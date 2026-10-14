# ksort

Sort key=value lines by key, with optional natural numeric ordering for keys like `item2` and `item10`.

`ksort` is a small std-only Rust CLI. It reads a file or stdin, ignores blank lines and `#` comments, and keeps duplicate keys in first-seen order after the key comparison.

## Behavior

- Input format is `key=value`; the key and value are trimmed.
- Lines without `=` or with an empty key are skipped.
- Default mode compares keys lexically.
- `--numeric` compares digit runs by value, so `item2` sorts before `item10`.
- Duplicate keys keep the line order they had in the input.
- Output preserves the original line text for accepted entries.

## Usage

```sh
cargo run -- data.txt --numeric
```

```text
item1=one
item2=two
item10=ten
```

Read from stdin when no path is supplied:

```sh
printf 'b=2\na=1\n' | cargo run -- --numeric
```

## Caveats

- Keys are compared as text with ASCII digit handling; mixed Unicode digits are not interpreted numerically.
- Values are not parsed or reordered beyond their key.
- The tool prints accepted lines only; skipped lines are silent.
- Invalid flags and unreadable files exit with status 2.

## Tests

```sh
cargo test
```
