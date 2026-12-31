# 1.1 Installation

Let's get Aqo installed on your machine so you can compile and run every example in this book.

Aqo is currently in **v0.5.0 Alpha**.

## Quick Install (macOS Apple Silicon & Linux x86_64)

```bash
curl -fsSL https://raw.githubusercontent.com/k-wrk/aqo/main/install.sh | sh
```

## Build from Source

## Prerequisites

Before building Aqo, make sure you have:

1. **Rust toolchain (`cargo` and `rustc`)** — install via [rustup.rs](https://rustup.rs) if you don't have it yet.
2. **A C compiler (`cc`)** — `clang` on macOS (via Xcode Command Line Tools) or `gcc`/`clang` on Linux.

You can verify both are available in your terminal:

```bash
cargo --version
cc --version
```

## Building Aqo from Source

Clone the repository and compile the `aqo` binary in release mode:

```bash
git clone https://github.com/ricardo/Aqo.git
cd Aqo
cargo build --release
```

When the build finishes, the compiled binary is located at:

```text
./target/release/aqo
```

## Adding `aqo` to Your `PATH`

To run `aqo` from any directory, add the release directory to your shell `PATH` (or symlink the binary into `/usr/local/bin`):

```bash
# Option A: symlink into /usr/local/bin
sudo ln -sf "$(pwd)/target/release/aqo" /usr/local/bin/aqo

# Option B: add to ~/.zshrc or ~/.bashrc
export PATH="$PATH:/path/to/Aqo/target/release"
```

Verify the installation:

```bash
aqo --help
```

!!! tip "Running without installing globally"
    If you are actively hacking on the Aqo compiler itself, you can also run commands directly from the repository root with `cargo run -- run hello.aq`.

## Optional: `just` Task Runner

The Aqo repository includes a `justfile` with convenient recipes for running tests, examples, and the TUI showcase. If you have [`just`](https://github.com/casey/just) installed:

```bash
just test       # Run compiler tests and all .aq test suites
just examples   # Run bundled examples
just tui        # Launch the interactive TUI dashboard
```

---

Previous: **[Introduction](ch00-00-introduction.md)** · Next: **[1.2 Hello, World!](ch01-02-hello-world.md)**
