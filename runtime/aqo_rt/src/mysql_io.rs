use ::mysql::prelude::*;
use ::mysql::{Conn, Opts, Row, Value as MysqlValue};
use serde_json::{Map, Value};

fn mysql_val_to_json(v: &MysqlValue) -> Value {
    match v {
        MysqlValue::NULL => Value::Null,
        MysqlValue::Bytes(b) => Value::String(String::from_utf8_lossy(b).into_owned()),
        MysqlValue::Int(n) => Value::from(*n),
        MysqlValue::UInt(n) => Value::from(*n),
        MysqlValue::Float(f) => Value::from(*f),
        MysqlValue::Double(f) => Value::from(*f),
        MysqlValue::Date(y, m, d, h, min, s, us) => {
            if *h == 0 && *min == 0 && *s == 0 && *us == 0 {
                Value::String(format!("{y:04}-{m:02}-{d:02}"))
            } else if *us == 0 {
                Value::String(format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}"))
            } else {
                Value::String(format!(
                    "{y:04}-{m:02}-{d:02} {h:02}:{min:02}:{s:02}.{us:06}"
                ))
            }
        }
        MysqlValue::Time(neg, d, h, m, s, us) => {
            let sign = if *neg { "-" } else { "" };
            let total_hours = (*d as u64) * 24 + (*h as u64);
            if *us == 0 {
                Value::String(format!("{sign}{total_hours:02}:{m:02}:{s:02}"))
            } else {
                Value::String(format!("{sign}{total_hours:02}:{m:02}:{s:02}.{us:06}"))
            }
        }
    }
}

fn open_conn(conn_str: &str) -> Result<Conn, String> {
    let opts = Opts::from_url(conn_str).map_err(|e| e.to_string())?;
    Conn::new(opts).map_err(|e| e.to_string())
}

pub fn exec(conn_str: String, sql: String) -> Result<i64, String> {
    let mut conn = open_conn(&conn_str)?;
    conn.query_drop(&sql).map_err(|e| e.to_string())?;
    Ok(conn.affected_rows() as i64)
}

pub fn query_json(conn_str: String, sql: String) -> Result<Vec<String>, String> {
    let mut conn = open_conn(&conn_str)?;
    let rows: Vec<Row> = conn.query(&sql).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let cols = row.columns_ref();
        let mut obj = Map::with_capacity(cols.len());
        for (i, col) in cols.iter().enumerate() {
            let val = match row.as_ref(i) {
                Some(v) => mysql_val_to_json(v),
                None => Value::Null,
            };
            obj.insert(col.name_str().into_owned(), val);
        }
        out.push(Value::Object(obj).to_string());
    }
    Ok(out)
}

pub fn query_scalar(conn_str: String, sql: String) -> Result<Option<String>, String> {
    let mut conn = open_conn(&conn_str)?;
    let row: Option<Row> = conn.query_first(&sql).map_err(|e| e.to_string())?;
    let Some(row) = row else {
        return Ok(None);
    };
    let Some(v) = row.as_ref(0) else {
        return Ok(None);
    };
    match mysql_val_to_json(v) {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        other => Ok(Some(other.to_string())),
    }
}
