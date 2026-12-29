# Replies that come later

Sometimes a server cannot answer yet. Here the only table is taken, so the second guest has to wait until the first one leaves.

A `call` can take a `Caller<T>` right after the state: who is waiting. Then it may return only the new state, and the answer comes from `caller.reply(...)`, in the `call` itself or whenever the server has it. Until then the server takes other calls. If the state stays as it is, return nothing.

The server adds the `Caller`, so nobody passes it: `table.sit()` gives a `string`, as any `call` does.

A `call` that returns the reply itself can take a `Caller` too: `caller.process` tells who asks.
