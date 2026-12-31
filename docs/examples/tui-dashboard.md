# Real-Time TUI Dashboard

Build a **full-screen, responsive, flicker-free** ETL Mission Control dashboard in the style of **Bubble Tea + Ratatui + Glamour** using `std/tui`.

It dynamically reads `tui::term_width()` and `tui::term_height()` on every frame to fill 100% of your terminal with a split top workspace, a full-width live telemetry table, animated progress/spinner, and a pinned keyboard shortcut footer:

![Real-Time TUI Mission Control](../assets/tui/mission_control.gif)

Full multi-tab showcase source: `examples/tui/mission_control.aq` (using `tabs`, `kpi`, `sparkline`, `bar_chart`, `gauge`, `table`, `log_view`, `toast`, `callout`, `status_bar`, `divider`, `pad`, and `center`).

Run it in your terminal:

```bash
aqo run examples/tui/mission_control.aq
```

## Minimal Single-Screen Dashboard (`examples/tui/dashboard.aq`)

```rust
import std/str;
import std/slice;
import std/tui;
import std/math;

struct Model {
    selected: int,
    tick: int,
    paused: bool,
    running: bool,
}

fn render_view(m: Model) -> string {
    let w = math::max(80, tui::term_width());
    let h = math::max(24, tui::term_height());

    let status_badge = tui::badge("LIVE", "green");
    if m.paused {
        status_badge = tui::badge("PAUSED", "red");
    }

    let header = tui::badge("AQO MISSION CONTROL", "amber")
        + "  " + status_badge
        + "  " + tui::spinner(m.tick)
        + " " + tui::bold("Real-Time ETL Telemetry")
        + "  " + tui::dim("(${w}x${h})");

    let left_w = math::max(28, (w - 4) * 32 / 100);
    let right_w = math::max(44, w - left_w - 4);

    let pipelines = [
        "sales_2026.csv        [OK]",
        "crm_customers.jsonl   [RUN]",
        "ollama_schema_gate    [RUN]",
        "daily_inventory.pq    [WAIT]",
    ];
    let left_panel = tui::panel("Pipelines", tui::list(pipelines, m.selected), left_w);

    let pct = math::min(100, 35 + (m.tick * 4) % 66);
    let detail_md = match m.selected {
        0 => "# Sales 2026 (CSV -> SQLite)\n- Throughput: 48,200 rows/s\n- Valid: 12,397  |  DLQ: 3\n> Completed in 18ms",
        1 => "# CRM Customers (NDJSON Stream)\n- Throughput: 61,500 rows/s\n- Memory: O(1) constant stream\n> Active worker #2",
        2 => "# Ollama AI Schema Gate\n- Model: llama3.2 (JSON mode)\n- Accept: 94%  |  Review: 4%  |  Reject: 2%\n> Connected to localhost:11434",
        _ => "# Daily Inventory (Parquet -> S3)\n- Source: events.parquet\n- Target: s3://etl-staging/daily/\n> Waiting for upstream batch",
    };

    let bar_w = math::max(20, right_w - 22);
    let detail_body = tui::vstack(tui::markdown(detail_md), tui::progress_bar(pct, 100, bar_w), 1);
    let right_panel = tui::panel("Selected Pipeline Details", detail_body, right_w);

    let top_row = tui::hstack(left_panel, right_panel, 2);

    let tbl = tui::table(
        ["Pipeline", "Stage", "Rows", "DLQ", "Latency", "Status"],
        [
            ["sales_2026.csv",     "load",      "12,397", "3",  "18ms",  "OK"],
            ["crm_customers.jsonl","transform", "84,120", "0",  "42ms",  "RUNNING"],
            ["ollama_schema_gate", "validate",  "1,040",  "21", "112ms", "RUNNING"],
            ["daily_inventory.pq", "extract",   "0",      "0",  "-",     "QUEUED"],
        ],
    );
    let bottom_panel = tui::panel("Live Stage Telemetry", tbl, w - 2);

    let body = tui::vstack(header, tui::vstack(top_row, bottom_panel, 1), 1);
    let used_lines = slice::len(str::split(body, "\n"));
    let pad_lines = math::max(1, h - used_lines - 2);
    let footer = tui::dim("↑/↓ select pipeline  •  space pause/resume  •  r reset  •  q quit");

    return tui::vstack(body, footer, pad_lines);
}

fn update(m: Model, key: string) -> Model {
    return match key {
        "q" => Model { running: false, ..m },
        "down" => Model { selected: math::min(3, m.selected + 1), ..m },
        "up" => Model { selected: math::max(0, m.selected - 1), ..m },
        " " => Model { paused: !m.paused, ..m },
        "r" => Model { tick: 0, selected: 0, paused: false, ..m },
        "tick" => match m.paused {
            true => m,
            false => Model { tick: m.tick + 1, ..m },
        },
        _ => m,
    };
}

fn main() {
    let m = Model { selected: 0, tick: 0, paused: false, running: true };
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

## Run It

```bash
aqo run examples/tui/dashboard.aq
```
