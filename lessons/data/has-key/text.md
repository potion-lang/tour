# Map.has_key and unchecked

`prices[drink]` compiles only where the compiler knows that the key is there. It knows after `Map.has_key`, after an assignment such as `counts[word] = 1;`, and for a map written out with that key.

A parameter can be any map, so a function has to check first. The check can be an `if`, the left side of `&&`, or the `if` of a comprehension, as in `total`.

Two keys may be the same when the program runs, and the later entry then replaces the earlier one. In `value`, `menu[a].price` compiles because the check before it says that `a` and `b` differ. It would compile without the check, too, if both entries had a `price`.

`unchecked prices[drink]` reads without the check. If the key is missing after all, it raises an error when the program runs, as the last line shows. Use it when you know something that the compiler cannot.

Take the `unchecked` away and see what the compiler says.
