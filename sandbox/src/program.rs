//! One run, inside the sandbox, in two processes: one compiles the program,
//! the other is the Erlang VM that runs it. Both start before there is a
//! program (pool.rs), and get ready for it.
//!
//! Standard output, which they share, is the only way out. The compiler's
//! answer is its first line: a 31 byte, then JSON ([`Compiled`]). What the
//! program prints comes next, and then the VM's answer, written the same way
//! (runtime/tour_run.erl).

use crate::parts::{self, Version};
use crate::sandbox;
use potion::ast::{Type, Visibility};
use potion::cache::{Mode, Setup};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const PROJECT: &str = potion::project::FILE;
/// The package that a program with `use Web;` gets.
const WEB: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/web.rs"));
/// Its `priv` folder, which `prepare` writes to `priv_folder`.
const PRIV: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/priv.rs"));

/// Where `Application.priv(#potion_web)` looks: beside the modules, as in a
/// release.
pub fn priv_folder(ebin: &Path) -> PathBuf {
    ebin.parent().unwrap_or(ebin).join("packages/potion_web/priv")
}
/// The modules of the package that `prepare` compiled, in the folder with the
/// lib's: a line for each, see `known`.
const COMPILED: &str = "web.modules";

/// What the compiler found out about the lib and the package when `prepare`
/// compiled them (potion's `src/cache.rs`): a file for each job, beside the
/// modules. The runs only read it.
fn checked(ebin: &Path, job: Job, mode: Mode) -> Setup {
    let file = if job == Job::Run { "run.cache" } else { "show.cache" };
    // (One Erlang for `prepare` and the runs: nothing to tell apart.)
    Setup { file: ebin.join(file), mode, also: String::new() }
}

/// A module as `prepare` writes it into `COMPILED`: the same line means the
/// same code, whatever the program around it is.
fn known(o: &potion::CompileOutput) -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    o.forms.hash(&mut hasher);
    format!("{:016x} {} {}", hasher.finish(), o.forms.len(), o.module)
}

/// The package's own schema: who uses each table, its name and its text.
const WEB_SCHEMAS: &[(&str, &str, &str)] = &[
    ("SqlSessions", "sessions", include_str!("../../../web/schema/sessions.sql")),
    ("SqlTokens", "oauth_tokens", include_str!("../../../web/schema/tokens.sql")),
];

/// The compiler's answer.
#[derive(Serialize, Deserialize, Default)]
pub struct Compiled {
    pub error: Option<Finding>,
    pub warnings: Vec<Finding>,
    /// Asked for the compiled code: the Rust of its pure functions.
    pub rust: Option<String>,
}

/// What to do with a program.
#[derive(Clone, Copy, PartialEq)]
pub enum Job {
    Run,
    /// Show what the compiler makes of it. Nothing of it runs.
    Show,
}

/// An error or a warning, and where it is.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Finding {
    pub message: String,
    pub file: String,
    /// The version that wrote the file, in a program with versions.
    pub version: Option<String>,
    pub line: usize,
    pub col: usize,
}

/// Where Erlang is (`ERLANG`, or where Docker's `erlang` images have it).
pub fn erlang() -> PathBuf {
    std::env::var_os("ERLANG").map_or("/usr/local/lib/erlang".into(), PathBuf::from)
}

/// Erlang's own start program. (`erl` is a shell script, and the sandbox has
/// no shell.)
fn erlexec(erlang: &Path) -> Result<PathBuf, String> {
    std::fs::read_dir(erlang)
        .map_err(|e| format!("{}: {e}", erlang.display()))?
        .flatten()
        .map(|d| d.path().join("bin/erlexec"))
        .find(|p| p.is_file())
        .ok_or_else(|| format!("no Erlang in {} (set ERLANG)", erlang.display()))
}

fn answer(compiled: &Compiled) {
    println!("\u{1f}{}", serde_json::to_string(compiled).unwrap());
}

/// Where the compiler tells the VM what to do: its file descriptor 3.
pub const TO_VM: i32 = 3;

