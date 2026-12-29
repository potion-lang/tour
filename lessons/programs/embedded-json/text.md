# JSON files as constants

With another type than `string` and `bytes`, `@embed` reads a `.json` file, as `Json.decode<list<Plan>>` would. But it does so while compiling: `PLANS` is a `list<Plan>`, not a `Result`, and a mistake in the file never reaches your users.

Fields with a default may be missing, and the checks of the fields apply. The error says where in the file the mistake is.

In `plans.json`, make a price `-5` or `"free"`, and press Run.
