# scoped: provide for one block

Some values belong to one piece of work, such as the shop that a request is for. An entry marked `scoped` can be replaced inside a function: `provide { Shop: Shop(name) }` holds until its block ends.

`title` takes the shop with `= provided`, and `page` in between does not mention it. A task that is started in the block has it too. Other processes and servers do not, and after the block the program's own value is back.

Only a function's parameter can take a scoped value. A field would keep it for too long.
