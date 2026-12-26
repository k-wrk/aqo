# 8.2 Strings (`string`)

Strings in Aqo are immutable UTF-8 text values backed by Reference Counting and Copy-on-Write.

## Concatenation vs. Interpolation

You can combine strings with `+` or embed expressions directly with `${...}`:

```rust
let user = "Ada";
let rows = 42;

let a = "User " + user + " processed " + int_to_string(rows) + " rows";
let b = "User ${user} processed ${rows} rows";
```

Prefer `${...}` interpolation whenever you are formatting mixed types (`int`, `float`, `bool`, `string`).

## Cleaning and Normalizing Text with `std/str`

Text normalization is a daily task in ETL. `std/str` functions take the target string as their first argument so they compose naturally with `|>`:

```rust
import std/str;

fn main() {
    let raw = "  Ada, Grace, Linus  ";
    let names = raw
        |> str::trim()
        |> str::to_lower()
        |> str::replace(" ", "")
        |> str::split(",");

    println(str::join(names, " | ")); // ada | grace | linus
}
```

## Safe Numeric Parsing

Converting text to numbers can fail on malformed input, so `str::parse_int` and `str::parse_float` return `Result[int, string]` and `Result[float, string]`:

```rust
import std/str;

fn parse_qty(raw: string) -> int {
    return match str::parse_int(str::trim(raw)) {
        Ok(n) => n,
        Err(_) => 0,
    };
}
```

See the full **[`std/str` Reference](../stdlib/str.md)** for all string functions.

---

Previous: **[8.1 Slices (`Slice[T]`)](ch08-01-slices.md)** · Next: **[8.3 Maps (`Map[string, V]`)](ch08-03-maps.md)**
