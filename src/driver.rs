use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::codegen_c::CCodegen;
use crate::lexer::Lexer;
use crate::parser::Parser;
use crate::typeck::{CheckedProgram, TypeChecker};

pub fn compile_source_to_checked(filename: &str, source: &str) -> Result<CheckedProgram, String> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|d| d.render(filename, source))?;
    let program = Parser::new(tokens)
        .parse_program()
        .map_err(|d| d.render(filename, source))?;
    TypeChecker::check(program).map_err(|d| d.render(filename, source))
}

pub fn compile_source_to_c(filename: &str, source: &str) -> Result<String, String> {
    let checked = compile_source_to_checked(filename, source)?;
    Ok(CCodegen::generate(&checked))
}

pub fn load_source_with_imports(path: &Path) -> Result<String, String> {
    let mut visited = HashSet::new();
    let mut combined = String::new();
    load_file_recursive(path, &mut visited, &mut combined)?;
    Ok(combined)
}

fn load_file_recursive(
    path: &Path,
    visited: &mut HashSet<PathBuf>,
    out: &mut String,
) -> Result<(), String> {
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if !visited.insert(canonical.clone()) {
        return Ok(());
    }
    let source = fs::read_to_string(path)
        .map_err(|e| format!("failed to read '{}': {}", path.display(), e))?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));

    let mut own_lines = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("import ./") {
            let mod_name = rest.trim_end_matches(';').trim();
            let mod_path = base_dir.join(format!("{}.aq", mod_name));
            load_file_recursive(&mod_path, visited, out)?;
        } else {
            own_lines.push(line);
        }
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&own_lines.join("\n"));
    out.push('\n');
    Ok(())
}

pub fn check_file(path: &Path) -> Result<(), String> {
    let source = load_source_with_imports(path)?;
    let _ = compile_source_to_checked(&path.display().to_string(), &source)?;
    Ok(())
}

pub fn emit_c_file(path: &Path) -> Result<String, String> {
    let source = load_source_with_imports(path)?;
    compile_source_to_c(&path.display().to_string(), &source)
}

pub fn find_runtime_dir() -> Result<PathBuf, String> {
    // 1. Check ./runtime relative to current working directory
    let cwd_rt = PathBuf::from("runtime");
    if cwd_rt.join("aqo_rt.h").exists() && cwd_rt.join("aqo_rt.c").exists() {
        return Ok(cwd_rt);
    }
    // 2. Check CARGO_MANIFEST_DIR/runtime (useful during cargo test / cargo run)
    let manifest_rt = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime");
    if manifest_rt.join("aqo_rt.h").exists() && manifest_rt.join("aqo_rt.c").exists() {
        return Ok(manifest_rt);
    }
    Err("could not locate runtime/aqo_rt.h and runtime/aqo_rt.c".to_string())
}

pub fn build_file(path: &Path, output: Option<&Path>) -> Result<PathBuf, String> {
    build_file_with_libs(path, output, &[])
}

pub fn build_file_with_libs(
    path: &Path,
    output: Option<&Path>,
    libs: &[String],
) -> Result<PathBuf, String> {
    let c_code = emit_c_file(path)?;
    let runtime_dir = find_runtime_dir()?;

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aqo_out");

    let out_bin = match output {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from(stem),
    };

    let tmp_dir = std::env::temp_dir().join("aqo_build");
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("failed to create temp build dir: {}", e))?;
    let c_path = tmp_dir.join(format!("{}.c", stem));
    fs::write(&c_path, &c_code)
        .map_err(|e| format!("failed to write generated C file: {}", e))?;

    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let mut cmd = Command::new(&cc);
    cmd.arg("-std=c99")
        .arg("-O2")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Wno-unused-parameter")
        .arg("-I")
        .arg(&runtime_dir)
        .arg(&c_path)
        .arg(runtime_dir.join("aqo_rt.c"))
        .arg("-lm");
    for lib in libs {
        cmd.arg(format!("-l{}", lib));
    }
    let status = cmd
        .arg("-o")
        .arg(&out_bin)
        .output()
        .map_err(|e| format!("failed to invoke C compiler '{}': {}", cc, e))?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(format!("C compilation failed:\n{}", stderr));
    }

    Ok(out_bin)
}

pub fn run_file(path: &Path) -> Result<i32, String> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aqo_run");
    let tmp_bin = std::env::temp_dir()
        .join("aqo_build")
        .join(format!("{}_bin", stem));
    let bin = build_file(path, Some(&tmp_bin))?;
    let status = Command::new(&bin)
        .status()
        .map_err(|e| format!("failed to execute '{}': {}", bin.display(), e))?;
    Ok(status.code().unwrap_or(1))
}

pub fn test_file(path: &Path) -> Result<i32, String> {
    let source = load_source_with_imports(path)?;
    let checked = compile_source_to_checked(&path.display().to_string(), &source)?;
    let c_code = CCodegen::generate_tests(&checked);
    let runtime_dir = find_runtime_dir()?;

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aqo_test");
    let tmp_dir = std::env::temp_dir().join("aqo_build");
    fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("failed to create temp build dir: {}", e))?;
    let c_path = tmp_dir.join(format!("{}_test.c", stem));
    let out_bin = tmp_dir.join(format!("{}_test_bin", stem));
    fs::write(&c_path, &c_code)
        .map_err(|e| format!("failed to write generated test C file: {}", e))?;

    let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
    let status = Command::new(&cc)
        .arg("-std=c99")
        .arg("-O2")
        .arg("-Wall")
        .arg("-Wextra")
        .arg("-Wno-unused-parameter")
        .arg("-I")
        .arg(&runtime_dir)
        .arg(&c_path)
        .arg(runtime_dir.join("aqo_rt.c"))
        .arg("-lm")
        .arg("-o")
        .arg(&out_bin)
        .output()
        .map_err(|e| format!("failed to invoke C compiler '{}': {}", cc, e))?;

    if !status.status.success() {
        let stderr = String::from_utf8_lossy(&status.stderr);
        return Err(format!("C test compilation failed:\n{}", stderr));
    }

    let run_status = Command::new(&out_bin)
        .status()
        .map_err(|e| format!("failed to execute test binary '{}': {}", out_bin.display(), e))?;
    Ok(run_status.code().unwrap_or(1))
}
