# provide struct and provide in a supervisor

A struct can say itself that it is the one to use, without an entry in the `provide` block: `provide struct`. It then stands for its own type and for the interfaces it implements.

Several structs may be marked for one interface. All of them together are its `list<Check>`, so a new check is only a new struct. Write one more, and `main` finds it.

In a supervisor, `provide Memory();` does the same for a server. `Cart` gets the running `Memory` as its `store`, and nobody has to name `App.Memory`.
