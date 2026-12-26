#[cfg(feature = "compress")]
pub mod compress;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "mongo")]
pub mod mongo;
#[cfg(feature = "mysql")]
#[path = "mysql_io.rs"]
pub mod mysql;
#[cfg(feature = "parquet")]
#[path = "parquet_io.rs"]
pub mod parquet;
#[cfg(feature = "pg")]
pub mod pg;
pub mod runner;
#[cfg(feature = "s3")]
pub mod s3;
#[cfg(feature = "sqlite")]
pub mod sqlite;
pub mod tui;
#[cfg(feature = "xlsx")]
pub mod xlsx;

pub use serde;

pub type AqoInt = i64;
pub type AqoFloat = f64;
pub type AqoBool = bool;
pub type AqoString = String;
pub type AqoSlice<T> = Vec<T>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AqoMap<V> {
    entries: Vec<(String, V)>,
}

impl<V: serde::Serialize> serde::Serialize for AqoMap<V> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.entries.len()))?;
        for (k, v) in &self.entries {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

impl<'de, V: serde::Deserialize<'de>> serde::Deserialize<'de> for AqoMap<V> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let map: std::collections::BTreeMap<String, V> = serde::Deserialize::deserialize(deserializer)?;
        Ok(Self {
            entries: map.into_iter().collect(),
        })
    }
}

impl<V> AqoMap<V> {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn len(&self) -> i64 {
        self.entries.len() as i64
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn has(&self, key: &str) -> bool {
        self.entries.iter().any(|(k, _)| k == key)
    }

    pub fn get(&self, key: &str) -> Option<V>
    where
        V: Clone,
    {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    pub fn set(mut self, key: String, val: V) -> Self {
        if let Some((_, existing)) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            *existing = val;
        } else {
            self.entries.push((key, val));
        }
        self
    }

    pub fn remove(mut self, key: &str) -> Self {
        self.entries.retain(|(k, _)| k != key);
        self
    }

    pub fn keys(&self) -> Vec<String> {
        self.entries.iter().map(|(k, _)| k.clone()).collect()
    }

    pub fn values(&self) -> Vec<V>
    where
        V: Clone,
    {
        self.entries.iter().map(|(_, v)| v.clone()).collect()
    }

    pub fn merge(mut self, other: Self) -> Self {
        for (k, v) in other.entries {
            self = self.set(k, v);
        }
        self
    }
}

pub mod prelude {
    pub fn println(s: String) {
        std::println!("{s}");
    }

    pub fn print(s: String) {
        std::print!("{s}");
    }

    pub fn eprintln(s: String) {
        std::eprintln!("{s}");
    }

    pub fn int_to_string(v: i64) -> String {
        v.to_string()
    }

    pub fn float_to_string(v: f64) -> String {
        v.to_string()
    }

    pub fn bool_to_string(v: bool) -> String {
        if v {
            "true".to_string()
        } else {
            "false".to_string()
        }
    }

    pub fn aqo_assert(cond: bool, msg: &str) {
        if !cond {
            std::eprintln!("assertion failed: {msg}");
            std::process::exit(1);
        }
    }
}

pub mod str {
    pub fn len(s: String) -> i64 {
        s.len() as i64
    }

    pub fn trim(s: String) -> String {
        s.trim().to_string()
    }

    pub fn split(s: String, sep: String) -> Vec<String> {
        if sep.is_empty() {
            return vec![s];
        }
        s.split(&sep).map(|part| part.to_string()).collect()
    }

    pub fn join(parts: Vec<String>, sep: String) -> String {
        parts.join(&sep)
    }

    pub fn contains(s: String, sub: String) -> bool {
        s.contains(&sub)
    }

    pub fn starts_with(s: String, prefix: String) -> bool {
        s.starts_with(&prefix)
    }

    pub fn ends_with(s: String, suffix: String) -> bool {
        s.ends_with(&suffix)
    }

    pub fn replace(s: String, from: String, to: String) -> String {
        if from.is_empty() {
            return s;
        }
        s.replace(&from, &to)
    }

    pub fn to_lower(s: String) -> String {
        s.to_ascii_lowercase()
    }

    pub fn to_upper(s: String) -> String {
        s.to_ascii_uppercase()
    }

