#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}
pub(crate) fn execute(
    app: &mut Application,
    session: &mut SessionState,
    ext: ExtendedCommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(CommandId::Extended(ext), CommandPayload::None),
    )
}
pub(crate) fn declared_units(unit: cad_domain::Unit, decimal_places: u8) -> UnitsCommand {
    UnitsCommand {
        declared: Some(DeclaredUnits {
            unit,
            decimal_places,
        }),
        length_format: None,
        angle_format: None,
        angle_precision: None,
        angle_base_degrees: None,
        angle_clockwise: None,
    }
}
pub(crate) fn units_settings() -> UnitsCommand {
    UnitsCommand {
        declared: None,
        length_format: None,
        angle_format: None,
        angle_precision: None,
        angle_base_degrees: None,
        angle_clockwise: None,
    }
}
#[test]
pub(crate) fn units_reports_the_live_document_header_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::Units).expect("UNITS is admitted");
    assert!(outcome.changes.is_none());
    let report = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "units.report")
        .expect("UNITS reports the display rule");
    // The hand-built document uses `UnitContext::drawing_units()`: drawing
    // units, 3 decimal places. The report must read that value, not a fixed 4.
    assert!(
        report
            .message
            .contains("drawing units with 3 decimal place"),
        "{}",
        report.message
    );
    let length = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "units.length_format")
        .expect("UNITS reports the live length format");
    assert!(length.message.contains("decimal"), "{}", length.message);
    let angle = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "units.angle_format")
        .expect("UNITS reports the live angular settings");
    assert!(
        angle.message.contains("decimal_degrees") && angle.message.contains("East"),
        "{}",
        angle.message
    );
    let gap = outcome
        .diagnostics
        .iter()
        .find(|row| row.code == "units.not_implemented")
        .expect("UNITS names the remaining boundary");
    assert!(gap.message.contains("INSUNITS"), "{}", gap.message);
    assert!(gap.message.contains("dialog"), "{}", gap.message);
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
#[test]
pub(crate) fn units_writes_the_declared_unit_and_precision_in_one_header_revision() {
    let (mut app, mut session) = application_with_document();
    let before = app.workspace.documents[&DocumentId(1)].revision();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(declared_units(cad_domain::Unit::Millimeter, 2)),
            ),
        )
        .expect("UNITS writes the declared unit");
    assert!(outcome.changes.is_some());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].revision().0,
        before.0 + 1
    );
    let units = &app.workspace.documents[&DocumentId(1)].units;
    assert_eq!(units.source, cad_domain::Unit::Millimeter);
    assert_eq!(units.display, cad_domain::Unit::Millimeter);
    assert_eq!(units.display_per_source, Some(1.0));
    assert_eq!(units.decimal_places, 2);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "units.set" && row.message.contains("2 decimal place")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "units.not_implemented"));
    assert!(
        !app.can_undo(&DocumentId(1)),
        "header settings have no undo patch kind"
    );

    // `-UNITS` is the same write path, not a second implementation.
    let dash = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashUnits),
                CommandPayload::Units(declared_units(cad_domain::Unit::Meter, 4)),
            ),
        )
        .expect("-UNITS writes the declared unit");
    assert!(dash.changes.is_some());
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].units.display,
        cad_domain::Unit::Meter
    );

    // Re-applying the same setting is a no-op with no revision.
    let after = revision(&app);
    let stable = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(declared_units(cad_domain::Unit::Meter, 4)),
            ),
        )
        .expect("an identical unit write is admitted");
    assert!(stable.changes.is_none());
    assert_eq!(revision(&app), after);
    assert!(stable
        .diagnostics
        .iter()
        .any(|row| row.code == "units.unchanged"));
}
#[test]
pub(crate) fn units_writes_length_and_angle_settings_in_one_header_revision() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let mut payload = units_settings();
    payload.length_format = Some(cad_db::LengthFormat::Architectural);
    payload.angle_format = Some(cad_db::AngleFormat::DegreesMinutesSeconds);
    payload.angle_precision = Some(3);
    payload.angle_base_degrees = Some(90.0);
    payload.angle_clockwise = Some(true);
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(payload),
            ),
        )
        .expect("UNITS writes the representable Units settings");
    assert!(outcome.changes.is_some());
    assert_eq!(revision(&app).0, before.0 + 1);
    let stored = *app.workspace.documents[&DocumentId(1)]
        .drawing
        .units_display();
    assert_eq!(stored.length_format, cad_db::LengthFormat::Architectural);
    assert_eq!(
        stored.angle_format,
        cad_db::AngleFormat::DegreesMinutesSeconds
    );
    assert_eq!(stored.angle_precision, 3);
    assert_eq!(stored.angle_base_degrees, 90.0);
    assert!(stored.angle_clockwise);
    assert_eq!(stored.base_direction(), Some("North"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "units.set_display" && row.message.contains("architectural")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "units.no_history"));
    assert!(!app.can_undo(&DocumentId(1)));

    // A declared-unit write and a settings write in one command stay one
    // revision: the settings go through the header patch and the declared unit
    // rides the same ChangeSet.
    let next = revision(&app);
    let mut combined = declared_units(cad_domain::Unit::Centimeter, 1);
    combined.angle_precision = Some(2);
    let both = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(combined),
            ),
        )
        .expect("a combined write is admitted");
    assert!(both.changes.is_some());
    assert_eq!(revision(&app).0, next.0 + 1);
    let document = &app.workspace.documents[&DocumentId(1)];
    assert_eq!(document.units.display, cad_domain::Unit::Centimeter);
    assert_eq!(document.units.decimal_places, 1);
    assert_eq!(document.drawing.units_display().angle_precision, 2);
}
#[test]
pub(crate) fn units_refuses_empty_out_of_range_and_viewer_writes() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(units_settings()),
            ),
        )
        .expect_err("an empty patch is refused");
    assert!(error.to_string().contains("units.empty"), "{error}");
    assert_eq!(revision(&app), before);

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(declared_units(cad_domain::Unit::Millimeter, 9)),
            ),
        )
        .expect_err("a precision above 8 is refused");
    assert!(
        error.to_string().contains("units.invalid_precision"),
        "{error}"
    );
    assert_eq!(revision(&app), before);

    let mut bad_angle = units_settings();
    bad_angle.angle_precision = Some(9);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(bad_angle),
            ),
        )
        .expect_err("an angular precision above 8 is refused");
    assert!(
        error.to_string().contains("units.invalid_angle_precision"),
        "{error}"
    );
    assert_eq!(revision(&app), before);

    let mut bad_base = units_settings();
    bad_base.angle_base_degrees = Some(f64::NAN);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::Units),
                CommandPayload::Units(bad_base),
            ),
        )
        .expect_err("a non-finite base angle is refused");
    assert!(
        error.to_string().contains("units.invalid_angle_base"),
        "{error}"
    );
    assert_eq!(revision(&app), before);

    session.switch_mode(AppMode::Viewer).unwrap();
    let viewer = app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::Units),
            CommandPayload::Units(declared_units(cad_domain::Unit::Millimeter, 2)),
        ),
    );
    assert!(viewer.is_err(), "Viewer may not declare the drawing units");
    assert_eq!(revision(&app), before);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].units,
        cad_domain::UnitContext::drawing_units()
    );
}
#[test]
pub(crate) fn units_settings_round_trip_through_document_json() {
    let (mut app, mut session) = application_with_document();
    let mut payload = units_settings();
    payload.length_format = Some(cad_db::LengthFormat::Fractional);
    payload.angle_format = Some(cad_db::AngleFormat::SurveyorsUnits);
    payload.angle_precision = Some(4);
    payload.angle_base_degrees = Some(45.5);
    payload.angle_clockwise = Some(true);
    app.execute(
        &mut session,
        command(
            CommandId::Extended(ExtendedCommandId::Units),
            CommandPayload::Units(payload),
        ),
    )
    .expect("settings write");

    let document = &app.workspace.documents[&DocumentId(1)];
    let snapshot = document
        .drawing
        .snapshot(
            document.units.clone(),
            document.identity.clone(),
            document.resource_keys.clone(),
            document.drawing.revision(),
        )
        .expect("snapshot");
    let block = snapshot
        .header
        .variables
        .get("units_display")
        .expect("a non-default setting is written");
    assert_eq!(block["length_format"], "fractional");
    assert_eq!(block["angle_format"], "surveyors_units");
    assert_eq!(block["angle_precision"], 4);
    assert_eq!(block["angle_base_degrees"], 45.5);
    assert_eq!(block["angle_clockwise"], true);

    let loaded = cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    assert_eq!(loaded.units_display(), document.drawing.units_display());

    // A default document writes no block at all: old archives stay identical.
    let (default_app, _session) = application_with_document();
    let default_document = &default_app.workspace.documents[&DocumentId(1)];
    let default_snapshot = default_document
        .drawing
        .snapshot(
            default_document.units.clone(),
            default_document.identity.clone(),
            default_document.resource_keys.clone(),
            default_document.drawing.revision(),
        )
        .expect("default snapshot");
    assert!(
        default_snapshot
            .header
            .variables
            .get("units_display")
            .is_none(),
        "the default block must not be written"
    );
}
#[test]
pub(crate) fn dim_lists_the_implemented_dimension_selectors_without_creating_one() {
    let (mut app, mut session) = application_with_document();
    let before = revision(&app);
    let outcome =
        execute(&mut app, &mut session, ExtendedCommandId::DimRouter).expect("DIM is admitted");
    assert!(outcome.changes.is_none());
    let names: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == "dim.available")
        .map(|row| row.message.clone())
        .collect();
    assert!(names.iter().any(|row| row.contains("DIMLINEAR")));
    assert!(names.iter().any(|row| row.contains("QDIM")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|row| row.code == "dim.router_only"));
    assert_eq!(revision(&app), before);
}
pub(crate) const REFUSALS: [(ExtendedCommandId, &str); 2] = [
    (
        ExtendedCommandId::DimExport,
        "dimex.unsupported: dimension-style export files are not modeled",
    ),
    (
        ExtendedCommandId::DimImport,
        "dimim.unsupported: dimension-style import files are not modeled",
    ),
];
#[test]
pub(crate) fn wave9_report_refusals_answer_with_their_exact_stable_reason() {
    for (ext, expected) in REFUSALS {
        let (mut app, mut session) = application_with_document();
        let before = revision(&app);
        let error = execute(&mut app, &mut session, ext).expect_err("a refusal never succeeds");
        match error {
            CadError::Unsupported(reason) => assert_eq!(reason, expected),
            other => panic!("{ext:?} must be Unsupported, got {other:?}"),
        }
        assert_eq!(revision(&app), before);
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(!ext.requires_work_mode(), "{ext:?} stays Viewer-legal");
    }
}
