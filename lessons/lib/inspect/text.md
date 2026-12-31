# Looking at a value

`IO.println` takes text. `IO.inspect` prints a value of any type as Potion writes it: a list, a map, a struct.

It gives the value back, so it can stand in the middle of a pipe while you look for a mistake. The second argument is a label for the line.

A running program does not know types such as `Option`, so `Ok(25)` is shown as what it is, `(#ok, 25)`.
