#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn set_makes_an_existing_layer_current_without_touching_the_table() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    let before = revision(&app);

    let outcome =
        dash(&mut app, &mut session, DashLayerOps::Set("WALLS".into())).expect("SET is admitted");
    assert_eq!(session.active_layer, walls);
    assert!(outcome.changes.is_none(), "session-only");
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(codes(&outcome), ["layer.current"]);

    // SET to the layer that is already current changes nothing and says so.
    let outcome = dash(&mut app, &mut session, DashLayerOps::Set("walls".into()))
        .expect("SET resolves case-insensitively");
    assert_eq!(session.active_layer, walls);
    assert_eq!(codes(&outcome), ["layer.unchanged"]);
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn set_refuses_a_locked_frozen_or_off_layer_before_any_mutation() {
    let (mut app, mut session) = application_with_document();
    for (key, value, code) in [
        ("locked", "true", "layer.current_locked"),
        ("frozen", "true", "layer.current_frozen"),
        ("off", "true", "layer.current_off"),
    ] {
        // Write the flag with the ordinary panel command (WALLS is not current).
        execute(
            &mut app,
            &mut session,
            CommandId::SetLayerProperty,
            CommandPayload::SetLayerProperty {
                layer: "WALLS".into(),
                key: key.into(),
                value: value.into(),
            },
        )
        .expect("the panel write is admitted on a non-current layer");
        let error = dash(&mut app, &mut session, DashLayerOps::Set("WALLS".into()))
            .expect_err("an unusable layer cannot become current");
        assert!(format!("{error}").contains(code), "{key}: {error}");
        assert_eq!(session.active_layer, LayerId(0), "the session is untouched");
        // Restore the flag for the next round.
        execute(
            &mut app,
            &mut session,
            CommandId::SetLayerProperty,
            CommandPayload::SetLayerProperty {
                layer: "WALLS".into(),
                key: key.into(),
                value: "false".into(),
            },
        )
        .expect("the flag clears");
    }
}
#[test]
pub(crate) fn make_creates_a_missing_layer_then_makes_it_current_in_one_step() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome = dash(&mut app, &mut session, DashLayerOps::Make("DOORS".into()))
        .expect("MAKE creates and selects");
    let doors = layer_id(&app, "DOORS").expect("the created layer");
    assert_eq!(session.active_layer, doors);
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1, "create + select is one table step");
    assert_eq!(codes(&outcome), ["layer.created", "layer.current"]);

    // Undo restores the table; the session's active layer choice is not history,
    // exactly like DELETELAYER's fallback (documented, not undone).
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(layer_id(&app, "DOORS").is_none());
    assert_eq!(session.active_layer, doors, "the session choice stays");
}
#[test]
pub(crate) fn make_on_an_existing_layer_is_session_only() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    let before = revision(&app);
    let outcome = dash(&mut app, &mut session, DashLayerOps::Make("WALLS".into()))
        .expect("MAKE selects the existing layer");
    assert_eq!(session.active_layer, walls);
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(codes(&outcome), ["layer.current"]);
}

// ---------------------------------------------------------------------------
// COLOR / LTYPE / LWEIGHT / PLOT
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn color_accepts_a_bare_aci_and_refuses_bylayer() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    let before = revision(&app);

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Color {
            value: "3".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect("a bare ACI number is the command-line spelling");
    let color = attributes(&app, walls).color;
    assert_eq!(color.aci, Some(3), "bare 3 is normalised to aci:3");
    assert_eq!(color.rgb, crate::property_value::rgb_for_aci(3).unwrap());
    assert_eq!(revision(&app), Revision(before.0 + 1));

    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Color {
            value: "BYLAYER".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect_err("a layer colour cannot be ByLayer");
    assert!(
        format!("{error}").contains("layer.property.value"),
        "{error}"
    );
    assert_eq!(attributes(&app, walls).color.aci, Some(3), "unchanged");
}
#[test]
pub(crate) fn color_accepts_the_standard_names() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();
    dash(
        &mut app,
        &mut session,
        DashLayerOps::Color {
            value: "red".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect("AutoCAD's -LAYER Color prompt accepts the standard names");
    let color = attributes(&app, walls).color;
    assert_eq!(color.aci, Some(1), "red is ACI 1");
    assert_eq!(color.rgb, crate::property_value::rgb_for_aci(1).unwrap());
}
#[test]
pub(crate) fn ltype_requires_an_existing_table_entry() {
    let (mut app, mut session) = app_with_linetype();
    let walls = layer_id(&app, "WALLS").unwrap();

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Linetype {
            name: "DASHED".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect("DASHED exists in this drawing");
    assert_eq!(attributes(&app, walls).linetype, "DASHED");

    let before = revision(&app);
    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Linetype {
            name: "PHANTOM".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect_err("an unknown linetype is refused");
    assert!(
        format!("{error}").contains("layer.linetype_missing"),
        "{error}"
    );
    assert_eq!(attributes(&app, walls).linetype, "DASHED");
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn lweight_uses_the_layer_grammar_and_plot_sets_plottable() {
    let (mut app, mut session) = application_with_document();
    let walls = layer_id(&app, "WALLS").unwrap();

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Lineweight {
            value: "35".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect("35 is 0.35 mm in the layer grammar");
    assert_eq!(
        attributes(&app, walls).lineweight,
        cad_db::LayerLineWeight::Hundredths(35)
    );

    dash(
        &mut app,
        &mut session,
        DashLayerOps::Plot {
            plottable: false,
            layers: names(&["WALLS"]),
        },
    )
    .expect("PLOT N writes");
    assert!(!attributes(&app, walls).plottable);

    let error = dash(
        &mut app,
        &mut session,
        DashLayerOps::Lineweight {
            value: "999".into(),
            layers: names(&["WALLS"]),
        },
    )
    .expect_err("an out-of-range lineweight is refused");
    assert!(
        format!("{error}").contains("layer.property.value"),
        "{error}"
    );
    assert_eq!(
        attributes(&app, walls).lineweight,
        cad_db::LayerLineWeight::Hundredths(35)
    );
}

// ---------------------------------------------------------------------------
// Authorization and the read-only report
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_typed_writes_are_refused_in_viewer_mode() {
    let (mut app, _) = application_with_document();
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    let before = revision(&app);

    let error = dash(&mut app, &mut viewer, DashLayerOps::New(names(&["DOORS"])))
        .expect_err("Viewer mode refuses a drawing write");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert!(layer_id(&app, "DOORS").is_none());
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // The read-only report stays Viewer-legal: `-LAYER` and `-LAYER ?` never go
    // through the write carrier.
    let report = execute(
        &mut app,
        &mut viewer,
        CommandId::Extended(ExtendedCommandId::DashLayer),
        CommandPayload::None,
    )
    .expect("-LAYER reports in Viewer mode");
    assert!(report.changes.is_none());
    assert!(report
        .diagnostics
        .iter()
        .any(|row| row.code == "layer.entry" && row.message.contains("'WALLS'")));
}
