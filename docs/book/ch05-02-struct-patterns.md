# 5.2 Struct Patterns for ETL

In real-world data pipelines, structs do more than hold fields — they act as **compile-time contracts** between stages of your pipeline.

## Separate Raw Input from Validated Domain Structs

A common mistake in scripts is passing around loosely typed dictionaries (`Map[string, string]`) everywhere. In Aqo, define distinct structs for each stage:

```rust
import std/str;

// Stage 1: Raw parsed text from CSV/JSON
struct RawSale {
    id: string,
    region: string,
    amount: string,
}

// Stage 2: Validated, strongly typed domain record
struct CleanSale {
    id: int,
    region: string,
    amount_cents: int,
}

fn normalize_sale(raw: RawSale) -> Result[CleanSale, string] {
    let id = str::parse_int(str::trim(raw.id))?;
    let amount = str::parse_int(str::trim(raw.amount))?;
    let region = str::to_lower(str::trim(raw.region));

    if amount <= 0 {
        return Err("amount must be positive for sale #${id}");
    }

    return Ok(CleanSale {
        id: id,
        region: region,
        amount_cents: amount,
    });
}
```

Once a `RawSale` becomes a `CleanSale`, every downstream function that accepts `CleanSale` is **guaranteed by the compiler** to receive a valid integer `id`, a normalized lowercase `region`, and a positive `amount_cents`.

## Pipeline Stage Transformations with `..base`

Combine `..base` with `|>` for clean, composable enrichment steps:

```rust
fn normalize_region(s: CleanSale) -> CleanSale {
    return CleanSale { region: str::to_upper(s.region), ..s };
}

fn add_fee(s: CleanSale, fee_cents: int) -> CleanSale {
    return CleanSale { amount_cents: s.amount_cents + fee_cents, ..s };
}

fn enrich(s: CleanSale) -> CleanSale {
    return s
        |> normalize_region
        |> add_fee(150);
}
```

---

Previous: **[5.1 Defining and Instantiating Structs](ch05-01-defining-structs.md)** · Next: **[6.1 Defining Tagged Unions](ch06-01-defining-unions.md)**
