# Dashboard TUI Interativo

Combinando `struct` + `..base` + `match` + `std/tui`, construímos um dashboard ETL multi-painel interativo no estilo **Bubble Tea + Ratatui + Glamour** com rodapé fixado na base do terminal.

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
        + tui::fg_hex("Monitor de Pipelines em Tempo Real", "#F1F5F9");

    let pipelines = ["vendas_2026.csv", "clientes_crm.jsonl", "estoque_diario.csv"];
    let left_panel = tui::panel("Pipelines", tui::list(pipelines, m.selected), 28);

    let detail_md = match m.selected {
        0 => "# Vendas 2026\n- Status: OK\n- Registros: 12.400\n> Concluído em 18ms",
        1 => "# Clientes CRM\n- Status: Rodando\n- Formato: NDJSON streaming\n> Memória O(1)",
        _ => "# Estoque Diário\n- Status: Aguardando\n- Destino: relatorio.csv",
    };

    let detail_body = tui::vstack(tui::markdown(detail_md), tui::progress_bar(75, 100, 26), 1);
    let right_panel = tui::panel("Detalhes", detail_body, 44);

    let content = tui::vstack(header, tui::hstack(left_panel, right_panel, 2), 1);
    let pad_lines = math::max(1, tui::term_height() - slice::len(str::split(content, "\n")) - 2);
    let footer = tui::dim("↑/↓ navegar  •  q sair");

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

Execute diretamente no terminal:

```bash
just run examples/tui_dashboard.aq
```