    pub fn slice(s: String, start: i64, len: i64) -> String {
        let total = s.len() as i64;
        let start = start.max(0);
        if start >= total || len <= 0 {
            return String::new();
        }
        let avail = total - start;
        let take = len.min(avail) as usize;
        let start = start as usize;
        String::from_utf8_lossy(&s.as_bytes()[start..start + take]).into_owned()
    }

    pub fn pad_left(s: String, width: i64, ch: String) -> String {
        let len = s.len() as i64;
        if len >= width {
            return s;
        }
        let pad_ch = ch.chars().next().unwrap_or(' ');
        let diff = (width - len) as usize;
        let mut out = String::with_capacity(width as usize);
        for _ in 0..diff {
            out.push(pad_ch);
        }
        out.push_str(&s);
        out
    }

    pub fn pad_right(s: String, width: i64, ch: String) -> String {
        let len = s.len() as i64;
        if len >= width {
            return s;
        }
        let pad_ch = ch.chars().next().unwrap_or(' ');
        let diff = (width - len) as usize;
        let mut out = String::with_capacity(width as usize);
        out.push_str(&s);
        for _ in 0..diff {
            out.push(pad_ch);
        }
        out
    }

    pub fn parse_int(s: String) -> Result<i64, String> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("empty integer string".to_string());
        }
        trimmed
            .parse::<i64>()
            .map_err(|_| format!("invalid int: {trimmed}"))
    }

    pub fn parse_float(s: String) -> Result<f64, String> {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            return Err("empty float string".to_string());
        }
        trimmed
            .parse::<f64>()
            .map_err(|_| format!("invalid float: {trimmed}"))
    }
}

pub mod slice {
    pub fn len<T>(s: Vec<T>) -> i64 {
        s.len() as i64
    }

    pub fn is_empty<T>(s: Vec<T>) -> bool {
        s.is_empty()
    }

    pub fn push<T>(mut s: Vec<T>, elem: T) -> Vec<T> {
        s.push(elem);
        s
    }

    pub fn set<T>(mut s: Vec<T>, index: i64, elem: T) -> Vec<T> {
        if index < 0 || (index as usize) >= s.len() {
            panic!("aqo runtime panic: slice index out of bounds in set");
        }
        s[index as usize] = elem;
        s
    }

    pub fn get_unchecked<T: Clone>(s: &[T], index: i64) -> T {
        if index < 0 || (index as usize) >= s.len() {
            panic!("aqo runtime panic: slice index out of bounds in get");
        }
        s[index as usize].clone()
    }

    pub fn get<T: Clone>(s: Vec<T>, index: i64) -> Option<T> {
        if index < 0 {
            return None;
        }
        s.get(index as usize).cloned()
    }

    pub fn take<T>(s: Vec<T>, n: i64) -> Vec<T> {
        if n <= 0 {
            return Vec::new();
        }
        s.into_iter().take(n as usize).collect()
    }

    pub fn skip<T>(s: Vec<T>, n: i64) -> Vec<T> {
        let skip = if n <= 0 { 0 } else { n as usize };
        s.into_iter().skip(skip).collect()
    }

    pub fn reverse<T>(mut s: Vec<T>) -> Vec<T> {
        s.reverse();
        s
    }

    pub fn concat<T>(mut a: Vec<T>, b: Vec<T>) -> Vec<T> {
        a.extend(b);
        a
    }

    pub fn chunk<T: Clone>(s: Vec<T>, chunk_size: i64) -> Vec<Vec<T>> {
        if s.is_empty() || chunk_size <= 0 {
            return Vec::new();
        }
        s.chunks(chunk_size as usize).map(|c| c.to_vec()).collect()
    }
}

pub mod map {
    use crate::AqoMap;

    pub fn new<V>() -> AqoMap<V> {
        AqoMap::new()
    }

    pub fn len<V>(m: AqoMap<V>) -> i64 {
        m.len()
    }

    pub fn has<V>(m: AqoMap<V>, key: String) -> bool {
        m.has(&key)
    }

    pub fn get<V: Clone>(m: AqoMap<V>, key: String) -> Option<V> {
        m.get(&key)
    }

    pub fn set<V>(m: AqoMap<V>, key: String, val: V) -> AqoMap<V> {
        m.set(key, val)
    }

    pub fn remove<V>(m: AqoMap<V>, key: String) -> AqoMap<V> {
        m.remove(&key)
    }

    pub fn keys<V>(m: AqoMap<V>) -> Vec<String> {
        m.keys()
    }

