# 8.1 Slices (`Slice[T]`)

`Slice[T]` is Aqo's primary ordered collection — a dynamically sized, contiguous sequence of elements of the same type `T`, backed by Reference Counting and Copy-on-Write (COW).

## Creating Slices

Create a slice using square brackets `[...]`. Empty slices require an explicit type annotation:

```rust
let numbers = [10, 20, 30, 40];
let names = ["Ada", "Grace", "Linus"];
let empty: Slice[int] = [];
```

## Reading Elements and Length

Use zero-based indexing `xs[i]` (with runtime bounds checking) and `slice_len(xs)`:

```rust
let xs = [100, 200, 300];
let first = xs[0];          // 100
let count = slice_len(xs);  // 3
```

## Appending and Updating (Copy-on-Write)

Because slices are immutable values, operations like `slice_push` (or `slice::push`) return a new slice:

```rust
let xs = [1, 2];
let ys = slice_push(xs, 3);
// xs == [1, 2], ys == [1, 2, 3]
```

## Functional Transformations with `std/slice`

For data pipelines, `std/slice` provides declarative combinators that work seamlessly with `|>` and closures (`|x| expr`):

```rust
import std/slice;

struct Order {
    id: int,
    region: string,
    amount: int,
}

fn main() {
    let orders = [
        Order { id: 1, region: "south", amount: 150 },
        Order { id: 2, region: "north", amount: 80  },
        Order { id: 3, region: "south", amount: 300 },
        Order { id: 4, region: "south", amount: -10 },
    ];

    let south_total = orders
        |> slice::filter(|o| o.region == "south" && o.amount > 0)
        |> slice::sum_by(|o| o.amount);

    println("South valid total: ${south_total}"); // 450
}
```

See the full **[`std/slice` Reference](../stdlib/slice.md)** for `map`, `filter`, `fold`, `sum_by`, `any`, `all`, `sort`, and more.

---

Previous: **[7.1 Modules & Imports](ch07-01-modules-and-imports.md)** · Next: **[8.2 Strings (`string`)](ch08-02-strings.md)**
