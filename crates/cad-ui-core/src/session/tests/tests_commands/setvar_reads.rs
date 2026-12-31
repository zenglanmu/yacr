fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn drawing(session: &CadSession) -> std::sync::Arc<cad_db::DrawingDatabase> {
    session
        .core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
}

#[test]
fn setvar_reads_the_closed_set_and_refuses_unknown_names() {
    let session = fresh_session();
    for line in [
        "SETVAR PDMODE",
        "SETVAR PDSIZE",
        "SETVAR SNAPUNIT",
        "SETVAR LTSCALE",
        "SETVAR GRID",
        "SETVAR SNAP",
        "SETVAR ORTHO",
        "SETVAR TEXTSIZE",
    ] {
        session
            .command(line)
            .unwrap_or_else(|error| panic!("{line}: {error}"));
    }
    let echoed: Vec<String> = session
        .snapshot(None, None, 0)
        .command_log
        .iter()
        .filter_map(|entry| entry.command.clone())
        .collect();
    assert_eq!(
        echoed
            .iter()
            .filter(|name| name.as_str() == "SETVAR")
            .count(),
        8,
        "each typed line echoes the canonical selector: {echoed:?}"
    );
    let error = session.command("SETVAR NOT_A_VAR").unwrap_err();
    assert!(error.contains("setvar.unknown_variable"), "{error}");
}

#[test]
fn setvar_writes_route_through_the_existing_variable_handlers() {
    let session = fresh_session();
    let before = drawing(&session).revision();

    session.command("SETVAR PDMODE 35").expect("$PDMODE write");
    assert_eq!(drawing(&session).point_display_mode(), 35);
    assert!(drawing(&session).revision() > before);

    session.command("SETVAR PDSIZE -20").expect("$PDSIZE write");
    assert_eq!(drawing(&session).point_display_size(), -20.0);

    session
        .command("SETVAR LTSCALE 2.5")
        .expect("$LTSCALE write");
    assert_eq!(drawing(&session).linetype_scale(), 2.5);

    // Session-only variables write the same session state their own selector
    // writes; nothing here is a second path.
    session
        .command("SETVAR SNAPUNIT 5")
        .expect("$SNAPUNIT write");
    assert_eq!(session.snapshot(None, None, 0).snap_spacing, 5.0);
    session.command("SETVAR GRID OFF").expect("GRID OFF");
    assert!(!session.snapshot(None, None, 0).grid_enabled);
    session.command("SETVAR SNAP ON").expect("SNAP ON");
    assert!(session.snapshot(None, None, 0).snap_grid_enabled);
    session.command("SETVAR ORTHO ON").expect("ORTHO ON");
    assert!(session.snapshot(None, None, 0).ortho_enabled);

    // EXPLMODE (also `EXPMODE`) is the session switch the EXPLODE path reads;
    // the write never touches the drawing.
    assert!(session.core.controller.borrow().session.explode_mode());
    session
        .command("SETVAR EXPLMODE 0")
        .expect("EXPLMODE write");
    assert!(!session.core.controller.borrow().session.explode_mode());
    session
        .command("SETVAR EXPMODE ON")
        .expect("EXPMODE alias write");
    assert!(session.core.controller.borrow().session.explode_mode());

    // TEXTSIZE is the session tool-parameter channel, not a drawing header.
    session
        .command("SETVAR TEXTSIZE 7.5")
        .expect("TEXTSIZE write");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .tool_parameter(ToolParameter::TextHeight),
        ToolValue::Number(7.5)
    );
}

