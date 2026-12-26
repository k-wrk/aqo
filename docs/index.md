---
hide:
  - navigation
  - toc
---

<section class="aqo-hero-split">
  <div class="aqo-hero-split__brand">
    <img src="assets/logo-dark.png" alt="Aqo Logo" class="aqo-hero__logo" />
  </div>
  <div class="aqo-hero-split__content">
    <div class="aqo-version-pill">v0.2.1 · Alpha — Active Development</div>
    <h1 class="aqo-hero__headline">
      <strong>Aqo</strong> is a <strong>minimalist</strong>, <strong>explicit</strong> language for
      <strong>ETL</strong> and <strong>fast native CLIs</strong>.
    </h1>
    <div class="aqo-hero__actions">
      <a href="book/title-page/" class="aqo-btn aqo-btn--primary">Read the Book</a>
      <a href="book/ch01-01-installation/" class="aqo-btn aqo-btn--secondary">Install</a>
    </div>
  </div>
</section>

<div class="aqo-divider"></div>

<section class="aqo-pair">
  <div class="aqo-pair__text">
    <p class="aqo-lead">
      The clarity of explicit Go-like syntax, the expressiveness of functional pipelines
      and tagged unions, and the speed of a single native binary with no Garbage Collector.
    </p>
  </div>
  <div class="aqo-pair__code" markdown="1">

```rust
fn greet(name: string) -> string {
    return "Hello from " + name + "!";
}

fn main() {
    "Aqo" |> greet |> println;
}
```

  </div>
</section>

<section class="aqo-pair aqo-pair--reverse">
  <div class="aqo-pair__text">
    <h2>Explicit, zero hidden magic</h2>
    <p>
      Function signatures and <code>return</code> statements are always explicit, with local
      type inference only in <code>let</code> bindings.
    </p>
    <p>
      Instead of <code>null</code> or exceptions, model every state with tagged
      <code>union</code> types and compiler-checked exhaustive <code>match</code>.
    </p>
  </div>
  <div class="aqo-pair__code" markdown="1">

```rust
union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}

fn describe(status: RowStatus) -> string {
    return match status {
        RowStatus::Valid(amt) => "valid: ${amt}",
        RowStatus::Skipped => "skipped",
        RowStatus::Invalid { id, reason } => "invalid #${id}: ${reason}",
    };
}
```

  </div>
</section>

<section class="aqo-pair">
  <div class="aqo-pair__text">
    <h2>Built for ETL &amp; data flows</h2>
    <p>
      Data is immutable by default and flows top-to-bottom through the pipe operator
      (<code>|&gt;</code>), making transformations easy to read and refactor.
    </p>
    <p>
      The standard library ships with <code>std/csv</code>, <code>std/json</code>,
      <code>std/slice</code>, <code>std/map</code>, and O(1) streaming file I/O.
    </p>
  </div>
  <div class="aqo-pair__code" markdown="1">

```rust
import std/slice;

let south_total = sales
    |> slice::filter(|s| s.region == "south")
    |> slice::sum_by(|s| s.amount);

println("South total: ${south_total}");
```

  </div>
</section>

<section class="aqo-pair aqo-pair--reverse">
  <div class="aqo-pair__text">
    <h2>Single native binary, no GC</h2>
    <p>
      Aqo compiles to portable C99 and links into a standalone native binary with
      reference-counted Copy-on-Write <code>string</code>, <code>Slice[T]</code>, and
      <code>Map[string, V]</code>.
    </p>
    <p>
      Need SQLite, DuckDB, or zlib? Call C libraries directly with <code>extern fn</code>
      and link with <code>-l</code>.
    </p>
  </div>
  <div class="aqo-pair__code" markdown="1">

```rust
extern fn abs(x: int) -> int;

fn main() {
    println("abs(-42) = ${abs(-42)}");
}
```

```bash
aqo build app.aq -o app -l sqlite3
```

  </div>
</section>

<section class="aqo-pair">
  <div class="aqo-pair__text">
    <h2>Tooling &amp; TUI included</h2>
    <p>
      Write tests right next to your code with built-in <code>test</code> blocks, format
      with <code>aqo fmt</code>, and get live editor diagnostics via <code>aqo lsp</code>.
    </p>
    <p>
      Build rich terminal interfaces out of the box with <code>std/tui</code>.
    </p>
  </div>
  <div class="aqo-pair__code" markdown="1">

```rust
test "basic math" {
    assert(2 + 2 == 4);
    assert_eq("aqo", "aqo");
}
```

```bash
aqo test pipeline.aq
aqo fmt pipeline.aq
```

  </div>
</section>

<section class="aqo-closing">
  <h2>Ready to try Aqo?</h2>
  <p>
    Start with the language guide, walk through a full ETL pipeline, or grab the
    LLM-friendly docs.
  </p>
  <div class="aqo-hero__actions">
    <a href="book/title-page/" class="aqo-btn aqo-btn--primary">Read the Book</a>
    <a href="book/ch02-00-etl-project/" class="aqo-btn aqo-btn--secondary">ETL Project</a>
    <a href="llms-guide/" class="aqo-btn aqo-btn--secondary">LLMs Guide</a>
  </div>
</section>
