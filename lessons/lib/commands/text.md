# Command

`Command.run` starts another program, waits for its end and gives a `Command.Done` with its exit `status` and its `output`. No shell reads the arguments, so nothing in them has to be quoted.

`input` is what the program reads, and `timeout` how many milliseconds it may take. `dir` and `env` are its folder and more environment variables. A program that is too slow, or writes too much, is ended together with the programs it started, and comes back as an `Error`.

The tour's server has no other programs, so here the answer is `#not_found`. On your computer this prints the lines from `tea` to `cake`.
