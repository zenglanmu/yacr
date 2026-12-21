//! Dynamic text field rows (`tables/fields.json`, `.ymodel` minor 72).
//!
//! A field host is a `TEXT`/`MTEXT` entity whose text was produced from a
//! `_text` template with `%<\_FldIdx N>%` child markers. One row records the
//! template, whether the host is MTEXT (its display escapes backslashes), and
//! each child field in template order:
//!
//! * `start`/`end` — the byte span of the child's cached display inside the
//!   host's current text (the span a UI highlights);
//! * `evaluator`/`code`/`format`/`evaluation_option` — the acadrust field
//!   definition as imported (never rewritten to a made-up evaluator);
//! * `display` — the raw cached display value of that child (for MTEXT the
//!   host text stores its backslashes escaped, so the span length can differ).
//!
//! Only one `_text` container with direct, non-nested children is modeled.
//! Nested fields, formulas, object properties and table-cell fields are not
//! representable here and are refused/diagnosed upstream instead of being
//! flattened into this shape.
//!
//! The row is the persistence contract; it does not evaluate anything. The
//! evaluator lives in `cad-connector-acadrust` (acadrust owns the field
//! language) and updates a row's cached display text through [`FieldRow::with_values`].

use crate::EntityId;

/// The most child fields one host row may carry. A hand-authored template is
/// far smaller; the bound only stops a corrupt archive from allocating without
/// limit.
pub const MAX_FIELDS_PER_HOST: usize = 64;

const MARKER_PREFIX: &str = "%<\\_FldIdx ";

/// One child field of a `_text` container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpan {
    /// First byte of the cached display inside the host text.
    pub start: usize,
    /// One past the last byte of the cached display inside the host text.
    pub end: usize,
    /// The field evaluator id (`AcVar`, `AcVar.16.2`, `_text`, ...).
    pub evaluator: String,
    /// The full field code, including its `\f "..."` format suffix.
    pub code: String,
    /// The stored field format (acadrust `Field.format` / value format).
    pub format: String,
    /// The stored evaluation option bit set (acadrust `evaluation_option`).
    pub evaluation_option: i32,
    /// The raw cached display value (unescaped, even for MTEXT).
    pub display: String,
}

/// One host entity's field template and children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRow {
    /// The host `TEXT`/`MTEXT` entity.
    pub entity: EntityId,
    /// The `_text` container code (literal text plus `%<\_FldIdx N>%` markers).
    pub template: String,
    /// Whether the host is MTEXT (field displays escape backslashes in text).
    pub mtext: bool,
    /// Child fields in template order; index `i` is marker `%<\_FldIdx i>%`.
    pub fields: Vec<FieldSpan>,
}

fn is_marker_start(text: &str) -> bool {
    text.starts_with("%<")
}

/// Split a template into its literal segments and child indices.
///
/// Returns `(literals, indices)` where `literals.len() == indices.len() + 1`.
/// Every `%<` must open a well-formed `%<\_FldIdx N>%` marker; anything else
/// (a literal `%<`, a truncated marker, another marker family) is refused so a
/// template this model cannot round-trip is never stored.
fn split_template(template: &str) -> Option<(Vec<String>, Vec<usize>)> {
    let mut literals = Vec::new();
    let mut indices = Vec::new();
    let mut rest = template;
    loop {
        if let Some(at) = rest.find("%<") {
            if !is_marker_start(&rest[at..]) {
                return None;
            }
            literals.push(rest[..at].to_string());
            let after = &rest[at..];
            let end = after.find(">%")?;
            let inner = after[2..end].trim();
            let number = inner
                .strip_prefix("\\_FldIdx")?
                .trim()
                .parse::<usize>()
                .ok()?;
            if inner != format!("\\_FldIdx {number}") {
                return None;
            }
            indices.push(number);
            rest = &after[end + 2..];
        } else {
            literals.push(rest.to_string());
            break;
        }
    }
    Some((literals, indices))
}

fn escape_mtext(value: &str) -> String {
    value.replace('\\', "\\\\")
}

fn unescape_mtext(escaped: &str) -> Option<String> {
    let mut out = String::with_capacity(escaped.len());
    let mut chars = escaped.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                _ => return None,
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}

impl FieldRow {
    /// The cached display value exactly as it appears in the host text (MTEXT
    /// escapes backslashes; TEXT does not).
    fn rendered_display(&self, field: &FieldSpan) -> String {
        if self.mtext {
            escape_mtext(&field.display)
        } else {
            field.display.clone()
        }
    }

