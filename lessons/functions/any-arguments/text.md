# Any number of arguments

`...A` stands for any number of types, and `...args: A` takes that many arguments. `logged("area", area, 2.0, 3.5)` calls `area(2.0, 3.5)`, and `logged("greet", greet, "Ada")` calls `greet("Ada")`: one function for both.

Every argument is still checked. Leave out `3.5`, or write a string there, and it does not compile.

Such a function must be `inline`: each call is compiled for the number of arguments it has, so nothing is lost in speed. In the body, `args` can only be passed on, as `...args`.
