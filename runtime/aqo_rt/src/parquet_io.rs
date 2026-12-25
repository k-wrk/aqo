use std::fs::File;

use parquet::file::reader::{FileReader, SerializedFileReader};

pub fn read_json(path: String) -> Result<Vec<String>, String> {
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let reader = SerializedFileReader::new(file).map_err(|e| e.to_string())?;
    let iter = reader.get_row_iter(None).map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for row_res in iter {
        let row = row_res.map_err(|e| e.to_string())?;
        out.push(row.to_json_value().to_string());
    }
    Ok(out)
}
