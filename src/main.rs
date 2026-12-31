mod ast;
mod codegen_rs;
mod driver;
mod fmt;
mod lexer;
mod lsp;
mod parser;
mod span;
mod token;
mod typeck;

use std::env;
use std::path::Path;
use std::process;

fn print_usage() {
    eprintln!(
        "aqo — Compiler for the Aqo (.aq) language\n\
         \n\
         Usage:\n\
           aqo run <file.aq> [flags]      Compile and execute immediately\n\
             --dry-run                    Set AQO_DRY_RUN=1 (skip side effects / DLQ writes)\n\
             --headless                   Set AQO_HEADLESS=1 (disable interactive TUI)\n\
             --sample <N>                 Set AQO_SAMPLE=<N> (limit records processed)\n\
             --dlq <path>                 Set AQO_DLQ_PATH=<path> (default: rejected.ndjson)\n\
             --json                       Emit a compact JSON execution report to stdout\n\
           aqo init <file.aq>             Create a starter ETL .aq template\n\
           aqo build <file.aq> [-o out] [--release]  Compile to a native binary via Rust (aqo_rt)\n\
           aqo check <file.aq>            Type-check without generating a binary\n\
           aqo emit-rs <file.aq>          Emit generated Rust to stdout\n\
           aqo test <file.aq>             Compile and run test blocks\n\
           aqo fmt <file.aq>              Format an Aqo source file in-place\n\
           aqo lsp                        Start the Aqo Language Server (stdio)"
    );
}

fn resolve_manifest_entry() -> Option<String> {
    let content = std::fs::read_to_string("aqo.toml").ok()?;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim() == "entry" {
                let val = v.trim().trim_matches('"').trim_matches('\'');
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }
    None
}

