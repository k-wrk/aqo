# Escrevendo Arquivos e Relatórios

Em pipelines de ETL, a etapa final (Load) serializa um `Slice[T]` transformado para um novo arquivo CSV, TSV ou relatório de texto usando `std/csv` e `std/fs`.

## 1. Serializando uma `struct` com `csv::format_row`

`csv::format_row` faz o escape automático de vírgulas e aspas:

```rust
import std/csv;
import std/fs;

struct SummaryRow {
    region: string,
    orders: int,
    revenue: int,
}

fn format_summary_row(row: SummaryRow) -> string {
    csv::format_row([
        row.region,
        int_to_string(row.orders),
        int_to_string(row.revenue),
    ], ",")
}
```

## 2. Montando o Conteúdo Completo

```rust
fn build_csv_report(rows: Slice[SummaryRow]) -> string {
    let out = "region,orders,revenue\n";
    for r in rows {
        out = out + format_summary_row(r) + "\n";
    }
    out
}
```

## 3. Gravando em Disco com `fs::write_string`

O retorno `Result[unit, string]` obriga o chamador a tratar falhas de escrita (permissão negada, diretório inexistente, etc.):

```rust
fn main() {
    let report_rows = [
        SummaryRow { region: "sul",     orders: 12, revenue: 4500 },
        SummaryRow { region: "sudeste", orders: 28, revenue: 9800 },
        SummaryRow { region: "norte",   orders: 7,  revenue: 2100 },
    ];

    let csv_text = report_rows |> build_csv_report;

    match fs::write_string("relatorio_vendas.csv", csv_text) {
        Ok(_) => println("Relatório salvo em relatorio_vendas.csv"),
        Err(err) => eprintln("Falha ao gravar arquivo: " + err),
    }
}
```
