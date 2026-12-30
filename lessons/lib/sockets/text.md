# Sockets: Tcp, Udp, Unix

A program talks to others over the network with `Tcp`. `Tcp.connect` gives a socket to write to and read from, and `read_line` waits for a line, here for a second at most. A failure is an `Error` with a `SocketError`, such as `#refused` when nobody listens.

`Tcp.Server` takes connections and runs `handle` for each, in a process of its own. The connection closes when `handle` returns. When one fails, the others go on.

```potion
Tcp.Server(() -> Tcp.listen(4000), handle: Echo.talk) as Echo;
```

Without `host: "127.0.0.1"`, as here, it also answers other machines.

The tour's server allows no network, so here `ask` gives `#no_access`. On your computer, with `supervisor = "App"` under `[application]` in `potion.toml`, this starts the server and asks it:

```sh
potion run Main ask '<<"tea">>'
```

It prints:

```text
{ok,<<"you said tea">>}
```

`Unix.connect` and `Unix.listen` give the same sockets for programs on one computer, over a file such as `/tmp/echo.sock`. `Udp` sends single packets, which may get lost. For binary messages, `read_exactly` reads a number of bytes.
