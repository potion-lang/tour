# Interfaces from others

An interface can be made from others: `interface Card for T: Named, Html.Renderable`. What is a `Card` is then a `Named` and a `Html.Renderable` too.

A struct lists only `Card`, and has the functions of all three. A `Card` goes wherever a `Named` is asked for, and a default body may use what the others have, as `label` does.

Take `name` out of `Tea`: the compiler asks for it.
