//! R59 `DIMASSOC` at the `cad-app` command layer: the closed modelled set,
//! default `2`, strict 0/1/2 grammar, creation gating of the bounded source
//! association and the explicit `DIMREASSOCIATE` escape hatch.

#![allow(unused_imports, unused_macros)]
use super::dimension_radial::{
    dimension, radial_app, radial_payload, radial_points, ARC_ID, CIRCLE_ID,
};
use super::*;

fn apply(assignments: &[(&str, &str)]) -> Vec<SysVarAssignment> {
    assignments
        .iter()
        .map(|(name, value)| SysVarAssignment {
            name: (*name).to_string(),
            value: (*value).to_string(),
        })
        .collect()
}

fn select(session: &mut SessionState, ids: &[u128]) {
    session
        .selection
        .replace(ids.iter().copied().map(ref_of).collect::<Vec<_>>());
}

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|d| d.code.as_str() == code)
}

fn entity_assoc(app: &Application, id: u128) -> Option<DimensionAssociativity> {
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(id))
        .expect("entity exists")
        .geometry
    {
        SemanticGeometry::Dimension(dimension) => dimension.assoc().cloned(),
        other => panic!("expected a dimension, got {other:?}"),
    }
}

#[test]
fn dimassoc_is_modelled_once_with_default_two_and_reports_without_writing() {
    let (mut app, mut session) = radial_app(0.0);
    let before = revision(&app);
    assert_eq!(
        MODELLED_SYSTEM_VARIABLES
            .iter()
            .filter(|candidate| **candidate == "DIMASSOC")
            .count(),
        1,
        "DIMASSOC appears exactly once in the closed set"
    );
    assert_eq!(MODELLED_SYSTEM_VARIABLES.len(), 63);
    assert_eq!(session.dim_assoc(), 2, "the documented default is 2");
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::SetVar,
        CommandPayload::SetVar("DIMASSOC".into()),
    )
    .expect("a modelled variable reports");
    let report = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "setvar.value")
        .expect("setvar.value diagnostic");
    assert!(
        report.message.contains("DIMASSOC = 2"),
        "{}",
        report.message
    );
    assert!(report.message.contains("integer"), "{}", report.message);
    assert_eq!(revision(&app), before, "reporting writes nothing");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn dimassoc_zero_and_one_create_non_associative_dimensions_with_named_notes() {
    for (value, code) in [
        (0u8, "dimassoc.unsupported"),
        (1u8, "dimassoc.non_associative"),
    ] {
        let (mut app, mut session) = radial_app(0.0);
        session.set_dim_assoc(value).expect("valid DIMASSOC value");
        let out = execute(
            &mut app,
            &mut session,
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, point(0.0, 6.0)),
        )
        .expect("DIMRADIUS");
        let dim_id = out.objects[0].0;
        assert!(
            has_diagnostic(&out, code),
            "DIMASSOC={value}: expected {code}, got {:?}",
            out.diagnostics
        );
        assert!(
            entity_assoc(&app, dim_id).is_none(),
            "DIMASSOC={value}: the new dimension is non-associative"
        );

        // The selected-ARC DIMARC path is gated the same way.
        select(&mut session, &[ARC_ID]);
        let out = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimArc),
            CommandPayload::None,
        )
        .expect("DIMARC");
        let arc_dim = out.objects[0].0;
        assert!(has_diagnostic(&out, code), "DIMARC at DIMASSOC={value}");
        assert!(entity_assoc(&app, arc_dim).is_none());
    }
}

#[test]
fn dimassoc_two_keeps_the_r58_creation_association() {
    let (mut app, mut session) = radial_app(0.0);
    assert_eq!(session.dim_assoc(), 2);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS");
    let dim_id = out.objects[0].0;
    assert!(
        !has_diagnostic(&out, "dimassoc.unsupported"),
        "no note when association is enabled"
    );
    assert!(!has_diagnostic(&out, "dimassoc.non_associative"));
    assert_eq!(
        entity_assoc(&app, dim_id),
        Some(DimensionAssociativity::new(
            EntityId(CIRCLE_ID),
            DimensionAssocAnchor::CenterRadius
        ))
    );
}

