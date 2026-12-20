# Pipeline ETL na Prática

Vamos juntar tudo o que vimos no guia analisando `examples/etl_basic.aq` passo a passo.

## 1. Modelando os Dados

Começamos definindo o registro de entrada (`RawRow`) e o resultado explícito da validação (`RowStatus`):

```rust
struct RawRow {
    id: int,
    customer: string,
    amount: int,
}

union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}
```

## 2. Validando Cada Registro

Uma função pura transforma `RawRow` em `RowStatus`:

```rust
fn validate_row(row: RawRow) -> RowStatus {
    if row.amount < 0 {
        return RowStatus::Invalid { id: row.id, reason: "negative amount" };
    }
    if row.amount == 0 {
        return RowStatus::Skipped;
    }
    RowStatus::Valid(row.amount)
}
```

## 3. Filtrando com `match` Exaustivo

Percorremos o lote (`Slice[RawRow]`) e acumulamos apenas os valores válidos em um novo `Slice[int]`:

```rust
fn filter_valid_amounts(rows: Slice[RawRow]) -> Slice[int] {
    let out: Slice[int] = [];
    for r in rows {
        let status = validate_row(r);
        match status {
            RowStatus::Valid(amt) => {
                out = slice_push(out, amt);
            },
            RowStatus::Skipped => {
                println("skipped row #" + int_to_string(r.id));
            },
            RowStatus::Invalid { id, reason } => {
                println("invalid row #" + int_to_string(id) + ": " + reason);
            },
        }
    }
    out
}
```

## 4. Conectando o Pipeline com `|>`

Na função `main`, criamos a variável `batch` — que **não é uma palavra-chave da linguagem**, mas simplesmente um `Slice[RawRow]` representando um lote de registros em memória — e passamos esse lote pelo pipeline com `|>`:

```rust
fn main() {
    let batch = [
        RawRow { id: 1, customer: "Ana",   amount: 150 },
        RawRow { id: 2, customer: "Beto",  amount: 0   },
        RawRow { id: 3, customer: "Carla", amount: -20 },
        RawRow { id: 4, customer: "Diego", amount: 300 },
    ];

    batch
        |> filter_valid_amounts
        |> sum_amounts
        |> format_summary
        |> println;
}
```

Execute com:

```bash
just run examples/etl_basic.aq
```

Saída esperada:

```text
skipped row #2
invalid row #3: negative amount
Total valid revenue: 450
```
