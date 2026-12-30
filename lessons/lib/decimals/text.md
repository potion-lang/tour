# Decimal numbers

A `float` cannot hold 0.1 exactly, so money does not belong in one. A `Decimal` holds every digit it is given.

`+`, `-` and `*` are exact, and take an `int` on either side: `3 * price`. A division may never end, so there is no `/`: `divide(3, 2)` says how many digits to keep after the point. `format(2)` writes a price with both of its digits.

An `int` becomes a `Decimal` by itself. `(Decimal) "19.90"` is for numbers in your program and raises if the text is not one. For text from elsewhere, `Decimal.parse` gives an `Option`.