#[test]
fn dimassoc_zero_does_not_clear_an_existing_association_and_source_edits_still_rebuild() {
    let (mut app, mut session) = radial_app(0.0);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::DimRadius,
        radial_payload(CIRCLE_ID, point(0.0, 6.0)),
    )
    .expect("DIMRADIUS at the default DIMASSOC=2");
    let dim_id = out.objects[0].0;
    assert!(entity_assoc(&app, dim_id).is_some());
    session.set_dim_assoc(0).expect("valid DIMASSOC value");
    let moved = execute(
        &mut app,
        &mut session,
        CommandId::MoveEntities,
        CommandPayload::Move {
            refs: vec![ref_of(CIRCLE_ID)],
            delta: p3(2.0, 3.0, 0.0),
        },
    )
    .expect("MOVE circle");
    assert!(has_diagnostic(&moved, "dim.rebuilt"));
    assert!(
        entity_assoc(&app, dim_id).is_some(),
        "changing DIMASSOC never clears an existing record"
    );
    let (group10, _, _) = radial_points(&dimension(&app, ObjectId(dim_id)));
    assert_eq!(
        group10,
        p3(2.0, 3.0, 0.0),
        "the existing association still follows the moved circle"
    );
}

#[test]
fn explicit_dimreassociate_still_attaches_a_record_at_dimassoc_zero_and_one() {
    for value in [0u8, 1u8] {
        let (mut app, mut session) = radial_app(0.0);
        session.set_dim_assoc(value).expect("valid DIMASSOC value");
        let out = execute(
            &mut app,
            &mut session,
            CommandId::DimRadius,
            radial_payload(CIRCLE_ID, point(0.0, 6.0)),
        )
        .expect("DIMRADIUS");
        let dim_id = out.objects[0].0;
        assert!(entity_assoc(&app, dim_id).is_none());
        select(&mut session, &[dim_id, CIRCLE_ID]);
        let out = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::DimReassociate),
            CommandPayload::None,
        )
        .expect("DIMREASSOCIATE");
        assert!(has_diagnostic(&out, "dimreassociate.applied"));
        assert_eq!(
            entity_assoc(&app, dim_id),
            Some(DimensionAssociativity::new(
                EntityId(CIRCLE_ID),
                DimensionAssocAnchor::CenterRadius
            )),
            "DIMASSOC={value}: explicit reassociation still attaches"
        );
    }
}

#[test]
fn sysvdlg_applies_dimassoc_and_refuses_bad_values_without_writing() {
    let (mut app, mut session) = radial_app(0.0);
    let before = revision(&app);
    for (text, expected) in [("0", 0u8), ("1", 1u8), ("2", 2u8)] {
        let outcome = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(vec![SysVarAssignment {
                name: "DIMASSOC".into(),
                value: text.into(),
            }])),
        )
        .expect("valid DIMASSOC applies");
        assert_eq!(session.dim_assoc(), expected);
        assert!(
            outcome
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "sysvdlg.applied"
                    && diagnostic
                        .message
                        .contains(&format!("DIMASSOC = {expected}"))),
            "{:?}",
            outcome.diagnostics
        );
    }
    assert_eq!(
        revision(&app),
        before,
        "preference mirror: no drawing revision"
    );

    for bad in ["3", "-1", "1.0", "ON", "", "2 1"] {
        let error = execute(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::SysVarDialog),
            CommandPayload::SysVarDialog(SysVarDialogCommand::Apply(apply(&[("DIMASSOC", bad)]))),
        )
        .expect_err("an out-of-domain DIMASSOC value is refused");
        assert!(
            error.to_string().contains("sysvdlg.invalid_value"),
            "DIMASSOC={bad}: {error}"
        );
        assert!(
            error.to_string().contains("DIMASSOC"),
            "DIMASSOC={bad}: the refusal names DIMASSOC: {error}"
        );
    }
    assert_eq!(session.dim_assoc(), 2, "refusals changed nothing");
    assert_eq!(revision(&app), before);
    assert!(!app.can_undo(&DocumentId(1)));
}
