# Tagged atoms

Some libraries hand out names. Erlang's `ets`, which keeps tables in memory, gives an atom for each table. As a plain `atom`, any other atom could go in its place.

`atom<#table>` is an atom with a tag, as `ref<#timer>` is a reference with one. Only what `ets.new` gave is a `Table`. It is still an atom, so `label` takes it. The tag exists only for the compiler, so functions that give one are `unchecked`.

`node` is made this way too: `type node = atom<#node>;`.

Both come from one built-in type: `atom<T>` is `tagged<#atom, T>` and `ref<T>` is `tagged<#ref, T>`. The first argument says what the value is when the program runs. An open socket of `Tcp` is a `tagged<#port, #tcp>`, so `Tcp.Socket("hello")` does not compile.

Try `ets.insert(#prices, ("tea", 5))`: it does not compile, and the message says `Table`.