#[test]
fn setvar_current_property_tokens_validate_against_the_drawing_and_project() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    session
        .command("SETVAR CECOLOR 3")
        .expect("CECOLOR routes through the existing COLOR command");
    session
        .command("SETVAR CELTYPE BYBLOCK")
        .expect("CELTYPE BYBLOCK is valid without a linetype table entry");
    session
        .command("SETVAR CELWEIGHT 0.35")
        .expect("CELWEIGHT accepts a canonical millimetre value");
    session
        .command("SETVAR CETRANSPARENCY 40")
        .expect("CETRANSPARENCY accepts 0..=90 percent");
    assert_eq!(
        drawing(&session).revision(),
        before,
        "session current-property tokens never write the drawing"
    );
    let status = session.snapshot(None, None, 0);
    let properties = status.current_properties.expect("document projection");
    assert_eq!(properties.color_aci, 3);
    assert_eq!(properties.linetype, "ByBlock");
    assert_eq!(properties.lineweight, "0.35");
    assert_eq!(properties.transparency, "40");
    assert!(properties
        .transparency_options
        .iter()
        .any(|value| value == "40"));
    assert!(properties
        .transparency_options
        .iter()
        .any(|value| value == "ByLayer"));
    assert!(properties
        .linetype_options
        .iter()
        .any(|name| name == "ByLayer"));
    assert!(properties
        .linetype_options
        .iter()
        .any(|name| name == "ByBlock"));
    assert!(properties
        .lineweight_options
        .iter()
        .any(|value| value == "0.35"));

    let error = session.command("SETVAR CELTYPE NOPE").unwrap_err();
    assert!(error.contains("property.unknown_linetype"), "{error}");
    let error = session.command("SETVAR CELWEIGHT 0.37").unwrap_err();
    assert!(error.contains("property.invalid_value"), "{error}");
    let error = session.command("SETVAR CETRANSPARENCY 91").unwrap_err();
    assert!(error.contains("property.invalid_value"), "{error}");
    assert_eq!(
        session
            .snapshot(None, None, 0)
            .current_properties
            .unwrap()
            .linetype,
        "ByBlock"
    );

    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    let refused = session.command("SETVAR CELTYPE BYLAYER").unwrap_err();
    assert!(refused.contains("setvar.viewer_write"), "{refused}");
}

