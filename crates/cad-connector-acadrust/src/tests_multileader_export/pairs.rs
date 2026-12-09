#![allow(unused_imports, unused_macros)]
use super::*;

/// Parse the ASCII DXF into `(group code, value)` pairs.
pub(crate) fn pairs(bytes: &[u8]) -> Vec<(i32, String)> {
    let text = String::from_utf8(bytes.to_vec()).expect("ASCII DXF");
    let mut lines = text.split("\r\n");
    let mut out = Vec::new();
    while let Some(code) = lines.next() {
        let code = code.trim();
        if code.is_empty() {
            continue;
        }
        let Ok(code) = code.parse::<i32>() else {
            continue;
        };
        match lines.next() {
            Some(value) => out.push((code, value.to_string())),
            None => break,
        }
    }
    out
}
/// Group the pairs into records at every `0` marker.
pub(crate) fn records(pairs: &[(i32, String)]) -> Vec<(String, Vec<(i32, String)>)> {
    let mut out: Vec<(String, Vec<(i32, String)>)> = Vec::new();
    for (code, value) in pairs {
        if *code == 0 {
            out.push((value.clone(), Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push((*code, value.clone()));
        }
    }
    out
}
pub(crate) fn bodies<'a>(
    records: &'a [(String, Vec<(i32, String)>)],
    name: &str,
) -> Vec<&'a Vec<(i32, String)>> {
    records
        .iter()
        .filter(|(record, _)| record == name)
        .map(|(_, body)| body)
        .collect()
}
pub(crate) fn value(body: &[(i32, String)], code: i32) -> Option<&str> {
    body.iter()
        .find(|(candidate, _)| *candidate == code)
        // Numeric groups are right-aligned in a six-character field; string
        // groups are not padded, so trimming only removes field padding.
        .map(|(_, value)| value.trim())
}
pub(crate) fn values(body: &[(i32, String)], code: i32) -> Vec<&str> {
    body.iter()
        .filter(|(candidate, _)| *candidate == code)
        .map(|(_, value)| value.trim())
        .collect()
}
/// The entity tail: everything after the `CONTEXT_DATA` closing marker.
pub(crate) fn tail(body: &[(i32, String)]) -> &[(i32, String)] {
    let end = body
        .iter()
        .position(|pair| pair == &(301, "}".to_string()))
        .expect("CONTEXT_DATA is closed");
    &body[end + 1..]
}
pub(crate) fn hex(body: &[(i32, String)], code: i32) -> u64 {
    u64::from_str_radix(value(body, code).expect("handle group"), 16).expect("hex handle")
}
/// The `(name, handle)` entries of the DICTIONARY stored under `dictionary` in
/// the root dictionary. A DXF writer emits a dictionary entry as group 3 (the
/// key) followed by its 350/360 handle.
pub(crate) fn dictionary_entries(
    records: &[(String, Vec<(i32, String)>)],
    dictionary: &str,
) -> Vec<(String, u64)> {
    let handle = records
        .iter()
        .filter(|(name, _)| name == "DICTIONARY")
        .find_map(|(_, body)| {
            let mut pending: Option<&str> = None;
            for (code, value) in body {
                match *code {
                    3 => pending = Some(value.trim()),
                    350 | 360 => {
                        if let (Some(name), Ok(handle)) =
                            (pending, u64::from_str_radix(value.trim(), 16))
                        {
                            if name == dictionary {
                                return Some(handle);
                            }
                        }
                        pending = None;
                    }
                    _ => pending = None,
                }
            }
            None
        })
        .unwrap_or_else(|| panic!("{dictionary} dictionary entry"));
    let body = records
        .iter()
        .find(|(name, body)| name == "DICTIONARY" && hex(body, 5) == handle)
        .map(|(_, body)| body)
        .unwrap_or_else(|| panic!("{dictionary} dictionary record"));
    let mut entries = Vec::new();
    let mut pending = None;
    for (code, value) in body {
        if *code == 3 {
            pending = Some(value.trim().to_string());
        } else if *code == 350 || *code == 360 {
            if let Some(name) = pending.take() {
                if let Ok(handle) = u64::from_str_radix(value.trim(), 16) {
                    entries.push((name, handle));
                }
            }
        }
    }
    entries
}
/// The nested `LEADER_LINE{ … }` bodies, in written order.
pub(crate) fn leader_lines(body: &[(i32, String)]) -> Vec<Vec<(i32, String)>> {
    let mut out = Vec::new();
    let mut current: Option<Vec<(i32, String)>> = None;
    for pair in body {
        if pair.0 == 304 && pair.1 == "LEADER_LINE{" {
            current = Some(Vec::new());
        } else if pair.0 == 305 {
            if let Some(line) = current.take() {
                out.push(line);
            }
        } else if let Some(line) = current.as_mut() {
            line.push(pair.clone());
        }
    }
    out
}
/// The nested `LEADER{ … }` bodies (leader-line content excluded), in order.
pub(crate) fn leader_roots(body: &[(i32, String)]) -> Vec<Vec<(i32, String)>> {
    let mut out = Vec::new();
    let mut current: Option<Vec<(i32, String)>> = None;
    let mut in_line = false;
    for pair in body {
        if pair.0 == 302 && pair.1 == "LEADER{" {
            current = Some(Vec::new());
        } else if pair.0 == 303 {
            if let Some(root) = current.take() {
                out.push(root);
            }
        } else if pair.0 == 304 && pair.1 == "LEADER_LINE{" {
            in_line = true;
        } else if pair.0 == 305 {
            in_line = false;
        } else if !in_line {
            if let Some(root) = current.as_mut() {
                root.push(pair.clone());
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Byte assertions.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn first_class_multileader_kind_name_is_multileader() {
    let geometry = SemanticGeometry::MultiLeader(Box::new(rich_multileader()));
    assert_eq!(crate::export::kind_name(&geometry), "MultiLeader");
}
#[test]
pub(crate) fn multileader_is_written_as_a_real_multileader_entity() {
    let (bytes, _report) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let text = String::from_utf8(bytes.clone()).expect("ASCII DXF");
    assert!(text.contains("\r\nMULTILEADER\r\n"), "entity type missing");

    let decoded = pairs(&bytes);
    let all = records(&decoded);
    let multileaders = bodies(&all, "MULTILEADER");
    assert_eq!(multileaders.len(), 1, "exactly one MULTILEADER entity");
    // The derived display is never written as separate primitives.
    for kind in ["LINE", "LWPOLYLINE", "SPLINE", "MTEXT", "TEXT"] {
        assert!(
            bodies(&all, kind).is_empty(),
            "{kind} must not be emitted for a MULTILEADER"
        );
    }
}
#[test]
pub(crate) fn the_override_mask_and_style_handle_are_written_verbatim_in_the_tail() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let all = records(&pairs(&bytes));
    let body = bodies(&all, "MULTILEADER").remove(0);
    let entity_tail = tail(body);

    // The entity tail starts with the style handle, then the raw `90` mask.
    assert_eq!(entity_tail[0].0, 340, "{entity_tail:?}");
    let style_handle = u64::from_str_radix(entity_tail[0].1.trim(), 16).expect("hex handle");
    assert_eq!(
        (entity_tail[1].0, entity_tail[1].1.trim()),
        (90, "66064"),
        "the stored mask 0x0001_0210 must be written verbatim"
    );
    assert_eq!(
        (entity_tail[2].0, entity_tail[2].1.trim()),
        (170, "1"),
        "leader path type"
    );
    assert_eq!(value(entity_tail, 172), Some("2"), "content type is MText");
    assert_eq!(
        value(entity_tail, 45),
        Some("2.0"),
        "tail 45 is the scale factor"
    );

    // `340` points at an emitted MLEADERSTYLE record.
    let styles = bodies(&all, "MLEADERSTYLE");
    let target = styles
        .iter()
        .find(|style| hex(style, 5) == style_handle)
        .expect("the entity's style handle resolves to an emitted record");
    // Group 3 is the description (empty for Standard); the name is the
    // ACAD_MLEADERSTYLE dictionary key.
    assert_eq!(value(target, 3), Some(""));
    assert_eq!(
        dictionary_entries(&all, "ACAD_MLEADERSTYLE")
            .into_iter()
            .find(|(_, handle)| *handle == style_handle)
            .map(|(name, _)| name),
        Some("Standard".to_string())
    );

    // A zero mask is still written (never omitted).
    let (zero_bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(multileader(
        "Standard", 0, 0.05,
    ))));
    let zero_records = records(&pairs(&zero_bytes));
    let zero_body = bodies(&zero_records, "MULTILEADER").remove(0);
    let zero_tail = tail(zero_body);
    assert_eq!(
        (zero_tail[1].0, zero_tail[1].1.trim()),
        (90, "0"),
        "a zero mask is written as 0, not omitted"
    );
}
#[test]
pub(crate) fn leader_roots_nest_their_lines_and_write_every_vertex() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let all = records(&pairs(&bytes));
    let body = bodies(&all, "MULTILEADER").remove(0);

    assert_eq!(values(body, 302), vec!["LEADER{", "LEADER{"]);
    let line_markers: Vec<&str> = values(body, 304)
        .into_iter()
        .filter(|value| value.starts_with("LEADER_LINE"))
        .collect();
    assert_eq!(
        line_markers,
        vec!["LEADER_LINE{", "LEADER_LINE{", "LEADER_LINE{"]
    );
    assert_eq!(values(body, 303), vec!["}", "}"]);
    assert_eq!(values(body, 305), vec!["}", "}", "}"]);

    // One `10/20/30` triple per input vertex, per line, in order.
    let lines = leader_lines(body);
    assert_eq!(lines.len(), 3);
    let xs: Vec<Vec<&str>> = lines.iter().map(|line| values(line, 10)).collect();
    assert_eq!(xs[0], vec!["0.0", "5.0", "9.0"]);
    assert_eq!(xs[1], vec!["0.0", "5.0"]);
    assert_eq!(xs[2], vec!["-6.0", "-5.5", "-5.0"]);
    for line in &lines {
        assert_eq!(values(line, 10).len(), values(line, 20).len());
        assert_eq!(values(line, 10).len(), values(line, 30).len());
    }

    // Per-root `leader_index` (90) and dogleg length (40).
    let roots = leader_roots(body);
    assert_eq!(roots.len(), 2);
    assert_eq!(values(&roots[0], 90), vec!["0"]);
    assert_eq!(values(&roots[1], 90), vec!["1"]);
    assert_eq!(values(&roots[0], 40), vec!["0.3"]);
    assert_eq!(values(&roots[1], 40), vec!["0.25"]);
    // The root break pair is written as 12/13, once.
    assert_eq!(values(&roots[0], 12), vec!["1.0"]);
    assert_eq!(values(&roots[0], 13), vec!["2.0"]);
    assert!(values(&roots[1], 12).is_empty());
}
#[test]
pub(crate) fn per_line_override_flags_and_arrowhead_fields_are_written() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let all = records(&pairs(&bytes));
    let body = bodies(&all, "MULTILEADER").remove(0);

    // 91 = line index, 93 = the verbatim per-line override word, 40 = the
    // per-line arrowhead size.
    let lines = leader_lines(body);
    assert_eq!(lines.len(), 3);
    assert_eq!(values(&lines[0], 91), vec!["0"]);
    assert_eq!(values(&lines[1], 91), vec!["1"]);
    assert_eq!(values(&lines[2], 91), vec!["0"]);
    assert_eq!(values(&lines[0], 93), vec!["1"]);
    assert_eq!(values(&lines[1], 93), vec!["16"]);
    assert_eq!(values(&lines[2], 93), vec!["0"]);
    assert_eq!(values(&lines[0], 40), vec!["0.35"]);
    assert_eq!(values(&lines[1], 40), vec!["0.4"]);
    assert_eq!(values(&lines[2], 40), vec!["0.2"]);

    // The second line carries the custom arrowhead handle (341); the others
    // write the null handle acadrust always emits.
    assert_eq!(values(&lines[1], 341), vec!["2A"]);
    assert_eq!(values(&lines[0], 341), vec!["0"]);
    // The first line's break segment index (90) is written once.
    assert_eq!(values(&lines[0], 90), vec!["1"]);
    assert!(values(&lines[1], 90).is_empty());

    // The entity tail's own per-line defaults: 91 colour, 341 linetype, 171 weight.
    let tail = tail(body);
    assert!(value(tail, 91).is_some());
    assert!(value(tail, 341).is_some());
    assert!(value(tail, 171).is_some());
}
#[test]
pub(crate) fn attachment_direction_is_written_where_acadrust_writes_it() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let all = records(&pairs(&bytes));
    let body = bodies(&all, "MULTILEADER").remove(0);

    // 271: once per LEADER root (root 0 = vertical, root 1 = horizontal) and
    // once in the entity tail (from root 0). 272/273: in CONTEXT_DATA and in
    // the tail — acadrust writes both, so this pins that we do not suppress
    // either occurrence.
    let roots = leader_roots(body);
    assert_eq!(values(&roots[0], 271), vec!["1"]);
    assert_eq!(values(&roots[1], 271), vec!["0"]);
    assert_eq!(value(tail(body), 271), Some("1"));
    assert_eq!(values(body, 272), vec!["9", "9"]);
    assert_eq!(values(body, 273), vec!["9", "9"]);
}
#[test]
pub(crate) fn classes_entries_carry_the_exact_names_and_flags() {
    let (bytes, _) = export_one(SemanticGeometry::MultiLeader(Box::new(rich_multileader())));
    let text = String::from_utf8(bytes.clone()).expect("ASCII DXF");
    // The literal strings, not a rendered equivalent.
    for literal in [
        "\r\nMULTILEADER\r\n",
        "\r\nAcDbMLeader\r\n",
        "\r\nACDB_MLEADER_CLASS\r\n",
        "\r\nMLEADERSTYLE\r\n",
        "\r\nAcDbMLeaderStyle\r\n",
        "\r\nACDB_MLEADERSTYLE_CLASS\r\n",
    ] {
        assert!(text.contains(literal), "missing literal {literal:?}");
    }

    let all = records(&pairs(&bytes));
    let classes = bodies(&all, "CLASS");
    assert!(
        !classes.is_empty(),
        "acadrust writes its default class table"
    );

    let entity_class = classes
        .iter()
        .find(|class| value(class, 1) == Some("MULTILEADER"))
        .expect("entity class present");
    assert_eq!(value(entity_class, 2), Some("AcDbMLeader"));
    assert_eq!(value(entity_class, 3), Some("ACDB_MLEADER_CLASS"));
    assert_eq!(value(entity_class, 90), Some("1025"), "proxy flags (U-5)");
    assert_eq!(
        value(entity_class, 91),
        Some("1"),
        "instance count: the writer now counts the emitted entity"
    );
    assert_eq!(value(entity_class, 280), Some("0"), "was-zombie (U-5)");
    assert_eq!(value(entity_class, 281), Some("1"), "is-an-entity");

    let style_class = classes
        .iter()
        .find(|class| value(class, 1) == Some("MLEADERSTYLE"))
        .expect("style class present");
    assert_eq!(value(style_class, 2), Some("AcDbMLeaderStyle"));
    assert_eq!(value(style_class, 3), Some("ACDB_MLEADERSTYLE_CLASS"));
    assert_eq!(value(style_class, 90), Some("4095"));
    assert_eq!(
        value(style_class, 91),
        Some("1"),
        "the emitted Standard record"
    );
    assert_eq!(value(style_class, 280), Some("0"));
    assert_eq!(value(style_class, 281), Some("0"), "not an entity");

    // Exactly one entry per class, and group 1 is never `MLEADER` (a real file
    // registers the entity class as `MULTILEADER`).
    for name in ["MULTILEADER", "MLEADERSTYLE"] {
        assert_eq!(
            classes
                .iter()
                .filter(|class| value(class, 1) == Some(name))
                .count(),
            1,
            "{name}"
        );
    }
    assert!(!classes
        .iter()
        .any(|class| value(class, 1) == Some("MLEADER")));
}
#[test]
pub(crate) fn one_style_record_per_distinct_name_is_shared_by_both_entities() {
    let db = db_with(vec![
        SemanticGeometry::MultiLeader(Box::new(multileader("Test", 0x10, 0.05))),
        SemanticGeometry::MultiLeader(Box::new(multileader("Test", 0x10, 0.05))),
    ]);
    let (bytes, _) = export_db(&db);
    let all = records(&pairs(&bytes));

    let styles = bodies(&all, "MLEADERSTYLE");
    assert_eq!(styles.len(), 2, "Standard plus one deduped 'Test' record");
    let entries = dictionary_entries(&all, "ACAD_MLEADERSTYLE");
    assert_eq!(entries.len(), 2, "{entries:?}");
    let handle_of = |wanted: &str| {
        entries
            .iter()
            .find(|(name, _)| name == wanted)
            .map(|(_, handle)| *handle)
            .unwrap_or_else(|| panic!("{wanted} record"))
    };
    let style_position = |handle: u64| {
        all.iter()
            .position(|(name, body)| name == "MLEADERSTYLE" && hex(body, 5) == handle)
            .unwrap_or_else(|| panic!("MLEADERSTYLE {handle:X} record"))
    };
    let test_handle = handle_of("Test");
    let standard_position = style_position(handle_of("Standard"));
    let test_position = style_position(test_handle);
    // Standard is emitted first (the document already owns its low handle).
    assert!(
        standard_position < test_position,
        "{standard_position} < {test_position}"
    );

    let test = &all[test_position].1;
    assert_eq!(hex(test, 5), test_handle);
    let emitted: Vec<u64> = bodies(&all, "MULTILEADER")
        .iter()
        .map(|body| hex(tail(body), 340))
        .collect();
    assert_eq!(emitted, vec![test_handle, test_handle]);

    // The record carries the resolved snapshot, not a second source of truth.
    assert_eq!(value(test, 173), Some("1"), "path type");
    assert_eq!(value(test, 43), Some("0.3"), "landing distance");
    assert_eq!(value(test, 42), Some("0.05"), "landing gap");
    assert_eq!(value(test, 44), Some("0.2"), "arrowhead size");
    assert_eq!(value(test, 45), Some("0.25"), "text height");
}
#[test]
pub(crate) fn conflicting_shared_style_names_keep_the_first_and_say_so() {
    let db = db_with(vec![
        SemanticGeometry::MultiLeader(Box::new(multileader("Test", 0x10, 0.05))),
        SemanticGeometry::MultiLeader(Box::new(multileader("Test", 0x10, 0.09))),
    ]);
    let (bytes, report) = export_db(&db);
    let all = records(&pairs(&bytes));
    assert_eq!(bodies(&all, "MLEADERSTYLE").len(), 2);
    assert!(
        report.entries.iter().any(|entry| {
            entry.code == "export.converted.multileader"
                && entry.message.contains("first entity's snapshot")
        }),
        "{:?}",
        report.entries
    );
}

// ---------------------------------------------------------------------------
// Report: named deviations for everything the writer can observe.
// ---------------------------------------------------------------------------
