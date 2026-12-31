# Sets

A `Set<T>` holds each value once and answers quickly whether it has one. `Set.from` makes it from a list. An empty one needs its type: `Set.from<string>([])`.

It is a struct, so `add` and `remove` give a new set. `union`, `intersection` and `difference` put two sets together, and two sets with the same values are equal, whatever order they were made in.

A `for` goes over the values, and `to_list` gives them sorted.