fn main() {
    let mut args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "lsp" {
        lsp::run_lsp();
        return;
    }
    if args.len() >= 2
        && matches!(args[1].as_str(), "run" | "build" | "check" | "test" | "emit-rs" | "fmt")
        && (args.len() == 2 || args[2].starts_with('-'))
    {
        if let Some(entry) = resolve_manifest_entry() {
            args.insert(2, entry);
        }
    }
    if args.len() < 3 {
        print_usage();
        process::exit(1);
    }

    let cmd = args[1].as_str();
    let file = Path::new(&args[2]);

    match cmd {
        "check" => match driver::check_file(file) {
            Ok(()) => println!("ok: {}", file.display()),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
        "emit-rs" => match driver::emit_rs_file(file) {
            Ok(rs) => print!("{}", rs),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
        "build" => {
            let mut out: Option<&Path> = None;
            let mut libs: Vec<String> = Vec::new();
            let mut release = false;
            let mut i = 3;
            while i < args.len() {
                if args[i] == "-o" && i + 1 < args.len() {
                    out = Some(Path::new(&args[i + 1]));
                    i += 2;
                } else if args[i] == "--release" {
                    release = true;
                    i += 1;
                } else if args[i] == "-l" && i + 1 < args.len() {
                    libs.push(args[i + 1].clone());
                    i += 2;
                } else if let Some(l) = args[i].strip_prefix("-l") {
                    libs.push(l.to_string());
                    i += 1;
                } else {
                    i += 1;
                }
            }
            match driver::build_file_with_options(file, out, &libs, release) {
                Ok(bin) => println!("built: {}", bin.display()),
                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }
        "test" => match driver::test_file(file) {
            Ok(code) => process::exit(code),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
        "fmt" => {
            let source = std::fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("failed to read '{}': {}", file.display(), e);
                process::exit(1);
            });
            match fmt::format_source(&file.display().to_string(), &source) {
                Ok(formatted) => {
                    if let Err(e) = std::fs::write(file, formatted) {
                        eprintln!("failed to write '{}': {}", file.display(), e);
                        process::exit(1);
                    }
                    println!("formatted: {}", file.display());
                }
                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }
        "init" => {
            if file.exists() {
                eprintln!("error: '{}' already exists", file.display());
                process::exit(1);
            }
            if let Some(parent) = file.parent() {
                if !parent.as_os_str().is_empty() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("failed to create directory '{}': {}", parent.display(), e);
                        process::exit(1);
                    }
                }
            }
            let template = r#"import std/json;
import std/runner;
import std/slice;

union RecordCheck {
    Valid { id: string, amount: int },
    Rejected { raw: string, reason: string },
}

fn validate(raw: string) -> RecordCheck {
    if !json::is_valid(raw) {
        return RecordCheck::Rejected { raw: raw, reason: "invalid JSON" };
    }
    let id_opt = json::get_string(raw, "id");
    if !opt::is_some(id_opt) {
        return RecordCheck::Rejected { raw: raw, reason: "missing id" };
    }
    let amt_opt = json::get_int(raw, "amount");
    if !opt::is_some(amt_opt) {
        return RecordCheck::Rejected { raw: raw, reason: "missing amount" };
    }
    let id = opt::unwrap_or(id_opt, "");
    let amount = opt::unwrap_or(amt_opt, 0);
    if amount <= 0 {
        return RecordCheck::Rejected { raw: raw, reason: "non-positive amount" };
    }
    return RecordCheck::Valid { id: id, amount: amount };
}

fn main() {
    let records = [
        "{\"id\":\"ord-1\",\"amount\":120}",
        "{\"id\":\"ord-2\",\"amount\":-5}",
        "{\"id\":\"ord-3\",\"amount\":300}",
    ];

    let batch = match runner::sample_limit() {
        Some(n) => slice::take(records, n),
        None => records,
    };

    let valid_count = 0;
    let rejected_count = 0;

    for raw in batch {
        match validate(raw) {
            RecordCheck::Valid { id, amount } => {
                valid_count = valid_count + 1;
                if !runner::is_headless() {
                    println("[ok] ${id}: ${amount}");
                }
            },
            RecordCheck::Rejected { raw, reason } => {
                rejected_count = rejected_count + 1;
                let _ = runner::dlq_write(raw);
                if !runner::is_headless() {
                    println("[dlq] ${reason}");
                }
            },
        }
    }

    if !runner::is_headless() {
        println("done: valid=${valid_count} rejected=${rejected_count} dry_run=${runner::is_dry_run()}");
    }
}
"#;
            if let Err(e) = std::fs::write(file, template) {
                eprintln!("failed to write '{}': {}", file.display(), e);
                process::exit(1);
            }
            println!("initialized: {}", file.display());
        }
        "run" => {
            let mut opts = driver::RunOptions::default();
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--dry-run" => {
                        opts.dry_run = true;
                        i += 1;
                    }
                    "--headless" => {
                        opts.headless = true;
                        i += 1;
                    }
                    "--json" => {
                        opts.json_report = true;
                        i += 1;
                    }
                    "--sample" => {
                        if i + 1 >= args.len() {
                            eprintln!("error: --sample requires a positive integer argument");
                            process::exit(1);
                        }
                        match args[i + 1].parse::<i64>() {
                            Ok(n) if n > 0 => opts.sample = Some(n),
                            _ => {
                                eprintln!(
                                    "error: invalid --sample value '{}' (expected positive integer)",
                                    args[i + 1]
                                );
                                process::exit(1);
                            }
                        }
                        i += 2;
                    }
                    "--dlq" => {
                        if i + 1 >= args.len() {
                            eprintln!("error: --dlq requires a file path argument");
                            process::exit(1);
                        }
                        opts.dlq_path = Some(args[i + 1].clone());
                        i += 2;
                    }
                    other => {
                        eprintln!("error: unknown flag '{}' for 'aqo run'", other);
                        print_usage();
                        process::exit(1);
                    }
                }
            }
            match driver::run_file_with_options(file, &opts) {
                Ok(code) => process::exit(code),
                Err(e) => {
                    eprintln!("{}", e);
                    process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("unknown command '{}'", cmd);
            print_usage();
            process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::driver;
    use std::path::Path;
    use std::process::Command;

    #[test]
    fn pipe_desugaring_and_typecheck() {
        let src = r#"
            fn add(a: int, b: int) -> int {
                return a + b;
            }
            fn double(x: int) -> int {
                return x * 2;
            }
            fn main() {
                let res = 10 |> add(5) |> double;
                println(int_to_string(res));
            }
        "#;
        let rs = driver::compile_source_to_rs("test.aq", src).expect("should compile");
        assert!(
            rs.contains("aqo_fn_double(aqo_fn_add("),
            "unexpected Rust output:\n{}",
            rs
        );
    }

    #[test]
    fn non_exhaustive_union_match_rejected() {
        let src = r#"
            union Status {
                Pending,
                Done(int),
                Failed { code: int, msg: string },
            }
            fn describe(s: Status) -> string {
                return match s {
                    Status::Pending => "pending",
                    Status::Done(n) => int_to_string(n),
                };
            }
        "#;
        let err = driver::compile_source_to_checked("test.aq", src).unwrap_err();
        assert!(
            err.contains("non-exhaustive match on union 'Status'") && err.contains("Failed"),
            "unexpected error: {}",
            err
        );
    }

    #[test]
    fn examples_compile_and_run() {
        for (file, expected_substr) in [
            ("examples/hello.aq", "Hello from Aqo!"),
            ("examples/etl_basic.aq", "Total valid revenue: 450"),
            ("examples/std_demo.aq", "process: aqo-ok"),
            ("examples/advanced_etl.aq", "Sul total: 300"),
        ] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
            let stem = path.file_stem().unwrap().to_str().unwrap();
            let out_bin = std::env::temp_dir().join(format!("aqo_test_{}", stem));
            let bin = driver::build_file(&path, Some(&out_bin)).expect("build should succeed");
            let out = Command::new(&bin).output().expect("run should succeed");
            let _ = std::fs::remove_file(&bin);
            assert!(out.status.success());
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(
                stdout.contains(expected_substr),
                "expected '{}' in stdout, got:\n{}",
                expected_substr,
                stdout
            );
        }
    }
}
