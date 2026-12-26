//! RFC 4180 CSV parsing for `DESIGNTABLEIMPORT <path.csv>`.
//!
//! The parser is deliberately syntax-only: it enforces the design-table shape
//! (`PARAMETER,<config>...,BASE` header, one value cell per configuration column
//! plus the base column, finite decimal numbers) and returns the parsed rows.
//! Document semantics (parameter names exist, base values match, configuration
//! names/cap, override application) live in `cad-app` (`app_design_table_import`).
//!
//! Syntax rules:
//!
//! * a leading UTF-8 BOM is ignored;
//! * records end with CRLF, LF or CR; the final record may omit the terminator;
//! * quoted fields may contain commas, CR/LF and doubled quotes (`""`); an
//!   unquoted field may not contain a quote;
//! * every record must have exactly as many fields as the header;
//! * trailing blank records are ignored, while an empty file or a header without
//!   data rows is refused (`design-table-import.csv`);
//! * every value/base cell is parsed by `str::parse::<f64>` after trimming and
//!   must be finite — expressions, embedded whitespace, `NaN` and infinities are
//!   refused with `design-table-import.csv`.

use std::collections::BTreeSet;

use cad_app::{DesignTableImportCommand, DesignTableImportRow};

/// Parse one design-table CSV file into its header configurations and rows.
pub fn parse_design_table_csv(bytes: &[u8]) -> Result<DesignTableImportCommand, String> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("design-table-import.csv: the file is not UTF-8: {error}"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut records = parse_records(text)?;
    while records
        .last()
        .is_some_and(|(_, fields)| fields.len() == 1 && fields[0].is_empty())
    {
        records.pop();
    }
    if records.is_empty() {
        return Err("design-table-import.csv: the file is empty or has no records".to_string());
    }

    let (header_line, header) = &records[0];
    if header.len() < 2 {
        return Err(format!(
            "design-table-import.header: line {header_line}: the header needs a PARAMETER field \
             and a BASE field, found {} field(s)",
            header.len()
        ));
    }
    if header[0].trim() != "PARAMETER" {
        return Err(format!(
            "design-table-import.header: line {header_line}: the first field must be PARAMETER, \
             found `{}`",
            header[0].trim()
        ));
    }
    let last = header.len();
    if header[last - 1].trim() != "BASE" {
        return Err(format!(
            "design-table-import.header: line {header_line}: the last field must be BASE, found \
             `{}`",
            header[last - 1].trim()
        ));
    }

    let mut configs = Vec::with_capacity(last.saturating_sub(2));
    let mut seen = BTreeSet::new();
    for (index, raw) in header[1..last - 1].iter().enumerate() {
        let name = raw.trim();
        if name.is_empty() {
            return Err(format!(
                "design-table-import.header: line {header_line} column {}: the configuration name \
                 is empty",
                index + 2
            ));
        }
        if !seen.insert(name.to_string()) {
            return Err(format!(
                "design-table-import.header: line {header_line}: configuration {name:?} appears \
                 more than once"
            ));
        }
        configs.push(name.to_string());
    }

    if records.len() < 2 {
        return Err(
            "design-table-import.csv: the file has a header but no parameter rows".to_string(),
        );
    }

    let mut rows = Vec::with_capacity(records.len() - 1);
    for (line, fields) in &records[1..] {
        if fields.len() != header.len() {
            return Err(format!(
                "design-table-import.csv: line {line}: expected {} fields, found {}",
                header.len(),
                fields.len()
            ));
        }
        let parameter = fields[0].trim();
        if parameter.is_empty() {
            return Err(format!(
                "design-table-import.csv: line {line}: the parameter name is empty"
            ));
        }
        let mut cells = Vec::with_capacity(configs.len());
        for (index, raw) in fields[1..fields.len() - 1].iter().enumerate() {
            cells.push(parse_value(raw, *line, index + 2)?);
        }
        let base = parse_value(&fields[fields.len() - 1], *line, fields.len())?;
        rows.push(DesignTableImportRow {
            parameter: parameter.to_string(),
            base,
            cells,
        });
    }

    Ok(DesignTableImportCommand { configs, rows })
}

fn parse_value(raw: &str, line: usize, column: usize) -> Result<f64, String> {
    let trimmed = raw.trim();
    let value: f64 = trimmed.parse().map_err(|_| {
        format!(
            "design-table-import.csv: line {line} column {column}: `{trimmed}` is not a finite \
             decimal number"
        )
    })?;
    if !value.is_finite() {
        return Err(format!(
            "design-table-import.csv: line {line} column {column}: `{trimmed}` is not a finite \
             decimal number"
        ));
    }
    Ok(value)
}

/// One parsed record: its 1-based starting line and its unquoted fields.
type Record = (usize, Vec<String>);

struct Cursor {
    chars: Vec<char>,
    index: usize,
    line: usize,
    column: usize,
}

impl Cursor {
    fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            index: 0,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.index).copied()
    }

    /// Consume one character, counting LF, CRLF and lone CR as line breaks.
    fn bump(&mut self) {
        let Some(ch) = self.peek() else {
            return;
        };
        self.index += 1;
        if ch == '\n' {
            self.line += 1;
            self.column = 1;
        } else if ch == '\r' {
            if self.peek() != Some('\n') {
                self.line += 1;
                self.column = 1;
            }
        } else {
            self.column += 1;
        }
    }
}

