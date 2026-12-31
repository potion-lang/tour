# Grouping and splitting lists

`List.group_by` puts the elements in a map by a key, and `List.frequencies` counts how often each one is there. `List.partition` makes two lists, of those that pass a test and those that do not, and `List.chunk` cuts a list into pieces of the same length.

`List.with_index` pairs each element with its position, from 0. `min_by` and `max_by` find the element with the smallest or largest key.

`List.sort` knows numbers and texts. A struct may have an order of its own, as `Decimal` has: `List.sort_with` takes a function that compares two elements, here `Decimal.compare`.
