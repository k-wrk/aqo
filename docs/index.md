---
hide:
  - toc
---

<div class="aqo-hero">
  <img src="assets/logo-dark.png" alt="Aqo Logo" class="aqo-hero__logo" />
  <div class="aqo-version-pill">v0.1.0 · Alpha — Active Development</div>
  <h1 class="aqo-hero__title">Aqo</h1>
  <p class="aqo-hero__subtitle">
    A minimalist, explicit language with a lean functional core for
    <strong>ETL, batch data processing, and fast native CLIs</strong> —
    compiled to a single binary with no Garbage Collector.
  </p>
  <div class="aqo-hero__actions">
    <a href="guide/basic-types/" class="aqo-btn aqo-btn--primary">Get Started</a>
  </div>
</div>

<div class="aqo-grid">
  <div class="aqo-card">
    <h3>Explicit like Go</h3>
    <p>Explicit function signatures and <code>return</code> statements, local type inference only in <code>let</code>, and zero hidden magic.</p>
  </div>
  <div class="aqo-card">
    <h3>Functional like Elixir</h3>
    <p>Immutable by default, tagged <code>union</code> with exhaustive <code>match</code>, and the pipe operator (<code>|&gt;</code>) for clear data flows.</p>
  </div>
  <div class="aqo-card">
    <h3>Native and Lean</h3>
    <p>Compiles to a single native binary with reference-counted Copy-on-Write <code>Slice[T]</code>, <code>Map[string, V]</code>, and <code>string</code>.</p>
  </div>
</div>

## In 10 Seconds

```rust
fn greet(name: string) -> string {
    return "Hello from " + name + "!";
}

fn main() {
    "Aqo" |> greet |> println;
}
```

Run with the CLI:

```bash
aqo run hello.aq
# Hello from Aqo!
```
