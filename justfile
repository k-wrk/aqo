# Justfile for the Aqo (.aq) seed compiler

default:
    @just --list

# Run all compiler and end-to-end tests
test:
    cargo test

# Type-check a .aq file
check file:
    cargo run --quiet -- check {{file}}

# Compile and run a .aq file
run file:
    cargo run --quiet -- run {{file}}

# Build a native binary from a .aq file
build file out="":
    #!/usr/bin/env sh
    if [ -n "{{out}}" ]; then
        cargo run --quiet -- build {{file}} -o {{out}}
    else
        cargo run --quiet -- build {{file}}
    fi

# Emit generated C99 code to stdout
emit-c file:
    cargo run --quiet -- emit-c {{file}}

# Run all bundled examples
examples:
    cargo run --quiet -- run examples/hello.aq
    cargo run --quiet -- run examples/etl_basic.aq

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