/// `potion-tour sandbox <slot> <ebin>`: `r` or `s` (run or show) and the
/// program on standard input. An error in the program is an exit status too:
/// then the VM has nothing to do.
pub fn run(slot: u32, ebin: &Path) -> Result<(), String> {
    let erlang = erlang();
    let erlexec = erlexec(&erlang)?;
    let home = sandbox::enter(slot, &erlang, ebin)?;
    // (Read and checked once in a process, for every program.)
    potion::builtin::modules();
    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).map_err(|e| e.to_string())?;
    let job = if source.starts_with('s') { Job::Show } else { Job::Run };
    let source = source.get(1..).unwrap_or_default();

    let bin = erlexec.parent().unwrap();
    erlang_names(&erlang, bin, &home);
    // The compiler asks it about regex literals.
    std::env::set_var("ERL", &erlexec);
    // (And to run the code of `@validates` and `@embed`: small, as below.)
    std::env::set_var("ERL_FLAGS", "+S 1:1 +SDcpu 1:1 +SDio 1 +A 1 +P 65536 +Q 1024 +t 262144 +JMsingle true");

    let wrong = |error: Finding| {
        answer(&Compiled { error: Some(error), ..Default::default() });
        Err(String::new())
    };
    let mut versions = match parts::split(source) {
        Ok(versions) => versions,
        Err(error) => return wrong(error),
    };
    let names: Vec<Option<String>> = versions.iter().map(|v| v.name.clone()).collect();
    // Where something is: the version is the one that wrote the file.
    let found = |v: &Version, message: &str, file: &Path, span: Option<potion::error::Span>| Finding {
        message: message.to_string(),
        file: file.display().to_string(),
        version: v.from.get(file).and_then(|n| names[*n].clone()),
        line: span.map_or(1, |s| s.line.max(1)),
        col: span.map_or(1, |s| s.col.max(1)),
    };
    let main_file = Path::new(parts::MAIN);
    if job == Job::Show {
        versions.drain(..versions.len() - 1);
    }
    let work = work_folder(&home)?;
    let web = std::fs::read_to_string(ebin.join(COMPILED)).unwrap_or_default();
    let web: std::collections::HashSet<&str> = web.lines().collect();
    let mut compiled = Compiled::default();
    let mut plans = Vec::new();
    let last = versions.len() - 1;
    for (n, version) in versions.iter().enumerate() {
        let outputs = match compile(version, &home, job, checked(ebin, job, Mode::Fixed)) {
            Ok(outputs) => outputs,
            // (The web package's own files are not in the editor.)
            Err(e) if version.files.iter().any(|(f, _)| *f == e.path) => return wrong(found(version, &e.error.message, &e.path, Some(e.error.span))),
            Err(e) => return wrong(found(version, &format!("{}: {}", e.path.display(), e.error.message), main_file, None)),
        };
        // (The program's `provide` block is a module that is made for it.)
        let own = |o: &&potion::CompileOutput| !o.lib && !o.extern_only && (o.kind != "runtime" || potion::provide::is_block(&o.module));
        let forms = work.join(n.to_string());
        std::fs::create_dir(&forms).map_err(|e| e.to_string())?;
        // (The web package runs along, but is not shown. Its modules are in
        // `ebin`; one that is not as it was there, because the program has a
        // module of that name, is compiled and wins.)
        let shown = |o: &&potion::CompileOutput| {
            own(o) && (!o.module.starts_with("Web.") || job == Job::Run && !web.contains(known(o).as_str()))
        };
        let files = write_forms(outputs.iter().filter(shown), &forms)?;
        if job == Job::Show {
            let rust: Vec<String> = outputs.iter().filter(own).filter_map(|o| Some(own_rust(&o.module, o.rust.as_ref()?))).collect();
            compiled.rust = Some(rust.join("\n")).filter(|r| !r.is_empty());
            return tell_erlang(&work, format!("{{show, [{}]}}.\n", files.join(", ")), &compiled);
        }
        for o in outputs.iter().filter(own).filter(|o| version.files.iter().any(|(f, _)| *f == o.path)) {
            for w in &o.warnings {
                // (With the name that `@Allow` takes, as `potion` shows it.)
                let found = found(version, &format!("{} [{}]", w.message, w.kind.name()), &o.path, Some(w.span));
                // (A file that two versions share.)
                if !compiled.warnings.contains(&found) {
                    compiled.warnings.push(found);
                }
            }
        }
        let main = outputs.iter().filter(own).find_map(|o| {
            let f = o.ast.as_ref()?.functions.iter().find(|f| f.name == "main" && f.params.is_empty() && f.visibility == Visibility::Export)?;
            Some((o.beam(), f.ret == Type::Void))
        });
        let tests: Vec<String> = outputs
            .iter()
            .filter(own)
            .flat_map(|o| o.tests.iter().map(move |t| (o, t)))
            .map(|(o, t)| format!("{{{}, {}, <<{}/utf8>>}}", potion::codegen::atom(&o.beam()), potion::codegen::atom(&t.function), potion::repl::erl_string(&format!("{}: {}", o.module, t.name))))
            .collect();
        let main = match main {
            Some((module, void)) => format!("{{{}, {void}}}", potion::codegen::atom(&module)),
            None if !tests.is_empty() => "none".to_string(),
            None => return wrong(found(version, "the tour runs `export function main()`, and no module here has one", main_file, None)),
        };
        // Tests run once, at the end.
        let tests = if n == last { tests.join(", ") } else { String::new() };
        let mut structs = Vec::new();
        for o in &outputs {
            let Some(fields) = o.ast.as_ref().and_then(|a| a.fields.as_ref()) else { continue };
            let fields: Vec<String> = fields.iter().map(|f| format!("{{{}, any}}", potion::codegen::atom(&f.name))).collect();
            let name = potion::codegen::atom(&potion::codegen::struct_atom(&o.module));
            structs.push(format!("{name} => {{{}, [{}]}}", potion::repl::erl_string(&o.module), fields.join(", ")));
        }
        let name = potion::repl::erl_string(version.name.as_deref().unwrap_or(""));
        let sources: Vec<String> = version
            .files
            .iter()
            .map(|(f, _)| format!("{} => <<{}/utf8>>", potion::repl::erl_string(&f.display().to_string()), potion::repl::erl_string(names[version.from[f]].as_deref().unwrap_or(""))))
            .collect();
        plans.push(format!("{{{name}, [{}], {main}, [{tests}], #{{{}}}, #{{{}}}}}", files.join(", "), structs.join(", "), sources.join(", ")));
    }
    // The lib and the run-time modules are in `ebin`, already compiled.
    let plan = format!("{{run, [{}]}}.\n", plans.join(", "));
    tell_erlang(&work, plan, &compiled)
}

