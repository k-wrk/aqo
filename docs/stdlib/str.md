# `std/str`

Immutable UTF-8 string manipulation, formatting, and safe numeric parsing for text cleaning and ETL normalization.

```rust
import std/str;
```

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

## Example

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
        Ok(n) => println("Parsed: " + int_to_string(n)),
        Err(e) => eprintln("Parse error: " + e),
    }
}
```
