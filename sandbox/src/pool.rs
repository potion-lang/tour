//! Processes that wait for programs: `potion-tour pool <slots>` keeps the two
//! processes of the next run ready in each slot, so that nobody waits for
//! Erlang to start. Each pair runs one program and is gone; then the slot gets
//! a new one. `potion-tour run` asks here, and starts its own where no pool is.

use crate::program::Job;
use crate::runner::{self, Failure, Outcome, Ready};
use std::fs::File;
use std::io::{Read, Write};
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

/// Where the pool of this program and these compiled modules listens: one of
/// an older build is another one.
fn socket(ebin: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    let exe = std::env::current_exe().unwrap_or_default();
    exe.metadata().and_then(|m| m.modified()).ok().hash(&mut h);
    (exe, ebin).hash(&mut h);
    ebin.join("tour_run.beam").metadata().and_then(|m| m.modified()).ok().hash(&mut h);
    std::env::temp_dir().join(format!("potion-tour-{:016x}.pool", h.finish()))
}

/// Who has it has the slot: the pool as long as it lives, or one run without a
/// pool. (Two at once would end each other's processes.)
fn lock(slot: u32) -> std::io::Result<File> {
    File::options().create(true).append(true).open(std::env::temp_dir().join(format!("potion-tour-{slot}.lock")))
}

/// How long a run looks for a pool while something else has its slot.
const PATIENCE: Duration = Duration::from_secs(5);

/// One program, in the pool or without it.
pub fn run(ebin: &Path, slot: u32, source: &[u8], job: Job) -> (u8, String) {
    let started = Instant::now();
    loop {
        if let Some(answer) = ask(ebin, slot, source, job) {
            return answer;
        }
        match lock(slot) {
            Err(e) => return (1, format!("the slot's lock: {e}")),
            Ok(file) if file.try_lock().is_ok() => return answer(runner::run(ebin, slot, source, job)),
            Ok(_) if started.elapsed() > PATIENCE => return (1, format!("slot {slot} is in use")),
            Ok(_) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
}

fn answer(result: Result<Outcome, Failure>) -> (u8, String) {
    match result {
        Ok(outcome) => (0, serde_json::to_string(&outcome).unwrap()),
        Err(Failure::Run(e)) => (1, e),
        Err(Failure::Slot(e)) => (2, e),
    }
}

/// The program goes to the pool: `r` or `s`, the slot, the program. Back come
/// the exit status and the text of `potion-tour run`. `None`: there is none.
fn ask(ebin: &Path, slot: u32, source: &[u8], job: Job) -> Option<(u8, String)> {
    let mut pool = UnixStream::connect(socket(ebin)).ok()?;
    let mut request = vec![if job == Job::Show { b's' } else { b'r' }];
    request.extend(slot.to_le_bytes());
    request.extend(source);
    pool.write_all(&request).ok()?;
    pool.shutdown(Shutdown::Write).ok()?;
    let mut answer = Vec::new();
    pool.read_to_end(&mut answer).ok()?;
    let (code, text) = answer.split_first()?;
    Some((*code, String::from_utf8(text.to_vec()).ok()?))
}

struct Request {
    from: UnixStream,
    source: Vec<u8>,
    job: Job,
}

/// `potion-tour pool <slots>`: until the server ends.
pub fn serve(ebin: &Path, slots: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) };
    let path = socket(ebin);
    if UnixStream::connect(&path).is_ok() {
        return Err(format!("another pool listens at {}", path.display()));
    }
    let _ = std::fs::remove_file(&path);
    let io = |e: std::io::Error| format!("{}: {e}", path.display());
    let listener = UnixListener::bind(&path).map_err(io)?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).map_err(io)?;
    // A thread for each slot, for good: the processes end with the thread
    // that started them.
    let slots: Vec<_> = (0..slots)
        .map(|slot| {
            let (send, requests) = channel();
            let ebin = ebin.to_path_buf();
            std::thread::spawn(move || keep(&ebin, slot, requests));
            send
        })
        .collect();
    for mut from in listener.incoming().flatten() {
        let slots = slots.clone();
        std::thread::spawn(move || {
            let mut request = Vec::new();
            let longest = runner::LONGEST_PROGRAM as u64 + 5;
            if (&mut from).take(longest).read_to_end(&mut request).is_err() || request.len() < 5 {
                return;
            }
            let source = request.split_off(5);
            let job = if request[0] == b's' { Job::Show } else { Job::Run };
            let slot = u32::from_le_bytes([request[1], request[2], request[3], request[4]]);
            // (Of a slot that is not here, `ask` gets no answer.)
            if let Some(slot) = slots.get(slot as usize) {
                let _ = slot.send(Request { from, source, job });
            }
        });
    }
    Ok(())
}

fn keep(ebin: &Path, slot: u32, requests: Receiver<Request>) {
    let locked = lock(slot).and_then(|file| file.lock().map(|_| file));
    let mut next = Ready::new(ebin, slot).ok();
    for mut request in requests {
        let waiting = next.take().and_then(|mut ready| ready.waits().then_some(ready));
        let ready = waiting.map_or_else(|| Ready::new(ebin, slot), Ok);
        let (code, text) = answer(ready.and_then(|r| r.run(&request.source, request.job)));
        let _ = request.from.write_all(&[code]).and_then(|_| request.from.write_all(text.as_bytes()));
        drop(request);
        next = Ready::new(ebin, slot).ok();
    }
    drop(locked);
}
