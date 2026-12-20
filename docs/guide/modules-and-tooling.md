# Módulos e Ferramentas

## Importando Módulos

Aqo suporta dois tipos de `import` no topo do arquivo:

### 1. Biblioteca Padrão (`std/*`)
```rust
import std/str;
import std/fs;
import std/csv;
import std/map;
```

### 2. Módulos Locais (`import ./arquivo;`)
Você pode dividir seu projeto em múltiplos arquivos `.aq`. O compilador resolve caminhos relativos ao arquivo atual e evita ciclos automaticamente:

```rust
// helpers.aq
struct Order {
    region: string,
    amount: int,
}

fn apply_bonus(o: Order, bonus: int) -> Order {
    Order { amount: o.amount + bonus, ..o }
}
```

```rust
// main.aq
import ./helpers;

fn main() {
    let o = Order { region: "sul", amount: 100 };
    let boosted = apply_bonus(o, 10);
    println(int_to_string(boosted.amount)); // 110
}
```

---

## Testes Nativos (`aqo test`)

Aqo possui blocos `test` integrados à linguagem, sem necessidade de framework externo:

```rust
test "soma básica" {
    assert(2 + 2 == 4);
    assert_eq("aqo", "aqo");
}
```

Execute com:

```bash
aqo test meu_arquivo.aq
```

Em builds normais (`aqo build` / `aqo run`), os blocos `test` são ignorados e não entram no binário final.

---

## Formatador Oficial (`aqo fmt`)

Assim como `gofmt` e `mix format`, o Aqo inclui um formatador canônico integrado à CLI:

```bash
aqo fmt examples/advanced_etl.aq
```

Ele reescreve o arquivo no padrão oficial (indentação de 4 espaços, espaçamento consistente em operadores, `struct`, `union`, `fn` e `match`).

---

## Language Server (`aqo lsp`)

O compilador inclui um servidor LSP mínimo (JSON-RPC 2.0 sobre `stdio`) que reutiliza o `lexer`, `parser` e `typeck` para publicar diagnósticos ao vivo no editor:

```bash
aqo lsp
```

Ele responde a `initialize`, `textDocument/didOpen`, `textDocument/didChange`, `shutdown` e `exit`, enviando `textDocument/publishDiagnostics` com linha, coluna e mensagem exata do erro.

Próximo passo: explore a **[Biblioteca Padrão](../stdlib/prelude.md)** ou veja um **[Pipeline ETL na Prática](etl-walkthrough.md)**.
