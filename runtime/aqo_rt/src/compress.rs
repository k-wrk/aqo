use std::fs::File;
use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

pub fn gzip_read(path: String) -> Result<String, String> {
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let mut decoder = GzDecoder::new(file);
    let mut out = String::new();
    decoder.read_to_string(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn gzip_write(path: String, content: String) -> Result<(), String> {
    let file = File::create(&path).map_err(|e| e.to_string())?;
    let mut encoder = GzEncoder::new(file, Compression::default());
    encoder
        .write_all(content.as_bytes())
        .map_err(|e| e.to_string())?;
    encoder.finish().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn zstd_read(path: String) -> Result<String, String> {
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let mut decoder = zstd::stream::read::Decoder::new(file).map_err(|e| e.to_string())?;
    let mut out = String::new();
    decoder.read_to_string(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

pub fn zstd_write(path: String, content: String) -> Result<(), String> {
    let file = File::create(&path).map_err(|e| e.to_string())?;
    let mut encoder = zstd::stream::write::Encoder::new(file, 3).map_err(|e| e.to_string())?;
    encoder
        .write_all(content.as_bytes())
        .map_err(|e| e.to_string())?;
    encoder.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gzip_roundtrip() {
        let path = std::env::temp_dir()
            .join(format!("aqo_test_gzip_{}.gz", std::process::id()))
            .to_string_lossy()
            .into_owned();
        let payload = "hello gzip world\nline 2\n".to_string();
        gzip_write(path.clone(), payload.clone()).expect("gzip_write failed");
        let read_back = gzip_read(path.clone()).expect("gzip_read failed");
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_back, payload);
    }

    #[test]
    fn test_zstd_roundtrip() {
        let path = std::env::temp_dir()
            .join(format!("aqo_test_zstd_{}.zst", std::process::id()))
            .to_string_lossy()
            .into_owned();
        let payload = "hello zstd world\nline 2\n".to_string();
        zstd_write(path.clone(), payload.clone()).expect("zstd_write failed");
        let read_back = zstd_read(path.clone()).expect("zstd_read failed");
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_back, payload);
    }
}
