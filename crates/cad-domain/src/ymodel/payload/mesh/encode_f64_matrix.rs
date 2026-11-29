#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn encode_f64_matrix(rows: &[&[f64]]) -> Value {
    Value::Array(
        rows.iter()
            .map(|row| Value::Array(row.iter().map(|value| json::encode_f64(*value)).collect()))
            .collect(),
    )
}
pub(crate) fn decode_f64_matrix(
    value: &Value,
    rows: usize,
    columns: usize,
    field: &str,
) -> Result<Vec<Vec<f64>>, PayloadError> {
    let Value::Array(raw_rows) = value else {
        return Err(PayloadError::new(format!(
            "{field}: expected an array of rows"
        )));
    };
    if raw_rows.len() != rows {
        return Err(PayloadError::new(format!("{field}: expected {rows} rows")));
    }
    let mut out = Vec::with_capacity(rows);
    for raw_row in raw_rows {
        let Value::Array(raw_cells) = raw_row else {
            return Err(PayloadError::new(format!(
                "{field}: expected an array of rows"
            )));
        };
        if raw_cells.len() != columns {
            return Err(PayloadError::new(format!(
                "{field}: expected {columns} columns"
            )));
        }
        let mut cells = Vec::with_capacity(columns);
        for cell in raw_cells {
            cells.push(json::decode_f64(cell).map_err(PayloadError::from)?);
        }
        out.push(cells);
    }
    Ok(out)
}
