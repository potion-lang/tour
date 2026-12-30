//! One run, from outside the sandbox: starts it, watches it, reads what comes
//! out and cleans up. The tour's server (`src/` of the repository, in Potion)
//! starts `potion-tour run` for each.

use crate::program::{Compiled, Finding, Job, TO_VM};
use crate::sandbox;
use serde::{Deserialize, Serialize};
use std::io::{PipeReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::RecvTimeoutError;
use std::time::{Duration, Instant};

/// The longest program, in bytes.
pub const LONGEST_PROGRAM: usize = 32 * 1024;
/// The most a program can print, in bytes, with its result.
const LONGEST_OUTPUT: usize = 128 * 1024;
/// The most compiled code the page gets, in bytes.
const LONGEST_CODE: usize = 1024 * 1024;
/// How long a run may take, with compiling.
const TIME: Duration = Duration::from_secs(10);
/// The memory a run may use, in bytes.
const MEMORY: u64 = 256 * 1024 * 1024;
/// How often its time and memory are looked at.
const WATCH: Duration = Duration::from_millis(10);

/// What the page gets.
#[derive(Serialize, Default, Debug, PartialEq)]
pub struct Outcome {
    /// A compile error; nothing ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compile_error: Option<Finding>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<Finding>,
    /// What the program printed.
    pub output: String,
    /// What `main` gave, in Potion's notation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// An error while it ran, and its place if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Asked for the compiled code ([`Job::Show`]): it as Erlang, and the
    /// Rust of its pure functions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub erlang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rust: Option<String>,
}

/// The VM's answer (runtime/tour_run.erl).
#[derive(Deserialize, Default)]
struct Answer {
    value: Option<String>,
    error: Option<String>,
    line: Option<usize>,
    file: Option<String>,
    version: Option<String>,
}

/// Why there is no outcome.
pub enum Failure {
    /// The run went wrong, not the program. The slot is clean.
    Run(String),
    /// The slot could not be cleaned: it must not be used again.
    Slot(String),
}

enum End {
    Done,
    Time,
    Memory,
    Output,
}

/// Runs `source` in `slot`, or shows it compiled, and cleans the slot. The
/// caller gives a slot to one run at a time.
pub fn run(ebin: &Path, slot: u32, source: &[u8], job: Job) -> Result<Outcome, Failure> {
    let ready = Ready::new(ebin, slot)?;
    ready.run(source, job)
}

/// The two processes of a run (program.rs), started and without a program.
/// They end with the thread that started them.
pub struct Ready {
    slot: u32,
    compiler: Child,
    vm: Child,
    stdin: ChildStdin,
    stdout: PipeReader,
}

impl Ready {
    pub fn new(ebin: &Path, slot: u32) -> Result<Ready, Failure> {
        // (What a run left whose server was killed.)
        reap(slot).map_err(Failure::Slot)?;
        Ready::start(ebin, slot).map_err(|e| Failure::Run(e.to_string()))
    }

    fn start(ebin: &Path, slot: u32) -> std::io::Result<Ready> {
        let (slot_name, ebin) = (slot.to_string(), ebin.display().to_string());
        let errors = || if std::env::var_os("TOUR_DEBUG").is_some() { Stdio::inherit() } else { Stdio::null() };
        let (stdout, output) = std::io::pipe()?;
        let (orders, to_vm) = std::io::pipe()?;
        let vm = this(&["vm", &slot_name, &ebin])?.stdin(orders).stdout(output.try_clone()?).stderr(errors()).process_group(0).spawn()?;
        let mut compiler = this(&["sandbox", &slot_name, &ebin])?;
        compiler.stdin(Stdio::piped()).stdout(output).stderr(errors()).process_group(0);
        let fd = to_vm.as_raw_fd();
        unsafe {
            compiler.pre_exec(move || match fd == TO_VM {
                // (`dup2` to itself would keep it from the new program.)
                true if libc::fcntl(fd, libc::F_SETFD, 0) == 0 => Ok(()),
                false if libc::dup2(fd, TO_VM) == TO_VM => Ok(()),
                _ => Err(std::io::Error::last_os_error()),
            });
        }
        let mut compiler = compiler.spawn()?;
        let stdin = compiler.stdin.take().unwrap();
        Ok(Ready { slot, compiler, vm, stdin, stdout })
    }

    /// Whether both still wait: the system may have ended one, for its memory.
    pub fn waits(&mut self) -> bool {
        matches!((self.compiler.try_wait(), self.vm.try_wait()), (Ok(None), Ok(None)))
    }

    pub fn run(self, source: &[u8], job: Job) -> Result<Outcome, Failure> {
        let slot = self.slot;
        let outcome = in_slot(self, source, job);
        reap(slot).map_err(Failure::Slot)?;
        outcome.map_err(Failure::Run)
    }
}

fn this(args: &[&str]) -> std::io::Result<Command> {
    let mut c = Command::new(std::env::current_exe()?);
    c.args(args).env_clear().env("ERLANG", crate::program::erlang()).env("LANG", "C.UTF-8");
    if let Some(tmp) = std::env::var_os("TMPDIR") {
        c.env("TMPDIR", tmp);
    }
    Ok(c)
}

/// (A process of its own, since it becomes another user.)
fn reap(slot: u32) -> Result<(), String> {
    let status = this(&["reap", &slot.to_string()]).and_then(|mut c| c.stdin(Stdio::null()).status()).map_err(|e| e.to_string())?;
    if status.success() { Ok(()) } else { Err(format!("reap: {status}")) }
}

fn in_slot(ready: Ready, source: &[u8], job: Job) -> Result<Outcome, String> {
    let io = |e: std::io::Error| e.to_string();
    let Ready { slot, mut compiler, mut vm, mut stdin, mut stdout } = ready;
    let longest = if job == Job::Show { LONGEST_CODE } else { LONGEST_OUTPUT };
    let pids = [compiler.id(), vm.id()];
    let kill = || -> Result<(), String> {
        match sandbox::is_root() {
            true => reap(slot),
            false => {
                pids.iter().for_each(|&pid| unsafe {
                    libc::kill(-(pid as i32), libc::SIGKILL);
                });
                Ok(())
            }
        }
    };
    let started = Instant::now();
    // (A program that cannot be compiled may not read all of it. It fits into
    // the pipe, so this does not wait.)
    let _ = stdin.write_all(if job == Job::Show { b"s" } else { b"r" });
    let _ = stdin.write_all(source);
    drop(stdin);

    let (send, parts) = std::sync::mpsc::sync_channel::<Vec<u8>>(4);
    std::thread::spawn(move || {
        let mut part = vec![0; 16 * 1024];
        while let Ok(n @ 1..) = stdout.read(&mut part) {
            if send.send(part[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    let mut text = Vec::new();
    let mut watched = started;
    let mut compiled = None;
    let end = loop {
        match parts.recv_timeout(WATCH) {
            Ok(part) => {
                text.extend_from_slice(&part);
                if text.len() > longest {
                    text.truncate(longest);
                    break End::Output;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break End::Done,
            Err(RecvTimeoutError::Timeout) => {}
        }
        if compiled.is_none() {
            compiled = compiler.try_wait().map_err(io)?;
            // There is nothing to run: the VM need not get ready for it.
            if compiled.is_some_and(|s| !s.success()) {
                kill()?;
            }
        }
        // (Also while it prints without a pause.)
        if watched.elapsed() >= WATCH {
            watched = Instant::now();
            if started.elapsed() > TIME {
                break End::Time;
            }
            if memory(&pids, slot) > MEMORY {
                break End::Memory;
            }
        }
    };
    // Whatever is left goes, also when the program closed its output.
    kill()?;
    let ran = vm.wait().map_err(io)?;
    let compiled = compiler.wait().map_err(io)?;
    let status = if compiled.success() { ran } else { compiled };
    let mut outcome = read(&text, end, status)?;
    if job == Job::Show && outcome.compile_error.is_none() {
        let code = std::mem::take(&mut outcome.output);
        match outcome.error {
            None => outcome.erlang = Some(code),
            Some(_) => outcome.error = Some("the compiled code is too long to show".to_string()),
        }
    }
    Ok(outcome)
}

fn failed(error: &str) -> Outcome {
    Outcome { error: Some(error.to_string()), ..Default::default() }
}

/// The memory a run uses now, in bytes: that of every process of its slot's
/// user, since a program can start Erlang again. Without root all runs have
/// one user, and only the two it began with are known.
fn memory(pids: &[u32], slot: u32) -> u64 {
    let pages = |pid: u32| -> u64 { std::fs::read_to_string(format!("/proc/{pid}/statm")).ok().and_then(|s| s.split(' ').nth(1)?.parse().ok()).unwrap_or(0) };
    let user = format!("Uid:\t{}\t", sandbox::FIRST_UID + slot);
    let used: u64 = match std::fs::read_dir("/proc") {
        Ok(all) if sandbox::is_root() => all
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse().ok())
            .filter(|p| std::fs::read_to_string(format!("/proc/{p}/status")).is_ok_and(|s| s.contains(&user)))
            .map(pages)
            .sum(),
        _ => pids.iter().map(|&pid| pages(pid)).sum(),
    };
    used * unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64
}

/// Takes the output apart (see `program`).
fn read(text: &[u8], end: End, status: std::process::ExitStatus) -> Result<Outcome, String> {
    let late = match end {
        End::Done => None,
        End::Time => Some(format!("stopped: it ran for more than {} seconds", TIME.as_secs())),
        End::Memory => Some(format!("stopped: it used more than {} MB of memory", MEMORY / 1024 / 1024)),
        End::Output => Some("stopped: it printed too much".to_string()),
    };
    let text = String::from_utf8_lossy(text);
    let Some((compiled, rest)) = text.strip_prefix('\u{1f}').and_then(|t| t.split_once('\n')) else {
        // The compiler itself ran out of something, or the sandbox failed.
        return match late {
            Some(why) => Ok(failed(&why)),
            // (The compiler's stack, or memory, was not enough.)
            None if matches!(status.signal(), Some(libc::SIGABRT | libc::SIGSEGV)) => {
                Ok(failed("the compiler gave up on this program: something in it is too large or nested too deeply"))
            }
            None => Err(format!("no answer from the sandbox ({status})")),
        };
    };
    let compiled: Compiled = serde_json::from_str(compiled).map_err(|e| e.to_string())?;
    let mut outcome = Outcome { compile_error: compiled.error, warnings: compiled.warnings, rust: compiled.rust, ..Default::default() };
    if outcome.compile_error.is_some() {
        return Ok(outcome);
    }
    let answer = rest.rsplit_once("\n\u{1f}").and_then(|(output, json)| Some((output, serde_json::from_str::<Answer>(json.trim_end()).ok()?)));
    match answer {
        Some((output, a)) => {
            outcome.output = output.to_string();
            (outcome.value, outcome.error) = (a.value, a.error);
            (outcome.line, outcome.file, outcome.version) = (a.line, a.file, a.version);
        }
        None => {
            outcome.output = rest.to_string();
            outcome.error = Some(late.unwrap_or_else(|| "stopped: it used too much memory or CPU time, or ended the Erlang VM".to_string()));
        }
    }
    Ok(outcome)
}