/// How the compiler works for a job, whatever the program is.
fn options(job: Job) -> potion::Options {
    let run = job == Job::Run;
    // `Show` is as `potion build` compiles: pure functions in Rust.
    potion::Options { no_nif: run, beam_fallback: run, keep_ast: run, tests: if run { potion::Tests::Check } else { potion::Tests::Leave }, ..Default::default() }
}

/// Compiles one version. Its files are in `home` for that long: the
/// compiler looks for the parts of a declaration on disk.
fn compile(version: &Version, home: &Path, job: Job, cache: Setup) -> Result<Vec<potion::CompileOutput>, potion::FileError> {
    let is = |f: &Path, ending: &str| f.to_string_lossy().ends_with(ending);
    let mut schema: Vec<(PathBuf, String)> = version.files.iter().filter(|(f, _)| is(f, ".sql")).cloned().collect();
    schema.sort();
    let mut sources: Vec<(PathBuf, String)> = version.files.iter().filter(|(f, _)| is(f, ".potion")).cloned().collect();
    if sources.iter().any(|(_, text)| text.lines().any(|l| l.trim().strip_prefix("use Web").is_some_and(|l| l.starts_with([';', '.', ' '])))) {
        // Compiled as files of the program, the package's queries need its
        // tables in the program's schema: only where `SqlSessions` or
        // `SqlTokens` is used.
        let used = |name: &str| version.files.iter().any(|(_, text)| text.contains(name));
        let left_out = |f: &str| WEB_SCHEMAS.iter().any(|(name, _, _)| f == format!("Web/{name}.potion") && !used(name));
        sources.extend(WEB.iter().filter(|(f, _)| !left_out(f)).map(|(f, text)| (PathBuf::from(f), text.to_string())));
        for (name, table, text) in WEB_SCHEMAS {
            if used(name) && !schema.iter().any(|(_, s)| s.contains(&format!("create table {table}"))) {
                schema.push((PathBuf::from(format!("Web/{table}.sql")), text.to_string()));
            }
        }
    }
    let tests = match job {
        Job::Run if sources.iter().any(|(f, _)| potion::partial::is_test_file(f)) => potion::Tests::Run,
        Job::Run => options(job).tests,
        Job::Show => {
            sources.retain(|(f, _)| !potion::partial::is_test_file(f));
            options(job).tests
        }
    };
    // Folders with a potion.toml are packages, which the program depends on.
    let packages = packages(version)?;
    sources.retain(|(f, _)| !packages.iter().any(|(_, folder)| f.starts_with(folder)));
    let options = potion::Options {
        version: version.name.clone(),
        sql: (!schema.is_empty()).then(|| potion::sql::Setup { dialect: "postgres".to_string(), files: schema, database: None }),
        tests,
        cache: Some(cache),
        extra_sources: if packages.is_empty() { Vec::new() } else { sources.clone() },
        ..options(job)
    };
    let mut written = Vec::new();
    let in_packages = version.files.iter().filter(|(f, _)| packages.iter().any(|(_, folder)| f.starts_with(folder)));
    let embedded = version.files.iter().filter(|(f, _)| parts::is_embedded(&f.to_string_lossy()));
    for (f, text) in sources.iter().chain(in_packages).chain(embedded) {
        let path = home.join(f);
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(&path, text);
        written.push(path);
    }
    let outputs = if packages.is_empty() {
        potion::compile_sources_with(sources, &[], &options)
    } else {
        // (The program's own files are `extra_sources`: it has no `src`.)
        potion::project::Project::load_str("[project]\nname = \"tour_program\"\n", Path::new(""))
            .map_err(|e| in_file(PROJECT.into(), e))
            .and_then(|mut project| {
                project.path_dependencies = packages.into_iter().collect();
                potion::compile_project(&project, &options)
            })
    };
    for path in written {
        let _ = std::fs::remove_file(&path);
        let folders = path.ancestors().skip(1).take_while(|f| *f != home);
        for folder in folders {
            let _ = std::fs::remove_dir(folder);
        }
    }
    outputs
}

