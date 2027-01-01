/// Encode one field's resolved object references (`object_refs` array).
fn object_refs_to_json(refs: &[FieldObjectRef]) -> serde_json::Value {
    use serde_json::{json, Value};
    Value::Array(
        refs.iter()
            .map(|reference| {
                json!({
                    "index": reference.index as u64,
                    "entity": reference.entity.0,
                })
            })
            .collect(),
    )
}

/// Strictly decode one optional `object_refs` array. Absent means no object
/// references; an explicit empty array is refused (omit the key instead), an
/// unknown key or wrong type is an error, and the entries must be strictly
/// increasing by `index` within [`MAX_FIELD_OBJECT_REFS`] and name a non-zero
/// entity.
fn decode_object_refs(value: Option<&serde_json::Value>) -> Result<Vec<FieldObjectRef>, String> {
    use serde_json::Value;
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let rows = value
        .as_array()
        .ok_or_else(|| "object_refs is not an array".to_string())?;
    if rows.is_empty() {
        return Err("object_refs is an empty array; omit the key instead".into());
    }
    if rows.len() > MAX_FIELD_OBJECT_REFS {
        return Err(format!(
            "object_refs has {} entries, over the {MAX_FIELD_OBJECT_REFS}-entry cap",
            rows.len()
        ));
    }
    let mut refs = Vec::with_capacity(rows.len());
    for (position, entry) in rows.iter().enumerate() {
        let object = entry
            .as_object()
            .ok_or_else(|| format!("object_refs entry {position} is not an object"))?;
        for key in object.keys() {
            if key != "index" && key != "entity" {
                return Err(format!(
                    "object_refs entry {position} has unknown key '{key}'"
                ));
            }
        }
        let index = object
            .get("index")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| format!("object_refs entry {position} has no usize index"))?;
        let entity = object
            .get("entity")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("object_refs entry {position} has no u64 entity"))?;
        refs.push(FieldObjectRef {
            index,
            entity: EntityId(u128::from(entity)),
        });
    }
    validate_object_refs(&refs)?;
    Ok(refs)
}

/// Validate one field's object references: bounded count and index range,
/// strictly increasing indices (so a marker resolves to one entry) and no
/// reserved zero entity.
fn validate_object_refs(refs: &[FieldObjectRef]) -> Result<(), String> {
    if refs.len() > MAX_FIELD_OBJECT_REFS {
        return Err(format!(
            "{} object references exceed the {MAX_FIELD_OBJECT_REFS}-entry cap",
            refs.len()
        ));
    }
    let mut previous: Option<usize> = None;
    for reference in refs {
        if reference.index >= MAX_FIELD_OBJECT_REFS {
            return Err(format!(
                "object reference index {} is outside 0..{MAX_FIELD_OBJECT_REFS}",
                reference.index
            ));
        }
        if previous.is_some_and(|previous| reference.index <= previous) {
            return Err(
                "object references are not strictly increasing by index; each %<\\_ObjIdx N>% \
                 marker must name one entry"
                    .into(),
            );
        }
        if reference.entity.0 == 0 {
            return Err("an object reference names the reserved zero entity".into());
        }
        previous = Some(reference.index);
    }
    Ok(())
}

#[cfg(test)]
mod object_refs_tests {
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
    fn object_refs_round_trip_are_preserved_and_strictly_decoded() {
        let mut row = nested_expr_row();
        row.fields[0].object_refs = vec![FieldObjectRef {
            index: 0,
            entity: EntityId(42),
        }];
        row.fields[0].children[0].object_refs = vec![FieldObjectRef {
            index: 1,
            entity: EntityId(43),
        }];
        let json = row.to_json();
        assert_eq!(
            json["fields"][0]["object_refs"][0]["index"],
            serde_json::json!(0)
        );
        assert_eq!(
            json["fields"][0]["object_refs"][0]["entity"],
            serde_json::json!(42)
        );
        assert_eq!(
            json["fields"][0]["children"][0]["object_refs"][0]["entity"],
            serde_json::json!(43)
        );
        assert_eq!(FieldRow::from_json(&json).expect("decode"), row);

        // Recomputing values and reconciling the host text preserve the
        // resolved object references on direct and nested fields.
        let (_, updated) = row.with_values(&["8".to_string()]).expect("values");
        assert_eq!(updated.fields[0].object_refs, row.fields[0].object_refs);
        assert_eq!(
            updated.fields[0].children[0].object_refs,
            row.fields[0].children[0].object_refs
        );
        let restored = row
            .reconcile_with_text("9")
            .expect("the template still splits the restored text");
        assert_eq!(restored.fields[0].object_refs, row.fields[0].object_refs);
        assert_eq!(
            restored.fields[0].children[0].object_refs,
            row.fields[0].children[0].object_refs
        );

        // A field without references omits the key and keeps the older payload.
        let flat = date_row("2026-12-21").to_json();
        assert!(flat["fields"][0].get("object_refs").is_none());

        // An explicit empty array is refused; absent means none.
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] = serde_json::json!([]);
        assert!(FieldRow::from_json(&bad).is_err());
        // Unknown keys, missing fields and wrong types are refused.
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"][0]["extra"] = serde_json::json!(1);
        assert!(FieldRow::from_json(&bad).is_err());
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] = serde_json::json!([{"index": 0}]);
        assert!(FieldRow::from_json(&bad).is_err());
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] = serde_json::json!([{"index": "0", "entity": 42}]);
        assert!(FieldRow::from_json(&bad).is_err());
        // Indices must be strictly increasing (no duplicates, no reordering).
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] =
            serde_json::json!([{"index": 1, "entity": 42}, {"index": 1, "entity": 43}]);
        assert!(FieldRow::from_json(&bad).is_err());
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] =
            serde_json::json!([{"index": 1, "entity": 42}, {"index": 0, "entity": 43}]);
        assert!(FieldRow::from_json(&bad).is_err());
        // Index range and reserved zero entity are refused.
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] = serde_json::json!([{"index": 64, "entity": 42}]);
        assert!(FieldRow::from_json(&bad).is_err());
        let mut bad = json.clone();
        bad["fields"][0]["object_refs"] = serde_json::json!([{"index": 0, "entity": 0}]);
        assert!(FieldRow::from_json(&bad).is_err());
        // Nested child object references decode strictly too.
        let mut bad = json;
        bad["fields"][0]["children"][0]["object_refs"] = serde_json::json!([{"index": 0}]);
        assert!(FieldRow::from_json(&bad).is_err());
    }
}