#[test]
fn setvar_refuses_a_bad_value_or_variable_by_name() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    let error = session.command("SETVAR PDMODE 3.5").unwrap_err();
    assert!(error.contains("invalid SETVAR PDMODE value"), "{error}");
    let error = session.command("SETVAR MREDO 2").unwrap_err();
    assert!(error.contains("setvar.unknown_variable"), "{error}");
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn setvar_osm_mode_defaults_to_4133_writes_the_session_and_projects_status() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    // AutoCAD 2024's initial value: endpoint (1) + center (4) + intersection
    // (32) + the unmodelled extension bit (4096) = 4133.
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4133);
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.osnap_mode, 4133);
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert_eq!(wire["osnapMode"], 4133);

    // Report form: modelled closed set + systemVariables row.
    session
        .command("SETVAR OSMODE")
        .expect("SETVAR OSMODE report is admitted");
    let row = session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == "OSMODE")
        .expect("OSMODE is in the projected modelled closed set");
    assert_eq!(row.value.as_deref(), Some("4133"));
    assert_eq!(row.kind.as_deref(), Some("integer"));

    // Write form: session state only, no drawing revision and no history.
    session
        .command("SETVAR OSMODE 183")
        .expect("all six modelled bits on");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 183);
    assert_eq!(drawing(&session).revision(), before);
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.osnap_mode, 183);
    assert_eq!(serde_json::to_value(&status).unwrap()["osnapMode"], 183);

    // Unmodelled bits (extension 4096, parallel 8192, ...) are stored and
    // preserved verbatim.
    session
        .command("SETVAR OSMODE 4097")
        .expect("unmodelled extension bit plus endpoint");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4097);
    session
        .command("SETVAR OSMODE 32767")
        .expect("the whole 15-bit range is accepted");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 32767);
    session
        .command("SETVAR OSMODE 4097")
        .expect("restore the probe value");

    // Every invalid form is refused by a stable named reason and changes
    // nothing.
    for bad in [
        "SETVAR OSMODE -1",
        "SETVAR OSMODE 32768",
        "SETVAR OSMODE 1.5",
        "SETVAR OSMODE 1 2",
        "SETVAR OSMODE ON",
        "SETVAR OSMODE 99999999999999999999",
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(error.contains("setvar.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4097);
    }
    assert_eq!(drawing(&session).revision(), before);

    // OSMODE is a display-state session token like GRID/SNAP/ORTHO: Viewer may
    // write it and the drawing is untouched.
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    session
        .command("SETVAR OSMODE 4133")
        .expect("Viewer may set the display-state token");
    assert_eq!(session.core.controller.borrow().session.osnap_mode(), 4133);
    assert_eq!(drawing(&session).revision(), before);
}

#[test]
fn setvar_qp_mode_and_location_default_project_and_refuse_invalid_values() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    // AutoCAD 2024's initial values: QPMODE -1 (off but retained) and
    // QPLOCATION 0 (cursor-dependent).
    assert_eq!(session.core.controller.borrow().session.qp_mode(), -1);
    assert_eq!(session.core.controller.borrow().session.qp_location(), 0);
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.qp_mode, -1);
    assert_eq!(status.qp_location, 0);
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert_eq!(wire["qpMode"], -1);
    assert_eq!(wire["qpLocation"], 0);
    // The additive `uiConfig` projection reports the documented Quick
    // Properties palette defaults (top-right, 50 px, no collapse, 3 rows).
    assert_eq!(
        wire["uiConfig"]["quickProperties"],
        serde_json::json!({
            "quadrant": "top-right",
            "distancePx": 50,
            "autoCollapse": false,
            "minRows": 3,
        })
    );
    // The persisted `REFPATHTYPE` default is projected for the attach dialog.
    assert_eq!(
        wire["uiConfig"]["refPathType"],
        serde_json::json!("relative")
    );
    // No selection: the additive selection identity is absent.
    assert!(status.selection_key.is_none());

    // Report form: both names are in the modelled closed set.
    session
        .command("SETVAR QPMODE")
        .expect("SETVAR QPMODE report is admitted");
    session
        .command("SETVAR QPLOCATION")
        .expect("SETVAR QPLOCATION report is admitted");
    let rows = session.snapshot(None, None, 0).system_variables;
    let qp_mode = rows
        .iter()
        .find(|row| row.name == "QPMODE")
        .expect("QPMODE is in the projected modelled closed set");
    assert_eq!(qp_mode.value.as_deref(), Some("-1"));
    assert_eq!(qp_mode.kind.as_deref(), Some("integer"));
    let qp_location = rows
        .iter()
        .find(|row| row.name == "QPLOCATION")
        .expect("QPLOCATION is in the projected modelled closed set");
    assert_eq!(qp_location.value.as_deref(), Some("0"));
    assert_eq!(qp_location.kind.as_deref(), Some("integer"));

    // Write form: session state only, no drawing revision and no history.
    for (text, expected) in [
        ("SETVAR QPMODE 0", 0),
        ("SETVAR QPMODE 1", 1),
        ("SETVAR QPMODE 2", 2),
        ("SETVAR QPMODE -1", -1),
        ("SETVAR QPMODE -32768", -32768),
        ("SETVAR QPMODE 32767", 32767),
        ("SETVAR QPMODE 1", 1),
    ] {
        session.command(text).expect("QPMODE write is admitted");
        assert_eq!(
            session.core.controller.borrow().session.qp_mode(),
            expected,
            "{text}"
        );
        assert_eq!(drawing(&session).revision(), before);
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.qp_mode, 1);
    assert_eq!(serde_json::to_value(&status).unwrap()["qpMode"], 1);

    session
        .command("SETVAR QPLOCATION 1")
        .expect("QPLOCATION static is admitted");
    assert_eq!(session.core.controller.borrow().session.qp_location(), 1);
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.qp_location, 1);
    assert_eq!(serde_json::to_value(&status).unwrap()["qpLocation"], 1);
    session
        .command("SETVAR QPLOCATION 0")
        .expect("QPLOCATION cursor-dependent is admitted");
    assert_eq!(session.core.controller.borrow().session.qp_location(), 0);
    assert_eq!(drawing(&session).revision(), before);

    // A real selection reports one stable identity for the same selected refs.
    session
        .command("SELECTALL")
        .expect("SELECTALL selects the demo geometry");
    let selected = session.snapshot(None, None, 0);
    let key = selected
        .selection_key
        .clone()
        .expect("a non-empty selection has an identity key");
    assert!(!key.is_empty());
    assert_eq!(
        serde_json::to_value(&selected).unwrap()["selectionKey"],
        key
    );
    session
        .command("SELECTALL")
        .expect("SELECTALL again keeps the same selection");
    assert_eq!(
        session.snapshot(None, None, 0).selection_key.as_deref(),
        Some(key.as_str())
    );

    // Invalid QPMODE forms are refused by a stable named reason and change
    // nothing (the stored value stays 1).
    for bad in [
        "SETVAR QPMODE 32768",
        "SETVAR QPMODE -32769",
        "SETVAR QPMODE 1.5",
        "SETVAR QPMODE 1 2",
        "SETVAR QPMODE ON",
        "SETVAR QPMODE +1",
        "SETVAR QPMODE 99999999999999999999",
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(error.contains("setvar.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.qp_mode(), 1);
    }
    // QPLOCATION accepts only 0 or 1; every other integer or word is refused.
    for bad in [
        "SETVAR QPLOCATION 2",
        "SETVAR QPLOCATION -1",
        "SETVAR QPLOCATION 1.5",
        "SETVAR QPLOCATION ON",
        "SETVAR QPLOCATION 1 0",
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(error.contains("setvar.invalid_value"), "{bad}: {error}");
        assert_eq!(session.core.controller.borrow().session.qp_location(), 0);
    }
    assert_eq!(drawing(&session).revision(), before);

    // Both tokens are display-state session state like OSMODE: Viewer may
    // write them and the drawing is untouched.
    session
        .core
        .controller
        .borrow_mut()
        .set_mode(cad_app::AppMode::Viewer)
        .expect("switch to Viewer");
    session
        .command("SETVAR QPMODE 2")
        .expect("Viewer may set QPMODE");
    session
        .command("SETVAR QPLOCATION 1")
        .expect("Viewer may set QPLOCATION");
    assert_eq!(session.core.controller.borrow().session.qp_mode(), 2);
    assert_eq!(session.core.controller.borrow().session.qp_location(), 1);
    assert_eq!(drawing(&session).revision(), before);

    // The four Quick Properties palette preferences write through the typed
    // settings path and are projected in `cad_status.uiConfig`.
    session
        .core
        .apply_setting(
            cad_host::CadSettingKey::QpQuadrant,
            cad_host::CadSettingValue::Text("top-left".to_string()),
        )
        .expect("quadrant setting");
    session
        .core
        .apply_setting(
            cad_host::CadSettingKey::QpDistancePx,
            cad_host::CadSettingValue::Number(100),
        )
        .expect("distance setting");
    session
        .core
        .apply_setting(
            cad_host::CadSettingKey::QpAutoCollapse,
            cad_host::CadSettingValue::Bool(true),
        )
        .expect("collapse setting");
    session
        .core
        .apply_setting(
            cad_host::CadSettingKey::QpMinRows,
            cad_host::CadSettingValue::Number(5),
        )
        .expect("min rows setting");
    let wire = serde_json::to_value(session.snapshot(None, None, 0)).unwrap();
    assert_eq!(
        wire["uiConfig"]["quickProperties"],
        serde_json::json!({
            "quadrant": "top-left",
            "distancePx": 100,
            "autoCollapse": true,
            "minRows": 5,
        })
    );
}

#[test]
fn setvar_mode_aliases_read_and_write_the_same_session_switches_without_touching_the_drawing() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    for line in ["SETVAR GRIDMODE", "SETVAR SNAPMODE", "SETVAR ORTHOMODE"] {
        session
            .command(line)
            .unwrap_or_else(|error| panic!("{line}: {error}"));
    }
    assert!(!session.snapshot(None, None, 0).grid_enabled);
    assert!(!session.snapshot(None, None, 0).snap_grid_enabled);
    assert!(!session.snapshot(None, None, 0).ortho_enabled);

    // One flag, one writer: GRIDMODE/GRID, SNAPMODE/SNAP and ORTHOMODE/ORTHO
    // are two spellings of the same session switch.
    session
        .command("SETVAR GRIDMODE ON")
        .expect("GRIDMODE write");
    assert!(session.snapshot(None, None, 0).grid_enabled);
    session.command("SETVAR GRID OFF").expect("GRID toggle");
    assert!(!session.snapshot(None, None, 0).grid_enabled);
    session
        .command("SETVAR GRIDMODE 1")
        .expect("GRIDMODE numeric value");
    assert!(session.snapshot(None, None, 0).grid_enabled);

    session
        .command("SETVAR SNAPMODE ON")
        .expect("SNAPMODE write");
    session
        .command("SETVAR ORTHOMODE ON")
        .expect("ORTHOMODE write");
    assert!(session.snapshot(None, None, 0).snap_grid_enabled);
    assert!(session.snapshot(None, None, 0).ortho_enabled);

    // The alias rows come from the one reader and report the shared flag.
    let rows = session.snapshot(None, None, 0).system_variables;
    for name in ["GRIDMODE", "SNAPMODE", "ORTHOMODE"] {
        let row = rows
            .iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{name} is in the projected modelled closed set"));
        assert_eq!(row.value.as_deref(), Some("true"), "{name}");
        assert_eq!(row.kind.as_deref(), Some("boolean"), "{name}");
    }

    // A bad value is refused by name and changes nothing.
    let error = session.command("SETVAR GRIDMODE 2").unwrap_err();
    assert!(error.contains("invalid SETVAR GRIDMODE value"), "{error}");
    assert!(session.snapshot(None, None, 0).grid_enabled);
    let error = session.command("SETVAR SNAPMODE MAYBE").unwrap_err();
    assert!(error.contains("invalid SETVAR SNAPMODE value"), "{error}");
    assert_eq!(
        drawing(&session).revision(),
        before,
        "session switch aliases never touch the drawing"
    );
}

