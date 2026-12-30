//! The allocator of the process that compiles one program and ends. The
//! compiler makes many small values, and a general allocator takes about a
//! quarter of its time. Here a small block is cut from a large piece, and a
//! freed one waits in its thread's list for the next of its size.
//!
//! Nothing goes back to the system before the process ends, so this is off
//! until [`on`]: the pool lives as long as the server and never calls it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

pub struct Arena;

static ON: AtomicBool = AtomicBool::new(false);

/// For the rest of this process. Call it while there is one thread: another
/// could give the system a block that is not the system's.
pub fn on() {
    ON.store(true, Relaxed);
}

const PIECE: usize = 1 << 20;
/// Sizes and places are multiples of it.
const STEP: usize = 16;
/// Larger blocks are the system's.
const MOST: usize = 1024;

thread_local! {
    /// What is left of the thread's piece: from, to.
    static LEFT: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
    /// The first free block of each size; each block holds the next one's place.
    static FREE: [Cell<*mut u8>; MOST / STEP + 1] = const { [const { Cell::new(null_mut()) }; MOST / STEP + 1] };
}

fn is_small(l: Layout) -> bool {
    l.size() <= MOST && l.align() <= STEP
}

/// A small block is as large as its list says, also one that the system gave
/// before [`on`]: it may end up in that list.
fn whole(l: Layout) -> Layout {
    // SAFETY: at most `MOST`, and `STEP` is a power of two.
    unsafe { Layout::from_size_align_unchecked(l.size().next_multiple_of(STEP), STEP) }
}

/// # Safety
/// `size` is a multiple of `STEP`, and at most `MOST`.
unsafe fn cut(size: usize) -> *mut u8 {
    LEFT.with(|left| {
        let (from, to) = left.get();
        if size <= to - from {
            left.set((from + size, to));
            return from as *mut u8;
        }
        let piece = System.alloc(Layout::from_size_align_unchecked(PIECE, STEP));
        if !piece.is_null() {
            left.set((piece as usize + size, piece as usize + PIECE));
        }
        piece
    })
}

// SAFETY: a block comes from the system, from a thread's piece (which is never
// given back) or from a list of blocks of just its size that nobody uses; a
// thread only touches its own piece and lists.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if !is_small(l) {
            return System.alloc(l);
        }
        let l = whole(l);
        if !ON.load(Relaxed) {
            return System.alloc(l);
        }
        FREE.with(|free| {
            let first = &free[l.size() / STEP];
            let block = first.get();
            if block.is_null() {
                return cut(l.size());
            }
            first.set(*block.cast::<*mut u8>());
            block
        })
    }

    unsafe fn dealloc(&self, block: *mut u8, l: Layout) {
        if !is_small(l) {
            return System.dealloc(block, l);
        }
        let l = whole(l);
        if !ON.load(Relaxed) {
            return System.dealloc(block, l);
        }
        FREE.with(|free| {
            let first = &free[l.size() / STEP];
            *block.cast::<*mut u8>() = first.get();
            first.set(block);
        })
    }

    unsafe fn realloc(&self, block: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(size, l.align());
        match (is_small(l), is_small(new)) {
            (false, false) => return System.realloc(block, l, size),
            (true, true) if whole(l) == whole(new) => return block,
            _ => {}
        }
        let moved = self.alloc(new);
        if !moved.is_null() {
            std::ptr::copy_nonoverlapping(block, moved, l.size().min(size));
            self.dealloc(block, l);
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Blocks of all sizes, grown, shrunk and freed (also by another thread),
    /// keep what was written; `on` comes in the middle, as in a run.
    #[test]
    fn blocks_keep_what_they_hold() {
        let mut seed = 1u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        let mut blocks: Vec<(*mut u8, Layout, u8)> = Vec::new();
        let check = |(p, l, b): (*mut u8, Layout, u8)| unsafe {
            assert_eq!(p as usize % l.align(), 0);
            assert!(std::slice::from_raw_parts(p, l.size()).iter().all(|x| *x == b));
        };
        for k in 0..60_000 {
            if k == 20_000 {
                on();
            }
            let (size, byte) = (1 + next(if k % 10 == 0 { 5000 } else { 200 }), k as u8);
            match next(5) {
                0 | 1 if blocks.len() < 2000 => unsafe {
                    let l = Layout::from_size_align(size, 1 << next(7)).unwrap();
                    let p = Arena.alloc(l);
                    p.write_bytes(byte, size);
                    blocks.push((p, l, byte));
                },
                2 if !blocks.is_empty() => unsafe {
                    let (p, l, b) = blocks.swap_remove(next(blocks.len()));
                    check((p, l, b));
                    let q = Arena.realloc(p, l, size);
                    let new = Layout::from_size_align(size, l.align()).unwrap();
                    assert!(std::slice::from_raw_parts(q, size.min(l.size())).iter().all(|x| *x == b));
                    q.write_bytes(byte, size);
                    blocks.push((q, new, byte));
                },
                _ if !blocks.is_empty() => unsafe {
                    let (p, l, b) = blocks.swap_remove(next(blocks.len()));
                    check((p, l, b));
                    Arena.dealloc(p, l);
                },
                _ => {}
            }
        }
        let rest: Vec<(usize, Layout, u8)> = blocks.into_iter().map(|(p, l, b)| (p as usize, l, b)).collect();
        let free = move || rest.into_iter().for_each(|(p, l, b)| unsafe {
            check((p as *mut u8, l, b));
            Arena.dealloc(p as *mut u8, l);
        });
        std::thread::spawn(free).join().unwrap();
    }
}
