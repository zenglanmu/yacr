// Bounded DXF extraction contracts for `ATTEXT` / `-EATTEXT` / `EATTEXT`
// (Round 62): the ASCII DXF extraction subset, the `BL:` template fields and
// the session write path. Included from `attribute_file.rs` beside
// `attext_extract.rs`; the shared fixtures/imports live in that module.

/// The exact bytes of a list of DXF `(group code, value)` pairs: the code
/// right-aligned in three characters, then CRLF, then the value and CRLF.
fn attext_dxf_text(pairs: &[(i32, &str)]) -> String {
    pairs
        .iter()
        .map(|(code, value)| format!("{code:>3}\r\n{value}\r\n"))
        .collect()
}

/// Parse a DXF text into its `(group code, value)` pairs (CRLF-terminated
/// lines, an even number of lines).
fn attext_dxf_pairs(text: &str) -> Vec<(i32, String)> {
    let mut lines: Vec<&str> = text.split("\r\n").collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    assert_eq!(
        lines.len() % 2,
        0,
        "a DXF file is (group code, value) pairs: {text:?}"
    );
    lines
        .chunks(2)
        .map(|pair| {
            (
                pair[0]
                    .trim()
                    .parse::<i32>()
                    .unwrap_or_else(|_| panic!("bad DXF group code line `{}`", pair[0])),
                pair[1].to_string(),
            )
        })
        .collect()
}

/// Group the DXF pairs into records, each starting with a group 0 name.
fn attext_dxf_records(text: &str) -> Vec<(String, Vec<(i32, String)>)> {
    let mut records: Vec<(String, Vec<(i32, String)>)> = Vec::new();
    for (code, value) in attext_dxf_pairs(text) {
        if code == 0 {
            records.push((value, Vec::new()));
        } else {
            records
                .last_mut()
                .expect("the first DXF pair is a group 0 record name")
                .1
                .push((code, value));
        }
    }
    records
}

/// The first value of `code` in one DXF record.
fn attext_dxf_group(record: &[(i32, String)], code: i32) -> Option<String> {
    record
        .iter()
        .find(|(candidate, _)| *candidate == code)
        .map(|(_, value)| value.clone())
}

