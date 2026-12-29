
#[test]
fn text_styles_project_the_table_and_resource_keys() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: cad_domain::StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: cad_domain::StyleId(1),
            name: "Title".into(),
            resource_keys: vec!["fonts/noto-sans.ttf".into(), "fonts/noto-bold.ttf".into()],
        })
        .unwrap();
    // The extra fields are stored beside the row; the projection must carry them
    // verbatim (and default the row that has none).
    builder
        .set_style_attributes(
            cad_domain::StyleId(1),
            cad_db::StyleAttributes {
                font_name: Some("romans.shx".into()),
                font_style: Some("Bold".into()),
                big_font: Some("bigfont.shx".into()),
                height: 2.5,
                width_factor: 0.8,
                oblique_angle: 12.0,
                backwards: true,
                upside_down: false,
                vertical: true,
                annotative: true,
                match_orientation: true,
            },
        )
        .unwrap();
    let drawing = builder.finish().expect("text-style fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = std::sync::Arc::new(drawing);
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.text_styles.len(), 2, "one row per STYLE entry");
    assert_eq!(status.text_styles[0].name, "Standard");
    assert!(status.text_styles[0].resource_keys.is_empty());
    assert_eq!(status.text_styles[1].name, "Title");
    assert_eq!(
        status.text_styles[1].resource_keys,
        vec!["fonts/noto-sans.ttf", "fonts/noto-bold.ttf"]
    );
    // A row that stores no extra fields projects the documented defaults.
    assert_eq!(status.text_styles[0].font_name, None);
    assert_eq!(status.text_styles[0].height, 0.0);
    assert_eq!(status.text_styles[0].width_factor, 1.0);
    assert!(!status.text_styles[0].use_big_font);
    // The stored row projects every field verbatim.
    let title = &status.text_styles[1];
    assert_eq!(title.font_name.as_deref(), Some("romans.shx"));
    assert_eq!(title.font_style.as_deref(), Some("Bold"));
    assert_eq!(title.big_font.as_deref(), Some("bigfont.shx"));
    assert!(title.use_big_font);
    assert_eq!(title.height, 2.5);
    assert_eq!(title.width_factor, 0.8);
    assert_eq!(title.oblique_angle, 12.0);
    assert!(title.backwards);
    assert!(!title.upside_down);
    assert!(title.vertical);
    assert!(title.annotative);
    assert!(title.match_orientation);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["textStyles"][1]["name"], "Title");
    assert_eq!(
        value["textStyles"][1]["resourceKeys"][1],
        "fonts/noto-bold.ttf"
    );
    assert_eq!(value["textStyles"][1]["fontName"], "romans.shx");
    assert_eq!(value["textStyles"][1]["bigFont"], "bigfont.shx");
    assert_eq!(value["textStyles"][1]["useBigFont"], true);
    assert_eq!(value["textStyles"][1]["widthFactor"], 0.8);
    assert_eq!(value["textStyles"][1]["obliqueAngle"], 12.0);
    assert_eq!(value["textStyles"][1]["matchOrientation"], true);
    assert_eq!(value["textStyles"][0]["fontName"], serde_json::Value::Null);
}

#[test]
fn multiline_styles_project_the_session_store_and_current_flag() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("MLSTYLE SET Wall 2.5")
        .expect("MLSTYLE SET stores a session style");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.multiline_styles.len(), 2);
    let standard = status
        .multiline_styles
        .iter()
        .find(|row| row.name == "STANDARD")
        .expect("the default STANDARD row");
    assert_eq!(standard.spacing, 1.0);
    assert!(!standard.current);
    let wall = status
        .multiline_styles
        .iter()
        .find(|row| row.name == "Wall")
        .expect("the named row keeps its spelling");
    assert_eq!(wall.spacing, 2.5);
    assert!(wall.current);

    let value = serde_json::to_value(&status).unwrap();
    let rows = value["multilineStyles"]
        .as_array()
        .expect("camelCase array");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["name"], "Wall");
    assert_eq!(rows[1]["spacing"], 2.5);
    assert_eq!(rows[1]["current"], true);
}

#[test]
fn runtime_aliases_project_the_validated_runtime_table_into_cad_status() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("ALIASEDIT ADD QQ FIT")
        .expect("ALIASEDIT ADD persists the runtime row");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.runtime_aliases.len(), 1);
    assert_eq!(status.runtime_aliases[0].alias, "QQ");
    assert_eq!(status.runtime_aliases[0].command, "FIT");
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["runtimeAliases"][0]["alias"], "QQ");
    assert_eq!(value["runtimeAliases"][0]["command"], "FIT");

    session
        .command("ALIASEDIT REMOVE QQ")
        .expect("ALIASEDIT REMOVE drops the runtime row");
    let after = session.snapshot(None, None, 0);
    assert!(after.runtime_aliases.is_empty());
    let value = serde_json::to_value(&after).unwrap();
    assert!(
        value.get("runtimeAliases").is_none(),
        "empty list is omitted"
    );
}

