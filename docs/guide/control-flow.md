# Controle de Fluxo

Aqo oferece estruturas de controle de fluxo familiares, diretas e sem ambiguidades. Todas as condições exigem estritamente o tipo `bool`.

## Condicionais: `if` / `else if` / `else`

Não é necessário colocar parênteses em volta da condição, mas as chaves `{ ... }` são sempre obrigatórias:

```rust
fn classify_amount(amount: int) -> string {
    if amount < 0 {
        return "invalid";
    } else if amount == 0 {
        return "empty";
    } else if amount < 100 {
        return "small";
    } else {
        return "large";
    }
}
```

### Guard Clauses (Retornos Antecipados)

Em funções de validação, retornos antecipados com `if` + `return` evitam aninhamento profundo e deixam o "caminho feliz" claro no final da função:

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

---

## Iterando sobre Coleções: `for ... in`

`for` percorre cada elemento de um `Slice[T]` em ordem, com checagem de limites garantida pelo runtime:

```rust
fn sum_amounts(amounts: Slice[int]) -> int {
    let total = 0;
    for a in amounts {
        total = total + a;
    }
    total
}
```

### Construindo um Novo Slice em um Loop

Um padrão muito comum em ETL é filtrar ou transformar um `Slice[T]` em outro:

```rust
fn double_all(nums: Slice[int]) -> Slice[int] {
    let out: Slice[int] = [];
    for n in nums {
        out = slice_push(out, n * 2);
    }
    out
}
```

Como `out` tem referência única (`rc == 1`), cada `slice_push` aproveita o buffer alocado sem copiar o slice inteiro a cada iteração.

---

## Laços Condicionais: `while`

Use `while` quando o número de iterações depende de uma condição dinâmica (como índices, paginadores ou contadores):

```rust
fn count_down(start: int) {
    let n = start;
    while n > 0 {
        println(int_to_string(n));
        n = n - 1;
    }
    println("Pronto!");
}
```

---

## Blocos como Expressões

Um bloco `{ ... }` pode conter declarações e terminar com uma **expressão final** (sem `;`), avaliando para o valor dessa expressão. Isso é especialmente útil dentro de braços de `match`:

```rust
let fee = match amount > 100 {
    true => {
        let base = 10;
        base + amount / 20
    },
    false => 0,
};
```

Próximo capítulo: **[Funções](functions.md)**.
