use rusqlite::types::ValueRef;
use rusqlite::{Connection, params_from_iter};
use serde_json::{Map, Value};

fn open_db(db_path: &str) -> Result<Connection, String> {
    if db_path == ":memory:" {
        Connection::open_in_memory().map_err(|e| e.to_string())
    } else {
        Connection::open(db_path).map_err(|e| e.to_string())
    }
}

pub fn exec(db_path: String, sql: String) -> Result<i64, String> {
    let conn = open_db(&db_path)?;
    let affected = conn.execute(&sql, []).map_err(|e| e.to_string())?;
    Ok(affected as i64)
}

pub fn exec_params(db_path: String, sql: String, params: Vec<String>) -> Result<i64, String> {
    let conn = open_db(&db_path)?;
    let affected = conn
        .execute(&sql, params_from_iter(params.iter()))
        .map_err(|e| e.to_string())?;
    Ok(affected as i64)
}

pub fn query_json(
    db_path: String,
    sql: String,
    params: Vec<String>,
) -> Result<Vec<String>, String> {
    let conn = open_db(&db_path)?;
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let col_names: Vec<String> = stmt
        .column_names()
        .into_iter()
        .map(|s| s.to_string())
        .collect();

    let rows = stmt
        .query_map(params_from_iter(params.iter()), |row| {
            let mut obj = Map::with_capacity(col_names.len());
            for (i, name) in col_names.iter().enumerate() {
                let val = match row.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(n) => Value::from(n),
                    ValueRef::Real(f) => Value::from(f),
                    ValueRef::Text(bytes) => {
                        Value::String(String::from_utf8_lossy(bytes).into_owned())
                    }
                    ValueRef::Blob(bytes) => Value::Array(
                        bytes.iter().map(|b| Value::from(*b)).collect(),
                    ),
                };
                obj.insert(name.clone(), val);
            }
            Ok(Value::Object(obj).to_string())
        })
        .map_err(|e| e.to_string())?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

pub fn query_scalar(
    db_path: String,
    sql: String,
    params: Vec<String>,
) -> Result<Option<String>, String> {
    let conn = open_db(&db_path)?;
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let mut rows = stmt
        .query(params_from_iter(params.iter()))
        .map_err(|e| e.to_string())?;
    if let Some(row) = rows.next().map_err(|e| e.to_string())? {
        let val = match row.get_ref(0).map_err(|e| e.to_string())? {
            ValueRef::Null => None,
            ValueRef::Integer(n) => Some(n.to_string()),
            ValueRef::Real(f) => Some(f.to_string()),
            ValueRef::Text(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
            ValueRef::Blob(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        };
        Ok(val)
    } else {
        Ok(None)
    }
}
