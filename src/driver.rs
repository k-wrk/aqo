use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ast::Item;
use crate::codegen_rs::RsCodegen;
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

pub fn compile_source_to_rs(filename: &str, source: &str) -> Result<String, String> {
    let checked = compile_source_to_checked(filename, source)?;
    Ok(RsCodegen::generate(&checked))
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

pub fn emit_rs_file(path: &Path) -> Result<String, String> {
    let source = load_source_with_imports(path)?;
    compile_source_to_rs(&path.display().to_string(), &source)
}

pub fn find_rust_runtime_dir() -> Result<PathBuf, String> {
    let cwd_rt = PathBuf::from("runtime").join("aqo_rt");
    if cwd_rt.join("Cargo.toml").exists() {
        return Ok(fs::canonicalize(&cwd_rt).unwrap_or(cwd_rt));
    }
    let manifest_rt = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("runtime")
        .join("aqo_rt");
    if manifest_rt.join("Cargo.toml").exists() {
        return Ok(fs::canonicalize(&manifest_rt).unwrap_or(manifest_rt));
    }
    Err("could not locate runtime/aqo_rt/Cargo.toml".to_string())
}

fn aqo_cache_dir() -> Result<PathBuf, String> {
    let local = PathBuf::from(".aqo");
    if fs::create_dir_all(&local).is_ok() {
        return Ok(fs::canonicalize(&local).unwrap_or(local));
    }
    let fallback = std::env::temp_dir().join("aqo_cache");
    fs::create_dir_all(&fallback)
        .map_err(|e| format!("failed to create cache dir '{}': {}", fallback.display(), e))?;
    Ok(fallback)
}

fn detect_rt_features(checked: &CheckedProgram, rs_code: &str) -> Vec<&'static str> {
    let mut features = BTreeSet::new();
    for item in &checked.program.items {
        if let Item::Import(mod_path, _) = item {
            match mod_path.as_str() {
                "std/sqlite" => {
                    features.insert("sqlite");
                }
                "std/http" => {
                    features.insert("http");
                }
                "std/ai" => {
                    features.insert("http");
                    features.insert("sqlite");
                }
                "std/compress" => {
                    features.insert("compress");
                }
                "std/xlsx" => {
                    features.insert("xlsx");
                }
                "std/parquet" => {
                    features.insert("parquet");
                }
                "std/pg" => {
                    features.insert("pg");
                }
                "std/mysql" => {
                    features.insert("mysql");
                }
                "std/mongo" => {
                    features.insert("mongo");
                }
                "std/s3" => {
                    features.insert("s3");
                }
                _ => {}
            }
        }
    }
    if rs_code.contains("aqo_rt::sqlite::") {
        features.insert("sqlite");
    }
    if rs_code.contains("aqo_rt::http::") {
        features.insert("http");
    }
    if rs_code.contains("aqo_rt::compress::") {
        features.insert("compress");
    }
    if rs_code.contains("aqo_rt::xlsx::") {
        features.insert("xlsx");
    }
    if rs_code.contains("aqo_rt::parquet::") {
        features.insert("parquet");
    }
    if rs_code.contains("aqo_rt::pg::") {
        features.insert("pg");
    }
    if rs_code.contains("aqo_rt::mysql::") {
        features.insert("mysql");
    }
    if rs_code.contains("aqo_rt::mongo::") {
        features.insert("mongo");
    }
    if rs_code.contains("aqo_rt::s3::") {
        features.insert("s3");
    }
    features.into_iter().collect()
}

fn compile_rust_code(
    rs_code: &str,
    features: &[&str],
    libs: &[String],
    release: bool,
) -> Result<PathBuf, String> {
    let rt_dir = find_rust_runtime_dir()?;
    let cache_dir = aqo_cache_dir()?;
    let runner_dir = cache_dir.join("runner");
    let src_dir = runner_dir.join("src");
    let target_dir = cache_dir.join("target");

    fs::create_dir_all(&src_dir)
        .map_err(|e| format!("failed to create runner src dir: {}", e))?;

    let rt_path_str = rt_dir.to_string_lossy().replace('\\', "/");
    let features_list = features
        .iter()
        .map(|f| format!("\"{}\"", f))
        .collect::<Vec<_>>()
        .join(", ");
    let cargo_toml = format!(
        "[package]\n\
         name = \"aqo_app\"\n\
         version = \"0.1.0\"\n\
         edition = \"2021\"\n\
         \n\
         [dependencies]\n\
         aqo_rt = {{ path = \"{}\", features = [{}] }}\n",
        rt_path_str, features_list
    );
    let cargo_toml_path = runner_dir.join("Cargo.toml");
    let needs_toml = fs::read_to_string(&cargo_toml_path)
        .map(|existing| existing != cargo_toml)
        .unwrap_or(true);
    if needs_toml {
        fs::write(&cargo_toml_path, &cargo_toml)
            .map_err(|e| format!("failed to write runner Cargo.toml: {}", e))?;
    }

    let main_rs_path = src_dir.join("main.rs");
    fs::write(&main_rs_path, rs_code)
        .map_err(|e| format!("failed to write generated Rust file: {}", e))?;

    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .arg("--manifest-path")
        .arg(&cargo_toml_path)
        .env("CARGO_TARGET_DIR", &target_dir);
    if release {
        cmd.arg("--release");
    }

    if !libs.is_empty() {
        let mut flags = std::env::var("RUSTFLAGS").unwrap_or_default();
        for lib in libs {
            if !flags.is_empty() {
                flags.push(' ');
            }
            flags.push_str(&format!("-l {}", lib));
        }
        cmd.env("RUSTFLAGS", flags);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("failed to invoke cargo: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Rust compilation failed:\n{}", stderr));
    }

    let bin_name = if cfg!(windows) {
        "aqo_app.exe"
    } else {
        "aqo_app"
    };
    let profile_dir = if release { "release" } else { "debug" };
    Ok(target_dir.join(profile_dir).join(bin_name))
}