#[test]
fn setvar_clayer_viewres_and_tool_parameter_tokens_read_write_and_refuse_bad_values() {
    let session = fresh_session();
    session.create_layer("DOORS").expect("create DOORS");
    // The fixture already owns a `WALLS` layer; the case-insensitive CLAYER
    // lookup below resolves that existing row instead of creating a duplicate.
    session.create_layer("BLOCKED").expect("create BLOCKED");
    session
        .set_layer_property("BLOCKED", "locked", "true")
        .expect("lock BLOCKED");
    let before = drawing(&session).revision();

    // CLAYER resolves an exact name and then a unique case-insensitive match.
    session
        .command("SETVAR CLAYER DOORS")
        .expect("CLAYER DOORS write");
    let active = session.core.controller.borrow().session.active_layer;
    assert_eq!(
        drawing(&session).layer(active).map(|row| row.name.as_str()),
        Some("DOORS")
    );
    session
        .command("SETVAR CLAYER walls")
        .expect("CLAYER case-insensitive write");
    let active = session.core.controller.borrow().session.active_layer;
    assert_eq!(
        drawing(&session).layer(active).map(|row| row.name.as_str()),
        Some("WALLS")
    );
    let row = session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == "CLAYER")
        .expect("CLAYER is in the projected modelled closed set");
    assert_eq!(row.value.as_deref(), Some("WALLS"));
    assert_eq!(row.kind.as_deref(), Some("string"));

    // An unknown or locked layer is a named refusal and changes nothing.
    let error = session.command("SETVAR CLAYER NOPE").unwrap_err();
    assert!(error.contains("layer.unknown"), "{error}");
    let error = session.command("SETVAR CLAYER BLOCKED").unwrap_err();
    assert!(error.contains("layer.current_locked"), "{error}");
    let active = session.core.controller.borrow().session.active_layer;
    assert_eq!(
        drawing(&session).layer(active).map(|row| row.name.as_str()),
        Some("WALLS")
    );

    // VIEWRES reuses the session command and its 1..=1000 range.
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .view_extras
            .viewres_percent,
        1000
    );
    session
        .command("SETVAR VIEWRES 320")
        .expect("VIEWRES write");
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .view_extras
            .viewres_percent,
        320
    );
    for bad in [
        "SETVAR VIEWRES 0",
        "SETVAR VIEWRES 1001",
        "SETVAR VIEWRES -1",
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(
            error.contains("viewres.") || error.contains("VIEWRES argument"),
            "{bad}: {error}"
        );
    }
    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .view_extras
            .viewres_percent,
        320
    );
    let row = session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == "VIEWRES")
        .expect("VIEWRES is in the projected modelled closed set");
    assert_eq!(row.value.as_deref(), Some("320"));
    assert_eq!(row.kind.as_deref(), Some("integer"));

    // POLYSIDES/FILLETRAD/CHAMFERA/CHAMFERB write the existing session tool
    // parameters the POLYGON/FILLET/CHAMFER handlers read.
    session
        .command("SETVAR POLYSIDES 12")
        .expect("POLYSIDES write");
    session
        .command("SETVAR FILLETRAD 2.5")
        .expect("FILLETRAD write");
    session
        .command("SETVAR CHAMFERA 1.25")
        .expect("CHAMFERA write");
    session
        .command("SETVAR CHAMFERB 3")
        .expect("CHAMFERB write");
    {
        let controller = session.core.controller.borrow();
        let stored = &controller.session;
        assert_eq!(
            stored.tool_parameter(ToolParameter::PolygonSides),
            ToolValue::Number(12.0)
        );
        assert_eq!(
            stored.tool_parameter(ToolParameter::FilletRadius),
            ToolValue::Number(2.5)
        );
        assert_eq!(
            stored.tool_parameter(ToolParameter::ChamferDistanceA),
            ToolValue::Number(1.25)
        );
        assert_eq!(
            stored.tool_parameter(ToolParameter::ChamferDistanceB),
            ToolValue::Number(3.0)
        );
    }
    let rows = session.snapshot(None, None, 0).system_variables;
    for (name, expected) in [
        ("POLYSIDES", "12"),
        ("FILLETRAD", "2.5"),
        ("CHAMFERA", "1.25"),
        ("CHAMFERB", "3"),
    ] {
        let row = rows
            .iter()
            .find(|row| row.name == name)
            .unwrap_or_else(|| panic!("{name} is in the projected modelled closed set"));
        assert_eq!(row.value.as_deref(), Some(expected), "{name}");
    }

    // Every bad value is refused by a stable reason and changes nothing.
    for (bad, expected) in [
        ("SETVAR POLYSIDES 2", "12"),
        ("SETVAR POLYSIDES 1025", "12"),
        ("SETVAR POLYSIDES 4.5", "12"),
        ("SETVAR FILLETRAD -1", "2.5"),
        ("SETVAR CHAMFERA NaN", "1.25"),
        ("SETVAR CHAMFERB 1e2", "3"),
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(error.contains("setvar."), "{bad}: {error}");
        let row = session
            .snapshot(None, None, 0)
            .system_variables
            .into_iter()
            .find(|row| row.name == bad.split_whitespace().nth(1).unwrap())
            .expect("row");
        assert_eq!(row.value.as_deref(), Some(expected), "{bad}");
    }
    assert_eq!(
        drawing(&session).revision(),
        before,
        "CLAYER/VIEWRES/tool-parameter tokens never touch the drawing"
    );
}

