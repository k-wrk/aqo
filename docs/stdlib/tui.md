# `std/tui`

Biblioteca de terminal inspirada no ecossistema **Charm** (Lipgloss, Bubble Tea, Bubbles, Huh, Glamour) e **Ratatui**, com suporte a TrueColor 24-bit, painéis, tabelas, formulários interativos e renderização de Markdown.

```rust
import std/tui;
```

## Estilos (Lipgloss)

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `tui::bold` / `dim` / `italic` / `underline` | `(string) -> string` | Estilos tipográficos ANSI |
| `tui::fg` / `tui::bg` | `(string, string) -> string` | Cores nomeadas (`"amber"`, `"green"`, `"red"`, `"cyan"`, `"gray"`, etc.) |
| `tui::fg_hex` / `tui::bg_hex` | `(string, string) -> string` | Cores TrueColor 24-bit (ex.: `"#D99B43"`) |
| `tui::badge` | `(string, string) -> string` | Etiqueta destacada com fundo colorido |

## Layout e Painéis (Ratatui)

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `tui::panel` | `(string, string, int) -> string` | Caixa arredondada com título e largura controlada |
| `tui::box_rounded` | `(string) -> string` | Caixa arredondada ajustada ao conteúdo |
| `tui::hstack` | `(string, string, int) -> string` | Compõe dois blocos lado a lado com espaçamento `gap` |
| `tui::vstack` | `(string, string, int) -> string` | Empilha dois blocos verticalmente com espaçamento `gap` |
| `tui::term_width` / `tui::term_height` | `() -> int` | Dimensões atuais do terminal |

## Componentes (Bubbles & Glamour)

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `tui::list` | `(Slice[string], int) -> string` | Lista navegável com item selecionado destacado (`▸`) |
| `tui::table` | `(Slice[string], Slice[Slice[string]]) -> string` | Tabela UTF-8 alinhada automaticamente |
| `tui::progress_bar` | `(int, int, int) -> string` | Barra de progresso com percentual |
| `tui::spinner` | `(int) -> string` | Frame animado de spinner (`⠋⠙⠹...`) |
| `tui::markdown` | `(string) -> string` | Renderiza Markdown (`#`, `##`, `-`, `>`, ` ``` `) em ANSI |

## Formulários Interativos (Huh) e Event Loop (Bubble Tea)

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `tui::confirm` | `(string) -> bool` | Prompt interativo `[y/N]` |
| `tui::input` | `(string, string) -> string` | Campo de texto com placeholder |
| `tui::select` | `(string, Slice[string]) -> int` | Menu interativo com setas `↑`/`↓` e `Enter` |
| `tui::render` | `(string) -> unit` | Renderiza frame sem *flicker* (`\x1b[H...\x1b[J`) |
| `tui::read_key` | `() -> string` | Lê tecla em modo raw (`"up"`, `"down"`, `"enter"`, `"esc"`, `"q"`) |
| `tui::read_key_timeout` | `(int) -> string` | Lê tecla com timeout em ms (retorna `"tick"` se expirar) |
| `tui::enter_alt_screen` / `leave_alt_screen` | `() -> unit` | Entra/sai do buffer alternativo do terminal |
| `tui::hide_cursor` / `show_cursor` / `clear` | `() -> unit` | Controle do cursor e limpeza da tela |
