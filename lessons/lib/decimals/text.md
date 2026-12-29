# Decimal numbers

A `float` cannot hold 0.1 exactly, so money does not belong in one. A `Decimal` holds every digit it is given.

`add`, `subtract` and `multiply` are exact. A division may never end, so `divide(3, 2)` says how many digits to keep after the point. `format(2)` writes a price with both of its digits.

`Decimal.of` is for numbers in your program and raises if the text is not one. For text from elsewhere, `Decimal.parse` gives an `Option`.

`<` does not work on decimals. `compare` says `#less`, `#equal` or `#greater`.
