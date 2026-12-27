# provide and = provided

Code deep in a program often needs something that the program decides on: a store, a clock, a mailer. Passing it through every call is tiresome. A parameter or field with the default `provided` takes it from the program's `provide` block.

A program has one such block. An entry is a type and a value: whoever wants a `Greeter` gets `Friendly("Ada")`. The compiler fills it in, so a forgotten entry is a compile error and nothing is looked up while the program runs. Remove the `Greeter` line to see it.

A value that you pass yourself still wins. With `as`, a type can have a second entry, which `provided Night` takes. An entry with `once` is built at its first use and then kept.
