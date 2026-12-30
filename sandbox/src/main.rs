//! Compiles and runs the programs of the Potion language tour, in a sandbox.
//! The site itself is written in Potion. See README.md.

mod arena;
mod front;
mod parts;
mod pool;
mod program;
mod runner;
mod sandbox;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[global_allocator]
static ARENA: arena::Arena = arena::Arena;

const USAGE: &str = "usage:
  potion-tour prepare            compile Potion's lib for the runs (once, after building)
  potion-tour ready              can programs run here? prints warnings
  potion-tour run <slot>         run the program on standard input, and print
  potion-tour run <slot> show    what the page gets, as JSON; `show`: only compile it
  potion-tour pool <slots>       keep the processes of the next runs ready
  potion-tour health             does the server at TOUR_ADDRESS run programs?
  potion-tour front              for server.sh: reads a Caddy's running
                                 configuration and the tour's site, and gives the
                                 two as one; nothing if it is there already

environment:
  TOUR_EBIN      the folder `prepare` fills (ebin, next to this program's folder)
  TOUR_ADDRESS   where the server listens (127.0.0.1:8080)
  ERLANG         Erlang's folder (/usr/local/lib/erlang)";

fn setting(name: &str, default: &str) -> String {
    std::env::var(name).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // (target/release/potion-tour: target/ebin.)
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.with_file_name("ebin"))).unwrap_or_default();
    let ebin: PathBuf = std::path::absolute(setting("TOUR_EBIN", &beside.to_string_lossy())).unwrap_or_default();
    let slot = |s: &str| s.parse::<u32>().map_err(|e| e.to_string());
    let result = match args.as_slice() {
        ["prepare"] => program::prepare(&ebin),
        ["ready"] => ready(&ebin),
        ["run", s] | ["run", s, "show"] => match slot(s) {
            Ok(s) => return run(s, &ebin, if args.len() == 2 { program::Job::Run } else { program::Job::Show }),
            Err(e) => Err(e),
        },
        ["pool", n] => slot(n).and_then(|n| pool::serve(&ebin, n)),
        ["health"] => health(),
        ["front"] => front(),
        // `run` starts these itself.
        ["sandbox", s, ebin] => {
            arena::on();
            slot(s).and_then(|s| program::run(s, Path::new(ebin)))
        }
        ["vm", s, ebin] => slot(s).and_then(|s| program::vm(s, Path::new(ebin))),
        ["reap", s] => slot(s).and_then(sandbox::reap),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Whether programs can run here.
fn ready(ebin: &Path) -> Result<(), String> {
    if !ebin.join("tour_run.beam").is_file() {
        return Err(format!("{} is empty: run `potion-tour prepare` first", ebin.display()));
    }
    if !sandbox::is_root() {
        println!("warning: not started as root, so programs run as this user. Fine on your own machine, not for a public server.");
    }
    if !sandbox::has_landlock() {
        println!("warning: this kernel has no Landlock, so programs can read this machine's public files.");
    }
    Ok(())
}

/// One program, from standard input. Exit status 2: the slot is not clean.
fn run(slot: u32, ebin: &Path, job: program::Job) -> ExitCode {
    let mut source = Vec::new();
    let read = std::io::stdin().take(runner::LONGEST_PROGRAM as u64 + 1).read_to_end(&mut source);
    let (code, text) = match read {
        Err(e) => (1, e.to_string()),
        Ok(n) if n > runner::LONGEST_PROGRAM => (1, "the program is too long".to_string()),
        Ok(_) => pool::run(ebin, slot, &source, job),
    };
    println!("{text}");
    ExitCode::from(code)
}

fn address() -> String {
    setting("TOUR_ADDRESS", "127.0.0.1:8080")
}

/// For the container's health check: its image has no curl.
fn health() -> Result<(), String> {
    use std::io::Write;
    let ask = || -> std::io::Result<String> {
        let mut server = std::net::TcpStream::connect(address().replace("0.0.0.0", "127.0.0.1"))?;
        server.set_read_timeout(Some(std::time::Duration::from_secs(4)))?;
        server.write_all(b"GET /health HTTP/1.1\r\nHost: tour\r\nConnection: close\r\n\r\n")?;
        let mut answer = String::new();
        server.read_to_string(&mut answer)?;
        Ok(answer)
    };
    let answer = ask().map_err(|e| e.to_string())?;
    match answer.starts_with("HTTP/1.1 200 ") {
        true => Ok(()),
        false => Err(answer),
    }
}

fn front() -> Result<(), String> {
    let input = std::io::read_to_string(std::io::stdin()).map_err(|e| e.to_string())?;
    if let Some(new) = front::front(&input)? {
        println!("{new}");
    }
    Ok(())
}
