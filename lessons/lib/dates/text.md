# Dates and times

`Date` is a day of the calendar, `DateTime` a moment in time (always UTC), and `Duration` a length of time. All three are structs of the lib.

`Date.new` and the `parse` functions give an `Option`, because not every day exists.

`+` and `-` move a `DateTime` by a `Duration`, and `<` says which of two dates or moments is earlier.
