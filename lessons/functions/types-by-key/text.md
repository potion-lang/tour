# Types by key

A list of options holds a different type for each key. `E[K]` is the type that key `K` has in an `E`: with these options it is an `int` for `#port` and a `string` for `#name`. `K: atom` is the atom that the call writes.

So one function gives each key its own type. Ask for `#prot`, or give `"80"` where the port goes, and it does not compile.

In the function, the pattern `(==key, value)` finds the entry with that key, and its `value` is an `E[K]`.
