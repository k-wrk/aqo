# `std/csv`

RFC-4180 compliant CSV and TSV parsing and formatting with quote handling, `""` escape support, custom delimiters (`,`, `;`, `\t`, `|`), and header-keyed row extraction.

```rust
import std/csv;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `csv::parse_line` | `(string, string) -> Slice[string]` | Parse a single delimited line into fields, respecting quotes |
| `csv::format_row` | `(Slice[string], string) -> string` | Format fields into a delimited row with automatic escaping |
| `csv::parse_with_headers` | `(string, string) -> Slice[Map[string, string]]` | Parse CSV content using the first row as header keys |
| `csv::decode` | `(string, string) -> Result[Slice[T], string]` | Deserialize CSV directly into typed `Slice[Struct]` (annotate target type) |
| `csv::encode` | `(Slice[T], string) -> Result[string, string]` | Serialize a `Slice[Struct]` into CSV with header row |
| `csv::stream_file` | `(string, string, \|Map[string, string]\| -> unit) -> Result[unit, string]` | Stream CSV file row-by-row with $O(1)$ memory |

---

## Line-by-Line Parsing (`csv::parse_line`)

Use `csv::parse_line(line, delimiter)` inside `fs::each_line` for $O(1)$-memory streaming of large CSV/TSV files. Unlike `str::split`, it properly handles quoted commas and escaped quotes:

```rust
let fields = csv::parse_line("\"Ada, Lovelace\",42,\"London\"", ",");
// fields[0] == "Ada, Lovelace", fields[1] == "42"
```

## Header-Keyed Parsing (`csv::parse_with_headers`)

For small-to-medium CSV files where accessing columns by header name is clearer than numeric indices:

```rust
let rows = csv::parse_with_headers(raw_csv, ",");
for row in rows {
    let name = map::get_or(row, "name", "");
}
```

## Formatting Output Rows (`csv::format_row`)

Automatically quotes any field containing the delimiter, quotes, or newlines:

```rust
let line = csv::format_row(["Ada, Lovelace", "engineer"], ",");
// "\"Ada, Lovelace\",engineer"
```

---

## Putting It Together

```rust
import std/csv;

fn main() {
    let raw = "name,role\n\"Ada, Lovelace\",engineer\nGrace,architect";
    let rows = csv::parse_with_headers(raw, ",");

    for row in rows {
        let name = row["name"];
        let role = row["role"];
        let out = csv::format_row([name, role], "|");
        println(out);
    }

    let fields = csv::parse_line("\"hello, world\",42", ",");
    println("First field: ${fields[0]}");
}
```
