# 14.1 Styling, Colors & Typography

Aqo ships with **`std/tui`**, a batteries-included terminal UI library inspired by **Charm** (Lipgloss, Bubble Tea, Bubbles, Huh, Glamour) and **Ratatui**. Because it compiles directly into your native binary, you can add styled output, tables, progress bars, interactive prompts, and full-screen dashboards to any ETL pipeline or CLI with zero external dependencies.

In this first section, we cover text attributes, named colors, 24-bit TrueColor, and badges.

## Text Attributes & Named Colors

All styling helpers take the target `string` as their **first parameter**, so they compose cleanly with the pipe operator `|>`:

- **Attributes**: `tui::bold`, `tui::dim`, `tui::italic`, `tui::underline`
- **Named colors**: `tui::fg(text, color)` and `tui::bg(text, color)` (`"amber"`, `"green"`, `"red"`, `"cyan"`, `"yellow"`, `"blue"`, `"magenta"`, `"white"`, `"gray"`)
- **24-bit TrueColor**: `tui::fg_hex(text, "#RRGGBB")` and `tui::bg_hex(text, "#RRGGBB")`
- **Badges**: `tui::badge(label, color)`

```rust
import std/tui;

fn main() {
    let heading = "Aqo ETL Pipeline"
        |> tui::bold()
        |> tui::fg_hex("#D99B43");

    let subtitle = "v0.2.0 • Single Native Binary"
        |> tui::dim()
        |> tui::italic();

    let ok_badge  = tui::badge("OK", "green");
    let dlq_badge = tui::badge("DLQ: 3", "red");

    println("");
    println("${heading}  ${ok_badge} ${dlq_badge}");
    println(subtitle);
    println("Docs: " + tui::underline(tui::fg("https://aqo.dev", "cyan")));
    println("");
}
```

### Live Terminal Preview

![Aqo TUI styles demo](../../assets/tui/styles.gif)

---

Previous: **[13.1 C FFI (`extern fn`)](ch13-01-extern-fn.md)** · Next: **[14.2 Layouts, Panels & Widgets](ch14-02-tui-layouts.md)**
