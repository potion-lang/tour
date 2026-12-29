# extern server

Many Erlang libraries run a process of their own: a database pool, a web server. An `extern server` puts such a process under your supervisor, with functions that have types.

`start` starts it, under the `name` that Potion gives it. The exported functions get that name first, and callers leave it out: `App.Staff.join("tea", self())`.

An Erlang function may ask for the pid of a server of yours: `Process.pid(App.Cart)` gives it, or `#none` when the server is not running.

Below it is `pg`, which comes with Erlang and keeps groups of processes.
