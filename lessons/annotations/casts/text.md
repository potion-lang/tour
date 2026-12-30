# Casts of structs

`@Operator.cast` makes a struct's function a cast: `(Fahrenheit) today` calls the one that takes a `Celsius` and gives a `Fahrenheit`. Either of the two structs may have it.

With `implicit: true` you need not write the cast: a string becomes a `Tag` where a `Tag` is expected, and a `Tag` a string, also in `"${tag}"`. Keep that for what cannot fail and loses nothing.

`Decimal` has casts too. An `int` becomes one by itself, and `(Decimal) "19.90"` is written.
