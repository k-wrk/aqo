# Building a CLI

Model CLI subcommands as a `union`, parse `env::args()` with exhaustive `match`, and return OS exit codes from `main() -> int`:

```rust
import std/env;
import std/slice;

union Command {
    Validate { input_path: string, strict: bool },
    Stats { input_path: string },
    Help,
}

fn parse_args(args: Slice[string]) -> Result[Command, string] {
    let n = slice::len(args);
    if n < 2 {
        return Ok(Command::Help);
    }
    return match args[1] {
        "help" => Ok(Command::Help),
        "stats" => {
            if n < 3 { return Err("usage: etl-cli stats <file.csv>"); }
            Ok(Command::Stats { input_path: args[2] })
        },
        "validate" => {
            if n < 3 { return Err("usage: etl-cli validate <file.csv> [--strict]"); }
            Ok(Command::Validate {
                input_path: args[2],
                strict: n >= 4 && args[3] == "--strict",
            })
        },
        other => Err("unknown subcommand: ${other}"),
    };
}

fn main() -> int {
    return match parse_args(env::args()) {
        Ok(Command::Help) => { println("usage: etl-cli <validate|stats|help>"); 0 },
        Ok(Command::Validate { input_path, strict }) => {
            println("Validating ${input_path} (strict=${strict})");
            0
        },
        Ok(Command::Stats { input_path }) => {
            println("Computing stats for ${input_path}");
            0
        },
        Err(msg) => { eprintln("error: ${msg}"); 1 },
    };
}
```
