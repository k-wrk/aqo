# `std/env`

Argumentos de linha de comando, variáveis de ambiente, diretório atual e saída do processo.

```rust
import std/env;
```

## Funções

| Função | Assinatura | Descrição |
| --- | --- | --- |
| `env::args` | `() -> Slice[string]` | Argumentos passados ao programa (`argv`) |
| `env::var` | `(string) -> Option[string]` | Lê variável de ambiente |
| `env::cwd` | `() -> Result[string, string]` | Diretório de trabalho atual |
| `env::exit` | `(int) -> unit` | Encerra o processo com o código informado |

## Exemplo

```rust
import std/env;
import std/slice;

fn main() {
    let args = env::args();
    println("argc: " + int_to_string(slice::len(args)));

    match env::var("HOME") {
        Some(h) => println("HOME=" + h),
        None => println("HOME não definido"),
    }
}
```
