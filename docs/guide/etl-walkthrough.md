# ETL Pipeline Walkthrough

Let's walk through `examples/etl_basic.aq` step by step.

```rust
struct RawRow {
    id: int,
    customer: string,
    amount: int,
}

union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}

fn validate_row(row: RawRow) -> RowStatus {
    if row.amount < 0 {
        return RowStatus::Invalid { id: row.id, reason: "negative amount" };
    }
    if row.amount == 0 {
        return RowStatus::Skipped;
    }
    return RowStatus::Valid(row.amount);
}

fn filter_valid_amounts(rows: Slice[RawRow]) -> Slice[int] {
    let out: Slice[int] = [];
    for r in rows {
        match validate_row(r) {
            RowStatus::Valid(amt) => { out = slice_push(out, amt); },
            RowStatus::Skipped => { println("skipped row #${r.id}"); },
            RowStatus::Invalid { id, reason } => { println("invalid row #${id}: ${reason}"); },
        }
    }
    return out;
}

fn sum_amounts(amounts: Slice[int]) -> int {
    let total = 0;
    for a in amounts {
        total = total + a;
    }
    return total;
}

fn format_summary(total: int) -> string {
    return "Total valid revenue: ${total}";
}

fn main() {
    let batch = [
        RawRow { id: 1, customer: "Ana",   amount: 150 },
        RawRow { id: 2, customer: "Beto",  amount: 0   },
        RawRow { id: 3, customer: "Carla", amount: -20 },
        RawRow { id: 4, customer: "Diego", amount: 300 },
    ];

    batch
        |> filter_valid_amounts
        |> sum_amounts
        |> format_summary
        |> println;
}
```