#[test]
fn attext_dxf_default_writes_the_bounded_ascii_dxf_subset_bytes() {
    let inserts = vec![
        attext_insert("TITLE", 1, &[("ROOM", "O'Brien"), ("FLOOR", "2")]),
        attext_insert("OTHER", 9, &[]),
    ];
    let text = write_attribute_dxf_default(&inserts).expect("DXF");
    let expected = attext_dxf_text(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1015"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "INSERT"),
        (5, "1"),
        (100, "AcDbEntity"),
        (8, "0"),
        (66, "1"),
        (100, "AcDbBlockReference"),
        (2, "TITLE"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (41, "1.0"),
        (42, "1.0"),
        (43, "1.0"),
        (50, "0.0"),
        (0, "ATTRIB"),
        (100, "AcDbEntity"),
        (100, "AcDbAttribute"),
        (1, "O'Brien"),
        (2, "ROOM"),
        (70, "0"),
        (0, "ATTRIB"),
        (100, "AcDbEntity"),
        (100, "AcDbAttribute"),
        (1, "2"),
        (2, "FLOOR"),
        (70, "0"),
        (0, "SEQEND"),
        (100, "AcDbEntity"),
        (100, "AcDbSequenceEnd"),
        (0, "INSERT"),
        (5, "9"),
        (100, "AcDbEntity"),
        (8, "0"),
        (66, "1"),
        (100, "AcDbBlockReference"),
        (2, "OTHER"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (41, "1.0"),
        (42, "1.0"),
        (43, "1.0"),
        (50, "0.0"),
        (0, "SEQEND"),
        (100, "AcDbEntity"),
        (100, "AcDbSequenceEnd"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);
    assert_eq!(text, expected);
    // The record stream reads back as the bounded DXF subset: SECTION/ENDSEC,
    // then the official INSERT/ATTRIB/SEQEND records and EOF. A single quote is
    // ordinary DXF text and an INSERT with no stored values keeps its block
    // reference record with no ATTRIB.
    let records = attext_dxf_records(&text);
    let kinds: Vec<&str> = records.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(
        kinds,
        vec![
            "SECTION", "ENDSEC", "SECTION", "INSERT", "ATTRIB", "ATTRIB", "SEQEND", "INSERT",
            "SEQEND", "ENDSEC", "EOF"
        ]
    );
    let insert = &records[3].1;
    assert_eq!(attext_dxf_group(insert, 5).as_deref(), Some("1"));
    assert_eq!(attext_dxf_group(insert, 8).as_deref(), Some("0"));
    assert_eq!(attext_dxf_group(insert, 66).as_deref(), Some("1"));
    assert_eq!(attext_dxf_group(insert, 2).as_deref(), Some("TITLE"));
    let attrib = &records[4].1;
    assert_eq!(attext_dxf_group(attrib, 1).as_deref(), Some("O'Brien"));
    assert_eq!(attext_dxf_group(attrib, 2).as_deref(), Some("ROOM"));
    assert_eq!(attext_dxf_group(attrib, 70).as_deref(), Some("0"));
}

#[test]
fn attext_dxf_rejects_non_finite_block_properties_and_line_breaks() {
    let mut bad = attext_insert("TITLE", 1, &[("ROOM", "A1")]);
    bad.insertion = [f64::NAN, 0.0, 0.0];
    let error = write_attribute_dxf_default(&[bad]).expect_err("non-finite insertion");
    assert!(error.contains("attext.value"), "{error}");
    let mut bad_layer = attext_insert("TITLE", 1, &[("ROOM", "A1")]);
    bad_layer.layer = "line1\nline2".into();
    let error = write_attribute_dxf_default(&[bad_layer]).expect_err("line break");
    assert!(error.contains("attext.value"), "{error}");
    let bad_tag = attext_insert("TITLE", 1, &[("ROOM\nX", "A1")]);
    let error = write_attribute_dxf_default(&[bad_tag]).expect_err("tag line break");
    assert!(error.contains("attext.value"), "{error}");
}

#[test]
fn attext_dxf_with_template_orders_attrib_records_and_applies_the_fill_rule() {
    let template = parse_attribute_extract_template(
        "BL:NAME C010000\nROOM C005000\nBL:NUMBER N003000\nFLOOR N004001\nNOTE C004000\n\
         PRICE N006002\n",
        "t",
    )
    .expect("template");
    let inserts = vec![attext_insert(
        "TITLE",
        1,
        &[("ROOM", "O'Brien"), ("FLOOR", "2.5")],
    )];
    let text = write_attribute_extraction(AttributeExtractFormat::Dxf, &template, &inserts)
        .expect("template DXF");
    let records = attext_dxf_records(&text);
    let kinds: Vec<&str> = records.iter().map(|(kind, _)| kind.as_str()).collect();
    assert_eq!(
        kinds,
        vec![
            "SECTION", "ENDSEC", "SECTION", "INSERT", "ATTRIB", "ATTRIB", "ATTRIB", "ATTRIB",
            "SEQEND", "ENDSEC", "EOF"
        ]
    );
    let attribs: Vec<(String, String)> = records
        .iter()
        .filter(|(kind, _)| kind.as_str() == "ATTRIB")
        .map(|(_, pairs)| {
            (
                attext_dxf_group(pairs, 2).expect("tag"),
                attext_dxf_group(pairs, 1).expect("value"),
            )
        })
        .collect();
    assert_eq!(
        attribs,
        vec![
            ("ROOM".to_string(), "O'Brien".to_string()),
            ("FLOOR".to_string(), "2.5".to_string()),
            ("NOTE".to_string(), String::new()),
            ("PRICE".to_string(), "0.00".to_string()),
        ],
        "attribute-tag template fields only, in template order; BL: fields add no ATTRIB"
    );
    // A non-numeric value for an N template field is refused for DXF too.
    let error = write_attribute_extraction(
        AttributeExtractFormat::Dxf,
        &template,
        &[attext_insert("TITLE", 1, &[("FLOOR", "abc")])],
    )
    .expect_err("not a number");
    assert!(error.contains("attext.value"), "{error}");
}

#[test]
fn attext_cdf_sdf_templates_mix_bl_fields_and_tags_in_template_order() {
    let template = parse_attribute_extract_template(
        "BL:NAME C008000\nROOM C005000\nBL:NUMBER N003000\nBL:X N008003\nBL:ORIENT N008003\n\
         BL:HANDLE C008000\nFLOOR N004001\n",
        "t",
    )
    .expect("template");
    let mut insert = attext_insert("TITLE", 1, &[("ROOM", "A1"), ("FLOOR", "2.5")]);
    insert.handle = "1A".into();
    insert.insertion = [10.0, 20.0, 30.0];
    insert.rotation = 90.0;
    insert.scale = [2.0, 3.0, 4.0];
    assert_eq!(
        write_attribute_extraction(AttributeExtractFormat::Cdf, &template, &[insert.clone()])
            .unwrap(),
        "'TITLE', 'A1', 1, 10.000, 90.000, '1A', 2.5\r\n"
    );
    assert_eq!(
        write_attribute_extraction(AttributeExtractFormat::Sdf, &template, &[insert]).unwrap(),
        format!(
            "{:<8}{:<5}{:>3}{:>8}{:>8}{:<8}{:>4}\r\n",
            "TITLE", "A1", "1", "10.000", "90.000", "1A", "2.5"
        )
    );
    // The remaining official numeric block fields read the derived properties.
    let all = parse_attribute_extract_template(
        "BL:Y N008003\nBL:Z N008003\nBL:LEVEL N003000\nBL:XSCALE N006002\n\
         BL:YSCALE N006002\nBL:ZSCALE N006002\nBL:XEXTRUDE N006003\n\
         BL:YEXTRUDE N006003\nBL:ZEXTRUDE N006003\nBL:LAYER C008000\nROOM C005000\n",
        "t",
    )
    .expect("template");
    let mut insert = attext_insert("TITLE", 1, &[("ROOM", "A1")]);
    insert.layer = "WALLS".into();
    insert.insertion = [10.0, 20.0, 30.0];
    insert.scale = [2.0, 3.0, 4.0];
    insert.extrusion = [0.0, 0.0, 1.0];
    assert_eq!(
        write_attribute_extraction(AttributeExtractFormat::Cdf, &all, &[insert]).unwrap(),
        "20.000, 30.000, 1, 2.00, 3.00, 4.00, 0.000, 0.000, 1.000, 'WALLS', 'A1'\r\n"
    );
}

#[test]
fn attext_block_properties_derive_insertion_rotation_scale_and_extrusion() {
    use cad_domain::{Point3, Transform3, WorldAxis};
    let rotation = Transform3::rotation_axis(
        WorldAxis::Z,
        std::f64::consts::FRAC_PI_2,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let placed = Transform3::translation(Point3 {
        x: 10.0,
        y: 20.0,
        z: 30.0,
    })
    .matrix_mul(&rotation.matrix_mul(&Transform3::scale(2.0)));
    let properties = attribute_extract_block_properties(&placed);
    assert_eq!(properties.insertion, [10.0, 20.0, 30.0]);
    assert!(
        (properties.rotation - 90.0).abs() < 1e-9,
        "rotation {}",
        properties.rotation
    );
    assert_eq!(properties.scale, [2.0, 2.0, 2.0]);
    assert!(properties.extrusion[0].abs() < 1e-12);
    assert!(properties.extrusion[1].abs() < 1e-12);
    assert!((properties.extrusion[2] - 1.0).abs() < 1e-12);
    // Identity: origin insertion, zero rotation, unit scales, +Z normal.
    let identity = attribute_extract_block_properties(&Transform3::identity());
    assert_eq!(identity.insertion, [0.0, 0.0, 0.0]);
    assert_eq!(identity.rotation, 0.0);
    assert_eq!(identity.scale, [1.0, 1.0, 1.0]);
    assert_eq!(identity.extrusion, [0.0, 0.0, 1.0]);
}

#[test]
fn attext_dxf_extraction_writes_the_bounded_dxf_subset_and_is_read_only() {
    let dir = temp_dir("attext-dxf");
    let out = dir.join("out.dxf");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "1")]],
    );
    select(&session, &ids);
    let before = revision(&session);
    let undo_before = attext_can_undo(&session);
    session
        .command(&format!("ATTEXT {} DXF", out.display()))
        .expect("template-free DXF extraction");
    assert_eq!(revision(&session), before, "DXF extraction is read-only");
    assert_eq!(attext_can_undo(&session), undo_before, "no undo entry");
    let text = std::fs::read_to_string(&out).expect("DXF file");
    let handle = ids[0].0.to_string();
    let expected = attext_dxf_text(&[
        (0, "SECTION"),
        (2, "HEADER"),
        (9, "$ACADVER"),
        (1, "AC1015"),
        (0, "ENDSEC"),
        (0, "SECTION"),
        (2, "ENTITIES"),
        (0, "INSERT"),
        (5, handle.as_str()),
        (100, "AcDbEntity"),
        (8, "0"),
        (66, "1"),
        (100, "AcDbBlockReference"),
        (2, "TITLE"),
        (10, "0.0"),
        (20, "0.0"),
        (30, "0.0"),
        (41, "1.0"),
        (42, "1.0"),
        (43, "1.0"),
        (50, "0.0"),
        (0, "ATTRIB"),
        (100, "AcDbEntity"),
        (100, "AcDbAttribute"),
        (1, "A1"),
        (2, "ROOM"),
        (70, "0"),
        (0, "ATTRIB"),
        (100, "AcDbEntity"),
        (100, "AcDbAttribute"),
        (1, "1"),
        (2, "FLOOR"),
        (70, "0"),
        (0, "SEQEND"),
        (100, "AcDbEntity"),
        (100, "AcDbSequenceEnd"),
        (0, "ENDSEC"),
        (0, "EOF"),
    ]);
    assert_eq!(text, expected);
    let records = attext_dxf_records(&text);
    assert_eq!(
        records
            .iter()
            .map(|(kind, _)| kind.as_str())
            .collect::<Vec<_>>(),
        vec![
            "SECTION", "ENDSEC", "SECTION", "INSERT", "ATTRIB", "ATTRIB", "SEQEND", "ENDSEC", "EOF"
        ]
    );
}

