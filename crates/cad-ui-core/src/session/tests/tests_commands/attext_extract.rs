use crate::session::commands::{
    attribute_extract_block_properties, parse_attribute_extract_template,
    parse_attribute_extraction_argument, typed_command_argument, write_attribute_cdf_default,
    write_attribute_dxf_default, write_attribute_extraction, AttributeExtractField,
    AttributeExtractFieldKind, AttributeExtractFormat, AttributeExtractInsert, ATTEXT_SELECTOR,
    DASH_EATTEXT_SELECTOR, EATTEXT_SELECTOR,
};

fn attext_can_undo(session: &CadSession) -> bool {
    let controller = session.core.controller.borrow();
    controller.application.can_undo(&controller.document_id)
}

fn attext_template(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, text).expect("write the template fixture");
    path
}

fn attext_insert(block: &str, entity: u128, values: &[(&str, &str)]) -> AttributeExtractInsert {
    AttributeExtractInsert {
        block: block.into(),
        entity,
        handle: entity.to_string(),
        layer: "0".into(),
        level: 1,
        insertion: [0.0, 0.0, 0.0],
        rotation: 0.0,
        scale: [1.0, 1.0, 1.0],
        extrusion: [0.0, 0.0, 1.0],
        attributes: values
            .iter()
            .map(|(tag, value)| (tag.to_string(), value.to_string()))
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Pure grammar / template / writer contracts.
// ---------------------------------------------------------------------------

#[test]
fn attext_parse_accepts_the_documented_grammar_and_refuses_by_name() {
    let request = parse_attribute_extraction_argument("out.cdf").expect("default CDF");
    assert_eq!(request.path, "out.cdf");
    assert_eq!(request.format, AttributeExtractFormat::Cdf);
    assert_eq!(request.template, None);
    assert_eq!(request.format.label(), "CDF");

    let request =
        parse_attribute_extraction_argument("out.sdf sdf TEMPLATE C:\\T\\tpl.txt").expect("SDF");
    assert_eq!(request.format, AttributeExtractFormat::Sdf);
    assert_eq!(request.template.as_deref(), Some("C:\\T\\tpl.txt"));

    // Options in the other order and with mixed-case keywords.
    let request = parse_attribute_extraction_argument(
        "\"C:\\My Folder\\out.cdf\" template \"C:\\T mpl\\tpl.txt\" cdf",
    )
    .expect("quoted paths");
    assert_eq!(request.path, "C:\\My Folder\\out.cdf");
    assert_eq!(request.format, AttributeExtractFormat::Cdf);
    assert_eq!(request.template.as_deref(), Some("C:\\T mpl\\tpl.txt"));

    // DXF is a real format now, without or with a template; the format token
    // wins over the output path's extension.
    let request = parse_attribute_extraction_argument("out.dxf DXF").expect("DXF");
    assert_eq!(request.format, AttributeExtractFormat::Dxf);
    assert_eq!(request.template, None);
    assert_eq!(request.format.label(), "DXF");
    let request = parse_attribute_extraction_argument("out.cdf dxf TEMPLATE tpl.txt")
        .expect("DXF with a template");
    assert_eq!(request.format, AttributeExtractFormat::Dxf);
    assert_eq!(request.template.as_deref(), Some("tpl.txt"));

    for (line, code) in [
        ("", "attext.path"),
        ("\"\"", "attext.path"),
        ("bad\0.cdf", "attext.path"),
        ("out.cdf TEMPLATE", "attext.argument"),
        ("out.cdf CDF SDF", "attext.argument"),
        ("out.cdf TEMPLATE a.txt TEMPLATE b.txt", "attext.argument"),
        ("out.cdf BOGUS", "attext.argument"),
        ("\"unbalanced out.cdf", "attext.argument"),
        ("out.cdf TEMPLATE \"\"", "attext.template"),
        ("out.sdf SDF", "attext.template_required"),
    ] {
        let error = parse_attribute_extraction_argument(line)
            .expect_err(&format!("{line:?} is outside the grammar"));
        assert!(error.starts_with(code), "{line:?}: {error}");
    }
}

#[test]
fn attext_template_parser_reads_the_official_field_format_and_validates_it() {
    let template = parse_attribute_extract_template(
        "ROOM C005000\r\n\r\nFLOOR N003001\r\nPRICE n006002\r\n",
        "tpl.txt",
    )
    .expect("valid template");
    assert_eq!(
        template.fields,
        vec![
            AttributeExtractField {
                tag: "ROOM".into(),
                kind: AttributeExtractFieldKind::Character,
                width: 5,
                decimals: 0,
            },
            AttributeExtractField {
                tag: "FLOOR".into(),
                kind: AttributeExtractFieldKind::Numeric,
                width: 3,
                decimals: 1,
            },
            AttributeExtractField {
                tag: "PRICE".into(),
                kind: AttributeExtractFieldKind::Numeric,
                width: 6,
                decimals: 2,
            },
        ]
    );

    // The bounded BL: block-property fields: the 15 official names with their
    // official kinds; the stored tag is canonical upper-case, and BL: fields
    // mix with attribute tags in template order.
    let mixed = parse_attribute_extract_template(
        "BL:NAME C040000\nROOM C005000\nbl:number N003000\nBL:X N010003\n\
         BL:HANDLE C020000\nBL:LAYER C020000\nBL:LEVEL N003000\nBL:Y N010003\n\
         BL:Z N010003\nBL:ORIENT N010003\nBL:XSCALE N010003\nBL:YSCALE N010003\n\
         BL:ZSCALE N010003\nBL:XEXTRUDE N010003\nBL:YEXTRUDE N010003\n\
         BL:ZEXTRUDE N010003\n",
        "tpl.txt",
    )
    .expect("BL: block fields");
    assert_eq!(mixed.fields.len(), 16);
    assert_eq!(mixed.fields[0].tag, "BL:NAME");
    assert_eq!(mixed.fields[0].kind, AttributeExtractFieldKind::Character);
    assert_eq!(mixed.fields[1].tag, "ROOM");
    assert_eq!(mixed.fields[2].tag, "BL:NUMBER");
    assert_eq!(mixed.fields[3].tag, "BL:X");
    assert_eq!(mixed.fields[4].tag, "BL:HANDLE");
    assert_eq!(mixed.fields[5].tag, "BL:LAYER");
    assert_eq!(mixed.fields[9].tag, "BL:ORIENT");
    assert_eq!(mixed.fields[15].tag, "BL:ZEXTRUDE");

    for text in [
        "",
        "   \n\n",
        "ROOM",
        "ROOM X005000",
        "ROOM C005002",
        "ROOM N003005",
        "ROOM C000000",
        "ROOM C005000 EXTRA",
        "ROOM C005000\nroom C006000",
        "BL:NAME C040000",
        "BL:NAME C040000\nBL:NUMBER N003000",
        "BL:BOGUS C010000\nROOM C005000",
        "BL:NAME N010000\nROOM C005000",
        "BL:NUMBER C010000\nROOM C005000",
        "BL:X C010000\nROOM C005000",
        "BL:NAME C040000\nROOM C005000\nbl:name C040000",
        "C:QUOTE \"",
        "C:DELIM ;",
        "C:QUOTE \"\nROOM C005000",
        "ROOM C00500",
        "\u{feff}ROOM C005000",
    ] {
        let error = parse_attribute_extract_template(text, "tpl.txt")
            .expect_err(&format!("{text:?} is outside the template grammar"));
        assert!(
            error.contains("attext.template: tpl.txt"),
            "{text:?}: {error}"
        );
    }
}

#[test]
fn attext_default_cdf_is_the_attout_value_csv() {
    let inserts = vec![
        attext_insert("TITLE", 7, &[("ROOM", "A,1"), ("FLOOR", "2")]),
        attext_insert("OTHER", 9, &[]),
    ];
    assert_eq!(
        write_attribute_cdf_default(&inserts),
        "block,entity,tag,value\r\nTITLE,7,ROOM,\"A,1\"\r\nTITLE,7,FLOOR,2\r\n"
    );
}

#[test]
fn attext_writers_pin_cdf_and_sdf_bytes_and_refusals() {
    let template =
        parse_attribute_extract_template("ROOM C006000\nFLOOR N004001\nPRICE N006002\n", "t")
            .expect("template");
    let inserts = vec![
        attext_insert("TITLE", 1, &[("ROOM", "A1"), ("FLOOR", "2.5")]),
        attext_insert("TITLE", 2, &[("ROOM", "B1")]),
    ];
    assert_eq!(
        write_attribute_extraction(AttributeExtractFormat::Cdf, &template, &inserts).unwrap(),
        "'A1', 2.5, 0.00\r\n'B1', 0.0, 0.00\r\n"
    );
    assert_eq!(
        write_attribute_extraction(AttributeExtractFormat::Sdf, &template, &inserts).unwrap(),
        format!(
            "{:<6}{:>4}{:>6}\r\n{:<6}{:>4}{:>6}\r\n",
            "A1", "2.5", "0.00", "B1", "0.0", "0.00"
        )
    );
    // Missing-tag fill: a C field is left-padded with spaces in SDF and `''`
    // in CDF; an N field is zero with its decimals.
    let missing =
        parse_attribute_extract_template("NOTE C003000\nFLOOR N003001\n", "t").expect("template");
    assert_eq!(
        write_attribute_extraction(
            AttributeExtractFormat::Cdf,
            &missing,
            &[attext_insert("TITLE", 1, &[])]
        )
        .unwrap(),
        "'', 0.0\r\n"
    );
    assert_eq!(
        write_attribute_extraction(
            AttributeExtractFormat::Sdf,
            &missing,
            &[attext_insert("TITLE", 1, &[])]
        )
        .unwrap(),
        format!("{:<3}{:>3}\r\n", "", "0.0")
    );
    // Non-numeric value in an N field, width overflow in SDF, CR/LF value and
    // a CDF single-quote value are all named refusals with no output.
    let floor = parse_attribute_extract_template("FLOOR N003001\n", "t").unwrap();
    let error = write_attribute_extraction(
        AttributeExtractFormat::Sdf,
        &floor,
        &[attext_insert("TITLE", 1, &[("FLOOR", "abc")])],
    )
    .expect_err("not a number");
    assert!(error.contains("attext.value"), "{error}");
    let room = parse_attribute_extract_template("ROOM C001000\n", "t").unwrap();
    let error = write_attribute_extraction(
        AttributeExtractFormat::Sdf,
        &room,
        &[attext_insert("TITLE", 1, &[("ROOM", "A1")])],
    )
    .expect_err("too wide");
    assert!(error.contains("attext.width"), "{error}");
    let quote = attext_insert("TITLE", 1, &[("ROOM", "O'Brien")]);
    let wide = parse_attribute_extract_template("ROOM C010000\n", "t").unwrap();
    let error = write_attribute_extraction(AttributeExtractFormat::Cdf, &wide, &[quote])
        .expect_err("single quote");
    assert!(error.contains("attext.value"), "{error}");
    let newline = attext_insert("TITLE", 1, &[("ROOM", "line1\nline2")]);
    let wide = parse_attribute_extract_template("ROOM C020000\n", "t").unwrap();
    for format in [
        AttributeExtractFormat::Cdf,
        AttributeExtractFormat::Sdf,
        AttributeExtractFormat::Dxf,
    ] {
        let error =
            write_attribute_extraction(format, &wide, &[newline.clone()]).expect_err("line break");
        assert!(error.contains("attext.value"), "{error}");
    }
}

// ---------------------------------------------------------------------------
// Session contracts: selection, host channel, read-only, Viewer-legal.
// ---------------------------------------------------------------------------

#[test]
fn attext_default_cdf_writes_the_same_bytes_as_attout_and_is_read_only() {
    let dir = temp_dir("attext-default");
    let attout = dir.join("out.csv");
    let attext = dir.join("out.cdf");
    let explicit = dir.join("explicit.cdf");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[
            vec![("ROOM", "A1"), ("FLOOR", "1")],
            vec![("ROOM", "B1"), ("FLOOR", "2")],
        ],
    );
    select(&session, &ids);
    session
        .command(&format!("ATTOUT {}", attout.display()))
        .expect("ATTOUT export");
    let before = revision(&session);
    let undo_before = attext_can_undo(&session);
    session
        .command(&format!("ATTEXT {}", attext.display()))
        .expect("template-free CDF extraction");
    session
        .command(&format!("ATTEXT {} CDF", explicit.display()))
        .expect("explicit CDF extraction");
    assert_eq!(revision(&session), before, "ATTEXT is read-only");
    assert_eq!(attext_can_undo(&session), undo_before, "no undo entry");
    let expected = std::fs::read(&attout).expect("ATTOUT file");
    assert_eq!(std::fs::read(&attext).expect("ATTEXT file"), expected);
    assert_eq!(
        std::fs::read(&explicit).expect("explicit CDF file"),
        expected
    );
    assert_eq!(
        String::from_utf8(expected).unwrap(),
        format!(
            "block,entity,tag,value\r\nTITLE,{},ROOM,A1\r\nTITLE,{},FLOOR,1\r\n\
             TITLE,{},ROOM,B1\r\nTITLE,{},FLOOR,2\r\n",
            ids[0].0, ids[0].0, ids[1].0, ids[1].0
        )
    );
}

#[test]
fn attext_cdf_with_template_writes_one_quoted_record_per_insert_in_template_order() {
    let dir = temp_dir("attext-cdf-template");
    let out = dir.join("out.cdf");
    let template = attext_template(
        &dir,
        "fields.txt",
        "FLOOR N003001\n\nPRICE N006002\nROOM C005000\nNOTE C004000\n",
    );
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[
            vec![("ROOM", "A1"), ("FLOOR", "1")],
            vec![("ROOM", "B1"), ("FLOOR", "2")],
        ],
    );
    select(&session, &ids);
    let before = revision(&session);
    session
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            template.display()
        ))
        .expect("CDF template extraction");
    assert_eq!(revision(&session), before);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        "1.0, 0.00, 'A1', ''\r\n2.0, 0.00, 'B1', ''\r\n"
    );
}

