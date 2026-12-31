# Raise and try

`raise` is for what should never happen: it stops the function, and everything that called it, with a message. Nothing in the types shows it, so for failures a caller should handle, return a `Result`.

`try` runs a call and turns an error into a `Result`. It catches Erlang's errors too, such as the division by zero here.

What went wrong is a `Failure`. `f.text()` is the error in words. Its `class`, `reason` and `stack` are what the BEAM has, so a `match` can take out one failure by its reason, and `raise f` lets every other one go on as it was.

An error that nobody catches ends the program. Put `share(100, 0);` on a line of its own at the top of `main` to see it.
