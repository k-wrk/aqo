# `std/str`

Immutable UTF-8 string manipulation, text normalization, padding, and safe numeric parsing for ETL pipelines and CLIs. Every function takes the input `string` as its first parameter so it composes cleanly with `|>`.

```rust
import std/str;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `str::len` | `(string) -> int` | Byte length |
| `str::concat` | `(string, string) -> string` | Concatenate two strings |
| `str::trim` | `(string) -> string` | Strip leading/trailing whitespace |
| `str::split` | `(string, string) -> Slice[string]` | Split by delimiter |
| `str::join` | `(Slice[string], string) -> string` | Join parts with delimiter |
| `str::contains` | `(string, string) -> bool` | Check substring |
| `str::starts_with` | `(string, string) -> bool` | Check prefix |
| `str::ends_with` | `(string, string) -> bool` | Check suffix |
| `str::replace` | `(string, string, string) -> string` | Replace all occurrences |
| `str::to_lower` | `(string) -> string` | Lowercase ASCII |
| `str::to_upper` | `(string) -> string` | Uppercase ASCII |
| `str::slice` | `(string, int, int) -> string` | Substring `(start, len)` |
| `str::pad_left` | `(string, int, string) -> string` | Left-pad to `width` |
| `str::pad_right` | `(string, int, string) -> string` | Right-pad to `width` |
| `str::parse_int` | `(string) -> Result[int, string]` | Parse `int` safely |
| `str::parse_float` | `(string) -> Result[float, string]` | Parse `float` safely |

---

## Length, Concatenation & Slicing

- **`str::len(s)`** returns the byte length of `s`.
- **`str::concat(a, b)`** concatenates `a` and `b` (pipe-friendly equivalent of `a + b`).
- **`str::slice(s, start, len)`** extracts a substring starting at `start` of length `len`.

```rust
let code = "INV-2026-0042";
let year = str::slice(code, 4, 4); // "2026"
let size = str::len(code);         // 13
```

## Cleaning & Case Normalization

- **`str::trim(s)`** removes leading and trailing whitespace (`" "`, `\t`, `\r`, `\n`).
- **`str::to_lower(s)`** / **`str::to_upper(s)`** normalize ASCII casing.
- **`str::replace(s, from, to)`** replaces every occurrence of `from` with `to`.

```rust
let email = "  ADA@Example.COM \n"
    |> str::trim()
    |> str::to_lower(); // "ada@example.com"
```

## Splitting & Joining

- **`str::split(s, sep)`** splits `s` on every occurrence of `sep` into a `Slice[string]`.
- **`str::join(parts, sep)`** joins a `Slice[string]` with `sep` between elements.

```rust
let tags = str::split("etl,cli,native", ",");
let display = str::join(tags, " | "); // "etl | cli | native"
```

## Searching & Matching

- **`str::contains(s, needle)`**, **`str::starts_with(s, prefix)`**, **`str::ends_with(s, suffix)`** return `bool`.

```rust
if str::ends_with(filename, ".csv") && !str::starts_with(filename, "tmp_") {
    println("Processing ${filename}");
}
```

## Padding for Aligned Tables

- **`str::pad_left(s, width, pad)`** and **`str::pad_right(s, width, pad)`** pad `s` up to `width` characters — great for fixed-width exports and CLI tables.

```rust
let id_col = str::pad_left("42", 6, "0");     // "000042"
let label  = str::pad_right("South", 10, " "); // "South     "
```

## Safe Numeric Parsing

- **`str::parse_int(s)`** returns `Result[int, string]`.
- **`str::parse_float(s)`** returns `Result[float, string]`.

Always trim whitespace before parsing untrusted CSV/user input:

```rust
let parsed = " 1250 " |> str::trim() |> str::parse_int();
```

---

## Putting It Together

```rust
import std/str;

fn main() {
    let raw = "  Ada, Grace, Linus  ";
    let cleaned = raw
        |> str::trim()
        |> str::to_lower()
        |> str::replace(" ", "");

    let names = str::split(cleaned, ",");
    println("Joined: " + str::join(names, " | "));

    match str::parse_int("42") {
        Ok(n) => println("Parsed: ${n}"),
        Err(e) => eprintln("Parse error: ${e}"),
    }
}
```
