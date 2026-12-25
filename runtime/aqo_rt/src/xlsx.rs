use calamine::{Data, Reader, open_workbook_auto};
use serde_json::{Map, Number, Value};

fn cell_to_json(cell: &Data) -> Value {
    match cell {
        Data::Empty => Value::Null,
        Data::String(s) => Value::String(s.clone()),
        Data::Int(i) => Value::Number((*i).into()),
        Data::Float(f) => Number::from_f64(*f)
            .map(Value::Number)
            .unwrap_or(Value::Null),
        Data::Bool(b) => Value::Bool(*b),
        Data::DateTime(dt) => Value::String(dt.to_string()),
        Data::DateTimeIso(s) => Value::String(s.clone()),
        Data::DurationIso(s) => Value::String(s.clone()),
        Data::Error(e) => Value::String(e.to_string()),
    }
}

pub fn sheet_names(path: String) -> Result<Vec<String>, String> {
    let workbook = open_workbook_auto(&path).map_err(|e| e.to_string())?;
    Ok(workbook.sheet_names().to_vec())
}

pub fn read_sheet_json(path: String, sheet: String) -> Result<Vec<String>, String> {
    let mut workbook = open_workbook_auto(&path).map_err(|e| e.to_string())?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|e| e.to_string())?;

    let mut rows_iter = range.rows();
    let headers: Vec<String> = match rows_iter.next() {
        Some(header_row) => header_row.iter().map(|c| c.to_string()).collect(),
        None => return Ok(Vec::new()),
    };

    let mut out = Vec::new();
    for row in rows_iter {
        let mut obj = Map::new();
        for (idx, header) in headers.iter().enumerate() {
            let val = row.get(idx).map(cell_to_json).unwrap_or(Value::Null);
            obj.insert(header.clone(), val);
        }
        let json_str = serde_json::to_string(&Value::Object(obj)).map_err(|e| e.to_string())?;
        out.push(json_str);
    }
    Ok(out)
}
