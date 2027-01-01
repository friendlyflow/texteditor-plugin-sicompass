# Changelog

## Unreleased

- The first row of every level of a `.ff` file is its meta now (it was called header). It is hidden until you press `m`, and `m` hides it again, also from inside it. An empty level shows `i`, where you type the first row.
- Visual mode: v puts a checkbox on every line, node, file or folder, and one action (edit, delete, cut, copy, paste) works on all checked ones, as one undo step and one write of the file. Needs an app with plugin protocol 1.9.
- Ctrl+X and Ctrl+V work on lines, on `.ff` nodes with everything under them, and on files and folders.
- Files are deleted, cut and pasted in the background, with their progress in the header, and Ctrl+Z stops it.
- A rename no longer replaces another file of that name on Linux and macOS. It is refused, and says why.

## 0.3.4

- On Windows the plugin needs no Visual C++ Redistributable any more: the C runtime is built into it.
- Dependencies updated.

## 0.3.3

- The `.ff` format and its tree come from the SDK now, shared with the spreadsheet plugin. Files read and write exactly as before.
- Header rows of a `.ff` file are made by the SDK too, so they match the spreadsheet's.

## 0.3.2

- A line numbers setting: none, absolute or relative. The number is last in a line's list prefix, right-aligned, and a screen reader says it before the line.
- File lines and folder names are shown exactly as they are, and nothing on disk gains a backslash.
- Fixed: after reopening Sicompass inside a file, an edit was not saved, and a new line replaced the whole file. Both are written properly now. An edit that cannot be saved says why.
- Needs sicompass 0.2.4.
- Intel macs are not built any more.
- A text file opens as its lines, each with its indentation, like any text
  editor. Braces and Python's `:` no longer open levels, and an edit writes
  the line as you typed it, indentation included.
- Opens, edits and saves `.ff` files, a binary tree of nodes where every node
  carries a SHA-256 hash of its children and its text (a Merkle tree). A node
  whose text ends in `:` is a level to enter. Every Enter writes the file, and
  inserting and deleting nodes can be undone.
- Every level of a `.ff` file opens with a header row holding the hash of the
  node it lists, the root hash at the top.

## 0.3.1

- When creating, deleting, renaming or saving fails, it says why.
- In a folder or file you cannot write to, adding is refused before you type
  anything.
- Creating a file never empties a file that already exists.

## 0.3.0

Text Editor is a program of its own now, instead of a sandboxed WebAssembly component.
Sicompass starts it and talks to it, one per tab, and it runs with your rights, so
its entry in the Store says what it does before you install it, and installing it is
your approval.

- Deleting still goes to the trash and can be undone. Opening a very large file reads it whole, as before.
- One build for each of Linux (x86_64 and arm64, static), macOS (Apple Silicon and
  Intel) and Windows.
- Needs a Sicompass that runs plugin programs. An older Sicompass keeps the 0.2
  version it has.
