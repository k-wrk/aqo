# 7.1 Modules & Imports

As your Aqo programs grow from single-file scripts into multi-stage ETL pipelines and CLIs, you will want to split code across multiple `.aq` files and pull in modules from the standard library.

## Importing Standard Library Modules

Standard library modules live under the `std/` namespace and are imported at the top of a file with `import`:

```rust
import std/fs;
import std/str;
import std/csv;
import std/slice;
```

Once imported, you call functions using the module's short name and `::`:

```rust
let text = fs::read_to_string("sales.csv")?;
let trimmed = str::trim(text);
```

!!! note "The Prelude is always imported"
    Core functions and types — `println`, `eprintln`, `Option`, `Result`, `Some`, `None`, `Ok`, `Err`, `assert`, `assert_eq`, `int_to_string`, `slice_len`, `slice_push`, etc. — are in the **Prelude** and do not require an `import`. See [`std/prelude`](../stdlib/prelude.md) for the full list.

## Importing Local Modules

To split your own code across files, import another `.aq` file using a relative path (`./` or `../`) **without** the `.aq` extension:

```text
my_etl/
├── main.aq
├── models.aq
└── transforms.aq
```

In `transforms.aq`:

```rust
import std/str;

fn clean_name(raw: string) -> string {
    return raw |> str::trim() |> str::to_lower();
}
```

In `main.aq`:

```rust
import ./transforms;

fn main() {
    let name = transforms::clean_name("  ADA LOVELACE  ");
    println(name); // ada lovelace
}
```

## Organizing an ETL Project

A clean, idiomatic layout for a medium-to-large Aqo project separates concerns by responsibility:

- **`models.aq`** — `struct` and `union` definitions (raw rows, clean domain records, status unions).
- **`extract.aq`** — Reading from CSV, JSON, SQLite, Postgres, or S3.
- **`transform.aq`** — Pure validation, normalization, filtering, and aggregation functions (easy to unit-test with `aqo test`).
- **`load.aq`** — Writing to output files, databases, or Dead-Letter Queues.
- **`main.aq`** — CLI argument parsing (`std/env` or `std/runner`) and wiring the pipeline together.

---

Previous: **[6.2 Exhaustive Pattern Matching with `match`](ch06-02-match.md)** · Next: **[8.1 Slices (`Slice[T]`)](ch08-01-slices.md)**
