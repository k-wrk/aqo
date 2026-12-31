# 8.3 Maps (`Map[string, V]`)

`Map[string, V]` is Aqo's immutable, Copy-on-Write key-value dictionary. It is ideal for `GROUP BY` aggregations, frequency counts, deduplication, and in-memory lookup tables.

## Creating Maps (`#{ ... }` & `map::new()`)

Use the map literal syntax **`#{ "key": value }`** for inline maps, or `map::new()` with a type annotation for an empty map:

```rust
import std/map;

fn main() {
    let totals = #{
        "south": 300,
        "north": 150,
    };

    for region, total in totals {
        println("${region} => ${total}");
    }
}
```

## Updating Maps (Copy-on-Write)

Import `std/map` and annotate the map type when calling `map::new()`:

```rust
import std/map;

fn main() {
    let totals: Map[string, int] = map::new();
    totals = map::set(totals, "south", 300);
    totals = map::set(totals, "north", 150);

    let south = map::get_or(totals, "south", 0);
    let west  = map::get_or(totals, "west", 0);

    println("south=${south}, west=${west}"); // south=300, west=0
}
```

## Safe Lookups: `map::get` vs `map::get_or`

- **`map::get(m, key)`** returns `Option[V]` (`Some(v)` if present, `None` if absent).
- **`map::get_or(m, key, default)`** returns `V` directly, falling back to `default` when the key is missing.

## Grouping & Aggregating Pattern (`GROUP BY`)

A classic ETL pattern is summing values by key into a `Map[string, int]`:

```rust
import std/map;

struct Sale {
    region: string,
    amount: int,
}

fn sum_by_region(sales: Slice[Sale]) -> Map[string, int] {
    let acc: Map[string, int] = map::new();
    for s in sales {
        let prev = map::get_or(acc, s.region, 0);
        acc = map::set(acc, s.region, prev + s.amount);
    }
    return acc;
}
```

See the full **[`std/map` Reference](../stdlib/map.md)** for keys, iteration, removal, and membership checks.

---

Previous: **[8.2 Strings (`string`)](ch08-02-strings.md)** · Next: **[9.1 `Result[T, E]` & `Option[T]`](ch09-01-result-and-option.md)**
