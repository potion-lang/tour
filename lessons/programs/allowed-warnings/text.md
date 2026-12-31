# Allowing a warning

Each kind of warning has a name, shown at its end: `[prefer_const]`. `@Allow.prefer_const` above a line says that you know about it. It also goes above a `use` line, a function, or a whole `module` or `struct`.

An `@Allow` with nothing to silence is a warning itself, so none stay behind when the code changes.

Some functions are called for what they do, and their result is an extra. `@Allow.unused_result(in_callers: true)` on such a function is about the calls of it: `c.show();` is fine, while `c.add();` is a warning, because the new counter is lost.

For a whole project, `potion.toml` has `off = ["prefer_const"]` under `[warnings]`.
