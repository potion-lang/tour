# Live pages

A page can change without a reload, and without a script of your own. A struct that is a `Live` has a `render`, and functions that say what it becomes: `add` gives a new `Counter`.

`live-click=${c.on(Counter.add.with(15))}` calls one at a click. The state stays on the server: the browser sends the click over a WebSocket and gets back only what changed. A form does the same with `live-submit` and `c.on_form(...)`.

`Http.live` answers both the first request, with ordinary HTML, and the script that connects after it. The comments and `live-tag` in the HTML mark where the values are.

There is no browser here, so `main` shows that first HTML. The functions are ordinary ones, so a test can call them.
