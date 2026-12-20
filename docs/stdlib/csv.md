# `std/csv`

CSV/TSV line parsing and formatting with quote and `""` escape support.

```rust
import std/csv;
```

| Function | Signature | Description |
| --- | --- | --- |
| `csv::parse_line` | `(string, string) -> Slice[string]` | Parse CSV line respecting quotes |
| `csv::format_row` | `(Slice[string], string) -> string` | Format columns with automatic escaping |
