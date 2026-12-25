# Justfile for the Aqo (.aq) seed compiler

default:
    @just --list

# Run all Rust compiler tests and Aqo native test suites
test:
    cargo test
    cargo run --quiet -- test examples/ndjson_test.aq
    cargo run --quiet -- test examples/etl_data_ops_test.aq
    cargo run --quiet -- test examples/ffi_and_tui_test.aq
    cargo run --quiet -- test examples/tui_dashboard.aq
    cargo run --quiet -- test examples/etl_sqlite.aq
    cargo run --quiet -- test examples/ai_schema_gate.aq
    cargo run --quiet -- test examples/runner_demo.aq

# Run native `test` blocks in a single .aq file
aqo-test file:
    cargo run --quiet -- test {{file}}

# Type-check a .aq file
check file:
    cargo run --quiet -- check {{file}}

# Compile and run a .aq file
run file:
    cargo run --quiet -- run {{file}}

# Build a native binary from a .aq file (supports optional output path)
build file out="":
    #!/usr/bin/env sh
    if [ -n "{{out}}" ]; then
        cargo run --quiet -- build {{file}} -o {{out}}
    else
        cargo run --quiet -- build {{file}}
    fi

# Format a single .aq file, or all .aq files in the project if omitted
fmt file="":
    #!/usr/bin/env sh
    if [ -n "{{file}}" ]; then
        cargo run --quiet -- fmt "{{file}}"
    else
        find . -name '*.aq' -not -path './target/*' -exec cargo run --quiet -- fmt {} \;
    fi

# Start the Aqo Language Server (LSP over stdio)
lsp:
    cargo run --quiet -- lsp

# Emit generated Rust code to stdout
emit-rs file:
    cargo run --quiet -- emit-rs {{file}}

# Build and benchmark Fase 1 reference examples (incremental build time + execution time/peak RSS)
bench:
    #!/usr/bin/env sh
    set -eu
    mkdir -p /tmp/aqo_bench
    for ex in etl_sqlite ai_schema_gate; do
        src="examples/${ex}.aq"
        bin="/tmp/aqo_bench/${ex}"
        echo "=== Benchmark: ${src} ==="
        echo "-- Build (incremental) --"
        if [ "$(uname -s)" = "Darwin" ]; then
            /usr/bin/time -p cargo run --quiet -- build "${src}" -o "${bin}"
            echo "-- Execute (time + peak RSS) --"
            /usr/bin/time -l "${bin}"
        else
            time cargo run --quiet -- build "${src}" -o "${bin}"
            echo "-- Execute --"
            time "${bin}"
        fi
        echo ""
    done
    rm -rf /tmp/aqo_bench

# Run all non-interactive bundled examples
examples:
    cargo run --quiet -- run examples/hello.aq
    cargo run --quiet -- run examples/etl_basic.aq
    cargo run --quiet -- run examples/std_demo.aq
    cargo run --quiet -- run examples/advanced_etl.aq
    cargo run --quiet -- run examples/ffi_and_tui_test.aq

# Launch the interactive multi-panel TUI dashboard
tui:
    cargo run --quiet -- run examples/tui_dashboard.aq

# Launch the multi-tab ETL Mission Control TUI
mission:
    cargo run --quiet -- run examples/etl_mission_control.aq

# Launch the full-screen interactive Form & Animation TUI Showcase
showcase:
    cargo run --quiet -- run examples/tui_showcase.aq

# Launch the Aqo CRT-01 Multi-Channel ASCII Screen
screen:
    cargo run --quiet -- run examples/aqo_screen.aq

# Build the aqo compiler in release mode
release:
    cargo build --release

# Serve Zensical documentation locally
docs-serve:
    uvx zensical serve

# Build Zensical documentation into ./site
docs-build:
    uvx zensical build

# Remove Cargo and temporary build artifacts
clean:
    cargo clean
    rm -rf /tmp/aqo_build site
