# Grouping & Aggregation

Deduplicate records by ID, count frequencies, and compute `GROUP BY` sums declaratively with `std/slice` and `std/map`:

```rust
import std/slice;
import std/map;

struct Sale {
    id: string,
    region: string,
    amount: int,
}

fn main() {
    let raw_sales = [
        Sale { id: "1", region: "south", amount: 100 },
        Sale { id: "2", region: "north", amount: 50  },
        Sale { id: "1", region: "south", amount: 100 }, // duplicate
        Sale { id: "3", region: "south", amount: 200 },
    ];

    let unique = raw_sales |> slice::unique_by(|s| s.id);
    let counts = unique |> slice::count_by(|s| s.region);
    println("South orders: ${map::get_or(counts, \"south\", 0)}");

    let grouped = unique |> slice::group_by(|s| s.region);
    let south_total = map::get_or(grouped, "south", [])
        |> slice::sum_by(|s| s.amount);

    println("South revenue: ${south_total}");
}
```
