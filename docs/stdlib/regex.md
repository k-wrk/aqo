# `std/regex`

Regular expression matching, extraction, and replacement powered by Rust's linear-time `regex` engine — safe against catastrophic backtracking and ideal for ETL data cleaning and log parsing.

```rust
import std/regex;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `regex::is_match` | `(string, string) -> Result[bool, string]` | Check if `pattern` matches anywhere in `text` |
| `regex::find` | `(string, string) -> Result[Option[string], string]` | Return first match of `pattern` in `text` |
| `regex::find_all` | `(string, string) -> Result[Slice[string], string]` | Return all non-overlapping matches |
| `regex::replace_all` | `(string, string, string) -> Result[string, string]` | Replace all matches of `pattern` in `text` with `repl` |

## Example

```rust
import std/regex;

fn main() -> Result[unit, string] {
    let ok = regex::is_match("^[a-z]+-[0-9]+$", "inv-2026")?;
    let nums = regex::find_all("[0-9]+", "a1 b22 c333")?;
    let clean = regex::replace_all("\\s+", "Ada   Lovelace\t1843", " ")?;

    println("Matched: ${ok}, count: ${slice_len(nums)}, clean: ${clean}");
    return Ok(());
}
```
