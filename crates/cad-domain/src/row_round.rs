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
        Self::from_parts_at(
            entity,
            crate::FieldHostKind::Entity,
            template,
            mtext,
            fields,
        )
    }

    /// Build a row for one host location (the entity's own text, a `TABLE`
    /// cell or an `INSERT` attribute value).
    pub fn from_parts_at(
        entity: EntityId,
        host: crate::FieldHostKind,
        template: String,
        mtext: bool,
        fields: Vec<FieldSpan>,
    ) -> Result<FieldRow, String> {
        let values: Vec<String> = fields.iter().map(|field| field.display.clone()).collect();
        let mut row = FieldRow {
            entity,
            host,
            template,
            mtext,
            fields,
        };
        // Report a nested tree that is too deep or too wide by its own name;
        // `with_values` would collapse every structural failure below into a
        // generic template mismatch.
        row.validate_nested_structure()?;
        let rendered = row.with_values(&values).ok_or_else(|| {
            "field.row: the template markers do not match the field list".to_string()
        })?;
        row = rendered.1;
        row.validate_structure()?;
        Ok(row)
    }

    /// Retarget this row to another host location (the connector builds the
    /// row before it knows the imported `INSERT` attribute index).
    pub fn with_host(mut self, host: crate::FieldHostKind) -> FieldRow {
        self.host = host;
        self
    }

    /// Validate the row's field entries (direct children plus nested children):
    /// the field-entry count against [`MAX_FIELDS_PER_HOST`], the nested nesting
    /// depth against [`MAX_FIELD_NESTING_DEPTH`], and each nested child's
    /// non-empty evaluator and code. Host spans are not involved, so this runs
    /// before a row's spans are derived.
    pub fn validate_nested_structure(&self) -> Result<(), String> {
        if self.fields.len() > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "field.row: {} child fields exceed the {MAX_FIELDS_PER_HOST} field cap",
                self.fields.len()
            ));
        }
        let mut nested_total = 0usize;
        for field in &self.fields {
            if !field.children.is_empty() {
                validate_field_children(&field.children, 1, &mut nested_total)?;
            }
        }
        if self.fields.len().saturating_add(nested_total) > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "field.row: {} field entries (direct children plus nested children) exceed the \
                 {MAX_FIELDS_PER_HOST} field cap",
                self.fields.len().saturating_add(nested_total)
            ));
        }
        Ok(())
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
        self.validate_nested_structure()?;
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
            validate_object_refs(&field.object_refs)
                .map_err(|error| format!("field.row: field {position}: {error}"))?;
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
        let children: Vec<Vec<FieldChild>> = self
            .fields
            .iter()
            .map(|field| field.children.clone())
            .collect();
        self.with_values_and_children(values, &children)
    }

    /// Like [`Self::with_values`], but also replaces each top-level field's
    /// nested child fields. `children` must align one-for-one with `fields`;
    /// `UPDATEFIELD` uses this to persist the re-evaluated cached displays of
    /// an `AcExpr` field's operands.
    pub fn with_values_and_children(
        &self,
        values: &[String],
        children: &[Vec<FieldChild>],
    ) -> Option<(String, FieldRow)> {
        if values.len() != self.fields.len() || children.len() != self.fields.len() {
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
                children: children.get(position)?.clone(),
                object_refs: source.object_refs.clone(),
            });
        }
        out.push_str(literals.get(indices.len())?);
        let row = FieldRow {
            entity: self.entity,
            host: self.host,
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
                pos = text.len();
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
                children: source.children.clone(),
                object_refs: source.object_refs.clone(),
            })
            .collect();
        let row = FieldRow {
            entity: self.entity,
            host: self.host,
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
                if !field.children.is_empty() {
                    object.insert("children".into(), children_to_json(&field.children));
                }
                if !field.object_refs.is_empty() {
                    object.insert(
                        "object_refs".into(),
                        object_refs_to_json(&field.object_refs),
                    );
                }
                Value::Object(object)
            })
            .collect();
        let mut row = json!({
            "entity": self.entity.0,
            "template": self.template,
            "mtext": self.mtext,
            "fields": fields,
        });
        if self.host != crate::FieldHostKind::Entity {
            let host = match self.host {
                crate::FieldHostKind::Entity => unreachable!("entity host omits the host key"),
                crate::FieldHostKind::AttributeDefinition => json!({
                    "kind": "attdef"
                }),
                crate::FieldHostKind::TableCell { row, column } => json!({
                    "kind": "table_cell",
                    "row": row as u64,
                    "column": column as u64,
                }),
                crate::FieldHostKind::Attribute { index } => json!({
                    "kind": "attribute",
                    "index": index as u64,
                }),
            };
            if let Some(object) = row.as_object_mut() {
                object.insert("host".into(), host);
            }
        }
        row
    }

    /// Strictly decode one table row.
    ///
    /// `entity`/`template`/`mtext`/`fields` are required; the optional `host`
    /// object (`attdef`, `table_cell` or `attribute`) names the host location,
    /// and its absence is the plain `TEXT`/`MTEXT` entity host. No other key is
    /// accepted; wrong types,
    /// out-of-range spans, empty evaluators/codes and a template whose markers
    /// do not name `0..fields.len()` in order are `Err`, never a default.
    pub fn from_json(row: &serde_json::Value) -> Result<FieldRow, String> {
        use serde_json::Value;
        let object = row
            .as_object()
            .ok_or_else(|| "field.row: the row is not an object".to_string())?;
        let allowed = ["entity", "template", "mtext", "fields", "host"];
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
        let host = match object.get("host") {
            None => crate::FieldHostKind::Entity,
            Some(value) => {
                let host = value
                    .as_object()
                    .ok_or_else(|| "field.row: host is not an object".to_string())?;
                let kind = host
                    .get("kind")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "field.row: host has no string kind".to_string())?;
                let get_index = |key: &str, host: &serde_json::Map<String, Value>| {
                    host.get(key)
                        .and_then(Value::as_u64)
                        .and_then(|value| usize::try_from(value).ok())
                        .ok_or_else(|| format!("field.row: host has no usize {key}"))
                };
                match kind {
                    "attdef" => {
                        for key in host.keys() {
                            if key != "kind" {
                                return Err(format!("field.row: host has unknown key '{key}'"));
                            }
                        }
                        crate::FieldHostKind::AttributeDefinition
                    }
                    "table_cell" => {
                        for key in host.keys() {
                            if key != "kind" && key != "row" && key != "column" {
                                return Err(format!("field.row: host has unknown key '{key}'"));
                            }
                        }
                        crate::FieldHostKind::TableCell {
                            row: get_index("row", host)?,
                            column: get_index("column", host)?,
                        }
                    }
                    "attribute" => {
                        for key in host.keys() {
                            if key != "kind" && key != "index" {
                                return Err(format!("field.row: host has unknown key '{key}'"));
                            }
                        }
                        crate::FieldHostKind::Attribute {
                            index: get_index("index", host)?,
                        }
                    }
                    other => {
                        return Err(format!("field.row: host kind '{other}' is not supported"))
                    }
                }
            }
        };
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
                "children",
                "object_refs",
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
            let mut nested_total = 0usize;
            let children = decode_field_children(field.get("children"), 1, &mut nested_total)
                .map_err(|error| format!("field.row: field {position}: {error}"))?;
            let object_refs = decode_object_refs(field.get("object_refs"))
                .map_err(|error| format!("field.row: field {position}: {error}"))?;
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
                children,
                object_refs,
            });
        }
        let row = FieldRow {
            entity: EntityId(u128::from(entity)),
            host,
            template,
            mtext,
            fields,
        };
        row.validate_structure()?;
        Ok(row)
    }
}

