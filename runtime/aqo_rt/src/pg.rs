use postgres::types::Type;
use postgres::{Client, NoTls, Row};
use serde_json::{Map, Value};

fn pg_cell_to_json(row: &Row, idx: usize, ty: &Type) -> Value {
    match *ty {
        Type::BOOL => match row.try_get::<_, Option<bool>>(idx) {
            Ok(Some(v)) => Value::Bool(v),
            _ => Value::Null,
        },
        Type::INT2 => match row.try_get::<_, Option<i16>>(idx) {
            Ok(Some(v)) => Value::from(v),
            _ => Value::Null,
        },
        Type::INT4 => match row.try_get::<_, Option<i32>>(idx) {
            Ok(Some(v)) => Value::from(v),
            _ => Value::Null,
        },
        Type::INT8 => match row.try_get::<_, Option<i64>>(idx) {
            Ok(Some(v)) => Value::from(v),
            _ => Value::Null,
        },
        Type::FLOAT4 => match row.try_get::<_, Option<f32>>(idx) {
            Ok(Some(v)) => Value::from(v),
            _ => Value::Null,
        },
        Type::FLOAT8 => match row.try_get::<_, Option<f64>>(idx) {
            Ok(Some(v)) => Value::from(v),
            _ => Value::Null,
        },
        Type::BYTEA => match row.try_get::<_, Option<Vec<u8>>>(idx) {
            Ok(Some(bytes)) => Value::Array(bytes.into_iter().map(Value::from).collect()),
            _ => Value::Null,
        },
        _ => match row.try_get::<_, Option<String>>(idx) {
            Ok(Some(s)) => Value::String(s),
            _ => Value::Null,
        },
    }
}

pub fn exec(conn_str: String, sql: String) -> Result<i64, String> {
    let mut client = Client::connect(&conn_str, NoTls).map_err(|e| e.to_string())?;
    let affected = client.execute(&sql, &[]).map_err(|e| e.to_string())?;
    Ok(affected as i64)
}

pub fn query_json(conn_str: String, sql: String) -> Result<Vec<String>, String> {
    let mut client = Client::connect(&conn_str, NoTls).map_err(|e| e.to_string())?;
    let rows = client.query(&sql, &[]).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let cols = row.columns();
        let mut obj = Map::with_capacity(cols.len());
        for (i, col) in cols.iter().enumerate() {
            let val = pg_cell_to_json(&row, i, col.type_());
            obj.insert(col.name().to_string(), val);
        }
        out.push(Value::Object(obj).to_string());
    }
    Ok(out)
}

pub fn query_scalar(conn_str: String, sql: String) -> Result<Option<String>, String> {
    let mut client = Client::connect(&conn_str, NoTls).map_err(|e| e.to_string())?;
    let row = client.query_opt(&sql, &[]).map_err(|e| e.to_string())?;
    let Some(row) = row else {
        return Ok(None);
    };
    let Some(col) = row.columns().first() else {
        return Ok(None);
    };
    let val = pg_cell_to_json(&row, 0, col.type_());
    match val {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        other => Ok(Some(other.to_string())),
    }
}