#[test]
fn system_variables_project_live_values_absent_reasons_and_watch_flags() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session.command("PDMODE 3").expect("PDMODE write");
    session
        .command("SYSVARMONITOR ADD PDMODE")
        .expect("watch PDMODE");
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.system_variables.len(),
        cad_app::MODELLED_SYSTEM_VARIABLES.len()
    );
    let pdmode = status
        .system_variables
        .iter()
        .find(|row| row.name == "PDMODE")
        .expect("PDMODE row");
    assert_eq!(pdmode.value.as_deref(), Some("3"));
    assert_eq!(pdmode.kind.as_deref(), Some("integer"));
    assert!(pdmode.absent.is_none());
    assert!(pdmode.watched);
    let cvport = status
        .system_variables
        .iter()
        .find(|row| row.name == "CVPORT")
        .expect("CVPORT row");
    assert!(cvport.value.is_none());
    assert!(cvport
        .absent
        .as_deref()
        .is_some_and(|reason| reason.contains("not_stored")));
    let value = serde_json::to_value(&status).unwrap();
    let rows = value["systemVariables"]
        .as_array()
        .expect("camelCase array");
    assert!(rows
        .iter()
        .any(|row| row["name"] == "PDMODE" && row["value"] == "3" && row["watched"] == true));
    assert!(rows
        .iter()
        .any(|row| row["name"] == "CVPORT" && row["value"].is_null()));
}

#[test]
fn table_style_projects_the_selected_table_snapshot_and_tracks_tablestyle_writes() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("TABLE 3 2 5 2 10 20")
        .expect("the typed TABLE creates one table");
    let table_id = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("a drawing is open");
        drawing
            .model_space()
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Table(_)))
            .map(|entity| entity.id)
            .expect("the created table")
    };
    session
        .select_entities(&[table_id])
        .expect("select the single table");

    let status = session.snapshot(None, None, 0);
    let style = status
        .table_style
        .as_ref()
        .expect("the selected table style");
    assert_eq!(style.table_id, table_id.0.to_string());
    assert_eq!(style.name, "Standard");
    assert_eq!(style.description, "");
    assert!((style.horizontal_margin - 0.06).abs() < 1e-9);
    assert!((style.vertical_margin - 0.06).abs() < 1e-9);
    assert!((style.data_row.text_height - 2.5).abs() < 1e-9);
    assert_eq!(style.data_row.text_style_name, "Standard");
    assert_eq!(style.data_row.alignment, "MC");
    // The new additive row blocks: no colour override, no fill, visible single
    // borders with no colour/lineweight override, and the same on every edge.
    assert!(style.data_row.text_color.is_none());
    assert!(style.data_row.fill_color.is_none());
    for edge in [
        &style.data_row.borders.top,
        &style.data_row.borders.right,
        &style.data_row.borders.bottom,
        &style.data_row.borders.left,
    ] {
        assert!(edge.visible);
        assert_eq!(edge.double_spacing, 0.0);
        assert!(edge.color.is_none());
        assert!(edge.lineweight_hundredths.is_none());
    }
    assert!(style.title_row.is_none());
    assert!(style.header_row.is_none());
    assert!(!style.title_suppressed);
    assert!(!style.header_suppressed);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableStyle"]["name"], "Standard");
    assert_eq!(value["tableStyle"]["dataRow"]["alignment"], "MC");
    assert!(
        value["tableStyle"]["dataRow"].get("textColor").is_none(),
        "an absent colour override is omitted, not serialized as null"
    );
    assert!(value["tableStyle"]["dataRow"].get("fillColor").is_none());
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["visible"],
        true
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["doubleSpacing"],
        0.0
    );

    session
        .command(
            "TABLESTYLE Report MARGIN 0.2 0.3 ROW DATA HEIGHT 4 TEXTSTYLE Standard ALIGN TC \
             ROW TITLE HEIGHT 6 ALIGN TL TITLE OFF",
        )
        .expect("TABLESTYLE writes the selected table style");
    let after = session.snapshot(None, None, 0);
    let style = after.table_style.as_ref().expect("style after write");
    assert_eq!(style.name, "Report");
    assert!((style.horizontal_margin - 0.2).abs() < 1e-9);
    assert!((style.vertical_margin - 0.3).abs() < 1e-9);
    assert!((style.data_row.text_height - 4.0).abs() < 1e-9);
    assert_eq!(style.data_row.alignment, "TC");
    let title = style.title_row.as_ref().expect("distinct title row");
    assert!((title.text_height - 6.0).abs() < 1e-9);
    assert_eq!(title.alignment, "TL");
    assert!(style.title_suppressed);

    // The row appearance fields are projected too: text colour, fill, per-edge
    // border colour/lineweight, visibility and double-line spacing.
    session
        .command(
            "TABLESTYLE ROW DATA COLOR 1 FILL 2 BORDERCOLOR 5 LINEWEIGHT 0.50 \
             BORDER TOP DOUBLE 0.25 BORDER LEFT OFF ROW TITLE COLOR 3",
        )
        .expect("TABLESTYLE writes the row appearance");
    let with_appearance = session.snapshot(None, None, 0);
    let style = with_appearance
        .table_style
        .as_ref()
        .expect("style after the appearance write");
    let text_color = style.data_row.text_color.expect("data text colour");
    assert_eq!(text_color.rgb, [255, 0, 0]);
    assert_eq!(text_color.aci, Some(1));
    let fill = style.data_row.fill_color.expect("data fill");
    assert_eq!(fill.rgb, [255, 255, 0]);
    assert_eq!(fill.aci, Some(2));
    let borders = &style.data_row.borders;
    assert!(borders.top.visible);
    assert!((borders.top.double_spacing - 0.25).abs() < 1e-9);
    let border_color = borders.top.color.expect("border colour");
    assert_eq!(border_color.rgb, [0, 0, 255]);
    assert_eq!(border_color.aci, Some(5));
    assert_eq!(borders.top.lineweight_hundredths, Some(50));
    assert!(!borders.left.visible);
    assert_eq!(
        borders.left.color.map(|color| color.rgb),
        Some([0, 0, 255]),
        "the four-edge border colour reaches the hidden edge too"
    );
    let title = style.title_row.as_ref().expect("distinct title row");
    assert_eq!(
        title.text_color.map(|color| color.aci),
        Some(Some(3)),
        "the title row's own text colour is a distinct row set"
    );
    let value = serde_json::to_value(&with_appearance).unwrap();
    assert_eq!(
        value["tableStyle"]["dataRow"]["textColor"]["rgb"],
        serde_json::json!([255, 0, 0])
    );
    assert_eq!(value["tableStyle"]["dataRow"]["textColor"]["aci"], 1);
    assert_eq!(value["tableStyle"]["dataRow"]["fillColor"]["aci"], 2);
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["doubleSpacing"],
        0.25
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["lineweightHundredths"],
        50
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["top"]["color"]["aci"],
        5
    );
    assert_eq!(
        value["tableStyle"]["dataRow"]["borders"]["left"]["visible"],
        false
    );
    assert_eq!(value["tableStyle"]["titleRow"]["textColor"]["aci"], 3);

    // A field this build does not model is refused as a whole line before any
    // write: the projection stays exactly as it was.
    let error = session
        .command("TABLESTYLE ROW DATA LINETYPE Continuous")
        .unwrap_err();
    assert!(error.contains("tablestyle.argument"), "{error}");
    let unchanged = session.snapshot(None, None, 0);
    assert_eq!(unchanged.table_style, with_appearance.table_style);

    // Clearing the selection removes the selected-table projection.
    session.select_entities(&[]).expect("clear selection");
    let empty = session.snapshot(None, None, 0);
    assert!(empty.table_style.is_none());
}

