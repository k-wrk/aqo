# Lendo e Processando CSV

Um dos casos de uso centrais do Aqo é ler lotes de registros (como arquivos CSV), validar cada linha com tipos explícitos e agregar resultados usando `std/fs`, `std/csv`, `std/str`, `?` e o operador pipe (`|>`).

## 1. Definindo o Modelo e Fazendo Parse com `?`

Em vez de lançar exceções ao encontrar uma linha malformada, modelamos o resultado do parsing com `Result[SaleRow, string]` e propagamos erros com `?`:

```rust
import std/str;
import std/csv;
import std/slice;
import std/fs;

struct SaleRow {
    id: int,
    region: string,
    amount: int,
}

fn parse_csv_line(line: string) -> Result[SaleRow, string] {
    let cols = csv::parse_line(line, ",");
    if slice::len(cols) != 3 {
        return Err("esperadas 3 colunas, encontrado: " + int_to_string(slice::len(cols)));
    }

    let id = str::parse_int(cols[0])?;
    let amount = str::parse_int(cols[2])?;

    Ok(SaleRow {
        id: id,
        region: cols[1],
        amount: amount,
    })
}
```

## 2. Processando o Arquivo em Lote

Lemos o conteúdo do CSV, pulamos o cabeçalho (linha 0) e separamos registros válidos dos inválidos:

```rust
fn load_valid_sales(content: string) -> Slice[SaleRow] {
    let lines = str::split(content, "\n");
    let valid: Slice[SaleRow] = [];
    let i = 1;

    while i < slice::len(lines) {
        let line = str::trim(lines[i]);
        if str::len(line) > 0 {
            match parse_csv_line(line) {
                Ok(row) => {
                    valid = slice::push(valid, row);
                },
                Err(msg) => {
                    eprintln("aviso linha " + int_to_string(i + 1) + ": " + msg);
                },
            }
        }
        i = i + 1;
    }
    valid
}
```

## 3. Pipeline Completo com `|>` e Lambdas

```rust
fn main() {
    match fs::read_to_string("vendas.csv") {
        Ok(content) => {
            let total_sul = content
                |> load_valid_sales
                |> slice::filter(|r| r.region == "sul")
                |> slice::fold(0, |acc, r| acc + r.amount);

            println("Total região sul: " + int_to_string(total_sul));
        },
        Err(err) => eprintln("Erro ao abrir vendas.csv: " + err),
    }
}
```