#[test]
fn attext_dxf_with_template_writes_template_ordered_attribs_and_bl_fields() {
    let dir = temp_dir("attext-dxf-template");
    let out = dir.join("out.dxf");
    let template = attext_template(
        &dir,
        "fields.txt",
        "BL:NAME C010000\nROOM C005000\nBL:NUMBER N003000\nBL:X N010003\nFLOOR N004001\n\
         NOTE C004000\n",
    );
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "2.5")]],
    );
    select(&session, &ids);
    let before = revision(&session);
    session
        .command(&format!(
            "ATTEXT {} dxf template {}",
            out.display(),
            template.display()
        ))
        .expect("DXF template extraction");
    assert_eq!(revision(&session), before);
    let text = std::fs::read_to_string(&out).unwrap();
    let records = attext_dxf_records(&text);
    let attribs: Vec<(String, String)> = records
        .iter()
        .filter(|(kind, _)| kind.as_str() == "ATTRIB")
        .map(|(_, pairs)| {
            (
                attext_dxf_group(pairs, 2).expect("tag"),
                attext_dxf_group(pairs, 1).expect("value"),
            )
        })
        .collect();
    assert_eq!(
        attribs,
        vec![
            ("ROOM".to_string(), "A1".to_string()),
            ("FLOOR".to_string(), "2.5".to_string()),
            ("NOTE".to_string(), String::new()),
        ],
        "BL:NAME, BL:NUMBER and BL:X add no ATTRIB; attribute-tag fields keep template order \
         with the fill rule"
    );
    let insert = records
        .iter()
        .find(|(kind, _)| kind.as_str() == "INSERT")
        .map(|(_, pairs)| pairs)
        .expect("the INSERT record");
    assert_eq!(
        attext_dxf_group(insert, 5),
        Some(ids[0].0.to_string()),
        "no stored source handle: group 5 is the decimal entity id"
    );
    assert_eq!(attext_dxf_group(insert, 2).as_deref(), Some("TITLE"));
}

