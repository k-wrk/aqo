<p align="center">
  <img src="docs/assets/logo-dark.png" alt="Aqo Logo" width="120" />
</p>

<h1 align="center">Aqo (<code>.aq</code>)</h1>

<p align="center">
  A minimalist, explicit programming language with a lean functional core for <strong>ETL, batch data processing, and fast native CLIs</strong> — compiling to a single native binary with no Garbage Collector.
</p>

---

## Philosophy

- **Explicit like Go:** explicit function signatures and explicit `return` statements; local type inference only in `let`.
- **Functional like Elixir:** immutable by default, `struct` with functional update (`..base`), tagged `union` (ADTs) with exhaustive `match`, `Option[T]`/`Result[T, E]` with `?` propagation, and the pipe operator (`|>`).
- **Native and Lean:** zero-dependency Rust seed compiler emitting portable C99 + minimal runtime with RC + Copy-on-Write on `string`, `Slice[T]`, and `Map[string, V]`.

## Quick Example

```rust
import std/slice;

struct Sale {
    id: string,
    region: string,
    amount: int,
}

fn main() {
    let sales = [
        Sale { id: "1", region: "south", amount: 100 },
        Sale { id: "2", region: "north", amount: 50  },
        Sale { id: "3", region: "south", amount: 200 },
    ];

    let south_total = sales
        |> slice::filter(|s| s.region == "south")
        |> slice::sum_by(|s| s.amount);

    println("South total: ${south_total}");
}
```

## Getting Started

Requirements: `cargo` (Rust) and `cc` (`clang` or `gcc`).

```bash
# Run examples
cargo run -- run examples/hello.aq
cargo run -- run examples/etl_basic.aq
cargo run -- run examples/tui_dashboard.aq

# Run native test blocks in an .aq file
cargo run -- test examples/etl_data_ops_test.aq

# Build a native binary (supports C FFI linking via -l)
cargo run -- build examples/hello.aq -o hello

# Format code and run the LSP server
cargo run -- fmt examples/hello.aq
cargo run -- lsp
```

If you have [`just`](https://github.com/casey/just) installed:

```bash
just test        # Compiler tests and all .aq test suites
just examples    # Run non-interactive examples
just tui         # Launch the interactive TUI dashboard
just docs-serve  # Serve Zensical documentation locally
```

## Standard Library (`std`)

`std/str` • `std/slice` • `std/map` • `std/fs` (includes $O(1)$ streaming `each_line`) • `std/io` • `std/env` • `std/path` • `std/csv` • `std/json` • `std/time` • `std/math` • `std/process` • `std/tui` (panels, tables, TrueColor, terminal Markdown, and interactive event loop).

## Documentation & Editor

- **Docs (Zensical):** https://k-wrk.github.io/aqo/ (includes `/llms.txt` and `/llms-full.txt`).
- **Zed Extension:** available in `editors/zed/` (Tree-sitter + `aqo lsp`).