    pub fn values<V: Clone>(m: AqoMap<V>) -> Vec<V> {
        m.values()
    }

    pub fn merge<V>(a: AqoMap<V>, b: AqoMap<V>) -> AqoMap<V> {
        a.merge(b)
    }
}

pub mod fs {
    use std::fs::{self, File, OpenOptions};
    use std::io::{BufRead, BufReader, Write};

    pub fn read_to_string(path: String) -> Result<String, String> {
        fs::read_to_string(path).map_err(|e| e.to_string())
    }

    pub fn write_string(path: String, content: String) -> Result<(), String> {
        fs::write(path, content).map_err(|e| e.to_string())
    }

    pub fn append_string(path: String, content: String) -> Result<(), String> {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        f.write_all(content.as_bytes()).map_err(|e| e.to_string())
    }

    pub fn exists(path: String) -> bool {
        std::path::Path::new(&path).exists()
    }

    pub fn remove(path: String) -> Result<(), String> {
        fs::remove_file(path).map_err(|e| e.to_string())
    }

    pub fn read_lines(path: String) -> Result<Vec<String>, String> {
        let f = File::open(path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(f);
        let mut lines = Vec::new();
        for line in reader.lines() {
            lines.push(line.map_err(|e| e.to_string())?);
        }
        Ok(lines)
    }

    pub fn write_lines(path: String, lines: Vec<String>) -> Result<(), String> {
        let mut f = File::create(path).map_err(|e| e.to_string())?;
        for line in lines {
            f.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
            f.write_all(b"\n").map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn each_line<F: FnMut(String)>(path: String, mut f: F) -> Result<(), String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);
        for line in reader.lines() {
            let line = line.map_err(|e| e.to_string())?;
            f(line);
        }
        Ok(())
    }

    pub fn glob(pattern: String) -> Result<Vec<String>, String> {
        let entries = ::glob::glob(&pattern).map_err(|e| e.to_string())?;
        let mut paths = Vec::new();
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?;
            paths.push(path.to_string_lossy().into_owned());
        }
        paths.sort();
        Ok(paths)
    }

    pub fn list_dir(dir: String) -> Result<Vec<String>, String> {
        let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
        let mut paths = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            paths.push(entry.path().to_string_lossy().into_owned());
        }
        paths.sort();
        Ok(paths)
    }
}

pub mod io {
    use std::io::{self, BufRead, Read};

    pub fn read_line() -> Option<String> {
        let mut buf = String::new();
        let stdin = io::stdin();
        let n = stdin.lock().read_line(&mut buf).ok()?;
        if n == 0 {
            return None;
        }
        while buf.ends_with('\n') || buf.ends_with('\r') {
            buf.pop();
        }
        Some(buf)
    }

    pub fn read_stdin() -> Result<String, String> {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| e.to_string())?;
        Ok(buf)
    }
}

pub mod env {
    pub fn args() -> Vec<String> {
        std::env::args().collect()
    }

    pub fn var(name: String) -> Option<String> {
        std::env::var(name).ok()
    }

    pub fn cwd() -> Result<String, String> {
        std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .map_err(|e| e.to_string())
    }

    pub fn exit(code: i64) -> ! {
        std::process::exit(code as i32)
    }
}

pub mod path {
    pub fn join(a: String, b: String) -> String {
        if a.is_empty() {
            return b;
        }
        if b.is_empty() {
            return a;
        }
        if a.ends_with('/') {
            format!("{a}{b}")
        } else {
            format!("{a}/{b}")
        }
    }

    pub fn basename(p: String) -> String {
        match p.rfind('/') {
            Some(idx) => p[idx + 1..].to_string(),
            None => p,
        }
    }

    pub fn dirname(p: String) -> String {
        match p.rfind('/') {
            None => ".".to_string(),
            Some(0) => "/".to_string(),
            Some(idx) => p[..idx].to_string(),
        }
    }

    pub fn extension(p: String) -> String {
        let base = basename(p);
        match base.rfind('.') {
            Some(idx) if idx > 0 => base[idx + 1..].to_string(),
            _ => String::new(),
        }
    }
}

pub mod csv {
    pub fn parse_line(line: String, sep: String) -> Vec<String> {
        if line.is_empty() {
            return vec![String::new()];
        }
        let delim = sep.as_bytes().first().copied().unwrap_or(b',');
        let mut rdr = ::csv::ReaderBuilder::new()
            .has_headers(false)
            .delimiter(delim)
            .flexible(true)
            .from_reader(line.as_bytes());
        if let Some(Ok(record)) = rdr.records().next() {
            record.iter().map(|s| s.to_string()).collect()
        } else {
            vec![String::new()]
        }
    }

