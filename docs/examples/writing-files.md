# Writing Files

Format structured records with `csv::format_row` and write them with `fs::write_lines`:

```rust
import std/csv;
import std/fs;
import std/slice;

struct SummaryRow {
    region: string,
    orders: int,
    revenue: int,
}

fn format_row(r: SummaryRow) -> string {
    return csv::format_row([r.region, "${r.orders}", "${r.revenue}"], ",");
}

fn main() {
    let rows = [
        SummaryRow { region: "south", orders: 12, revenue: 4500 },
        SummaryRow { region: "north", orders: 7,  revenue: 2100 },
    ];

    let lines = ["region,orders,revenue"]
        |> slice::concat(rows |> slice::map(|r| format_row(r)));

    match fs::write_lines("report.csv", lines) {
        Ok(_) => println("Saved report.csv"),
        Err(err) => eprintln("Write failed: ${err}"),
    }
}
```
