# Construindo uma CLI

Aqo gera **binários únicos nativos** — ideais para ferramentas de linha de comando internas, validadores de dados e utilitários de automação.

Neste exemplo, usamos `std/env`, `std/slice`, `union` e `match` exaustivo para estruturar uma CLI com subcomandos (`validate`, `stats`, `help`) e *exit codes* padronizados.

## 1. Modelando os Comandos como `union`

```rust
import std/env;
import std/slice;

union Command {
    Validate { input_path: string, strict: bool },
    Stats { input_path: string },
    Help,
}
```

## 2. Fazendo o Parse de `env::args()`

```rust
fn parse_args(args: Slice[string]) -> Result[Command, string] {
    let n = slice::len(args);
    if n < 2 {
        return Ok(Command::Help);
    }

    match args[1] {
        "help" => Ok(Command::Help),
        "stats" => {
            if n < 3 {
                return Err("uso: etl-cli stats <arquivo.csv>");
            }
            Ok(Command::Stats { input_path: args[2] })
        },
        "validate" => {
            if n < 3 {
                return Err("uso: etl-cli validate <arquivo.csv> [--strict]");
            }
            let strict = n >= 4 && args[3] == "--strict";
            Ok(Command::Validate {
                input_path: args[2],
                strict: strict,
            })
        },
        other => Err("subcomando desconhecido: " + other),
    }
}
```

## 3. Executando Cada Subcomando

```rust
fn print_help() {
    println("etl-cli — Utilitário de validação de lotes em Aqo");
    println("  validate <arquivo.csv> [--strict]");
    println("  stats <arquivo.csv>");
    println("  help");
}

fn dispatch(cmd: Command) -> int {
    match cmd {
        Command::Help => {
            print_help();
            0
        },
        Command::Validate { input_path, strict } => {
            println("Validando " + input_path + " (strict=" + bool_to_string(strict) + ")");
            0
        },
        Command::Stats { input_path } => {
            println("Calculando estatísticas de " + input_path);
            0
        },
    }
}
```

## 4. Ponto de Entrada (`main -> int`)

```rust
fn main() -> int {
    let args = env::args();
    match parse_args(args) {
        Ok(cmd) => dispatch(cmd),
        Err(msg) => {
            eprintln("erro: " + msg);
            1
        },
    }
}
```

### Compilando para Binário Único

```bash
just build etl_cli.aq etl-cli
./etl-cli validate dados.csv --strict
```
