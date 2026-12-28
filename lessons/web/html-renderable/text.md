# Html.Renderable

A struct that is a `Html.Renderable` has a `render` that gives its `Html`. Then `${...}` in `html"..."` takes the struct itself: `${offer.price}` writes what `Euro`'s `render` gives.

A list of them goes in too, as `${offers}` does, and so does one case of several: `free ? "free" : euro`.

Different structs go in one list with the type `list<Html.Renderable>`. An attribute holds only text, so there you put in a field: `title="${euro.cents}"`.
