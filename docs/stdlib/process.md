# `std/process`

Execução de comandos externos e captura de saída (`stdout`).

```rust
import std/process;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `process::run` | `(string) -> Result[string, string]` | Executa comando shell e retorna `stdout` ou erro |

## Exemplo

```rust
import std/process;
import std/str;

fn main() {
    match process::run("uname -s") {
        Ok(out) => println("OS: " + str::trim(out)),
        Err(e) => eprintln("Erro: " + e),
    }
}
```
