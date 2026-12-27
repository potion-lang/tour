# Erlang's own strings

A Potion `string` is a binary, as in Elixir. Erlang's `"text"` is something else: a list of characters. Many functions of Erlang take or give one, and in an `extern` block its type is `list<int>`.

`String.to_charlist` makes one, `String.from_charlist` makes a `string` of one. A `string` given as it is mostly fails with `badarg` or `function_clause`.

Settings in `sys.config` need no conversion: `Application.get<string>(#shop, #title)` takes Erlang's `"text"` too.
