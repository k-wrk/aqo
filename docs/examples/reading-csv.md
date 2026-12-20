# Reading CSV

Parse CSV rows into typed structs with `std/fs`, `std/csv`, `std/str`, `?`, and `|>`:

```rust
import std/str;
import std/csv;
import std/slice;
import std/fs;

struct SaleRow {
    id: int,
    region: string,
    amount: int,
}

fn parse_csv_line(line: string) -> Result[SaleRow, string] {
    let cols = csv::parse_line(line, ",");
    if slice::len(cols) != 3 {
        return Err("expected 3 columns, got ${slice::len(cols)}");
    }
    let id = str::parse_int(cols[0])?;
    let amount = str::parse_int(cols[2])?;
    return Ok(SaleRow { id: id, region: cols[1], amount: amount });
}

fn main() {
    match fs::read_to_string("sales.csv") {
        Ok(content) => {
            let lines = str::split(content, "\n") |> slice::skip(1);
            let rows: Slice[SaleRow] = [];
            for line in lines {
                if str::len(str::trim(line)) > 0 {
                    match parse_csv_line(line) {
                        Ok(r) => { rows = slice::push(rows, r); },
                        Err(e) => eprintln("warn: ${e}"),
                    }
                }
            }
            let total = rows |> slice::sum_by(|r| r.amount);
            println("Total: ${total}");
        },
        Err(err) => eprintln("Failed to read sales.csv: ${err}"),
    }
}
```