/// Encode nested child fields (`children` array of a field object).
fn children_to_json(children: &[FieldChild]) -> serde_json::Value {
    use serde_json::{Map, Value};
    Value::Array(
        children
            .iter()
            .map(|child| {
                let mut object = Map::new();
                object.insert("evaluator".into(), Value::String(child.evaluator.clone()));
                object.insert("code".into(), Value::String(child.code.clone()));
                object.insert("format".into(), Value::String(child.format.clone()));
                object.insert(
                    "evaluation_option".into(),
                    Value::from(child.evaluation_option),
                );
                object.insert("display".into(), Value::String(child.display.clone()));
                if !child.children.is_empty() {
                    object.insert("children".into(), children_to_json(&child.children));
                }
                if !child.object_refs.is_empty() {
                    object.insert(
                        "object_refs".into(),
                        object_refs_to_json(&child.object_refs),
                    );
                }
                Value::Object(object)
            })
            .collect(),
    )
}

/// Strictly decode one optional `children` array. `depth` is the 1-based
/// nesting level of the entries in `value`; `total` counts every decoded
/// nested entry against the row cap.
fn decode_field_children(
    value: Option<&serde_json::Value>,
    depth: usize,
    total: &mut usize,
) -> Result<Vec<FieldChild>, String> {
    use serde_json::Value;
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    if depth > MAX_FIELD_NESTING_DEPTH {
        return Err(format!(
            "nested child fields are deeper than the {MAX_FIELD_NESTING_DEPTH}-level cap"
        ));
    }
    let rows = value
        .as_array()
        .ok_or_else(|| "children is not an array".to_string())?;
    if rows.is_empty() {
        return Err("children is an empty array; omit the key instead".into());
    }
    let mut children = Vec::with_capacity(rows.len());
    for (position, entry) in rows.iter().enumerate() {
        *total = total.saturating_add(1);
        if *total > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "nested child fields exceed the {MAX_FIELDS_PER_HOST} field cap"
            ));
        }
        let child = entry
            .as_object()
            .ok_or_else(|| format!("nested child {position} is not an object"))?;
        let allowed = [
            "evaluator",
            "code",
            "format",
            "evaluation_option",
            "display",
            "children",
            "object_refs",
        ];
        for key in child.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(format!("nested child {position} has unknown key '{key}'"));
            }
        }
        let get_string = |key: &str| {
            child
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("nested child {position} has no string {key}"))
        };
        let evaluation_option = child
            .get("evaluation_option")
            .and_then(Value::as_i64)
            .and_then(|value| i32::try_from(value).ok())
            .ok_or_else(|| format!("nested child {position} has no i32 evaluation_option"))?;
        let grandchildren = decode_field_children(child.get("children"), depth + 1, total)
            .map_err(|error| format!("nested child {position}: {error}"))?;
        let object_refs = decode_object_refs(child.get("object_refs"))
            .map_err(|error| format!("nested child {position}: {error}"))?;
        children.push(FieldChild {
            evaluator: get_string("evaluator")?,
            code: get_string("code")?,
            format: get_string("format")?,
            evaluation_option,
            display: get_string("display")?,
            children: grandchildren,
            object_refs,
        });
    }
    Ok(children)
}

