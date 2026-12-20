# `std/time`

Timestamps em milissegundos e medição de duração de pipelines.

```rust
import std/time;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `time::now_unix_ms` | `() -> int` | Timestamp Unix atual em milissegundos |
| `time::elapsed_ms` | `(int) -> int` | Milissegundos decorridos desde `start_ms` |

## Exemplo

```rust
import std/time;

let start = time::now_unix_ms();
// ... executa ETL ...
println("Tempo: " + int_to_string(time::elapsed_ms(start)) + " ms");
```
