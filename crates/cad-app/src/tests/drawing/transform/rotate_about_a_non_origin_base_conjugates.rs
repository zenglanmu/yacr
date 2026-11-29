#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn rotate_about_a_non_origin_base_conjugates() {
    let (mut app, mut session) = drawing_app();
    // 90° about (1,0): (0,0) -> (1,-1); (10,0) -> (1,9).
    execute(
        &mut app,
        &mut session,
        CommandId::RotateEntities,
        CommandPayload::Rotate {
            refs: vec![ref_of(1)],
            base: point(1.0, 0.0),
            angle: std::f64::consts::FRAC_PI_2,
        },
    )
    .unwrap();
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => {
            assert!(
                (start.x - 1.0).abs() < 1e-9 && (start.y + 1.0).abs() < 1e-9,
                "{start:?}"
            );
            assert!(
                (end.x - 1.0).abs() < 1e-9 && (end.y - 9.0).abs() < 1e-9,
                "{end:?}"
            );
        }
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn mirror_across_a_non_origin_axis() {
    let (mut app, mut session) = drawing_app();
    // Reflection across the vertical line x = 1: x -> 2 - x, so the copied
    // segment (0,0)-(10,0) becomes (2,0)-(-8,0). The original is retained.
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MirrorEntities,
        CommandPayload::Mirror {
            refs: vec![ref_of(1)],
            axis_start: point(1.0, 0.0),
            axis_end: point(1.0, 1.0),
        },
    )
    .unwrap();
    let copy_id = EntityId(outcome.objects[0].0);
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(copy_id)
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => {
            assert!(
                (start.x - 2.0).abs() < 1e-9 && start.y.abs() < 1e-9,
                "{start:?}"
            );
            assert!((end.x + 8.0).abs() < 1e-9 && end.y.abs() < 1e-9, "{end:?}");
        }
        other => panic!("expected a line, got {other:?}"),
    }
    // The original is untouched.
    match &app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { end, .. } => assert!((end.x - 10.0).abs() < 1e-9),
        other => panic!("expected a line, got {other:?}"),
    }
}
#[test]
pub(crate) fn scale_with_an_empty_selection_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::ScaleEntities,
        CommandPayload::Scale {
            refs: Vec::new(),
            base: point(0.0, 0.0),
            factor: 2.0,
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn mirror_with_an_empty_selection_is_refused_without_change() {
    let (mut app, mut session) = drawing_app();
    let rev = revision(&app);
    let err = execute(
        &mut app,
        &mut session,
        CommandId::MirrorEntities,
        CommandPayload::Mirror {
            refs: Vec::new(),
            axis_start: point(0.0, 0.0),
            axis_end: point(1.0, 1.0),
        },
    )
    .unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)));
    assert_eq!(revision(&app), rev);
}
#[test]
pub(crate) fn mirror_reports_the_uncarried_style_override() {
    let mut app = single_line_app(Some(non_default_attributes()));
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MirrorEntities,
        CommandPayload::Mirror {
            refs: vec![ref_of(1)],
            axis_start: point(0.0, 0.0),
            axis_end: point(1.0, 1.0),
        },
    )
    .unwrap();
    assert_eq!(outcome.diagnostics.len(), 1, "{:?}", outcome.diagnostics);
    assert_eq!(outcome.diagnostics[0].code, "drawing.mirror.style");
    let copy_id = EntityId(outcome.objects[0].0);
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_render_attributes(copy_id),
        cad_db::EntityRenderAttributes::default(),
        "the copy inherits the layer style, and that is reported"
    );
}
