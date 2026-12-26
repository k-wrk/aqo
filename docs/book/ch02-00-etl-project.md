# 2. Programming a Sales ETL Pipeline

Let's jump right into Aqo by building a real, hands-on program! This chapter introduces several of Aqo's most important features by walking through a small **Sales ETL (Extract, Transform, Load) pipeline**.

Don't worry if you don't understand every detail yet — we will unpack each concept thoroughly in the chapters that follow. The goal here is to feel how Aqo code fits together.

## What We're Building

Suppose we receive a batch of raw sales rows. Some rows are valid, some have an amount of `0` (and should be skipped), and some have negative amounts (which are invalid and must be logged).

Our pipeline will:

1. Model each raw input row with a **`struct`**.
2. Model validation outcomes explicitly with a tagged **`union`**.
3. Validate every row and classify it using exhaustive **`match`**.
4. Aggregate the valid revenue using a top-to-bottom **pipe (`|>`)**.
5. Print a clean summary report.

Create a file named `sales_etl.aq` and follow along step by step.

## Step 1: Modeling the Data

First, we define a `struct` for a raw sales record and a tagged `union` for the three possible validation outcomes:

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
```

Notice how expressive `RowStatus` is:

- `Valid(int)` carries the validated amount as a tuple-style payload.
- `Skipped` carries no extra data.
- `Invalid { id: int, reason: string }` carries named fields explaining *which* row failed and *why*.

There is no magic sentinel value like `-1` or `null` to misinterpret.

## Step 2: Writing the Validation Function

Next, we write a pure function `validate_row` that takes a `RawRow` and returns a `RowStatus`:

```rust
fn validate_row(row: RawRow) -> RowStatus {
    if row.amount < 0 {
        return RowStatus::Invalid { id: row.id, reason: "negative amount" };
    }
    if row.amount == 0 {
        return RowStatus::Skipped;
    }
    return RowStatus::Valid(row.amount);
}
```

Every branch explicitly returns a `RowStatus` variant.

## Step 3: Filtering Valid Amounts with `match`

Now we process a `Slice[RawRow]` and collect only the valid amounts into a `Slice[int]`, logging skipped and invalid rows along the way:

```rust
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
```

A few things to notice here:

- `let out: Slice[int] = [];` — Empty slices need an explicit type annotation because Aqo cannot infer the element type from `[]` alone.
- `match validate_row(r)` — The compiler verifies that all three variants of `RowStatus` are handled. If you forget `Skipped`, the code won't compile!
- `"skipped row #${r.id}"` — String interpolation embeds expressions directly inside double-quoted strings.
- `slice_push(out, amt)` — Returns a new slice with `amt` appended (using Copy-on-Write under the hood).

## Step 4: Aggregating and Formatting

Let's add two small, focused functions to sum the amounts and format the final report:

```rust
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
```

## Step 5: Connecting the Pipeline in `main`

Finally, we assemble sample data and flow it through our functions using the pipe operator `|>`:

```rust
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

## Running the Pipeline

Run your program with:

```bash
aqo run sales_etl.aq
```

Output:

```text
skipped row #2
invalid row #3: negative amount
Total valid revenue: 450
```

## Bonus: Adding a Built-in Test

Add a `test` block at the bottom of `sales_etl.aq` to verify your aggregation logic:

```rust
test "sum_amounts totals valid values" {
    let amounts = [150, 300];
    assert_eq(sum_amounts(amounts), 450);
}
```

Run it with:

```bash
aqo test sales_etl.aq
```

## Summary

In ~55 lines of clear, explicit code, you used structs, tagged unions, exhaustive pattern matching, string interpolation, slices, pipelines, and built-in tests! In the next chapter, we'll slow down and examine Aqo's core programming concepts one by one.

---

Previous: **[1.3 Tooling Overview](ch01-03-tooling.md)** · Next: **[3.1 Variables & Type Inference](ch03-01-variables.md)**