    pub fn format_row(cols: Vec<String>, sep: String) -> String {
        if cols.is_empty() {
            return String::new();
        }
        let delim = sep.as_bytes().first().copied().unwrap_or(b',');
        let mut wtr = ::csv::WriterBuilder::new()
            .delimiter(delim)
            .from_writer(Vec::new());
        let _ = wtr.write_record(&cols);
        let bytes = wtr.into_inner().unwrap_or_default();
        let mut s = String::from_utf8_lossy(&bytes).into_owned();
        while s.ends_with('\n') || s.ends_with('\r') {
            s.pop();
        }
        s
    }

    pub fn parse_with_headers(content: String, sep: String) -> Vec<crate::AqoMap<String>> {
        if content.trim().is_empty() {
            return Vec::new();
        }
        let delim = sep.as_bytes().first().copied().unwrap_or(b',');
        let mut rdr = ::csv::ReaderBuilder::new()
            .has_headers(true)
            .delimiter(delim)
            .flexible(true)
            .from_reader(content.as_bytes());
        let headers: Vec<String> = match rdr.headers() {
            Ok(h) => h.iter().map(|s| s.to_string()).collect(),
            Err(_) => return Vec::new(),
        };
        let mut rows = Vec::new();
        for record in rdr.records().flatten() {
            let mut row = crate::AqoMap::new();
            for (idx, header) in headers.iter().enumerate() {
                let val = record.get(idx).unwrap_or("").to_string();
                row = row.set(header.clone(), val);
            }
            rows.push(row);
        }
        rows
    }
}

pub mod json {
    use serde_json::Value;

    pub fn is_valid(s: String) -> bool {
        serde_json::from_str::<Value>(&s).is_ok()
    }

    pub fn get_string(json: String, key: String) -> Option<String> {
        let val: Value = serde_json::from_str(&json).ok()?;
        val.get(&key)?.as_str().map(|s| s.to_string())
    }

    pub fn get_int(json: String, key: String) -> Option<i64> {
        let val: Value = serde_json::from_str(&json).ok()?;
        val.get(&key)?.as_i64()
    }

    pub fn get_float(json: String, key: String) -> Option<f64> {
        let val: Value = serde_json::from_str(&json).ok()?;
        val.get(&key)?.as_f64()
    }

    pub fn get_bool(json: String, key: String) -> Option<bool> {
        let val: Value = serde_json::from_str(&json).ok()?;
        val.get(&key)?.as_bool()
    }

    pub fn get_path(json: String, path: String) -> Option<String> {
        let mut current: &Value = &serde_json::from_str::<Value>(&json).ok()?;
        for seg in path.split('.') {
            if seg.is_empty() {
                return None;
            }
            current = match current {
                Value::Object(map) => map.get(seg)?,
                Value::Array(arr) => {
                    let idx: usize = seg.parse().ok()?;
                    arr.get(idx)?
                }
                _ => return None,
            };
        }
        match current {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            other => Some(other.to_string()),
        }
    }

