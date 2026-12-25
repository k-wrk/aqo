# `std/csv`

CSV and TSV parsing and formatting with RFC-4180 quote handling, `""` escape support, and header-keyed row extraction.

```rust
import std/csv;
```

| Function | Signature | Description |
| --- | --- | --- |
| `csv::parse_line` | `(string, string) -> Slice[string]` | Parse a single delimited line into fields, respecting quotes |
| `csv::format_row` | `(Slice[string], string) -> string` | Format a slice of fields into a delimited row with automatic escaping |
| `csv::parse_with_headers` | `(string, string) -> Slice[Map[string, string]]` | Parse CSV content using the first row as header keys |

## Example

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
    println("First field: " + fields[0]);
}
```
