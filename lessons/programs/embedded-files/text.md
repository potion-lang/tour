# Files in the program: @embed

`@embed("welcome.txt")` gives a constant the content of a file. The compiler reads it, so the program that runs needs the file no more. The constant has no `=`, and its type is written: `string` for text in UTF-8, or `bytes` for any file, such as a picture.

The path starts at the folder of the `.potion` file. When the file is missing, that is a compile error.

It is a constant like any other: functions, other constants and patterns can use it. For many or large files a project has the folder `priv/` instead.

Change `welcome.txt` in its tab, or misspell its name in `@embed`, and press Run.
