# Uploads: Http.upload

A form sends files when it has `enctype="multipart/form-data"`. `Http.form` reads its texts as before, and `Http.upload(req, "photo")` gives the file of an input, or `#none` when none was chosen.

An `Upload` has a `name`, a `type`, a `size` and the `path` where the file is for now. `save` moves it to where you want to keep it. After the reply it is deleted.

The browser says what `name` and `type` are, so do not trust them: this program makes up its own file name.

The files go to the disk while they arrive, not to memory. `WebServer(max_upload: 50_000_000)` sets how many bytes one request may send; it is 8 MB otherwise.

Here the program makes the request itself, as there is no browser.