#[test]
fn table_cell_projects_the_picked_cell_and_only_for_the_selected_table() {
    let session = session(std::rc::Rc::new(FakeFiles {
        events: std::cell::RefCell::new(Vec::new()),
    }));
    session
        .command("TABLE 3 2 5 2 10 20")
        .expect("the typed TABLE creates one table");
    let table_id = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("a drawing is open");
        drawing
            .model_space()
            .iter()
            .find(|entity| matches!(entity.geometry, SemanticGeometry::Table(_)))
            .map(|entity| entity.id)
            .expect("the created table")
    };
    // Nothing picked yet: no cell, and the block is omitted from the wire.
    let fresh = session.snapshot(None, None, 0);
    assert!(fresh.table_cell.is_none());
    assert!(
        serde_json::to_value(&fresh)
            .unwrap()
            .get("tableCell")
            .is_none(),
        "an unpicked session omits the block entirely"
    );

    session
        .select_entities(&[table_id])
        .expect("select the single table");
    // A selection alone is not a cell: only a pick names one.
    assert!(session.snapshot(None, None, 0).table_cell.is_none());

    let cell = cad_app::table_cell::TableCellSelection::new(table_id, 2, 2);
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    let status = session.snapshot(None, None, 0);
    let block = status
        .table_cell
        .clone()
        .expect("the picked cell is projected");
    assert_eq!(block.entity_id, table_id.0.to_string());
    assert_eq!((block.row, block.col), (2, 2), "the address is 1-based");
    assert_eq!(
        (block.rows, block.cols),
        (Some(3), Some(2)),
        "the reported grid is the table's own"
    );
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["tableCell"]["entityId"], table_id.0.to_string());
    assert_eq!(value["tableCell"]["row"], 2);
    assert_eq!(value["tableCell"]["col"], 2);
    assert_eq!(value["tableCell"]["rows"], 3);
    assert_eq!(value["tableCell"]["cols"], 2);

    // An address the live grid cannot hold is dropped, never clamped to a
    // neighbour: the chrome must not be able to name a cell that does not exist.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cad_app::table_cell::TableCellSelection::new(
            table_id, 2, 9,
        )));
    assert!(session.snapshot(None, None, 0).table_cell.is_none());

    // A cell whose table is no longer the **single** selection is dropped too.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    session.select_entities(&[]).expect("clear the selection");
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_table_cell(Some(cell));
    assert!(
        session.snapshot(None, None, 0).table_cell.is_none(),
        "an empty selection has no current cell even if one were stored"
    );
}
