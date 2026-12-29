# A struct's own JSON: JsonValue

A struct is an object in JSON. One that implements `JsonValue<Raw>` is another value instead: `to_json` gives it, and `from_json` reads it back or says why it cannot.

Here an `Email` is a plain string in JSON, and still a type of its own in the program. The error of `from_json` comes with its place.

`Decimal` does the same: it is written as a string, so no digit is lost, and is read from a string or a number.