    pub fn parse_array(json: String) -> Result<Vec<String>, String> {
        let val: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let arr = val
            .as_array()
            .ok_or_else(|| "expected a JSON array".to_string())?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let s = serde_json::to_string(item).map_err(|e| e.to_string())?;
            out.push(s);
        }
        Ok(out)
    }

    pub fn stringify_string(s: String) -> String {
        serde_json::to_string(&s).unwrap_or_else(|_| "\"\"".to_string())
    }

    pub fn stringify_map(m: crate::AqoMap<String>) -> String {
        let mut obj = serde_json::Map::new();
        for (k, v) in m.entries {
            obj.insert(k, Value::String(v));
        }
        serde_json::to_string(&Value::Object(obj)).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn stringify_slice(xs: Vec<String>) -> String {
        serde_json::to_string(&xs).unwrap_or_else(|_| "[]".to_string())
    }

    pub fn encode<T: serde::Serialize>(val: &T) -> String {
        serde_json::to_string(val).unwrap_or_else(|_| "null".to_string())
    }

    pub fn encode_pretty<T: serde::Serialize>(val: &T) -> String {
        serde_json::to_string_pretty(val).unwrap_or_else(|_| "null".to_string())
    }

    pub fn decode<T: serde::de::DeserializeOwned>(json: String) -> Result<T, String> {
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn keys(json: String) -> Result<Vec<String>, String> {
        let val: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        let obj = val
            .as_object()
            .ok_or_else(|| "expected a JSON object".to_string())?;
        Ok(obj.keys().cloned().collect())
    }

    pub fn get_array(json: String, key: String) -> Option<Vec<String>> {
        let val: Value = serde_json::from_str(&json).ok()?;
        let arr = val.get(&key)?.as_array()?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            out.push(serde_json::to_string(item).ok()?);
        }
        Some(out)
    }

    pub fn merge(a: String, b: String) -> Result<String, String> {
        let mut va: Value = serde_json::from_str(&a).map_err(|e| e.to_string())?;
        let vb: Value = serde_json::from_str(&b).map_err(|e| e.to_string())?;
        let obj_a = va
            .as_object_mut()
            .ok_or_else(|| "first argument to json::merge must be a JSON object".to_string())?;
        let obj_b = vb
            .as_object()
            .ok_or_else(|| "second argument to json::merge must be a JSON object".to_string())?;
        for (k, v) in obj_b {
            obj_a.insert(k.clone(), v.clone());
        }
        serde_json::to_string(&va).map_err(|e| e.to_string())
    }
}

pub mod time {
    use std::time::{SystemTime, UNIX_EPOCH};

    pub fn now_unix_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }

    pub fn elapsed_ms(start_ms: i64) -> i64 {
        now_unix_ms() - start_ms
    }
}

pub mod math {
    pub fn abs(x: i64) -> i64 {
        x.abs()
    }

    pub fn abs_f(x: f64) -> f64 {
        x.abs()
    }

    pub fn min(a: i64, b: i64) -> i64 {
        a.min(b)
    }

    pub fn max(a: i64, b: i64) -> i64 {
        a.max(b)
    }

    pub fn clamp(x: i64, lo: i64, hi: i64) -> i64 {
        x.clamp(lo, hi)
    }

    pub fn floor(x: f64) -> f64 {
        x.floor()
    }

    pub fn ceil(x: f64) -> f64 {
        x.ceil()
    }

    pub fn round(x: f64) -> f64 {
        x.round()
    }
}

pub mod process {
    use std::process::Command;

