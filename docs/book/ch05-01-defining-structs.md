# 5.1 Defining and Instantiating Structs

A **struct** (structure) is a custom data type that groups related named values together into a single meaningful record. If you are used to dataclasses in Python, structs in Go/Rust, or rows in a SQL table, Aqo structs will feel immediately familiar.

## Defining a Struct

Use the `struct` keyword followed by a `PascalCase` name and a block of `field: Type` pairs:

```rust
struct Customer {
    id: int,
    name: string,
    email: string,
    active: bool,
}
```

## Instantiating a Struct

To create an instance of a struct, specify the struct name and provide concrete values for **every** field:

```rust
fn main() {
    let c = Customer {
        id: 101,
        name: "Ada Lovelace",
        email: "ada@example.com",
        active: true,
    };

    println("Customer #${c.id}: ${c.name} <${c.email}>");
}
```

Field order in the literal does not have to match the declaration order, though keeping them aligned makes code easier to read.

## Field Shorthand & Destructuring

When a local variable has the same name as a struct field, you can omit the `: value` repetition. You can also destructure fields directly in a `let` statement (using `..` to ignore remaining fields):

```rust
let id = 101;
let name = "Ada Lovelace";
let email = "ada@example.com";
let active = true;

// Shorthand construction
let c = Customer { id, name, email, active };

// Destructuring in let
let Customer { id, email, .. } = c;
println("#${id}: ${email}");
```

## Accessing Fields

Use dot notation (`value.field`) to read any field:

```rust
fn is_active_customer(c: Customer) -> bool {
    return c.active;
}
```

## Nested Structs

Structs can contain other structs, slices, maps, `Option[T]`, or tagged `union` types:

```rust
struct Address {
    city: string,
    country: string,
}

struct Order {
    order_id: int,
    customer: Customer,
    shipping: Address,
    total_cents: int,
}
```

Access nested fields by chaining dots: `order.shipping.city`.

## Immutability and Functional Update (`..base`)

Structs in Aqo are **immutable by default** — you cannot mutate a field in place (`row.amount = 10` is not allowed).

Instead, create a new struct with updated fields using the **functional update syntax (`..base`)**, which copies all remaining fields from `base` without repeating them:

```rust
struct RawRow {
    id: int,
    customer: string,
    amount: int,
}

fn apply_discount(row: RawRow, discount: int) -> RawRow {
    return RawRow { amount: row.amount - discount, ..row };
}

fn main() {
    let original = RawRow { id: 1, customer: "Ana", amount: 200 };
    let discounted = apply_discount(original, 25);

    println("Original:   ${original.amount}");   // 200
    println("Discounted: ${discounted.amount}"); // 175
}
```

!!! tip "Why `..base` shines in ETL"
    When a schema has 15 columns and a pipeline stage only normalizes 1 or 2 of them (like trimming `email` or adjusting `amount`), `..row` keeps the transformation concise and resilient when new columns are added later.

---

Previous: **[4.2 Performance Without a GC](ch04-02-no-gc-performance.md)** · Next: **[5.2 Struct Patterns for ETL](ch05-02-struct-patterns.md)**
