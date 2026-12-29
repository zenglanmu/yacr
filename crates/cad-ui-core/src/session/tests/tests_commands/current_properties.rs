
#[test]
fn current_properties_project_the_drawing_linetype_scale() {
    let session = fresh_session();
    let baseline = drawing(&session).linetype_scale();
    let properties = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection");
    assert_eq!(
        properties.linetype_scale, baseline,
        "the baseline projection matches the drawing header"
    );

    session
        .command("SETVAR LTSCALE 2.5")
        .expect("SETVAR LTSCALE writes the drawing header through the one setter");
    assert_eq!(drawing(&session).linetype_scale(), 2.5);
    let status = session.snapshot(None, None, 0);
    let properties = status.current_properties.expect("document projection");
    assert_eq!(properties.linetype_scale, 2.5);
    let wire = serde_json::to_value(&properties).expect("currentProperties serializes");
    assert_eq!(
        wire["linetypeScale"],
        serde_json::json!(2.5),
        "the camelCase wire name is linetypeScale"
    );

    for refused in [
        "SETVAR LTSCALE 0",
        "SETVAR LTSCALE -1",
        "SETVAR LTSCALE 1e3",
        "SETVAR LTSCALE nope",
    ] {
        let error = session
            .command(refused)
            .expect_err("an out-of-grammar LTSCALE value is refused");
        assert!(error.contains("LTSCALE"), "{refused}: {error}");
    }
    assert_eq!(
        drawing(&session).linetype_scale(),
        2.5,
        "a refused LTSCALE leaves the header untouched"
    );

    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let refused = session.command("SETVAR LTSCALE 3").unwrap_err();
    assert!(
        refused.contains("PermissionDenied") || refused.contains("setvar.viewer_write"),
        "Viewer mode refuses the LTSCALE write: {refused}"
    );
    assert_eq!(drawing(&session).linetype_scale(), 2.5);
}

#[test]
fn purge_and_rename_arguments_are_admitted_then_handled_by_the_command_layer() {
    let session = fresh_session();
    // `PURGE BLOCK` is a real table purge now. The fresh drawing has no block row,
    // so the command reports the named no-op (`purge.tables_none`) instead of
    // inventing work, and the revision does not move.
    let before = drawing(&session).revision();
    session
        .command("PURGE BLOCK")
        .expect("PURGE BLOCK is admitted and finds nothing to remove");
    assert_eq!(drawing(&session).revision(), before);
    let error = session.command("RENAME LAYER NOPE X").unwrap_err();
    assert!(error.contains("layer.unknown"), "{error}");
    let error = session.command("RENAME LAYER A").unwrap_err();
    assert!(error.contains("invalid RENAME argument"), "{error}");
    let error = session.command("RENAME WIDGET A B").unwrap_err();
    assert!(error.contains("invalid RENAME argument"), "{error}");
}

#[test]
fn dash_purge_is_the_purge_handler_and_removes_an_unused_layer() {
    let session = fresh_session();
    session
        .command("-LAYER NEW UNUSED")
        .expect("the typed NEW creates a layer");
    assert!(drawing(&session).layers().any(|row| row.name == "UNUSED"));

    // `-PURGE` canonicalises onto `PURGE`; it is the same handler, not a second
    // implementation. The unused layer row is removed exactly as bare `PURGE`
    // would remove it.
    session
        .command("-PURGE")
        .expect("-PURGE is the command-line spelling of PURGE");
    let names: Vec<String> = drawing(&session)
        .layers()
        .map(|row| row.name.clone())
        .collect();
    assert!(
        !names.contains(&"UNUSED".to_string()),
        "the unused layer survived -PURGE: {names:?}"
    );
    assert!(
        names.contains(&"0".to_string()),
        "layer 0 is never a purge candidate: {names:?}"
    );
}

#[test]
fn mredo_and_multiple_validate_their_typed_arguments() {
    let session = fresh_session();
    let error = session.command("MREDO 0").unwrap_err();
    assert!(error.contains("invalid MREDO argument"), "{error}");
    let error = session.command("MREDO nope").unwrap_err();
    assert!(error.contains("invalid MREDO argument"), "{error}");

    let error = session.command("MULTIPLE NOPE").unwrap_err();
    assert!(error.contains("multiple.unknown_command"), "{error}");
    session.command("MULTIPLE LINE").expect("LINE is admitted");
}

