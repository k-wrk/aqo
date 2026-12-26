# `std/xlsx`

Read Excel and OpenDocument workbooks (`.xlsx`, `.xls`, `.ods`) and extract worksheet rows as JSON object strings using the header row as keys.

!!! note "On-demand feature"
    `std/xlsx` is compiled on-demand via the `xlsx` Cargo feature in `runtime/aqo_rt` only when imported.

```rust
import std/xlsx;
```

## Quick Reference

| Function | Signature | Description |
| --- | --- | --- |
| `xlsx::sheet_names` | `(string) -> Result[Slice[string], string]` | List all worksheet names in the workbook |
| `xlsx::read_sheet_json` | `(string, string) -> Result[Slice[string], string]` | Read rows from `sheet_name` as JSON object strings |

---

## Inspecting Sheets & Extracting Rows

Combine `std/xlsx` with `std/json` to extract typed fields from business spreadsheets:

```rust
let sheets = xlsx::sheet_names("report.xlsx")?;
let rows   = xlsx::read_sheet_json("report.xlsx", "Sales")?;
```

---

## Putting It Together

```rust
import std/xlsx;
import std/json;

fn main() -> Result[unit, string] {
    let sheets = xlsx::sheet_names("report.xlsx")?;
    for name in sheets {
        println("Sheet: ${name}");
    }

    let rows = xlsx::read_sheet_json("report.xlsx", "Sales")?;
    for row in rows {
        let region = opt::unwrap_or(json::get_string(row, "region"), "unknown");
        println(region);
    }
    return Ok(());
}
```
