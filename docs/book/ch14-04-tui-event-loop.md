# 14.4 Building a Live Dashboard (Event Loop)

To build a full-screen, flicker-free interactive TUI — like a real-time ETL monitor or log explorer — Aqo pairs naturally with the **Model–View–Update (MVU)** pattern (the same architecture used by Elm and Bubble Tea):

1. **Model** — An immutable `struct` holding your entire UI state (`selected`, `tick`, `running`).
2. **View** — A pure function `render_view(m: Model) -> string` that turns the model into a styled screen string.
3. **Update** — A pure function `update(m: Model, key: string) -> Model` that reacts to keyboard events or timer ticks and returns a new `Model` using `..m`.

## Event Loop Primitives

| Function | Purpose |
| --- | --- |
| `tui::enter_alt_screen()` / `leave_alt_screen()` | Switch to an isolated full-screen buffer and restore the user's scrollback on exit |
| `tui::hide_cursor()` / `show_cursor()` | Hide the blinking terminal cursor during rendering and restore it on exit |
| `tui::clear()` | Clear the terminal screen |
| `tui::render(frame)` | Flicker-free frame update (moves cursor home and overwrites in place) |
| `tui::read_key()` | Blocking raw-mode key read (`"up"`, `"down"`, `"enter"`, `"esc"`, `"q"`, etc.) |
| `tui::read_key_timeout(ms)` | Non-blocking key read returning `"tick"` when `ms` elapses (drives animations) |

## Complete Live Dashboard

```rust
import std/str;
import std/slice;
import std/tui;
import std/math;

struct Model {
    selected: int,
    tick: int,
    running: bool,
}

fn render_view(m: Model) -> string {
    let header = tui::badge("AQO ETL", "amber") + "  " + tui::spinner(m.tick) + " "
        + tui::fg_hex("Real-Time Pipeline Monitor", "#F1F5F9");

    let pipelines = ["sales_2026.csv", "crm_customers.jsonl", "daily_inventory.csv"];
    let left_panel = tui::panel("Pipelines", tui::list(pipelines, m.selected), 28);

    let detail_md = match m.selected {
        0 => "# Sales 2026\n- Status: OK\n- Records: 12,400\n> Completed in 18ms",
        1 => "# CRM Customers\n- Status: Running\n- Format: NDJSON streaming\n> O(1) memory",
        _ => "# Daily Inventory\n- Status: Queued\n- Output: report.csv",
    };

    let detail_body = tui::vstack(tui::markdown(detail_md), tui::progress_bar(75, 100, 26), 1);
    let right_panel = tui::panel("Details", detail_body, 44);

    let content = tui::vstack(header, tui::hstack(left_panel, right_panel, 2), 1);
    let pad_lines = math::max(1, tui::term_height() - slice::len(str::split(content, "\n")) - 2);
    let footer = tui::dim("↑/↓ navigate  •  q quit");

    return tui::vstack(content, footer, pad_lines);
}

fn update(m: Model, key: string) -> Model {
    return match key {
        "q" => Model { running: false, ..m },
        "down" => Model { selected: math::min(2, m.selected + 1), ..m },
        "up" => Model { selected: math::max(0, m.selected - 1), ..m },
        "tick" => Model { tick: m.tick + 1, ..m },
        _ => m,
    };
}

fn main() {
    let m = Model { selected: 0, tick: 0, running: true };
    tui::enter_alt_screen();
    tui::hide_cursor();

    while m.running {
        render_view(m) |> tui::render;
        m = update(m, tui::read_key_timeout(120));
    }

    tui::show_cursor();
    tui::leave_alt_screen();
}
```

### Live Terminal Preview

![Aqo TUI live dashboard demo](../../assets/tui/dashboard.gif)

## Unit-Testing Your TUI Logic

Because `update(m, key)` is a pure function with no terminal side effects, you can test navigation and exit behavior directly with `aqo test`:

```rust
test "down arrow moves selection and q quits" {
    let m0 = Model { selected: 0, tick: 0, running: true };
    let m1 = update(m0, "down");
    assert_eq(m1.selected, 1);

    let m2 = update(m1, "q");
    assert(!m2.running);
}
```

---

Previous: **[14.3 Interactive CLI Prompts](ch14-03-tui-prompts.md)** · Next: **[Appendix A: Keywords & Operators](appendix-01-keywords.md)**
