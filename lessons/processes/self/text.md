# self() without receives

In a function without `receives`, `self()` is a `pid<void>`: a process that others can watch, but that nobody can send anything to.

That is enough here: `keep` waits for the end of the process that opened the shop, and then cleans up.

The compiler warns about such a `self()`, because a `receives` may have been forgotten. Write the type to say that you mean it: `const me: pid<void> = self();`. Leave `: pid<void>` out and see.