    /// Build a row from its metadata and raw child fields, deriving each
    /// child's span from the template and the cached display values.
    pub fn from_parts(
        entity: EntityId,
        template: String,
        mtext: bool,
        fields: Vec<FieldSpan>,
    ) -> Result<FieldRow, String> {
        let values: Vec<String> = fields.iter().map(|field| field.display.clone()).collect();
        let mut row = FieldRow {
            entity,
            template,
            mtext,
            fields,
        };
        let rendered = row.with_values(&values).ok_or_else(|| {
            "field.row: the template markers do not match the field list".to_string()
        })?;
        row = rendered.1;
        row.validate_structure()?;
        Ok(row)
    }

    /// Decide whether the row's shape is legal without knowing the host text.
    pub fn validate_structure(&self) -> Result<(), String> {
        if self.entity.0 == 0 {
            return Err("field.row: the entity id is the reserved zero".into());
        }
        if self.template.is_empty() {
            return Err("field.row: the template is empty".into());
        }
        if self.fields.is_empty() {
            return Err("field.row: the row has no child fields".into());
        }
        if self.fields.len() > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "field.row: {} child fields exceed the {MAX_FIELDS_PER_HOST} field cap",
                self.fields.len()
            ));
        }
        let (_, indices) = split_template(&self.template).ok_or_else(|| {
            "field.row: the template is not literal text plus _FldIdx markers".to_string()
        })?;
        if indices.len() != self.fields.len() {
            return Err(format!(
                "field.row: the template has {} marker(s) but the row has {} field(s)",
                indices.len(),
                self.fields.len()
            ));
        }
        for (position, index) in indices.iter().enumerate() {
            if *index != position {
                return Err(format!(
                    "field.row: marker {index} at position {position} is out of order; markers \
                     must name 0..{} exactly once in order",
                    indices.len()
                ));
            }
        }
        let mut last_end = 0usize;
        for (position, field) in self.fields.iter().enumerate() {
            if field.evaluator.is_empty() {
                return Err(format!(
                    "field.row: field {position} has an empty evaluator"
                ));
            }
            if field.code.is_empty() {
                return Err(format!("field.row: field {position} has an empty code"));
            }
            if field.start > field.end {
                return Err(format!(
                    "field.row: field {position} has start {} after end {}",
                    field.start, field.end
                ));
            }
            if position > 0 && field.start < last_end {
                return Err(format!(
                    "field.row: field {position} starts at {} before the previous field's end \
                     {last_end}",
                    field.start
                ));
            }
            let rendered = self.rendered_display(field);
            if field.end - field.start != rendered.len() {
                return Err(format!(
                    "field.row: field {position} span {}..{} does not match its display length {}",
                    field.start,
                    field.end,
                    rendered.len()
                ));
            }
            last_end = field.end;
        }
        Ok(())
    }

    /// Whether `text` is exactly this template with the cached displays
    /// substituted (and each span points at its display in `text`).
    pub fn validate_against_text(&self, text: &str) -> bool {
        if self.validate_structure().is_err() {
            return false;
        }
        let values: Vec<String> = self
            .fields
            .iter()
            .map(|field| field.display.clone())
            .collect();
        let Some((rendered, row)) = self.with_values(&values) else {
            return false;
        };
        if rendered != text {
            return false;
        }
        row.fields
            .iter()
            .zip(self.fields.iter())
            .all(|(actual, stored)| actual.start == stored.start && actual.end == stored.end)
    }

    /// Evaluate a new set of child values into the template.
    ///
    /// `values[i]` replaces child `i`'s cached display; the returned text is
    /// the full host text and the returned row carries the recomputed spans,
    /// displays and the original field metadata. `None` when the value count
    /// does not match or the template is not a supported marker form.
    pub fn with_values(&self, values: &[String]) -> Option<(String, FieldRow)> {
        if values.len() != self.fields.len() {
            return None;
        }
        let (literals, indices) = split_template(&self.template)?;
        if indices.len() != self.fields.len() {
            return None;
        }
        let mut out = String::new();
        let mut fields = Vec::with_capacity(self.fields.len());
        for (position, index) in indices.iter().enumerate() {
            if *index != position {
                return None;
            }
            let literal = literals.get(position)?;
            out.push_str(literal);
            let value = values.get(position)?;
            let rendered = if self.mtext {
                escape_mtext(value)
            } else {
                value.clone()
            };
            let start = out.len();
            out.push_str(&rendered);
            let end = out.len();
            let source = self.fields.get(position)?;
            fields.push(FieldSpan {
                start,
                end,
                evaluator: source.evaluator.clone(),
                code: source.code.clone(),
                format: source.format.clone(),
                evaluation_option: source.evaluation_option,
                display: value.clone(),
            });
        }
        out.push_str(literals.get(indices.len())?);
        let row = FieldRow {
            entity: self.entity,
            template: self.template.clone(),
            mtext: self.mtext,
            fields,
        };
        row.validate_structure().ok()?;
        Some((out, row))
    }

    /// Re-derive the cached spans/displays from the host's current text.
    ///
    /// Used after an undo or a text edit restores text that no longer matches
    /// the stored cache: the template's literal segments locate each child in
    /// the current text. The split is only accepted when it is unambiguous
    /// (a following literal must be non-empty, except the final marker, whose
    /// trailing literal may be empty). Returns `None` when the text does not
    /// contain the field structure any more (the caller drops the field row).
    pub fn reconcile_with_text(&self, text: &str) -> Option<FieldRow> {
        if self.validate_against_text(text) {
            return Some(self.clone());
        }
        let (literals, indices) = split_template(&self.template)?;
        if indices.len() != self.fields.len() || indices.iter().enumerate().any(|(i, n)| i != *n) {
            return None;
        }
        let count = indices.len();
        let mut pos = 0usize;
        let first = literals.first()?;
        if !text[pos..].starts_with(first.as_str()) {
            return None;
        }
        pos += first.len();
        let mut spans = Vec::with_capacity(count);
        for position in 0..count {
            let trailing = literals.get(position + 1)?;
            let rest = &text[pos..];
            let escaped = if position + 1 == count {
                if trailing.is_empty() {
                    rest.to_string()
                } else if rest.ends_with(trailing.as_str()) {
                    rest[..rest.len() - trailing.len()].to_string()
                } else {
                    return None;
                }
            } else {
                if trailing.is_empty() {
                    return None;
                }
                let at = rest.find(trailing.as_str())?;
                rest[..at].to_string()
            };
            let start = pos;
            let end = pos + escaped.len();
            let display = if self.mtext {
                unescape_mtext(&escaped)?
            } else {
                escaped
            };
            spans.push((start, end, display));
            if position + 1 == count {
                pos = if trailing.is_empty() {
                    text.len()
                } else {
                    text.len()
                };
            } else {
                pos = end + trailing.len();
            }
        }
        if pos != text.len() {
            return None;
        }
        let fields: Vec<FieldSpan> = self
            .fields
            .iter()
            .zip(spans)
            .map(|(source, (start, end, display))| FieldSpan {
                start,
                end,
                evaluator: source.evaluator.clone(),
                code: source.code.clone(),
                format: source.format.clone(),
                evaluation_option: source.evaluation_option,
                display,
            })
            .collect();
        let row = FieldRow {
            entity: self.entity,
            template: self.template.clone(),
            mtext: self.mtext,
            fields,
        };
        row.validate_structure().ok()?;
        Some(row)
    }

    /// Encode one table row (exact keys, no defaults omitted).
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::{json, Map, Value};
        let fields: Vec<Value> = self
            .fields
            .iter()
            .map(|field| {
                let mut object = Map::new();
                object.insert("start".into(), Value::from(field.start as u64));
                object.insert("end".into(), Value::from(field.end as u64));
                object.insert("evaluator".into(), Value::String(field.evaluator.clone()));
                object.insert("code".into(), Value::String(field.code.clone()));
                object.insert("format".into(), Value::String(field.format.clone()));
                object.insert(
                    "evaluation_option".into(),
                    Value::from(field.evaluation_option),
                );
                object.insert("display".into(), Value::String(field.display.clone()));
                Value::Object(object)
            })
            .collect();
        json!({
            "entity": self.entity.0,
            "template": self.template,
            "mtext": self.mtext,
            "fields": fields,
        })
    }

    /// Strictly decode one table row.
    ///
    /// Every key is required and no unknown key is accepted; wrong types,
    /// out-of-range spans, empty evaluators/codes and a template whose markers
    /// do not name `0..fields.len()` in order are `Err`, never a default.
    pub fn from_json(row: &serde_json::Value) -> Result<FieldRow, String> {
        use serde_json::Value;
        let object = row
            .as_object()
            .ok_or_else(|| "field.row: the row is not an object".to_string())?;
        let allowed = ["entity", "template", "mtext", "fields"];
        for key in object.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(format!("field.row: unknown key '{key}'"));
            }
        }
        let entity = object
            .get("entity")
            .and_then(Value::as_u64)
            .ok_or_else(|| "field.row: the row has no u64 entity".to_string())?;
        let template = object
            .get("template")
            .and_then(Value::as_str)
            .ok_or_else(|| "field.row: the row has no string template".to_string())?
            .to_string();
        let mtext = object
            .get("mtext")
            .and_then(Value::as_bool)
            .ok_or_else(|| "field.row: the row has no bool mtext".to_string())?;
        let rows = object
            .get("fields")
            .and_then(Value::as_array)
            .ok_or_else(|| "field.row: the row has no fields array".to_string())?;
        if rows.is_empty() {
            return Err("field.row: the fields array is empty".into());
        }
        if rows.len() > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "field.row: {} fields exceed the {MAX_FIELDS_PER_HOST} field cap",
                rows.len()
            ));
        }
        let mut fields = Vec::with_capacity(rows.len());
        for (position, entry) in rows.iter().enumerate() {
            let field = entry
                .as_object()
                .ok_or_else(|| format!("field.row: field {position} is not an object"))?;
            let field_allowed = [
                "start",
                "end",
                "evaluator",
                "code",
                "format",
                "evaluation_option",
                "display",
            ];
            for key in field.keys() {
                if !field_allowed.contains(&key.as_str()) {
                    return Err(format!(
                        "field.row: field {position} has unknown key '{key}'"
                    ));
                }
            }
            let get_u64 = |key: &str| {
                field
                    .get(key)
                    .and_then(Value::as_u64)
                    .ok_or_else(|| format!("field.row: field {position} has no u64 {key}"))
            };
            let get_string = |key: &str| {
                field
                    .get(key)
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| format!("field.row: field {position} has no string {key}"))
            };
            let start = usize::try_from(get_u64("start")?)
                .map_err(|_| format!("field.row: field {position} start does not fit usize"))?;
            let end = usize::try_from(get_u64("end")?)
                .map_err(|_| format!("field.row: field {position} end does not fit usize"))?;
            let evaluation_option = field
                .get("evaluation_option")
                .and_then(Value::as_i64)
                .and_then(|value| i32::try_from(value).ok())
                .ok_or_else(|| {
                    format!("field.row: field {position} has no i32 evaluation_option")
                })?;
            fields.push(FieldSpan {
                start,
                end,
                evaluator: get_string("evaluator")?,
                code: get_string("code")?,
                format: get_string("format")?,
                evaluation_option,
                display: get_string("display")?,
            });
        }
        let row = FieldRow {
            entity: EntityId(u128::from(entity)),
            template,
            mtext,
            fields,
        };
        row.validate_structure()?;
        Ok(row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date_row(text: &str) -> FieldRow {
        FieldRow::from_parts(
            EntityId(7),
            "%<\\_FldIdx 0>%".into(),
            false,
            vec![FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcVar".into(),
                code: "\\AcVar Date \\f \"yyyy-MM-dd\"".into(),
                format: "yyyy-MM-dd".into(),
                evaluation_option: 32,
                display: text.into(),
            }],
        )
        .expect("row")
    }

    #[test]
    fn a_row_round_trips_and_validates_its_host_text() {
        let row = date_row("2026-12-21");
        assert_eq!(row.fields[0].start, 0);
        assert_eq!(row.fields[0].end, 10);
        assert!(row.validate_against_text("2026-12-21"));
        assert!(!row.validate_against_text("2026-12-22"));
        let json = row.to_json();
        assert_eq!(FieldRow::from_json(&json).expect("decode"), row);
    }

    #[test]
    fn mtext_escaping_is_reflected_in_the_span_length() {
        let row = FieldRow::from_parts(
            EntityId(8),
            "path %<\\_FldIdx 0>%".into(),
            true,
            vec![FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcVar".into(),
                code: "\\AcVar Title".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "C:\\tmp".into(),
            }],
        )
        .expect("row");
        assert_eq!(row.fields[0].start, 5);
        assert_eq!(row.fields[0].end, 12);
        assert_eq!(row.fields[0].display, "C:\\tmp");
        assert!(row.validate_against_text("path C:\\\\tmp"));
    }

    #[test]
    fn with_values_recomputes_text_and_spans() {
        let row = date_row("2026-12-21");
        let (text, updated) = row
            .with_values(&["2027-01-02".to_string()])
            .expect("values");
        assert_eq!(text, "2027-01-02");
        assert_eq!(updated.fields[0].display, "2027-01-02");
        assert_eq!((updated.fields[0].start, updated.fields[0].end), (0, 10));
    }

    #[test]
    fn reconcile_recovers_a_restored_cache_after_an_undo() {
        let row = date_row("2027-01-02");
        let restored = row
            .reconcile_with_text("2026-12-21")
            .expect("the template still splits the restored text");
        assert_eq!(restored.fields[0].display, "2026-12-21");
        assert!(restored.validate_against_text("2026-12-21"));
        assert!(date_row("x")
            .reconcile_with_text("no markers left")
            .is_some());
    }

    #[test]
    fn a_strict_decode_rejects_unknown_keys_and_wrong_marker_order() {
        let row = date_row("2026-12-21");
        let mut json = row.to_json();
        json["extra"] = serde_json::json!(1);
        assert!(FieldRow::from_json(&json).is_err());
        let mut json = row.to_json();
        json["template"] = serde_json::json!("%<\\_FldIdx 1>%");
        assert!(FieldRow::from_json(&json).is_err());
        let mut json = row.to_json();
        json["fields"][0]["start"] = serde_json::json!(11);
        json["fields"][0]["end"] = serde_json::json!(13);
        assert!(FieldRow::from_json(&json).is_err());
    }
}
