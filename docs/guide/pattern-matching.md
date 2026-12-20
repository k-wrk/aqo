# Pattern Matching e Unions

Em vez de valores `null` espalhados ou hierarquias de exceções, Aqo usa **Tagged Unions (`union`)** e **`match` exaustivo** para tornar todos os estados possíveis visíveis no sistema de tipos.

## Declarando uma `union`

Uma `union` define um conjunto fechado de variantes. Cada variante pode carregar dados de três formas:

1. **Unitária** (sem payload): `Skipped`
2. **Tupla** (um valor posicional): `Valid(int)`
3. **Struct** (campos nomeados): `Invalid { id: int, reason: string }`

```rust
union RowStatus {
    Valid(int),
    Skipped,
    Invalid { id: int, reason: string },
}
```

### Construindo Valores

Use a sintaxe `NomeDaUnion::Variante`:

```rust
let ok_row = RowStatus::Valid(150);
let empty_row = RowStatus::Skipped;
let bad_row = RowStatus::Invalid {
    id: 3,
    reason: "negative amount",
};
```

---

## Expressão `match`

`match` inspeciona um valor e executa o primeiro braço cujo padrão corresponde. Como `match` é uma **expressão**, ele pode retornar um valor diretamente para um `let` ou como retorno de uma função:

```rust
fn describe(status: RowStatus) -> string {
    match status {
        RowStatus::Valid(amt) => "valid: " + int_to_string(amt),
        RowStatus::Skipped => "skipped",
        RowStatus::Invalid { id, reason } => {
            "invalid #" + int_to_string(id) + " (" + reason + ")"
        },
    }
}
```

### Desestruturação de Campos

Em variantes estilo struct, você pode usar o mesmo nome do campo ou renomear a variável com `campo: novo_nome`:

```rust
match status {
    RowStatus::Invalid { id: row_id, reason: msg } => {
        println("row " + int_to_string(row_id) + ": " + msg);
    },
    _ => {},
}
```

---

## Checagem de Exaustividade

O compilador **garante em tempo de compilação** que nenhum caso foi esquecido. Se você adicionar uma nova variante à `union` no futuro, o compilador aponta exatamente todos os `match` que precisam ser atualizados:

```rust
fn describe(s: RowStatus) -> string {
    match s {
        RowStatus::Valid(n) => int_to_string(n),
        RowStatus::Skipped => "skipped",
        // Esqueceu RowStatus::Invalid!
    }
}
```

Saída do `aqo check`:

```text
error: non-exhaustive match on union 'RowStatus': missing variant(s): Invalid
```

### Padrões em Tipos Primitivos e Curinga `_`

Você também pode usar `match` em `bool`, `int` e `string`. Para `int` e `string` (que têm infinitos valores), o curinga `_` (ou uma variável de captura) é obrigatório:

```rust
fn classify_code(code: int) -> string {
    match code {
        200 => "ok",
        404 => "not found",
        other => "status " + int_to_string(other),
    }
}
```

---

## `Option[T]` e `Result[T, E]`

Para ausência de valor e tratamento de erros recuperáveis, Aqo oferece dois tipos integrados ao prelude:

### `Option[T]` — `Some(valor)` ou `None`

```rust
fn find_first_positive(nums: Slice[int]) -> Option[int] {
    for n in nums {
        if n > 0 {
            return Some(n);
        }
    }
    None
}

fn show_first(nums: Slice[int]) {
    match find_first_positive(nums) {
        Some(v) => println("Encontrado: " + int_to_string(v)),
        None => println("Nenhum valor positivo"),
    }
}
```

### `Result[T, E]` — `Ok(valor)` ou `Err(erro)`

```rust
fn divide(a: int, b: int) -> Result[int, string] {
    if b == 0 {
        return Err("divisão por zero");
    }
    Ok(a / b)
}

fn main() {
    match divide(10, 2) {
        Ok(q) => println("Resultado: " + int_to_string(q)),
        Err(msg) => println("Erro: " + msg),
    }
}
```

---

## Propagação de Erros com `?`

Quando uma função encadeia várias operações que retornam `Result[T, E]` (ou `Option[T]`), o operador **`?`** evita repetir `match` a cada linha:

```rust
import std/str;
import std/csv;
import std/fs;

fn load_total(path: string) -> Result[int, string] {
    let text = fs::read_to_string(path)?;  // se Err, retorna Err imediatamente
    let cols = csv::parse_line(text, ",");
    let amount = str::parse_int(cols[2])?; // se Err, retorna Err imediatamente
    Ok(amount * 2)
}
```

- Se o valor for `Ok(v)` (ou `Some(v)`), `?` desempacota `v` e continua a função.
- Se for `Err(e)` (ou `None`), `?` interrompe a função atual e devolve o erro para quem a chamou tratar no `match`.

Próximo capítulo: **[Controle de Fluxo](control-flow.md)**.
