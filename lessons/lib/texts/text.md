# Working with text

`String` has the everyday tools: `replace`, `starts_with`, `ends_with`, `capitalize`, `repeat`. `split_once` cuts at the first separator only and gives an `Option`, since the separator may not be there.

`pad_end` fills a text up with spaces to a width, and `pad_start` does it at the front, also with another character: `String.pad_start("7", 3, "0")` is `007`.

`length`, `slice` and `characters` count what people see as characters, so `"ç"` is one, however many bytes it takes.
