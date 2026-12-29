# @validates and unique: true

Some annotations make no sense together, or not with these arguments. `@validates(from, to)` marks a function that the compiler calls for each field with both of them. It gets their arguments, in that order. `Ok()` means they are fine, and `Error(text)` is a compile error with your text.

It is a `pure function`, and it runs while compiling. It can use loops, lambdas and the lib's own functions, as `known` does. After 1 second the compiler gives up; `compile_timeout = 5_000` under `[build]` in `potion.toml` gives it 5.

`unique: true` says that an annotation goes on a field only once.

Swap the 9 and the 17 of `start`, give it a second `@Hours.from`, or write `"Mon Foo"` as the days, and press Run.
