# URI and MIME

`URI.encode` makes any text fit for an address: a space is `%20`. `URI.decode` turns it back, and is `#none` for what is no such text.

`URI.encode_query` and `URI.decode_query` write and read what follows the `?`. A query is a list of pairs, since a name may come twice.

`MIME.from_path` says what kind of file a name stands for, as a web server tells a browser.
