# Generic structs

A struct can take type parameters. `Page<string>` holds strings and `Page<int>` numbers, and the compiler works out which from the values you give.

The struct's functions know its `T`. They write only the type parameters they add, as `map` does with `U`.
