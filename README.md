# The Potion language tour

Online at https://tour.potion-lang.org.

A website that teaches Potion one short lesson at a time. Each lesson has a
program that the reader can change and run. The server compiles the program and
runs it on the BEAM, in a sandbox.

The website is written in Potion, with [potion_web](https://github.com/potion-lang/web):
`src` has the server, `priv/public` what the browser gets as it is, without any
JavaScript packages. For each run it starts `potion-tour`, a small Rust program
in `sandbox` that uses the compiler as a library.

`Main.erl` and `Main.rs`, at the bottom of the page, show the program as `potion build` compiles it, with a
tab for each module.
The tour itself runs pure functions on the BEAM, so the server needs no Rust.

## Try it

With Docker, on any system:

```bash
docker build -t potion-tour .
docker run --rm -p 8080:8080 potion-tour
```

Then open http://localhost:8080. (On a public server use compose.yaml, which
limits the container further.)

Without Docker it needs Linux, because the sandbox does, Erlang/OTP 29 or
newer, Elixir, `potion`, and clones of [potion](https://github.com/potion-lang/potion) and [web](https://github.com/potion-lang/web)
next to this repository. Then:

```bash
(cd sandbox && cargo run --release -- prepare)   # once per change to the compiler, its library or the web package
potion start
```

(It listens on every address of the machine, not only on 127.0.0.1.)

## Lessons

`src/Contents.potion` lists the chapters and lessons in order. A lesson is a folder,
`lessons/<chapter>/<lesson>/`, with three files:

- `text.md`: the text. Its first line is the title (`# Servers`).
- `code.potion`: the program. The tour runs `main` of the module that has one,
  then its tests.
- `output.txt`: what the program prints and returns. `Check.write` makes it.

```bash
export TOUR_ADDRESS=127.0.0.1:0   # any free port, next to a tour that runs
potion run Check lessons          # does every lesson still give its output.txt?
potion run Check write            # write the outputs anew, then read the diff
```

A program can have more than one file, and more than one version. Lines of
their own start them:

```text
// file: Shop/Prices.potion     (or schema.sql, Prices.test.potion)
// version 0.2
```

The page shows each file in a tab of its own, with a row of tabs for each
version. (Such a line typed into a file starts a new tab at the next run.)

The program begins in `main.potion`. The tour runs `main` of the first version,
loads the next one into the running system as `potion start --watch` does, and
runs its `main`. A version keeps the files it does not write again. A `.sql`
file is the schema that queries are checked against. A folder with a
`potion.toml` is a package, with its code in `src`, and the program depends on
it (`// file: kargo/potion.toml`, `// file: kargo/src/Rates.potion`). `use Web;`
brings in [the web package](https://github.com/potion-lang/web). `sandbox/src/parts.rs` has the rules.

Run `prepare` and `Check lessons` after a change to the language, the built-in library
or the compiler's messages. The Docker build runs both too, and fails if a
lesson does not give its output. Pages are made when the server starts, so
restart it to see a change.

The Docker build does not use the clones next to this repository. It gets the
compiler and the web package from GitHub, at the two commits named at the top
of the `Dockerfile`. When `Check lessons` passes with newer ones, `./pin.sh` writes them
there. The tour goes on with the old ones until then.

The tests start real servers, from a release of the project, and try to break
out of the sandbox. Run them as root too: only then does each run get a user of
its own.

```bash
potion release
rm -rf _build/server && mkdir _build/server && tar xzf _build/release/tour-*.tar.gz -C _build/server
(cd sandbox && cargo test --release)
```

## Put it on a server

It needs:

- Linux with kernel 5.13 or newer (6.7 or newer is better: Landlock then
  covers TCP as well) on x86-64 or ARM64, with systemd
- Docker with Compose (the script installs it on Ubuntu)
- 2 CPU cores, and 2 GB of memory for the tour and its builds
- a domain that points to it, and ports 80 and 443 open

On the server:

```bash
curl -fsSL https://raw.githubusercontent.com/potion-lang/tour/main/server.sh -o potion-tour.sh
sudo bash potion-tour.sh tour.example.com
```

[server.sh](server.sh) gets the tour into `/opt/potion-tour`, builds the tour,
puts it online with HTTPS, and shows the webhook to add on GitHub. Run it again
to update, to change the domain or after a change to the machine's other
sites; `--help` lists the rest. It keeps its settings in
`/opt/potion-tour/.env`. There you can also set the variables of
[compose.yaml](compose.yaml), such as `TOUR_SLOTS` and `TOUR_MEMORY`.

After a change of domain (`server.sh new.example.com`) the old one sends readers
to the same page at the new one, as long as its DNS record points to the server.
`--redirect old.example.com` adds such a domain by hand, and `--no-redirect`
drops them all. GitHub follows no redirects, so `/hooks/github` stays at the old
domain too; give the webhook the new address before the old domain goes.

### Next to other sites

The script looks at who has ports 80 and 443:

- **Nobody**: the tour gets a Caddy of its own.
- **A Caddy in Docker**, such as another project's: the tour's site
  ([proxy/site.caddy](proxy/site.caddy)) is added to the configuration that
  runs there, wherever it came from ([sandbox/src/front.rs](sandbox/src/front.rs)). Its other
  sites and its files do not change. It forgets the tour when it restarts or
  loads its file again, so the service `potion-tour-proxy` looks after each
  start of a container and every five minutes. Loading the site for the first
  time can close the other sites' open WebSocket connections once.
- **Something else**: the tour listens on `127.0.0.1:8095`, and the script
  shows what that web server needs. It must overwrite `X-Real-IP`, or a reader
  can get around the limit on runs.

The tour gives way to the machine's other services when the CPU is busy, and a
build leaves them a core. It does not start with too little free memory.

### Updates after a push

GitHub's webhook goes to `/hooks/github`. The server checks its signature
(`TOUR_WEBHOOK_SECRET`) and leaves an empty file in a volume. That is all the
container can do: on the machine, `potion-tour-update.path` sees the file and
starts `potion-tour-update.service`, which gets the branch from GitHub, builds
it and replaces the container.

The old version runs during the build. It stays when the build fails, which it
does when a lesson does not give its `output.txt`, and it comes back when the
new version does not start. See what happened with
`journalctl -u potion-tour-update`; try again with GitHub's "Redeliver", or by
running the script.

### By hand

Without the script:

```bash
TOUR_DOMAIN=tour.example.com docker compose up -d --build
```

`/health` answers `ok` while programs can be run.

| Variable | Meaning |
| --- | --- |
| `TOUR_ADDRESS` | an address with the port to listen on (`127.0.0.1:8080`); the server listens on every address |
| `TOUR_SLOTS` | how many programs run at once (the number of cores) |
| `TOUR_IP_HEADER` | the header with the reader's address, behind a web server |
| `TOUR_WEBHOOK_SECRET` | the secret of GitHub's webhook (none: no webhook) |
| `TOUR_BRANCH` | the branch whose pushes ask for an update (`main`) |
| `TOUR_UPDATE_REQUEST` | the file that asks for it (`/updates/requested`) |
| `TOUR_LESSONS` | the folder with the lessons (`lessons`) |
| `TOUR_SANDBOX` | the program that runs programs (`sandbox/target/release/potion-tour`) |
| `TOUR_EBIN` | the folder that `prepare` fills (`sandbox/target/ebin`) |

## The sandbox

A reader's program may call any Erlang function, so it is treated as hostile.
Every run has two new processes, the compiler and the Erlang that runs the
program. Both give up their rights before they read anything of it:

- a user of its own, and an empty folder that is deleted afterwards
- Landlock: it can read Erlang and the system's libraries, and write only in
  its folder
- seccomp: no sockets, no namespaces, no tracing of other processes
- limits: 10 seconds, 256 MB of memory for all of its processes together, 128 KB of output

The two are started before there is a program (`sandbox/src/pool.rs`), so that
nobody waits for Erlang to start: each slot has a pair that waits, with about
75 MB of memory. A pair runs one program and is gone. So the one with the
compiler gives no memory back to the system before it ends, which saves about a
fifth of its time (`sandbox/src/arena.rs`).

What the compiler finds out about the lib and the web package is the same in
every run: `prepare` keeps it (`run.cache` and `show.cache`, beside the compiled
modules), and the runs only read it.

The server gives each address 20 runs and then one every two seconds, and lets
it use half of the slots at the same time.
Compose adds a second wall: the container has a read-only file system, no way
out to the network, only the two rights it needs to change users, and limits on
its memory, processes and CPU. Nothing a reader writes is kept.

`sandbox/src/sandbox.rs` has the details.
