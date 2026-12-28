# f.type: the type of a field

In `fields<T>()`, `f.type` is the field's type as a value: `#int` for an `int`, `(#Option, #string)` for an `Option<string>`. A `match` can turn it into something else, here a column of a database table.

`SqlType` says which types a column can have, so the `match` needs no `_`. A field of any other type is a compile error at that field. Add `tags: list<string>` to `User` to see it.

In a function that should take every type, the parameter is `unknown`. Its `match` then needs a `_`.
