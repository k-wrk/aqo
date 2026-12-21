# Install Aqo

Aqo is currently in **v0.1.0 Alpha** and is built from source using its zero-dependency Rust seed compiler.

## Requirements

- **Rust** (`cargo`)
- **C compiler** (`cc` — `clang` or `gcc`)

## Build from Source

Clone the repository and build the compiler in release mode:

```bash
git clone https://github.com/ricardo/Aqo.git
cd Aqo
cargo build --release
```

The `aqo` binary will be available at `./target/release/aqo`. You can add it to your `PATH` or run it directly via `cargo run --`.

## Your First Program

Create `hello.aq`:

```rust
fn greet(name: string) -> string {
    return "Hello from " + name + "!";
}

fn main() {
    "Aqo" |> greet |> println;
}
```

Run it directly or compile it to a single native binary:

```bash
# Compile and run
aqo run hello.aq

# Build a standalone native binary
aqo build hello.aq -o hello
./hello
```

## Useful Commands

```bash
aqo check file.aq           # Type-check without building
aqo test file.aq            # Run built-in test blocks
aqo fmt file.aq             # Format source code
aqo lsp                     # Start the Language Server (stdio)
aqo build app.aq -l sqlite3 # Link external C libraries
```

If you have [`just`](https://github.com/casey/just) installed:

```bash
just test       # Run compiler tests and all .aq test suites
just examples   # Run bundled examples
just tui        # Launch the interactive TUI dashboard
```

Next: start the **[Language Guide](guide/basic-types.md)**.
