# Modules & Tooling

## Importing Modules

```rust
import std/fs;       // Standard library module
import ./helpers;    // Local file (helpers.aq)
```

## Native Tests (`aqo test`)

Aqo includes built-in `test` blocks with zero external frameworks:

```rust
test "basic math" {
    assert(2 + 2 == 4);
    assert_eq("aqo", "aqo");
}
```

Run tests with `aqo test file.aq`. In normal builds (`aqo build` / `aqo run`), `test` blocks are stripped out.

## Official Formatter (`aqo fmt`)

```bash
aqo fmt examples/hello.aq
```

## Language Server (`aqo lsp`)

`aqo lsp` runs a JSON-RPC 2.0 Language Server over `stdio` publishing live diagnostics for editors like Zed.

Next: **[C FFI](ffi.md)**.