#[test]
fn setvar_dimassoc_reads_default_two_writes_through_the_preference_and_refuses_bad_values() {
    let session = fresh_session();
    let before = drawing(&session).revision();
    session
        .command("SETVAR DIMASSOC")
        .expect("DIMASSOC is in the modelled closed set");
    let row = session
        .snapshot(None, None, 0)
        .system_variables
        .into_iter()
        .find(|row| row.name == "DIMASSOC")
        .expect("DIMASSOC row in the projected closed set");
    assert_eq!(row.value.as_deref(), Some("2"));
    assert_eq!(row.kind.as_deref(), Some("integer"));

    for (line, expected) in [
        ("SETVAR DIMASSOC 0", 0u8),
        ("SETVAR DIMASSOC 1", 1u8),
        ("SETVAR DIMASSOC 2", 2u8),
    ] {
        session.command(line).expect("valid DIMASSOC write");
        assert_eq!(
            session.core.controller.borrow().session.dim_assoc(),
            expected,
            "{line}"
        );
    }
    for bad in [
        "SETVAR DIMASSOC 3",
        "SETVAR DIMASSOC -1",
        "SETVAR DIMASSOC 1.0",
        "SETVAR DIMASSOC ON",
    ] {
        let error = session.command(bad).unwrap_err();
        assert!(error.contains("setvar.invalid_value"), "{bad}: {error}");
        assert!(error.contains("DIMASSOC"), "{bad}: {error}");
    }
    assert_eq!(session.core.controller.borrow().session.dim_assoc(), 2);
    assert_eq!(drawing(&session).revision(), before, "no drawing revision");
}