/// The packages among the files: the name and the folder of each.
fn packages(version: &Version) -> Result<Vec<(String, PathBuf)>, potion::FileError> {
    let tomls = version.files.iter().filter(|(f, _)| f.file_name().is_some_and(|n| n == PROJECT));
    tomls
        .map(|(f, text)| {
            let folder = f.parent().unwrap_or(Path::new("")).to_path_buf();
            let project = potion::project::Project::load_str(text, &folder).map_err(|e| in_file(f.clone(), e))?;
            if project.package.is_none() {
                return Err(in_file(f.clone(), "a folder with a potion.toml is a package here: it needs a `[package]` section".into()));
            }
            Ok((project.name, folder))
        })
        .collect()
}

fn in_file(path: PathBuf, message: String) -> potion::FileError {
    potion::FileError { path, source: String::new(), error: potion::error::CompileError::new(message, Default::default()) }
}

fn work_folder(home: &Path) -> Result<PathBuf, String> {
    let work = home.join(".tour");
    std::fs::create_dir(&work).map_err(|e| e.to_string())?;
    Ok(work)
}

/// The modules as files, and their names as Erlang strings.
fn write_forms<'a>(outputs: impl Iterator<Item = &'a potion::CompileOutput>, work: &Path) -> Result<Vec<String>, String> {
    outputs
        .map(|o| {
            let file = potion::write_forms(o, work).map_err(|e| e.to_string())?;
            Ok(potion::repl::erl_string(&file.display().to_string()))
        })
        .collect()
}

/// The part of a module's Rust that comes from the program. Before it are
/// hundreds of lines that are the same in every module.
fn own_rust(module: &str, rust: &str) -> String {
    const LAST: &str = "fn potion_native() -> bool {\n    true\n}\n";
    let Some((support, own)) = rust.split_once(LAST) else { return rust.to_string() };
    let left_out = support.lines().count() + LAST.lines().count();
    let mut out = format!("// The pure functions of `{module}`. Left out here: {left_out} lines of support\n// code that every module gets.\n");
    // The program's own atoms are declared among them.
    if let Some(atoms) = support.lines().find(|l| l.trim_start().starts_with("rustler::atoms!") && l.contains(" a0 = ")) {
        out += &format!("\nmod atoms {{\n{atoms}\n}}\n");
    }
    out + own
}

/// Gives the compiler's answer, and the VM the file that says what to do
/// (runtime/tour_run.erl).
fn tell_erlang(work: &Path, text: String, compiled: &Compiled) -> Result<(), String> {
    use std::os::fd::FromRawFd;
    let io = |e: std::io::Error| e.to_string();
    let plan = work.join("plan");
    std::fs::write(&plan, text).map_err(io)?;
    // (First, since the program may print at once.)
    answer(compiled);
    std::io::stdout().flush().map_err(io)?;
    let mut vm = unsafe { std::fs::File::from_raw_fd(TO_VM) };
    writeln!(vm, "{}", plan.display()).map_err(io)
}

fn erlang_names(erlang: &Path, bin: &Path, home: &Path) {
    for (name, value) in [("ROOTDIR", erlang), ("BINDIR", bin), ("EMU", Path::new("beam")), ("PROGNAME", Path::new("erl")), ("HOME", home), ("TMPDIR", home)] {
        std::env::set_var(name, value);
    }
}

