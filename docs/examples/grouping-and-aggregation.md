# Agregação e `GROUP BY` em Lote

Em pipelines de dados, é muito comum deduplicar registros por ID, agrupar por categoria/região (`GROUP BY`) e calcular somas e contagens. Em Aqo, isso é feito de forma declarativa com `std/slice` e `std/map`.

```rust
import std/slice;
import std/map;

struct Sale {
    id: string,
    region: string,
    amount: int,
}

fn main() {
    let raw_sales = [
        Sale { id: "1", region: "sul",   amount: 100 },
        Sale { id: "2", region: "norte", amount: 50  },
        Sale { id: "1", region: "sul",   amount: 100 }, // duplicado
        Sale { id: "3", region: "sul",   amount: 200 },
    ];

    // 1. Deduplica por ID
    let unique = raw_sales |> slice::unique_by(|s| s.id);

    // 2. Contagem por região
    let counts = unique |> slice::count_by(|s| s.region);
    println("Pedidos no sul: ${map::get_or(counts, \"sul\", 0)}");

    // 3. GROUP BY região e soma de receita
    let grouped = unique |> slice::group_by(|s| s.region);
    let sul_total = map::get_or(grouped, "sul", [])
        |> slice::sum_by(|s| s.amount);

    println("Receita total sul: ${sul_total}");
}
```