#[allow(dead_code)]
pub fn build_file(path: &Path, output: Option<&Path>) -> Result<PathBuf, String> {
    build_file_with_options(path, output, &[], false)
}

#[allow(dead_code)]
pub fn build_file_with_libs(
    path: &Path,
    output: Option<&Path>,
    libs: &[String],
) -> Result<PathBuf, String> {
    build_file_with_options(path, output, libs, false)
}

pub fn build_file_with_options(
    path: &Path,
    output: Option<&Path>,
    libs: &[String],
    release: bool,
) -> Result<PathBuf, String> {
    let source = load_source_with_imports(path)?;
    let checked = compile_source_to_checked(&path.display().to_string(), &source)?;
    let rs_code = RsCodegen::generate(&checked);
    let features = detect_rt_features(&checked, &rs_code);
    let built_bin = compile_rust_code(&rs_code, &features, libs, release)?;

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aqo_out");

    let out_bin = match output {
        Some(p) => p.to_path_buf(),
        None => PathBuf::from(stem),
    };

    if let Some(parent) = out_bin.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create output directory: {}", e))?;
        }
    }

    fs::copy(&built_bin, &out_bin).map_err(|e| {
        format!(
            "failed to copy binary '{}' to '{}': {}",
            built_bin.display(),
            out_bin.display(),
            e
        )
    })?;

    Ok(out_bin)
}

#[derive(Default, Debug, Clone)]
pub struct RunOptions {
    pub dry_run: bool,
    pub headless: bool,
    pub json_report: bool,
    pub sample: Option<i64>,
    pub dlq_path: Option<String>,
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

#[allow(dead_code)]
pub fn run_file(path: &Path) -> Result<i32, String> {
    run_file_with_options(path, &RunOptions::default())
}

fn load_dotenv_into_cmd(aq_path: &Path, cmd: &mut Command) {
    let cwd_env = PathBuf::from(".env");
    let env_path = if cwd_env.is_file() {
        Some(cwd_env)
    } else {
        aq_path
            .parent()
            .map(|p| p.join(".env"))
            .filter(|p| p.is_file())
    };
    let Some(env_path) = env_path else {
        return;
    };
    let Ok(content) = fs::read_to_string(&env_path) else {
        return;
    };
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((raw_k, raw_v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = raw_k.trim();
        if key.is_empty() || std::env::var_os(key).is_some() {
            continue;
        }
        let mut val = raw_v.trim();
        if val.len() >= 2
            && ((val.starts_with('"') && val.ends_with('"'))
                || (val.starts_with('\'') && val.ends_with('\'')))
        {
            val = &val[1..val.len() - 1];
        }
        cmd.env(key, val);
    }
}

pub fn run_file_with_options(path: &Path, opts: &RunOptions) -> Result<i32, String> {
    let source = load_source_with_imports(path)?;
    let checked = compile_source_to_checked(&path.display().to_string(), &source)?;
    let rs_code = RsCodegen::generate(&checked);
    let features = detect_rt_features(&checked, &rs_code);
    let bin = compile_rust_code(&rs_code, &features, &[], false)?;

    let mut cmd = Command::new(&bin);
    load_dotenv_into_cmd(path, &mut cmd);
    if opts.dry_run {
        cmd.env("AQO_DRY_RUN", "1");
    }
    if opts.headless {
        cmd.env("AQO_HEADLESS", "1");
    }
    if let Some(n) = opts.sample {
        cmd.env("AQO_SAMPLE", n.to_string());
    }
    if let Some(ref dlq) = opts.dlq_path {
        cmd.env("AQO_DLQ_PATH", dlq);
    }

    let start = std::time::Instant::now();
    let status = cmd
        .status()
        .map_err(|e| format!("failed to execute '{}': {}", bin.display(), e))?;
    let elapsed_ms = start.elapsed().as_millis();
    let exit_code = status.code().unwrap_or(1);

    if opts.json_report {
        let dlq_path = opts
            .dlq_path
            .clone()
            .unwrap_or_else(|| "rejected.ndjson".to_string());
        let dlq_count = fs::read_to_string(&dlq_path)
            .map(|c| c.lines().filter(|l| !l.trim().is_empty()).count())
            .unwrap_or(0);
        let sample_json = match opts.sample {
            Some(n) => n.to_string(),
            None => "null".to_string(),
        };
        println!(
            "{{\"file\":\"{}\",\"exit_code\":{},\"elapsed_ms\":{},\"dry_run\":{},\"headless\":{},\"sample\":{},\"dlq_path\":\"{}\",\"dlq_count\":{}}}",
            json_escape(&path.display().to_string()),
            exit_code,
            elapsed_ms,
            opts.dry_run,
            opts.headless,
            sample_json,
            json_escape(&dlq_path),
            dlq_count
        );
    }

    Ok(exit_code)
}

pub fn test_file(path: &Path) -> Result<i32, String> {
    let source = load_source_with_imports(path)?;
    let checked = compile_source_to_checked(&path.display().to_string(), &source)?;
    let rs_code = RsCodegen::generate_tests(&checked);
    let features = detect_rt_features(&checked, &rs_code);
    let bin = compile_rust_code(&rs_code, &features, &[], false)?;

    let run_status = Command::new(&bin)
        .status()
        .map_err(|e| format!("failed to execute test binary '{}': {}", bin.display(), e))?;
    Ok(run_status.code().unwrap_or(1))
}
