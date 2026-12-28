# T([...]): build a struct from its fields

`T([f in fields<T>() -> ...])` is the way back: it builds the struct from one value for each field. With it, `from_row` makes any struct out of a map.

Between `<` and `>`, `f.type` is the type itself. `Columns.read<f.type>` is `read<string>` for `name` and `read<int>` for `age`, so each value is checked against its field.

The `?` leaves `from_row` at the first error. Take `"age"` out of the first row, and the answer is `no column age`.
