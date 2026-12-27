# with

`with` gives a function all its parameters but the first, and the result is a function that waits for that first one: `between.with(0, 100)` is `n -> between(n, 0, 100)`.

It is short where a function with one parameter is asked for, as in `List.map`. On a struct's function the struct is what stays open: `Counter.add.with(15)` is a `Fn<Counter, Counter>`, and works for any counter.

It works on every function: yours, those of the lib, and lambdas in a variable. To leave out another parameter than the first, write a lambda.
