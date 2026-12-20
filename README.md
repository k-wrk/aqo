<p align="center">
  <img src="docs/assets/logo-dark.png" alt="Aqo Logo" width="120" />
</p>

<h1 align="center">Aqo (<code>.aq</code>)</h1>

<p align="center">
  Linguagem minimalista e explícita com núcleo funcional para <strong>ETL, processamento de dados em lote e CLIs nativas</strong> — compilando para binário único sem Garbage Collector.
</p>

---

## Filosofia

- **Explícita como Go:** assinaturas de função e `return` sempre explícitos; inferência apenas local em `let`.
- **Funcional como Elixir:** dados imutáveis por padrão, `struct` com atualização funcional (`..base`), `union` (ADTs) com `match` exaustivo, `Option[T]`/`Result[T, E]` com operador `?` e operador pipe (`|>`).
- **Nativa e Enxuta:** *seed compiler* em Rust com **zero dependências externas**, emitindo C99 portável + runtime mínimo com RC + Copy-on-Write em `string`, `Slice[T]` e `Map[string, V]`.

## Exemplo Rápido

```rust
import std/slice;
import std/map;

struct Sale {
    id: string,
    region: string,
    amount: int,
}

fn main() {
    let sales = [
        Sale { id: "1", region: "sul",   amount: 100 },
        Sale { id: "2", region: "norte", amount: 50  },
        Sale { id: "3", region: "sul",   amount: 200 },
    ];

    let total_sul = sales
        |> slice::filter(|s| s.region == "sul")
        |> slice::sum_by(|s| s.amount);

    println("Total sul: ${total_sul}");
}
```

## Começando

Requisitos: `cargo` (Rust) e `cc` (`clang` ou `gcc`).

```bash
# Executar exemplos
cargo run -- run examples/hello.aq
cargo run -- run examples/etl_basic.aq
cargo run -- run examples/tui_dashboard.aq

# Rodar testes nativos de um arquivo .aq
cargo run -- test examples/etl_data_ops_test.aq

# Gerar binário nativo (com suporte a FFI C via -l)
cargo run -- build examples/hello.aq -o hello

# Formatar código e rodar LSP
cargo run -- fmt examples/hello.aq
cargo run -- lsp
```

Se tiver [`just`](https://github.com/casey/just) instalado:

```bash
just test        # Testes do compilador e exemplos ponta-a-ponta
just examples    # Executa os exemplos principais
just docs-serve  # Sobe a documentação Zensical localmente
```

## Biblioteca Padrão (`std`)

`std/str` • `std/slice` • `std/map` • `std/fs` (inclui `each_line` em streaming $O(1)$) • `std/io` • `std/env` • `std/path` • `std/csv` • `std/json` • `std/time` • `std/math` • `std/process` • `std/tui` (painéis, tabelas, TrueColor, Markdown no terminal e event loop interativo).

## Documentação e Editor

- **Docs (Zensical):** `just docs-serve` (inclui `/llms.txt` e `/llms-full.txt`).
- **Extensão Zed:** disponível em `editors/zed/` (Tree-sitter + `aqo lsp`).
