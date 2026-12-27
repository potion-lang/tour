# provide in a package

A package may have a `provide` block too, with its defaults. The one in the folder `kargo` has a `FlatRate`, so a program that uses it needs no entry for `Rates` and can just call `Shipping.cost(5)`.

The program's own block wins, in the package's code as well: `box` never mentions a rate, and still takes `Express`. Remove the `provide` block of `main.potion`, and both prices are the package's again.

A package leaves out what each program has to decide itself, such as its database. A program that forgets it then gets a compile error.

Two packages never change each other's calls: a block in a second package only counts for that package's own code.
