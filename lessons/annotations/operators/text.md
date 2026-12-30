# Operators of structs

The annotations of `Operator` make a struct's function an operator. `a + b` calls the function marked `@Operator.add`, and `+=` uses it too.

With `commutative: true`, one function does both `step * 2.0` and `2.0 * step`. A struct may have several functions for one operator: the types of the two sides pick one.

`@Operator.compare` goes on a function that says `#less`, `#equal` or `#greater`, an `Ordering`. It gives `<`, `<=`, `>` and `>=`. `==` always compares the fields.

There is one for each of `+ - * / %`, `& | ^ ~ << >>` and `-a`.
