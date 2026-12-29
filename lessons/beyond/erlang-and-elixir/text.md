# Erlang and Elixir: extern

Potion compiles to ordinary BEAM modules, so it can call any Erlang or Elixir library, and they can call Potion.

An `extern module` block declares the functions you need. The compiler believes the types you write, and the program checks what comes back: a wrong declaration is an error at the call, not a surprise later.

`as` gives a module or a function another name. Elixir modules are declared with `extern elixir module`, and can bring their struct along (the tour's server has only Erlang):

```potion
extern elixir module URI {
    struct ExURI(scheme: string | #nil, host: string | #nil);
    function parse(text: string): ExURI;
}
```

Then `URI.parse(text).host` has a type, as with your own structs. (The struct is not called `URI` here, since the built-in library has a `URI` already.)
