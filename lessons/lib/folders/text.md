# Folders

`Folder.temporary()` makes a new empty folder for files that are needed for a while. Nobody but the program's own user can open it.

It stays until it is deleted. `defer Folder.delete(folder);` does that however the function ends, with everything in the folder.

`File.make_dir` makes a folder at a path you choose, and `File.list` gives the names in one.
