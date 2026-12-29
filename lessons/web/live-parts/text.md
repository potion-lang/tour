# Parts of a live page

A `Live` can stand in the `render` of another one. Each has a state of its own: `asked` below belongs to one row.

`key` says which row is which when the list changes, and `update` what a row takes from the new values: here the name, while `asked` stays.

`init` runs when a part appears. There `c.listen(topic, key, change)` changes it with each message of a `Topic`, so all visitors see the same list, and `c.later(ms, change)` changes it once, after a while.

When the connection is lost, the page starts anew. A server `WaitingPages` lets it wait for the browser: `Http.live(req, page, layout, waiting: Ok(App.Waiting))`.
