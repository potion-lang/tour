# Streams that close

`Stream.resource` makes a stream of something that has to be closed, such as a file or a connection. It takes three functions: one opens it, one gives the next element or `#none`, and one closes it.

The stream opens it each time it runs, and closes it when the run ends. A `break`, a `return`, `Stream.take` or an error in the loop does not leave it open.