    pub fn run(cmd: String) -> Result<String, String> {
        let output = Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("command exited with non-zero status".to_string());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_str_ops() {
        assert_eq!(str::len("hello".into()), 5);
        assert_eq!(str::trim("  hi \n".into()), "hi");
        assert_eq!(str::split("a,b,c".into(), ",".into()), vec!["a", "b", "c"]);
        assert_eq!(str::split("abc".into(), "".into()), vec!["abc"]);
        assert_eq!(str::join(vec!["a".into(), "b".into()], "-".into()), "a-b");
        assert!(str::contains("hello world".into(), "world".into()));
        assert!(str::starts_with("hello".into(), "he".into()));
        assert!(str::ends_with("hello".into(), "lo".into()));
        assert_eq!(
            str::replace("foo bar foo".into(), "foo".into(), "baz".into()),
            "baz bar baz"
        );
        assert_eq!(str::to_lower("AbC".into()), "abc");
        assert_eq!(str::to_upper("AbC".into()), "ABC");
        assert_eq!(str::slice("abcdef".into(), 1, 3), "bcd");
        assert_eq!(str::pad_left("42".into(), 5, "0".into()), "00042");
        assert_eq!(str::pad_right("hi".into(), 5, ".".into()), "hi...");
        assert_eq!(str::parse_int("  -42 ".into()), Ok(-42));
        assert!(str::parse_int("abc".into()).is_err());
        assert_eq!(str::parse_float("3.14".into()), Ok(3.14));
        assert!(str::parse_float("".into()).is_err());
    }

    #[test]
    fn test_slice_ops() {
        let s = slice::push(vec![1, 2], 3);
        assert_eq!(slice::len(s.clone()), 3);
        assert!(!slice::is_empty(s.clone()));
        assert_eq!(slice::get(s.clone(), 1), Some(2));
        assert_eq!(slice::get(s.clone(), 9), None);
        assert_eq!(slice::get_unchecked(&s, 2), 3);
        let s = slice::set(s, 1, 20);
        assert_eq!(s, vec![1, 20, 3]);
        assert_eq!(slice::take(s.clone(), 2), vec![1, 20]);
        assert_eq!(slice::skip(s.clone(), 1), vec![20, 3]);
        assert_eq!(slice::reverse(s.clone()), vec![3, 20, 1]);
        assert_eq!(slice::concat(vec![1, 2], vec![3, 4]), vec![1, 2, 3, 4]);
        assert_eq!(
            slice::chunk(vec![1, 2, 3, 4, 5], 2),
            vec![vec![1, 2], vec![3, 4], vec![5]]
        );
    }

    #[test]
    fn test_map_ops() {
        let m = map::new::<i64>();
        let m = map::set(m, "a".into(), 1);
        let m = map::set(m, "b".into(), 2);
        let m = map::set(m, "a".into(), 10);
        assert_eq!(map::len(m.clone()), 2);
        assert!(map::has(m.clone(), "a".into()));
        assert_eq!(map::get(m.clone(), "a".into()), Some(10));
        assert_eq!(map::keys(m.clone()), vec!["a", "b"]);
        assert_eq!(map::values(m.clone()), vec![10, 2]);
        let m2 = map::set(map::new(), "b".into(), 20);
        let m2 = map::set(m2, "c".into(), 30);
        let merged = map::merge(m, m2);
        assert_eq!(map::keys(merged.clone()), vec!["a", "b", "c"]);
        assert_eq!(map::get(merged.clone(), "b".into()), Some(20));
        let removed = map::remove(merged, "b".into());
        assert!(!map::has(removed.clone(), "b".into()));
        assert_eq!(map::keys(removed), vec!["a", "c"]);
    }

    #[test]
    fn test_csv_ops() {
        let parsed = csv::parse_line(r#"alice,"hello, world",42"#.into(), ",".into());
        assert_eq!(parsed, vec!["alice", "hello, world", "42"]);
        let formatted = csv::format_row(parsed, ",".into());
        assert_eq!(formatted, r#"alice,"hello, world",42"#);

        let csv_doc = "name,city,age\nalice,\"Sao Paulo\",30\nbob,Curitiba,25\n".to_string();
        let rows = csv::parse_with_headers(csv_doc, ",".into());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].get("name"), Some("alice".into()));
        assert_eq!(rows[0].get("city"), Some("Sao Paulo".into()));
        assert_eq!(rows[0].get("age"), Some("30".into()));
        assert_eq!(rows[1].get("name"), Some("bob".into()));
    }

    #[test]
    fn test_json_ops() {
        let doc = r#"{"name":"aqo","ver":1,"pi":3.14,"ok":true}"#.to_string();
        assert!(json::is_valid(doc.clone()));
        assert!(!json::is_valid("{bad".into()));
        assert_eq!(json::get_string(doc.clone(), "name".into()), Some("aqo".into()));
        assert_eq!(json::get_int(doc.clone(), "ver".into()), Some(1));
        assert_eq!(json::get_float(doc.clone(), "pi".into()), Some(3.14));
        assert_eq!(json::get_bool(doc, "ok".into()), Some(true));
        assert_eq!(json::stringify_string("a\"b\nc".into()), r#""a\"b\nc""#);

        let mut m = AqoMap::new();
        m = m.set("a".into(), "1".into());
        m = m.set("b".into(), "two".into());
        let obj = json::stringify_map(m);
        assert!(json::is_valid(obj.clone()));
        assert_eq!(json::get_string(obj.clone(), "a".into()), Some("1".into()));
        assert_eq!(json::get_string(obj, "b".into()), Some("two".into()));

        let arr = json::stringify_slice(vec!["x".into(), "y\"z".into()]);
        assert_eq!(arr, r#"["x","y\"z"]"#);

        let nested = r#"{"data":{"items":[{"name":"alpha","count":3,"ok":true,"nil":null}]}}"#.to_string();
        assert_eq!(
            json::get_path(nested.clone(), "data.items.0.name".into()),
            Some("alpha".into())
        );
        assert_eq!(
            json::get_path(nested.clone(), "data.items.0.count".into()),
            Some("3".into())
        );
        assert_eq!(
            json::get_path(nested.clone(), "data.items.0.ok".into()),
            Some("true".into())
        );
        assert_eq!(json::get_path(nested.clone(), "data.items.0.nil".into()), None);
        assert_eq!(json::get_path(nested.clone(), "data.items.5.name".into()), None);
        assert_eq!(json::get_path("{bad".into(), "a".into()), None);

        let parsed_arr = json::parse_array(r#"[{"id":1},"two",3]"#.into()).unwrap();
        assert_eq!(parsed_arr, vec![r#"{"id":1}"#, r#""two""#, "3"]);
        assert!(json::parse_array(r#"{"not":"array"}"#.into()).is_err());
    }

    #[test]
    fn test_fs_ops() {
        let dir = std::env::temp_dir().join(format!("aqo_rt_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("sample.txt").to_string_lossy().into_owned();

        assert!(fs::write_string(file.clone(), "line1\n".into()).is_ok());
        assert!(fs::append_string(file.clone(), "line2\n".into()).is_ok());
        assert!(fs::exists(file.clone()));
        assert_eq!(fs::read_to_string(file.clone()), Ok("line1\nline2\n".into()));
        assert_eq!(
            fs::read_lines(file.clone()),
            Ok(vec!["line1".into(), "line2".into()])
        );

        let mut seen = Vec::new();
        assert!(fs::each_line(file.clone(), |l| seen.push(l)).is_ok());
        assert_eq!(seen, vec!["line1", "line2"]);

        assert!(fs::write_lines(file.clone(), vec!["x".into(), "y".into()]).is_ok());
        assert_eq!(fs::read_lines(file.clone()), Ok(vec!["x".into(), "y".into()]));

        let file2 = dir.join("other.log").to_string_lossy().into_owned();
        assert!(fs::write_string(file2.clone(), "ok".into()).is_ok());

        let pattern = dir.join("*.txt").to_string_lossy().into_owned();
        let matched = fs::glob(pattern).unwrap();
        assert_eq!(matched, vec![file.clone()]);

        let entries = fs::list_dir(dir.to_string_lossy().into_owned()).unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries.contains(&file));
        assert!(entries.contains(&file2));

        assert!(fs::remove(file.clone()).is_ok());
        assert!(!fs::exists(file));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "sqlite")]
    #[test]
    fn test_sqlite_ops() {
        let dir = std::env::temp_dir().join(format!("aqo_rt_sql_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let db = dir.join("test.db").to_string_lossy().into_owned();

        assert!(sqlite::exec(
            db.clone(),
            "CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT, score REAL)".into()
        )
        .is_ok());

        let affected = sqlite::exec_params(
            db.clone(),
            "INSERT INTO users (name, score) VALUES (?1, ?2)".into(),
            vec!["Alice".into(), "9.5".into()],
        )
        .unwrap();
        assert_eq!(affected, 1);

        let scalar = sqlite::query_scalar(
            db.clone(),
            "SELECT name FROM users WHERE id = ?1".into(),
            vec!["1".into()],
        )
        .unwrap();
        assert_eq!(scalar, Some("Alice".into()));

        let rows = sqlite::query_json(
            db.clone(),
            "SELECT id, name, score FROM users".into(),
            vec![],
        )
        .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(json::get_string(rows[0].clone(), "name".into()), Some("Alice".into()));
        assert_eq!(json::get_int(rows[0].clone(), "id".into()), Some(1));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(feature = "http")]
    #[test]
    fn test_http_ops() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::thread;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind local listener");
        let addr = listener.local_addr().unwrap();

        let handle = thread::spawn(move || {
            for _ in 0..2 {
                if let Ok((mut stream, _)) = listener.accept() {
                    let mut buf = [0u8; 2048];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let resp_body = if req.starts_with("GET /hello") {
                        "hello from mock"
                    } else if req.starts_with("POST /api")
                        && req.contains("Authorization: Bearer secret-token")
                    {
                        r#"{"ok":true}"#
                    } else {
                        "unexpected"
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        resp_body.len(),
                        resp_body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                }
            }
        });

        let get_url = format!("http://{}/hello", addr);
        let body = http::get(get_url).expect("http::get should succeed");
        assert_eq!(body, "hello from mock");

        let post_url = format!("http://{}/api", addr);
        let post_body = http::post_json_auth(
            post_url,
            r#"{"msg":"hi"}"#.to_string(),
            "secret-token".to_string(),
        )
        .expect("http::post_json_auth should succeed");
        assert_eq!(post_body, r#"{"ok":true}"#);

        handle.join().unwrap();
    }
}