#[test]
fn sysvarmonitor_typed_forms_add_remove_and_list_one_or_all() {
    let session = fresh_session();
    session
        .command("SYSVARMONITOR ADD SNAPUNIT")
        .expect("ADD is admitted");
    let shown = session.snapshot(None, None, 0);
    assert_eq!(
        shown
            .command_log
            .iter()
            .filter(|entry| entry.command.as_deref() == Some("SYSVARMONITOR"))
            .count(),
        1,
        "the typed line echoes its canonical selector"
    );
    session
        .command("SYSVARMONITOR LIST SNAPUNIT")
        .expect("LIST <name> is admitted");
    session
        .command("SYSVARMONITOR LIST")
        .expect("bare LIST is admitted");
    session
        .command("SYSVARMONITOR REMOVE SNAPUNIT")
        .expect("REMOVE is admitted");

    let error = session.command("SYSVARMONITOR ADD").unwrap_err();
    assert!(error.contains("invalid SYSVARMONITOR"), "{error}");
    let error = session.command("SYSVARMONITOR ADD NOT_A_VAR").unwrap_err();
    assert!(error.contains("sysvarmonitor.unknown_variable"), "{error}");
}

#[test]
fn julian_typed_date_routes_to_the_report_and_refuses_impossible_dates() {
    let session = fresh_session();
    session
        .command("JULIAN 2000-01-01T12:00:00")
        .expect("a real date is admitted");
    session
        .command("JULIAN 2026/11/24")
        .expect("the slash spelling is admitted");
    let echoed = session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter(|entry| entry.command.as_deref() == Some("JULIAN"))
        .count();
    assert_eq!(echoed, 2, "each typed line echoes the canonical selector");

    for line in [
        "JULIAN 2026-02-30",
        "JULIAN 2026-13-01",
        "JULIAN 2026-01-01T24:00",
        "JULIAN not-a-date",
    ] {
        let error = session.command(line).unwrap_err();
        assert!(
            error.contains("julian.invalid_date"),
            "{line}: expected a named refusal, got {error}"
        );
    }
}

#[test]
fn dwgprops_typed_lines_write_summary_metadata_and_name_unknown_fields() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    session
        .command("DWGPROPS TITLE \"Pump station\"")
        .expect("TITLE write");
    session
        .command("DWGPROPS AUTHOR A. Drafter")
        .expect("unquoted spaces join the one value");
    session
        .command("DWGPROPS CUSTOM \"Project\" \"North\"")
        .expect("CUSTOM write");
    let after = drawing(&session);
    assert!(after.revision() > before);
    assert_eq!(
        after.document_metadata().title.as_deref(),
        Some("Pump station")
    );
    assert_eq!(
        after.document_metadata().author.as_deref(),
        Some("A. Drafter")
    );
    assert_eq!(
        after
            .document_metadata()
            .custom
            .get("Project")
            .map(String::as_str),
        Some("North")
    );
    // A quoted empty token clears; a bare field does not silently clear.
    session.command("DWGPROPS TITLE \"\"").expect("clear");
    assert!(drawing(&session).document_metadata().title.is_none());
    let error = session.command("DWGPROPS TITLE").unwrap_err();
    assert!(error.contains("dwgprops.invalid_argument"), "{error}");
    let error = session.command("DWGPROPS PRICE 3").unwrap_err();
    assert!(error.contains("dwgprops.unknown_field"), "{error}");
}

#[test]
fn units_typed_settings_lines_write_length_angle_and_direction() {
    let session = fresh_session();
    session
        .command("UNITS LENGTH architectural")
        .expect("length format write");
    session
        .command("UNITS ANGLE dms 3")
        .expect("angle format write");
    session
        .command("UNITS ANGLE DIRECTION north CW")
        .expect("direction write");
    {
        let controller = session.core.controller.borrow();
        let display = *controller.drawing().expect("a drawing").units_display();
        assert_eq!(display.length_format, cad_db::LengthFormat::Architectural);
        assert_eq!(
            display.angle_format,
            cad_db::AngleFormat::DegreesMinutesSeconds
        );
        assert_eq!(display.angle_precision, 3);
        assert_eq!(display.angle_base_degrees, 90.0);
        assert!(display.angle_clockwise);
    }
    // `other` needs the one angle it cannot derive.
    let error = session.command("UNITS ANGLE DIRECTION other").unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
    let error = session.command("UNITS ANGLE dms 9").unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
    let error = session.command("UNITS LENGTH bogus").unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
    let error = session
        .command("UNITS ANGLE DIRECTION north 45 90")
        .unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
}

#[test]
fn units_typed_lines_write_the_document_unit_and_refuse_bad_arguments() {
    let session = fresh_session();
    session.command("UNITS mm 2").expect("UNITS write");
    {
        let controller = session.core.controller.borrow();
        let units = &controller.application.workspace.documents[&controller.document_id].units;
        assert_eq!(units.display, cad_domain::Unit::Millimeter);
        assert_eq!(units.decimal_places, 2);
    }
    session.command("-UNITS m 4").expect("-UNITS write");
    {
        let controller = session.core.controller.borrow();
        let units = &controller.application.workspace.documents[&controller.document_id].units;
        assert_eq!(units.display, cad_domain::Unit::Meter);
        assert_eq!(units.decimal_places, 4);
    }
    let error = session.command("UNITS mm 9").unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
    let error = session.command("UNITS parsec 2").unwrap_err();
    assert!(error.contains("units.invalid_argument"), "{error}");
}

