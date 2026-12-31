# `std/tui`

Terminal UI library inspired by **Charm** (Lipgloss, Bubble Tea, Bubbles, Huh, Glamour) and **Ratatui**, with 24-bit TrueColor, multi-panel layouts, tables, interactive prompts, and terminal Markdown rendering.

```rust
import std/tui;
```

## Styling (Lipgloss)

| Function | Signature | Description |
| --- | --- | --- |
| `tui::bold` / `dim` / `italic` / `underline` | `(string) -> string` | ANSI text styles |
| `tui::fg` / `tui::bg` | `(string, string) -> string` | Named colors (`"amber"`, `"green"`, `"red"`, `"cyan"`, `"gray"`, etc.) |
| `tui::fg_hex` / `tui::bg_hex` | `(string, string) -> string` | 24-bit TrueColor (e.g. `"#D99B43"`) |
| `tui::badge` | `(string, string) -> string` | Highlighted pill badge |

All styling helpers take the text string first, so they compose naturally with `|>`:

```rust
let heading = "ETL Mission Control" |> tui::bold() |> tui::fg_hex("#D99B43");
```

## Layout & Panels (Ratatui)

| Function | Signature | Description |
| --- | --- | --- |
| `tui::panel` | `(string, string, int) -> string` | Rounded titled panel with target width |
| `tui::box_rounded` | `(string) -> string` | Content-fitted rounded box |
| `tui::hstack` | `(string, string, int) -> string` | Side-by-side horizontal composition |
| `tui::vstack` | `(string, string, int) -> string` | Vertical stacking with `gap` |
| `tui::term_width` / `tui::term_height` | `() -> int` | Current terminal dimensions |

## Components (Bubbles & Glamour)

| Function | Signature | Description |
| --- | --- | --- |
| `tui::list` | `(Slice[string], int) -> string` | Navigable list with active item (`▸`) |
| `tui::table` | `(Slice[string], Slice[Slice[string]]) -> string` | Auto-aligned UTF-8 table |
| `tui::progress_bar` | `(int, int, int) -> string` | Progress bar with percentage |
| `tui::spinner` | `(int) -> string` | Animated spinner frame (`⠋⠙⠹...`) |
| `tui::markdown` | `(string) -> string` | Render Markdown (`#`, `##`, `-`, `>`, ` ``` `) to ANSI |
| `tui::sparkline` | `(Slice[int]) -> string` | Inline Unicode sparkline (`▁▂▃▄▅▆▇█`) |
| `tui::bar_chart` | `(Slice[string], Slice[int], int) -> string` | Horizontal aligned bar chart |
| `tui::gauge` | `(string, int, int, int, string) -> string` | Labeled colored progress gauge `(label, cur, total, width, color)` |
| `tui::tabs` | `(Slice[string], int) -> string` | Tab bar highlighting the active tab |
| `tui::kpi` | `(string, string, string, string) -> string` | Rounded KPI metric card `(title, value, delta, color)` |
| `tui::status_bar` | `(string, string, int) -> string` | Left/right aligned full-width status bar |
| `tui::divider` | `(int) -> string` | Horizontal hairline divider |
| `tui::log_view` | `(Slice[string], int) -> string` | Tail last `max_lines` log entries |
| `tui::toast` | `(string, string) -> string` | Notification badge (`"ok"`, `"warn"`, `"err"`, `"info"`) |
| `tui::callout` | `(string, string, string) -> string` | Highlighted callout block with colored accent bar (`┃`) |
| `tui::pad` | `(string, int, int) -> string` | Add `(vertical, horizontal)` padding to any block |
| `tui::center` | `(string, int) -> string` | Center a block horizontally within `width` |
| `tui::render_image` | `(string, int) -> Result[string, string]` | Render PNG/JPEG/WebP/GIF to TrueColor 24-bit ASCII art |
| `tui::play_gif` | `(string, int, int) -> Result[unit, string]` | Play an animated `.gif` in TrueColor ASCII (`loops <= 0` = infinite, `q`/`esc` to quit) |

## Interactive Prompts (Huh) & Event Loop (Bubble Tea)

| Function | Signature | Description |
| --- | --- | --- |
| `tui::confirm` | `(string) -> bool` | Interactive `[y/N]` prompt |
| `tui::input` | `(string, string) -> string` | Text input with placeholder |
| `tui::password` | `(string) -> string` | Masked password/token input (`••••`) |
| `tui::select` | `(string, Slice[string]) -> int` | Arrow-key single-select menu |
| `tui::multi_select` | `(string, Slice[string]) -> Slice[int]` | Arrow-key + `Space` multi-select checkboxes |
| `tui::render` | `(string) -> unit` | Flicker-free frame render (`\x1b[H...\x1b[J`) |
| `tui::read_key` | `() -> string` | Raw-mode key read (`"up"`, `"down"`, `"enter"`, `"esc"`, `"q"`) |
| `tui::read_key_timeout` | `(int) -> string` | Non-blocking key read with timeout (`"tick"` on timeout) |
| `tui::enter_alt_screen` / `leave_alt_screen` | `() -> unit` | Alternate screen buffer |
| `tui::hide_cursor` / `show_cursor` / `clear` | `() -> unit` | Cursor visibility and screen clear |

---

## Putting It Together

```rust
import std/tui;

fn main() {
    let title = "Pipeline Status" |> tui::bold() |> tui::fg_hex("#D99B43");
    let status = tui::badge("OK", "green");
    let bar = tui::progress_bar(75, 100, 24);
    let table = tui::table(
        ["Stage", "Rows"],
        [["extract", "12,400"], ["transform", "12,400"]],
    );

    let body = tui::vstack(status + " " + bar, table, 1);
    let card = tui::panel(title, body, 48);
    println(card);

    if tui::confirm("Continue to load stage?") {
        println("Starting load...");
    }
}
```