/// Validate one nested child-field list in place (structure only; nested
/// children have no host-text span). `depth` is the 1-based nesting level of
/// `children`, and `total` accumulates every nested entry for the row cap.
fn validate_field_children(
    children: &[FieldChild],
    depth: usize,
    total: &mut usize,
) -> Result<(), String> {
    if depth > MAX_FIELD_NESTING_DEPTH {
        return Err(format!(
            "field.row: nested child fields are deeper than the {MAX_FIELD_NESTING_DEPTH}-level \
             cap"
        ));
    }
    for (position, child) in children.iter().enumerate() {
        *total = total.saturating_add(1);
        if *total > MAX_FIELDS_PER_HOST {
            return Err(format!(
                "field.row: nested child fields exceed the {MAX_FIELDS_PER_HOST} field cap"
            ));
        }
        if child.evaluator.is_empty() {
            return Err(format!(
                "field.row: nested child {position} at depth {depth} has an empty evaluator"
            ));
        }
        if child.code.is_empty() {
            return Err(format!(
                "field.row: nested child {position} at depth {depth} has an empty code"
            ));
        }
        validate_object_refs(&child.object_refs).map_err(|error| {
            format!("field.row: nested child {position} at depth {depth}: {error}")
        })?;
        validate_field_children(&child.children, depth + 1, total)?;
    }
    Ok(())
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
                children: Vec::new(),
                object_refs: Vec::new(),
            }],
        )
        .expect("row")
    }

    fn leaf(evaluator: &str, code: &str, display: &str) -> FieldChild {
        FieldChild {
            evaluator: evaluator.into(),
            code: code.into(),
            format: String::new(),
            evaluation_option: 63,
            display: display.into(),
            children: Vec::new(),
            object_refs: Vec::new(),
        }
    }

    fn nested_expr_row() -> FieldRow {
        FieldRow::from_parts(
            EntityId(9),
            "%<\\_FldIdx 0>%".into(),
            false,
            vec![FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcExpr".into(),
                code: "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "5".into(),
                children: vec![
                    leaf("AcVar", "\\AcVar Title", "2"),
                    leaf("AcVar", "\\AcVar Author", "3"),
                ],
                object_refs: Vec::new(),
            }],
        )
        .expect("nested row")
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
                children: Vec::new(),
                object_refs: Vec::new(),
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

    #[test]
    fn nested_child_fields_round_trip_and_survive_with_values() {
        let row = nested_expr_row();
        let json = row.to_json();
        assert_eq!(
            json["fields"][0]["children"].as_array().map(Vec::len),
            Some(2)
        );
        assert_eq!(json["fields"][0]["children"][0]["code"], "\\AcVar Title");
        assert_eq!(json["fields"][0]["children"][0]["display"], "2");
        let decoded = FieldRow::from_json(&json).expect("decode nested");
        assert_eq!(decoded, row);
        let (text, updated) = row
            .with_values(&["8".to_string()])
            .expect("values preserve nested children");
        assert_eq!(text, "8");
        assert_eq!(updated.fields[0].children, row.fields[0].children);
        assert!(updated.validate_against_text("8"));
    }

    #[test]
    fn nested_child_fields_with_values_refresh_nested_displays() {
        let row = nested_expr_row();
        let mut children = vec![row.fields[0].children.clone()];
        children[0][0].display = "20".into();
        children[0][1].display = "30".into();
        let (text, updated) = row
            .with_values_and_children(&["50".to_string()], &children)
            .expect("values with nested children");
        assert_eq!(text, "50");
        assert_eq!(updated.fields[0].display, "50");
        assert_eq!(updated.fields[0].children[0].display, "20");
        assert_eq!(updated.fields[0].children[1].display, "30");
        assert!(updated.validate_against_text("50"));
        // A children list that does not align with the fields is refused.
        assert!(row
            .with_values_and_children(&["50".to_string()], &[])
            .is_none());
    }

    #[test]
    fn a_flat_row_omits_the_children_key_and_decodes_older_payloads() {
        let json = date_row("2026-12-21").to_json();
        assert!(json["fields"][0].get("children").is_none());
        assert!(FieldRow::from_json(&json).is_ok());
        // An explicit empty children array is refused instead of silently
        // accepted; absent means flat.
        let mut json = json;
        json["fields"][0]["children"] = serde_json::json!([]);
        assert!(FieldRow::from_json(&json).is_err());
    }

    #[test]
    fn nested_child_trees_over_the_depth_or_count_cap_are_refused() {
        // A 17-level nested tree (the direct child's children count as level 1).
        let mut child = leaf("AcVar", "\\AcVar Title", "1");
        for _ in 0..16 {
            child = FieldChild {
                evaluator: "AcExpr".into(),
                code: "\\AcExpr 1".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "1".into(),
                children: vec![child],
                object_refs: Vec::new(),
            };
        }
        let deep = FieldRow::from_parts(
            EntityId(10),
            "%<\\_FldIdx 0>%".into(),
            false,
            vec![FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcExpr".into(),
                code: "\\AcExpr 1".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "1".into(),
                children: vec![child],
                object_refs: Vec::new(),
            }],
        );
        let error = deep.expect_err("too deep");
        assert!(error.contains("16-level"), "{error}");

        let wide = FieldRow::from_parts(
            EntityId(11),
            "%<\\_FldIdx 0>%".into(),
            false,
            vec![FieldSpan {
                start: 0,
                end: 0,
                evaluator: "AcExpr".into(),
                code: "\\AcExpr 1".into(),
                format: String::new(),
                evaluation_option: 63,
                display: "1".into(),
                children: (0..MAX_FIELDS_PER_HOST)
                    .map(|_| leaf("AcVar", "\\AcVar Title", "1"))
                    .collect(),
                object_refs: Vec::new(),
            }],
        );
        let error = wide.expect_err("too wide");
        assert!(error.contains("field cap"), "{error}");
    }
}