#[test]
fn units_status_projects_declared_unit_with_length_and_angle_settings() {
    let session = fresh_session();
    session.command("UNITS mm 2").expect("declared unit write");
    session
        .command("UNITS LENGTH architectural")
        .expect("length format write");
    session
        .command("UNITS ANGLE dms 3")
        .expect("angle format write");
    session
        .command("UNITS ANGLE DIRECTION other 45.5 CW")
        .expect("direction write");
    let status = session.snapshot(None, None, 0);
    let units = status
        .units
        .as_ref()
        .expect("the document units block is projected");
    assert_eq!(units.length_unit, "mm");
    assert_eq!(units.length_format, "architectural");
    assert_eq!(units.length_precision, 2);
    assert_eq!(units.angle_format, "degrees_minutes_seconds");
    assert_eq!(units.angle_precision, 3);
    assert_eq!(units.angle_base_degrees, 45.5);
    assert!(units.angle_clockwise);
    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["units"]["lengthUnit"], "mm");
    assert_eq!(value["units"]["lengthFormat"], "architectural");
    assert_eq!(value["units"]["angleBaseDegrees"], 45.5);
}

/// Install an authoritative drawing with the given text-style table rows
/// (tests only, the shared layout/font fixture pattern).
fn install_text_style_drawing(session: &CadSession, rows: &[(u128, &str, Option<&str>)]) {
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for (id, name, font) in rows {
        builder
            .insert_style(cad_db::Style {
                id: cad_domain::StyleId(*id),
                name: (*name).into(),
                resource_keys: font.map(|key| vec![key.to_string()]).unwrap_or_default(),
            })
            .unwrap();
    }
    let drawing = builder.finish().expect("text-style fixture builds");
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

#[test]
fn setvar_textstyle_validates_against_the_drawing_and_projects_current_properties() {
    let session = fresh_session();
    install_text_style_drawing(
        &session,
        &[(0, "Standard", None), (3, "Title", Some("title.shx"))],
    );
    let before = drawing(&session).revision();

    // Default: `Standard`, the drawing's own table rows, and the session
    // TEXTSIZE default (2.5) projected from the real tool parameter.
    let properties = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection");
    assert_eq!(properties.text_style, "Standard");
    assert_eq!(
        properties.text_style_options,
        vec!["Standard".to_string(), "Title".to_string()],
        "only the drawing's real style rows are listed"
    );
    assert_eq!(
        properties.text_height,
        Some(2.5),
        "the default TextHeight parameter is the documented 2.5"
    );
    let wire = serde_json::to_value(&properties).expect("currentProperties serializes");
    assert_eq!(wire["textStyle"], serde_json::json!("Standard"));
    assert_eq!(
        wire["textStyleOptions"],
        serde_json::json!(["Standard", "Title"])
    );
    assert_eq!(wire["textHeight"], serde_json::json!(2.5));

    session
        .command("SETVAR TEXTSTYLE title")
        .expect("an existing style name matches case-insensitively and stores table spelling");
    assert_eq!(
        drawing(&session).revision(),
        before,
        "the TEXTSTYLE token never writes the drawing"
    );
    let properties = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection");
    assert_eq!(properties.text_style, "Title");
    let status = session.snapshot(None, None, 0);
    let row = status
        .system_variables
        .iter()
        .find(|row| row.name == "TEXTSTYLE")
        .expect("TEXTSTYLE is in the projected modelled closed set");
    assert_eq!(row.value.as_deref(), Some("Title"));
    assert_eq!(row.kind.as_deref(), Some("string"));

    // The report form reads the same token.
    session
        .command("SETVAR TEXTSTYLE")
        .expect("SETVAR TEXTSTYLE report is admitted");

    // TEXTSIZE projects the tool parameter's real value.
    session
        .command("SETVAR TEXTSIZE 4.25")
        .expect("TEXTSIZE write");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .current_properties
            .unwrap()
            .text_height,
        Some(4.25)
    );

    // Missing style names are refused by name and change nothing.
    let error = session
        .command("SETVAR TEXTSTYLE Missing")
        .expect_err("an absent style is refused");
    assert!(error.contains("setvar.unknown_text_style"), "{error}");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .current_properties
            .unwrap()
            .text_style,
        "Title"
    );
    assert_eq!(drawing(&session).revision(), before);

    // Viewer mode may report the token but not set it.
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let refused = session
        .command("SETVAR TEXTSTYLE Standard")
        .expect_err("Viewer may not write the token");
    assert!(refused.contains("setvar.viewer_write"), "{refused}");
}
