# Files as streams

`File.lines` gives the lines of a file as a stream, so a file of any size needs only a little memory. The file is closed when the loop ends, also when it ends early, as here with `return`.

`File.write_lines` writes lines from a list or a stream. The new file takes the old one's place once all the lines are written, so a program can read and write the same file.

`File.chunks` and `File.write_chunks` do the same with `bytes`.
