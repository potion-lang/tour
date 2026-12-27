# Settings

Passwords, ports and addresses differ from machine to machine, so they come from environment variables. `Env.get` gives an `Option`. `Env.require` stops with an error when the variable is missing, which in a supervisor means that the program does not start half configured.

While developing, `[env] files = [".env"]` in `potion.toml` reads them from a file.

Erlang and Elixir libraries have settings of their own. An ordinary function of your project gives them, for each library by its name:

```potion
module Settings {
    export function all() -> {
        logger: [level: #info],
        mailer: [url: Env.require("MAIL_URL"), pool_size: 5],
    };
}
```

`potion.toml` names the function, and it runs once as the program starts:

```toml
[application]
supervisor = "App"
config = "Settings.all"
```

Your own program can keep settings there too, or in `sys.config`, as is usual on the BEAM. `Application.get<int>(#shop, #page_size)` reads one with its type, and gives `#none` when it is not set.
