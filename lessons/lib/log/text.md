# Log

`Log.info` writes a line about what the program did, `Log.warning` and `Log.error` about what is wrong. The second value holds fields of any type, which go after the text by name. `Log.context` adds fields to all later lines of the same process.

`Log.debug` lines are not written unless the program's settings have `logger: [level: #debug]`. There `format: #json` makes each line a JSON object, and `file: "log/shop.log"` writes the lines to a file instead of the standard error.

On your computer each line starts with its time, `2026-12-29T03:34:20.154Z`. The tour leaves it out.
