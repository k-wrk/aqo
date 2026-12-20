mod ast;
mod codegen_c;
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
        "aqo — Seed Compiler for the Aqo (.aq) language\n\
         \n\
         Usage:\n\
           aqo run <file.aq>              Compile and execute immediately\n\
           aqo build <file.aq> [-o out]   Compile to a native binary via cc (C99)\n\
           aqo check <file.aq>            Type-check without generating a binary\n\
           aqo emit-c <file.aq>           Emit generated C99 to stdout\n\
           aqo test <file.aq>             Compile and run test blocks\n\
           aqo fmt <file.aq>              Format an Aqo source file in-place\n\
           aqo lsp                        Start the Aqo Language Server (stdio)"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() >= 2 && args[1] == "lsp" {
        lsp::run_lsp();
        return;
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
        "emit-c" => match driver::emit_c_file(file) {
            Ok(c) => print!("{}", c),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
        "build" => {
            let mut out: Option<&Path> = None;
            let mut libs: Vec<String> = Vec::new();
            let mut i = 3;
            while i < args.len() {
                if args[i] == "-o" && i + 1 < args.len() {
                    out = Some(Path::new(&args[i + 1]));
                    i += 2;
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
            match driver::build_file_with_libs(file, out, &libs) {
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
        "run" => match driver::run_file(file) {
            Ok(code) => process::exit(code),
            Err(e) => {
                eprintln!("{}", e);
                process::exit(1);
            }
        },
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
        let c = driver::compile_source_to_c("test.aq", src).expect("should compile");
        assert!(c.contains("aqo_fn_double(aqo_fn_add(((aqo_int)10LL), ((aqo_int)5LL)))"));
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