#[test]
fn attext_cdf_keeps_commas_and_double_quotes_inside_single_quoted_character_fields() {
    let dir = temp_dir("attext-cdf-comma");
    let out = dir.join("out.cdf");
    let template = attext_template(&dir, "fields.txt", "ROOM C005000\nFLOOR N004001\n");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A,1"), ("FLOOR", "2.5")]],
    );
    select(&session, &ids);
    session
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            template.display()
        ))
        .expect("CDF extraction");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "'A,1', 2.5\r\n");
}

#[test]
fn attext_sdf_with_template_pads_fixed_width_fields_left_for_text_right_for_numbers() {
    let dir = temp_dir("attext-sdf-template");
    let out = dir.join("out.sdf");
    let template = attext_template(
        &dir,
        "fields.txt",
        "ROOM C006000\nFLOOR N004001\nPRICE N006002\nMISSING C003000\n",
    );
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "2.5")], vec![("ROOM", "B1")]],
    );
    select(&session, &ids);
    let before = revision(&session);
    session
        .command(&format!(
            "ATTEXT {} sdf template {}",
            out.display(),
            template.display()
        ))
        .expect("SDF template extraction");
    assert_eq!(revision(&session), before);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        format!(
            "{:<6}{:>4}{:>6}{:<3}\r\n{:<6}{:>4}{:>6}{:<3}\r\n",
            "A1", "2.5", "0.00", "", "B1", "0.0", "0.00", ""
        )
    );
}

