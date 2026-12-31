//! Document-level current plot style export (`$CEPSNTYPE` / `$CEPSNID` /
//! `$PSTYLEMODE`) and the import → export → import equivalence.
//!
//! Writer + our reader agreement is **internal consistency**, not third-party
//! compatibility: the exports are read back by the same acadrust reader.

use super::*;

fn db_with_plot_style(style: cad_db::DocumentPlotStyle) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_plot_style(style).unwrap();
    builder.finish().unwrap()
}

fn named_style(name: &str) -> cad_db::DocumentPlotStyle {
    cad_db::DocumentPlotStyle {
        mode: cad_db::PlotStyleMode::Named,
        current: cad_db::CurrentPlotStyle::Named { name: name.into() },
    }
}

fn has_header_variable(bytes: &[u8], name: &str) -> bool {
    dxf_pairs(bytes)
        .iter()
        .any(|(code, value)| *code == 9 && value == name)
}

/// The ACAD_PLOTSTYLENAME dictionary of a re-read document: the DXF reader
/// leaves the header field unset, so fall back to the root named-objects
/// dictionary's entry.
fn plotstyle_dictionary(acad: &acadrust::CadDocument) -> acadrust::Handle {
    let declared = acad.header.acad_plotstylename_dict_handle;
    if !declared.is_null() {
        return declared;
    }
    acad.named_objects_dictionary()
        .and_then(|root| root.get("ACAD_PLOTSTYLENAME"))
        .expect("the root dictionary names ACAD_PLOTSTYLENAME")
}

#[test]
fn an_ordinary_document_writes_the_default_plot_style_header() {
    let db = db_with_plot_style(cad_db::DocumentPlotStyle::default());
    let (bytes, report) = export_db(&db);
    assert_eq!(
        header_variable_pairs(&bytes, "$CEPSNTYPE"),
        vec![(380, "0".to_string())],
        "the default current plot style stays ByLayer"
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$PSTYLEMODE"),
        vec![(290, "1".to_string())],
        "the default plot style mode stays color-dependent"
    );
    assert!(
        !has_header_variable(&bytes, "$CEPSNID"),
        "a ByLayer current style writes no $CEPSNID"
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.contains("plot_style")),
        "a default header carries no loss note: {:?}",
        report.notes.iter().map(|n| &n.code).collect::<Vec<_>>()
    );
}

#[test]
fn a_named_current_plot_style_is_written_and_round_trips() {
    let style = named_style("StyleA");
    let db = db_with_plot_style(style.clone());
    let (bytes, report) = export_db(&db);

    assert_eq!(
        header_variable_pairs(&bytes, "$CEPSNTYPE"),
        vec![(380, "3".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$PSTYLEMODE"),
        vec![(290, "0".to_string())]
    );
    let cepsnid = header_variable_pairs(&bytes, "$CEPSNID");
    assert_eq!(cepsnid.len(), 1);
    assert_eq!(cepsnid[0].0, 390);
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.current_plot_style_not_written"),
        "a written named style is not a loss"
    );

    // The written handle names a PlaceHolder that the output document's
    // ACAD_PLOTSTYLENAME dictionary maps to "StyleA".
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    assert_eq!(acad.header.current_plotstyle_type, 3);
    assert!(!acad.header.plotstyle_mode, "AC1024-style named mode is 0");
    let handle = acad.header.current_plotstyle_handle;
    assert!(
        matches!(
            acad.objects.get(&handle),
            Some(acadrust::objects::ObjectType::PlaceHolder(_))
        ),
        "the exported $CEPSNID points at a PlaceHolder object"
    );
    let dictionary = plotstyle_dictionary(&acad);
    let entry = match acad.objects.get(&dictionary) {
        Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => dict
            .entries
            .iter()
            .find(|(name, entry)| name.as_str() == "StyleA" && *entry == handle)
            .is_some(),
        _ => false,
    };
    assert!(
        entry,
        "the ACAD_PLOTSTYLENAME dictionary maps StyleA to the handle"
    );

    // import → export → import is equivalent on the current plot style.
    let reopened = import_bytes(&bytes);
    assert_eq!(reopened.plot_style(), &style);
    let (again, _) = export_db(&reopened);
    let twice = import_bytes(&again);
    assert_eq!(twice.plot_style(), &style);
}

#[test]
fn a_dictionary_default_plot_style_round_trips() {
    let style = cad_db::DocumentPlotStyle {
        mode: cad_db::PlotStyleMode::Named,
        current: cad_db::CurrentPlotStyle::DictionaryDefault {
            name: "Custom".into(),
        },
    };
    let db = db_with_plot_style(style.clone());
    let (bytes, _) = export_db(&db);
    assert_eq!(
        header_variable_pairs(&bytes, "$CEPSNTYPE"),
        vec![(380, "2".to_string())]
    );
    assert!(
        !has_header_variable(&bytes, "$CEPSNID"),
        "a dictionary-default selection writes no handle"
    );
    // The output dictionary's default now names Custom.
    let acad = DxfReader::from_reader(Cursor::new(bytes.clone()))
        .expect("reader")
        .read()
        .expect("the export re-reads");
    let dictionary = plotstyle_dictionary(&acad);
    let is_default = match acad.objects.get(&dictionary) {
        Some(acadrust::objects::ObjectType::DictionaryWithDefault(dict)) => dict
            .entries
            .iter()
            .any(|(name, handle)| name.as_str() == "Custom" && *handle == dict.default_handle),
        _ => false,
    };
    assert!(is_default, "Custom is the dictionary default in the output");
    let reopened = import_bytes(&bytes);
    assert_eq!(reopened.plot_style(), &style);
}

#[test]
fn the_by_block_and_named_mode_selections_round_trip() {
    let cases = [
        cad_db::DocumentPlotStyle {
            mode: cad_db::PlotStyleMode::ColorDependent,
            current: cad_db::CurrentPlotStyle::ByBlock,
        },
        cad_db::DocumentPlotStyle {
            mode: cad_db::PlotStyleMode::Named,
            current: cad_db::CurrentPlotStyle::ByLayer,
        },
    ];
    for style in cases {
        let db = db_with_plot_style(style.clone());
        let (bytes, _) = export_db(&db);
        let expected_mode = if style.mode == cad_db::PlotStyleMode::Named {
            "0"
        } else {
            "1"
        };
        assert_eq!(
            header_variable_pairs(&bytes, "$PSTYLEMODE"),
            vec![(290, expected_mode.to_string())],
            "{style:?}"
        );
        let expected_type = match style.current {
            cad_db::CurrentPlotStyle::ByLayer => "0",
            cad_db::CurrentPlotStyle::ByBlock => "1",
            _ => unreachable!(),
        };
        assert_eq!(
            header_variable_pairs(&bytes, "$CEPSNTYPE"),
            vec![(380, expected_type.to_string())],
            "{style:?}"
        );
        assert!(!has_header_variable(&bytes, "$CEPSNID"));
        let reopened = import_bytes(&bytes);
        assert_eq!(reopened.plot_style(), &style);
    }
}

#[test]
fn a_named_current_plot_style_survives_a_dwg_round_trip() {
    let style = named_style("StyleA");
    let db = db_with_plot_style(style.clone());
    let (bytes, _) = export_db_format(&db, ExportFormat::Dwg);
    let reopened = import_bytes(&bytes);
    assert_eq!(reopened.plot_style(), &style);
}
