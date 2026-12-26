# 14.2 Layouts, Panels & Widgets

Once you can style text, the next step is structuring information visually with boxes, panels, side-by-side layouts, tables, progress bars, spinners, and terminal Markdown.

## Boxes & Titled Panels (`box_rounded`, `panel`)

- **`tui::box_rounded(content)`** wraps content in a rounded Unicode border fitted to the content width.
- **`tui::panel(title, content, width)`** renders a fixed-width rounded panel with a title in the top border.

## Horizontal & Vertical Composition (`hstack`, `vstack`)

Combine any two rendered blocks (panels, tables, headers, footers) with configurable spacing (`gap`):

- **`tui::hstack(left, right, gap)`** places two blocks side by side with `gap` spaces between them.
- **`tui::vstack(top, bottom, gap)`** stacks two blocks vertically with `gap` blank lines between them.

## Responsive Dimensions (`term_width`, `term_height`)

Query the live terminal size at runtime so your panels and footers adapt to any window:

```rust
let w = tui::term_width();
let h = tui::term_height();
```

## Built-in Widgets (`table`, `list`, `progress_bar`, `spinner`, `markdown`)

```rust
import std/tui;

fn main() {
    let header = tui::badge("AQO ETL", "amber") + "  " + tui::spinner(0) + " Processing batch...";

    let tbl = tui::table(
        ["Stage", "Rows", "Duration"],
        [
            ["extract",   "12,400", "4ms"],
            ["transform", "12,400", "9ms"],
            ["load",      "12,397", "5ms"],
        ],
    );

    let left  = tui::panel("Stages", tbl, 38);
    let right = tui::panel(
        "Summary",
        tui::vstack(
            tui::markdown("# Batch #42\n- Valid: 12,397\n- DLQ: 3"),
            tui::progress_bar(85, 100, 22),
            1,
        ),
        32,
    );

    let screen = tui::vstack(header, tui::hstack(left, right, 2), 1);
    println("");
    println(screen);
    println("");
}
```

### Live Terminal Preview

![Aqo TUI layout demo](../../assets/tui/layout.gif)

---

Previous: **[14.1 Styling, Colors & Typography](ch14-01-tui-basics.md)** · Next: **[14.3 Interactive CLI Prompts](ch14-03-tui-prompts.md)**