#[test]
fn attext_template_mode_accepts_inserts_without_stored_values() {
    let dir = temp_dir("attext-template-empty");
    let out = dir.join("out.sdf");
    let template = attext_template(&dir, "fields.txt", "ROOM C005000\nFLOOR N003001\n");
    let (session, ids) = session_with_inserts(Rc::new(NativeFiles), &[Vec::new()]);
    select(&session, &ids);
    session
        .command(&format!(
            "ATTEXT {} SDF TEMPLATE {}",
            out.display(),
            template.display()
        ))
        .expect("fill rules still produce one record");
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        format!("{:<5}{:>3}\r\n", "", "0.0")
    );
}

#[test]
fn attext_extraction_is_viewer_legal_and_writes_through_the_host_channel() {
    let dir = temp_dir("attext-viewer");
    let out = dir.join("out.cdf");
    let template = attext_template(&dir, "fields.txt", "ROOM C005000\n");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "1")]],
    );
    select(&session, &ids);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .switch_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let before = revision(&session);
    session
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            template.display()
        ))
        .expect("a read-only extraction is Viewer-legal");
    assert_eq!(revision(&session), before, "Viewer extraction is read-only");
    assert!(!attext_can_undo(&session), "no undo entry");
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "'A1'\r\n");
}

#[test]
fn attext_and_eatttext_spellings_share_the_extraction_lane() {
    let dir = temp_dir("attext-spellings");
    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "1")]],
    );
    select(&session, &ids);
    let mut outputs = Vec::new();
    for (selector, name) in [
        ("ATTEXT", "a.cdf"),
        ("-EATTEXT", "b.cdf"),
        ("EATTEXT", "c.cdf"),
    ] {
        let out = dir.join(name);
        session
            .command(&format!("{selector} {}", out.display()))
            .unwrap_or_else(|error| panic!("{selector}: {error}"));
        outputs.push(std::fs::read_to_string(&out).expect("extraction file"));
    }
    assert_eq!(outputs[0], outputs[1]);
    assert_eq!(outputs[1], outputs[2]);
    // The DXF format is shared by the three spellings too: the files are
    // byte-identical bounded ASCII DXF extraction subsets.
    let mut dxf_outputs = Vec::new();
    for (selector, name) in [
        ("ATTEXT", "a.dxf"),
        ("-EATTEXT", "b.dxf"),
        ("EATTEXT", "c.dxf"),
    ] {
        let out = dir.join(name);
        session
            .command(&format!("{selector} {} DXF", out.display()))
            .unwrap_or_else(|error| panic!("{selector} DXF: {error}"));
        dxf_outputs.push(std::fs::read_to_string(&out).expect("DXF extraction file"));
    }
    assert_eq!(dxf_outputs[0], dxf_outputs[1]);
    assert_eq!(dxf_outputs[1], dxf_outputs[2]);
    assert_eq!(
        dxf_outputs[0].matches("\r\n  0\r\nINSERT\r\n").count(),
        1,
        "one INSERT record for the one selected INSERT"
    );
    assert!(dxf_outputs[0].ends_with("  0\r\nENDSEC\r\n  0\r\nEOF\r\n"));
    // A bare selector carries no destination path: the application answers its
    // stable `needs_path` fallback.
    for (selector, code) in [
        ("ATTEXT", "attext.needs_path"),
        ("-EATTEXT", "-eatttext.needs_path"),
        ("EATTEXT", "eatttext.needs_path"),
    ] {
        let error = session
            .command(selector)
            .expect_err("a bare extraction needs a destination path");
        assert!(error.contains(code), "{selector}: {error}");
    }
    for selector in [ATTEXT_SELECTOR, DASH_EATTEXT_SELECTOR, EATTEXT_SELECTOR] {
        assert!(crate::session::commands::ARGUMENT_SELECTORS.contains(&selector));
        assert!(crate::session::commands::COMMAND_TABLE
            .iter()
            .any(|(name, _)| *name == selector));
        let line = format!("{selector} values.cdf");
        let (split, argument) = typed_command_argument(&line).expect("argument selector");
        assert_eq!(split, selector);
        assert_eq!(argument, "values.cdf");
    }
    assert!(!crate::session::commands::ARGUMENT_SELECTORS.contains(&"-ATTEXT"));
}

