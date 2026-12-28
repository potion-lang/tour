# fields<T>(): the fields of a struct

A default body in an interface can go through the fields of the struct that implements it. `fields<T>()` stands for them: `f.name` is a field's name, and `f.of(value)` its value in `value`, with the field's own type.

The compiler writes the list out for each struct, before it checks types. So `Text.of` is chosen for each field, and nothing is looked up while the program runs. Give `Place` a field `size: float` and the compiler says that no `Text.of` takes it.

An `if` leaves fields out, as in `names`. The result can also be a map: `{f in fields<T>() -> [f.name]: f.of(value)}`.