#[test]
fn attext_dxf_with_template_ignores_cdf_delimiter_directives() {
    // R63: `C:QUOTE` / `C:DELIM` are CDF-only template records. DXF has no
    // quote character or field delimiter, so the same template produces the
    // same evidence regardless of the directives and never refuses a value for
    // containing the custom quote/delimiter character.
    let dir = temp_dir("attext-dxf-directives");
    let plain = attext_template(&dir, "plain.txt", "ROOM C020000\nFLOOR N004001\n");
    let directed = attext_template(
        &dir,
        "directed.txt",
        "C:QUOTE \"\nC:DELIM ;\nROOM C020000\nFLOOR N004001\n",
    );
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A;1 'q' \"x\""), ("FLOOR", "2.5")]],
    );
    select(&session, &ids);
    let plain_out = dir.join("plain.dxf");
    let directed_out = dir.join("directed.dxf");
    for (template, target) in [(plain, plain_out.clone()), (directed, directed_out.clone())] {
        session
            .command(&format!(
                "ATTEXT {} DXF TEMPLATE {}",
                target.display(),
                template.display()
            ))
            .expect("DXF extraction ignores the CDF quote/delimiter directives");
    }
    let plain_text = std::fs::read_to_string(&plain_out).unwrap();
    let directed_text = std::fs::read_to_string(&directed_out).unwrap();
    assert_eq!(directed_text, plain_text);
    let records = attext_dxf_records(&directed_text);
    let attribs: Vec<(String, String)> = records
        .iter()
        .filter(|(kind, _)| kind.as_str() == "ATTRIB")
        .map(|(_, pairs)| {
            (
                attext_dxf_group(pairs, 2).expect("tag"),
                attext_dxf_group(pairs, 1).expect("value"),
            )
        })
        .collect();
    assert_eq!(
        attribs,
        vec![
            ("ROOM".to_string(), "A;1 'q' \"x\"".to_string()),
            ("FLOOR".to_string(), "2.5".to_string()),
        ]
    );
}