#[test]
fn attext_browser_runtime_and_bad_templates_refuse_with_zero_write() {
    let dir = temp_dir("attext-refusals");
    let out = dir.join("out.cdf");
    // Browser carrier: no filesystem for the template read or output write.
    let (browser, ids) = session_with_inserts(
        Rc::new(BrowserFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "1")]],
    );
    select(&browser, &ids);
    let error = browser
        .command(&format!("ATTEXT {}", out.display()))
        .expect_err("no filesystem");
    assert!(error.contains("unsupported-runtime: attext"), "{error}");
    assert!(!out.exists());
    let error = browser
        .command(&format!("ATTEXT {} DXF", out.display()))
        .expect_err("no filesystem for DXF either");
    assert!(error.contains("unsupported-runtime: attext"), "{error}");
    assert!(!out.exists());
    let template = attext_template(&dir, "fields.txt", "ROOM C005000\n");
    let error = browser
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            template.display()
        ))
        .expect_err("no filesystem for the template read either");
    assert!(error.contains("unsupported-runtime: attext"), "{error}");
    assert!(!out.exists());

    let (session, ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "1")]],
    );
    select(&session, &ids);
    let before = revision(&session);
    let missing = dir.join("missing-template.txt");
    let error = session
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            missing.display()
        ))
        .expect_err("missing template");
    assert!(error.contains("attext.template_read_failed"), "{error}");
    assert!(!out.exists());
    let binary = dir.join("binary.txt");
    std::fs::write(&binary, [0xffu8, 0xfe]).expect("write non-UTF-8 fixture");
    let error = session
        .command(&format!(
            "ATTEXT {} CDF TEMPLATE {}",
            out.display(),
            binary.display()
        ))
        .expect_err("non-UTF-8 template");
    assert!(error.contains("attext.template"), "{error}");
    assert!(!out.exists());
    for (label, content) in [
        ("empty", ""),
        ("tag-only", "ROOM\n"),
        ("bad-type", "ROOM X005000\n"),
        ("char-decimals", "ROOM C005002\n"),
        ("width-small", "ROOM N003005\n"),
        ("zero-width", "ROOM C000000\n"),
        ("duplicate", "ROOM C005000\nroom C006000\n"),
        ("block-only", "BL:NAME C040000\n"),
        ("block-unknown", "BL:BOGUS C010000\nROOM C005000\n"),
        ("block-kind", "BL:NAME N010000\nROOM C005000\n"),
        ("delimiter", "C:QUOTE \"\n"),
    ] {
        let bad = attext_template(&dir, &format!("bad-{label}.txt"), content);
        let error = session
            .command(&format!(
                "ATTEXT {} CDF TEMPLATE {}",
                out.display(),
                bad.display()
            ))
            .expect_err(label);
        assert!(error.contains("attext.template"), "{label}: {error}");
        assert!(!out.exists(), "{label} writes nothing");
    }
    // Value/width refusals and the argument/selection refusals leave no file.
    let numeric = attext_template(&dir, "numeric.txt", "FLOOR N003001\n");
    let (bad_value, bad_value_ids) = session_with_inserts(
        Rc::new(NativeFiles),
        &[vec![("ROOM", "A1"), ("FLOOR", "abc")]],
    );
    select(&bad_value, &bad_value_ids);
    let error = bad_value
        .command(&format!(
            "ATTEXT {} SDF TEMPLATE {}",
            out.display(),
            numeric.display()
        ))
        .expect_err("non-numeric N field");
    assert!(error.contains("attext.value"), "{error}");
    assert!(!out.exists());
    let narrow = attext_template(&dir, "narrow.txt", "ROOM C001000\n");
    let error = session
        .command(&format!(
            "ATTEXT {} SDF TEMPLATE {}",
            out.display(),
            narrow.display()
        ))
        .expect_err("SDF field overflow");
    assert!(error.contains("attext.width"), "{error}");
    assert!(!out.exists());
    let error = session
        .command(&format!("ATTEXT {} SDF", out.display()))
        .expect_err("SDF needs a template");
    assert!(error.contains("attext.template_required"), "{error}");
    assert!(!out.exists());
    for (line, code) in [
        (
            format!("ATTEXT {} CDF SDF", out.display()),
            "attext.argument",
        ),
        (
            format!("ATTEXT {} TEMPLATE", out.display()),
            "attext.argument",
        ),
        (format!("ATTEXT {} BOGUS", out.display()), "attext.argument"),
        ("ATTEXT \"unbalanced".to_string(), "attext.argument"),
        ("ATTEXT bad\0.cdf".to_string(), "attext.path"),
        (
            format!("ATTEXT {} TEMPLATE \"\"", out.display()),
            "attext.template",
        ),
    ] {
        let error = session.command(&line).expect_err(&line);
        assert!(error.contains(code), "{line}: {error}");
    }
    // Selection rules mirror ATTOUT: empty, non-INSERT, no stored values.
    let (empty, empty_ids) = session_with_inserts(Rc::new(NativeFiles), &[vec![("ROOM", "A")]]);
    let error = empty
        .command(&format!("ATTEXT {}", out.display()))
        .expect_err("no selection");
    assert!(error.contains("attext.no_selection"), "{error}");
    assert!(!out.exists());
    select(&empty, &[EntityId(11)]);
    let error = empty
        .command(&format!("ATTEXT {}", out.display()))
        .expect_err("an ATTDEF is not an INSERT");
    assert!(error.contains("attext.not_insert"), "{error}");
    assert!(!out.exists());
    let (no_values, no_value_ids) = session_with_inserts(Rc::new(NativeFiles), &[Vec::new()]);
    select(&no_values, &no_value_ids);
    let error = no_values
        .command(&format!("ATTEXT {}", out.display()))
        .expect_err("no values");
    assert!(error.contains("attext.empty"), "{error}");
    assert!(!out.exists());
    assert_eq!(revision(&session), before, "every refusal is zero-write");
    assert!(!attext_can_undo(&session), "no undo entry");
    let _ = empty_ids;
}