fn parse_records(text: &str) -> Result<Vec<Record>, String> {
    let mut cursor = Cursor::new(text);
    let mut records = Vec::new();
    loop {
        if cursor.peek().is_none() {
            break;
        }
        let record_line = cursor.line;
        let mut fields = Vec::new();
        loop {
            let mut field = String::new();
            if cursor.peek() == Some('"') {
                let open_line = cursor.line;
                cursor.bump();
                loop {
                    let Some(ch) = cursor.peek() else {
                        return Err(format!(
                            "design-table-import.csv: line {open_line}: unterminated quoted field"
                        ));
                    };
                    if ch == '"' {
                        cursor.bump();
                        if cursor.peek() == Some('"') {
                            field.push('"');
                            cursor.bump();
                            continue;
                        }
                        break;
                    }
                    field.push(ch);
                    cursor.bump();
                }
                if let Some(ch) = cursor.peek() {
                    if ch != ',' && ch != '\r' && ch != '\n' {
                        return Err(format!(
                            "design-table-import.csv: line {} column {}: unexpected character \
                             `{ch}` after a closing quote",
                            cursor.line, cursor.column
                        ));
                    }
                }
            } else {
                loop {
                    let Some(ch) = cursor.peek() else {
                        break;
                    };
                    if ch == ',' || ch == '\r' || ch == '\n' {
                        break;
                    }
                    if ch == '"' {
                        return Err(format!(
                            "design-table-import.csv: line {} column {}: an unquoted field cannot \
                             contain a quote",
                            cursor.line, cursor.column
                        ));
                    }
                    field.push(ch);
                    cursor.bump();
                }
            }
            fields.push(field);
            if cursor.peek() == Some(',') {
                cursor.bump();
                continue;
            }
            if cursor.peek() == Some('\r') {
                cursor.bump();
                if cursor.peek() == Some('\n') {
                    cursor.bump();
                }
            } else if cursor.peek() == Some('\n') {
                cursor.bump();
            }
            break;
        }
        records.push((record_line, fields));
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_export_spelling_with_crlf_and_quoted_config_names() {
        let table = parse_design_table_csv(
            b"PARAMETER,\"A,B\",\"Q\"\"X\",BASE\r\nr,5,7.5,20\r\nq,10,10,10\r\n",
        )
        .expect("table");
        assert_eq!(table.configs, vec!["A,B".to_string(), "Q\"X".to_string()]);
        assert_eq!(table.rows.len(), 2);
        assert_eq!(table.rows[0].parameter, "r");
        assert_eq!(table.rows[0].cells, vec![5.0, 7.5]);
        assert_eq!(table.rows[0].base, 20.0);
    }

    #[test]
    fn accepts_bom_lf_cr_no_final_newline_and_blank_tail_lines() {
        for text in [
            "\u{feff}PARAMETER,BASE\nr,12\n",
            "PARAMETER,BASE\rr,12\r",
            "PARAMETER,BASE\nr,12",
            "PARAMETER,BASE\nr,12\n\n\n",
        ] {
            let table = parse_design_table_csv(text.as_bytes()).expect(text);
            assert_eq!(table.configs.len(), 0, "{text:?}");
            assert_eq!(table.rows.len(), 1, "{text:?}");
            assert_eq!(table.rows[0].parameter, "r");
            assert_eq!(table.rows[0].base, 12.0);
        }
    }

    #[test]
    fn quoted_fields_keep_commas_quotes_and_newlines() {
        let table = parse_design_table_csv("PARAMETER,\"A\nB\",BASE\r\nr,5,20\r\n".as_bytes())
            .expect("quoted newline");
        assert_eq!(table.configs, vec!["A\nB".to_string()]);
        assert_eq!(table.rows[0].cells, vec![5.0]);
    }

    #[test]
    fn accepts_the_documented_numeric_spellings() {
        let table = parse_design_table_csv(b"PARAMETER,C,BASE\nr,1e3,+2\ns,-3,12.5\nw, 12 ,20\n")
            .expect("numbers");
        assert_eq!(table.rows[0].cells, vec![1000.0]);
        assert_eq!(table.rows[0].base, 2.0);
        assert_eq!(table.rows[1].cells, vec![-3.0]);
        assert_eq!(table.rows[1].base, 12.5);
        assert_eq!(table.rows[2].cells, vec![12.0]);
        assert_eq!(table.rows[2].base, 20.0);
    }

    #[test]
    fn refuses_broken_syntax_and_numbers_with_the_csv_marker() {
        for (text, _label) in [
            ("", "empty file"),
            ("\n\n", "blank file"),
            ("PARAMETER,BASE\n", "header without rows"),
            ("PARAMETER,C,BASE\nr,1\n", "field count mismatch"),
            ("PARAMETER,C\nr,1\n", "missing BASE column"),
            ("parameter,BASE\nr,1\n", "wrong PARAMETER spelling"),
            ("PARAMETER,C,C,BASE\nr,1,2,3\n", "duplicate configuration"),
            ("PARAMETER,,BASE\nr,1,2\n", "empty configuration name"),
            ("PARAMETER,C,BASE\n,1,2\n", "empty parameter name"),
            (
                "PARAMETER,C,BASE\nr,\"unterminated,2\n",
                "unterminated quote",
            ),
            ("PARAMETER,C,BASE\nr,1\"x,2\n", "quote in unquoted field"),
            ("PARAMETER,C,BASE\nr,1+2,2\n", "expression"),
            ("PARAMETER,C,BASE\nr,1 2,2\n", "embedded whitespace"),
            ("PARAMETER,C,BASE\nr,NaN,2\n", "NaN"),
            ("PARAMETER,C,BASE\nr,inf,2\n", "infinity"),
            ("PARAMETER,C,BASE\nr,,2\n", "empty value"),
        ] {
            let error = parse_design_table_csv(text.as_bytes()).unwrap_err();
            assert!(
                error.starts_with("design-table-import.csv")
                    || error.starts_with("design-table-import.header"),
                "{text:?}: {error}"
            );
        }
    }
}