#[test]
fn attext_dxf_refusals_leave_no_file() {
    let dir = temp_dir("attext-dxf-refusals");
    let out = dir.join("out.dxf");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A1")]]);
    let error = session
        .command(&format!("ATTEXT {} DXF", out.display()))
        .expect_err("no selection");
    assert!(error.contains("attext.no_selection"), "{error}");
    assert!(!out.exists());
    select(&session, &ids);
    // A template-free DXF selection without any stored value is attext.empty.
    let (empty, empty_ids) = session_with_inserts(Rc::new(NativeFiles), &[Vec::new()]);
    select(&empty, &empty_ids);
    let error = empty
        .command(&format!("ATTEXT {} DXF", out.display()))
        .expect_err("no stored values");
    assert!(error.contains("attext.empty"), "{error}");
    assert!(!out.exists());
    // A bad template refuses DXF by name before the write.
    let bad = attext_template(&dir, "bad-dxf.txt", "BL:NAME C040000\n");
    let error = session
        .command(&format!(
            "ATTEXT {} DXF TEMPLATE {}",
            out.display(),
            bad.display()
        ))
        .expect_err("a BL:-only template has no attribute tag field");
    assert!(error.contains("attext.template"), "{error}");
    assert!(!out.exists());
    let bad = attext_template(&dir, "bad-field.txt", "BL:X C010000\nROOM C005000\n");
    let error = session
        .command(&format!(
            "ATTEXT {} DXF TEMPLATE {}",
            out.display(),
            bad.display()
        ))
        .expect_err("BL:X is numeric");
    assert!(error.contains("attext.template"), "{error}");
    assert!(!out.exists());
}
