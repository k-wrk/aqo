# 14.3 Interactive CLI Prompts

For operator-friendly CLIs — deployment scripts, interactive ETL wizards, or data-migration tools — `std/tui` provides three ready-to-use prompts inspired by **Huh**:

- **`tui::select(prompt, options)`** -> `int` (arrow-key selection menu returning the chosen index)
- **`tui::input(prompt, placeholder)`** -> `string` (single-line text input)
- **`tui::confirm(prompt)`** -> `bool` (`[y/N]` confirmation prompt)

## Building an Interactive Wizard

```rust
import std/tui;

fn main() {
    println("");
    let env_options = ["staging", "production", "local-sqlite"];
    let idx = tui::select("Select target environment:", env_options);
    let target = env_options[idx];

    let batch_tag = tui::input("Batch tag:", "2026-12-26");

    let summary = tui::panel(
        "Confirm Run",
        "Target: ${target}\nBatch:  ${batch_tag}",
        34,
    );
    println(summary);

    if tui::confirm("Start pipeline now?") {
        println(tui::badge("STARTED", "green") + " Running ${batch_tag} on ${target}...");
    } else {
        println(tui::badge("CANCELLED", "amber") + " Aborted by user.");
    }
    println("");
}
```

### Live Terminal Preview

![Aqo TUI interactive wizard demo](../../assets/tui/wizard.gif)

## Supporting Headless / CI Mode (`std/runner`)

Interactive prompts are great for humans, but they block in CI pipelines or cron jobs where no TTY is attached. Pair `std/tui` with **`runner::is_headless()`** so your CLI automatically skips prompts when invoked with `--headless` or `AQO_HEADLESS=1`:

```rust
import std/tui;
import std/runner;

fn should_proceed() -> bool {
    if runner::is_headless() {
        return true; // Non-interactive mode: proceed automatically
    }
    return tui::confirm("Continue to load stage?");
}
```

---

Previous: **[14.2 Layouts, Panels & Widgets](ch14-02-tui-layouts.md)** · Next: **[14.4 Building a Live Dashboard (Event Loop)](ch14-04-tui-event-loop.md)**