/// `potion-tour vm <slot> <ebin>`: becomes the Erlang VM of the run, which
/// loads what it needs and waits for its standard input ([`tell_erlang`]).
pub fn vm(slot: u32, ebin: &Path) -> Result<(), String> {
    let erlang = erlang();
    let erlexec = erlexec(&erlang)?;
    let home = sandbox::enter(slot, &erlang, ebin)?;
    erlang_names(&erlang, erlexec.parent().unwrap(), &home);
    use std::os::unix::process::CommandExt;
    let error = std::process::Command::new(&erlexec)
        .env_remove("ERL")
        .env_remove("ERL_FLAGS")
        // One scheduler of each kind, small tables. (`+JMsingle`: machine code
        // without a memory file, which the file size limit stops.)
        .args(["-noshell", "+S", "1:1", "+SDcpu", "1:1", "+SDio", "1", "+A", "1", "+P", "65536", "+Q", "1024", "+t", "262144"])
        .args(["+pc", "unicode", "+Bd", "+JMsingle", "true", "-pa"])
        .arg(ebin)
        .args(["-s", "tour_run", "main"])
        .exec();
    Err(format!("{}: {error}", erlexec.display()))
}

/// The run-time modules written in Erlang (build.rs). Those written in Potion
/// come with the lib.
const RUNTIME: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/runtime.rs"));

/// The web package's modules, as a run compiles them.
fn web_modules(work: &Path, job: Job, cache: Setup) -> Result<Vec<potion::CompileOutput>, String> {
    // (With the names of `WEB_SCHEMAS`, so that nothing is left out.)
    let names: Vec<&str> = WEB_SCHEMAS.iter().map(|(name, _, _)| *name).collect();
    let program = format!("use Web;\n\n// {}\nmodule Main {{\n    export function main() {{ }}\n}}\n", names.join(" "));
    let version = Version { files: vec![(parts::MAIN.into(), program)], ..Default::default() };
    let outputs = compile(&version, &work.join("web"), job, cache).map_err(|e| e.render())?;
    Ok(outputs.into_iter().filter(|o| !o.lib && !o.extern_only && o.kind != "runtime" && o.module.starts_with("Web.")).collect())
}

/// `potion-tour prepare <ebin>`: compiles the lib, the web package, the
/// run-time modules and tour_run.erl, once, when the server is built.
pub fn prepare(ebin: &Path) -> Result<(), String> {
    let io = |e: std::io::Error| format!("{}: {e}", ebin.display());
    std::fs::create_dir_all(ebin).map_err(io)?;
    let work = ebin.join("forms");
    std::fs::create_dir_all(&work).map_err(io)?;
    // All of the lib and the package as the runs compile them.
    let compiled = |job: Job| {
        let cache = checked(ebin, job, Mode::All);
        let _ = std::fs::remove_file(&cache.file);
        let options = potion::Options { all_lib: true, cache: Some(cache.clone()), ..options(job) };
        let lib = potion::compile_sources_with(vec![(PathBuf::from("prepare.potion"), "module Prepare { }".to_string())], &[], &options).map_err(|e| e.render())?;
        Ok::<_, String>((lib, web_modules(&work, job, cache)?))
    };
    compiled(Job::Show)?;
    let (outputs, package) = compiled(Job::Run)?;
    let mut files = Vec::new();
    for o in outputs.iter().filter(|o| o.lib && !o.forms.is_empty()) {
        files.push(potion::write_forms(o, &work).map_err(io)?);
    }
    let mut web = String::new();
    for o in package {
        files.push(potion::write_forms(&o, &work).map_err(io)?);
        web += &format!("{}\n", known(&o));
    }
    std::fs::write(ebin.join(COMPILED), web).map_err(io)?;
    for (module, forms) in RUNTIME {
        let file = work.join(format!("{module}.abstr"));
        std::fs::write(&file, forms).map_err(io)?;
        files.push(file);
    }
    let runner = work.join("tour_run.erl");
    std::fs::write(&runner, include_str!("../runtime/tour_run.erl")).map_err(io)?;
    files.push(runner);
    let done = std::process::Command::new(erlang().join("bin/erlc")).arg("-W0").arg("-o").arg(ebin).args(&files).status().map_err(|e| format!("erlc: {e}"))?;
    if !done.success() {
        return Err("erlc failed".into());
    }
    let files = priv_folder(ebin);
    std::fs::create_dir_all(&files).map_err(io)?;
    for (name, text) in PRIV {
        std::fs::write(files.join(name), text).map_err(io)?;
    }
    std::fs::remove_dir_all(&work).map_err(io)
}
