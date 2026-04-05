# grep

A small Rust command-line tool that works like a very basic `grep`.

## What it does

- Takes a search query and a file path
- Reads the file line by line
- Prints the lines that contain the search query
- Uses case-sensitive matching

## Usage

```bash
cargo run -- <search_query> <file_path>
```

## Example

```bash
cargo run -- hello notes.txt
```

This will print every line in `notes.txt` that contains `hello`.
