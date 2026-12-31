//! DIMARC / DIMJOGGED create-command contract tests (Round 56).
//!
//! Both commands write one real `Dimension` through the shared synthesis and
//! the single create funnel: one transaction, one undo step, active layer.
//! Typed payloads, selection-based forms (one ARC / CIRCLE-or-ARC), measurement,
//! synthesized display/text, undo/redo, named refusals and the DXF/DWG
//! export → re-import round trip are pinned here.

#![allow(unused_imports, unused_macros)]
use super::dimension_radial::{
    approx, dimension, display_lines, distance, drawn_text, radial_app, ARC_ID, CIRCLE_ID, LINE_ID,
};
use super::*;
use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};
use cad_connector_acadrust::{AcadrustImporter, ImportLimits, ImportRequest, Importer};
use std::sync::Arc;

fn arc_payload() -> CommandPayload {
    CommandPayload::DimArc(Box::new(DimArcCommand {
        center: point(0.0, 0.0),
        radius: 5.0,
        start_angle: 0.0,
        end_angle: std::f64::consts::FRAC_PI_2,
    }))
}

fn jogged_selection_payload() -> CommandPayload {
    CommandPayload::DimJogged(Box::new(DimJoggedCommand {
        definition: None,
        chord: None,
        override_center: point(12.0, 0.0),
        jog_point: point(8.0, 0.0),
        jog_angle: std::f64::consts::FRAC_PI_4,
    }))
}

fn jogged_explicit_payload() -> CommandPayload {
    CommandPayload::DimJogged(Box::new(DimJoggedCommand {
        definition: Some(point(0.0, 0.0)),
        chord: Some(point(0.0, 10.0)),
        override_center: point(20.0, 0.0),
        jog_point: point(10.0, 5.0),
        jog_angle: 0.0,
    }))
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6 && (a.z - b.z).abs() < 1e-6
}

#[test]
pub(crate) fn dimarc_typed_payload_measures_the_arc_and_draws_the_dimension_arc() {
    let (mut app, mut session) = radial_app(0.0);
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimArc),
        arc_payload(),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1);
    let dimension = dimension(&app, out.objects[0]);
    assert!(matches!(
        dimension.kind(),
        DimensionKind::ArcLength {
            is_partial: false,
            has_leader: false,
            ..
        }
    ));
    assert!(
        approx(dimension.measurement(), 5.0 * std::f64::consts::FRAC_PI_2),
        "arc length r*dtheta: {}",
        dimension.measurement()
    );
    assert_eq!(drawn_text(&dimension), "7.85");
    assert_eq!(
        dimension
            .display()
            .iter()
            .filter(|child| matches!(child, SemanticGeometry::Arc { .. }))
            .count(),
        1,
        "one dimension arc"
    );
    match &dimension.definition().points {
        DimensionPoints::ArcLength {
            center,
            first_extension,
            second_extension,
            arc_point,
            ..
        } => {
            assert_eq!(*center, point(0.0, 0.0));
            assert!(close(*first_extension, point(5.0, 0.0)));
            assert!(close(*second_extension, point(0.0, 5.0)));
            let expected = point(
                5.0 * std::f64::consts::FRAC_PI_4.cos(),
                5.0 * std::f64::consts::FRAC_PI_4.sin(),
            );
            assert!(close(*arc_point, expected), "{arc_point:?}");
        }
        other => panic!("expected ArcLength points, got {other:?}"),
    }
    let changes = out.changes.expect("change set");
    assert_eq!(changes.before, before);
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one entity");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
}

#[test]
pub(crate) fn dimarc_selection_form_uses_the_selected_arc_and_undo_redo_symmetry() {
    let (mut app, mut session) = radial_app(0.0);
    session.selection = SelectionSet::from_refs(vec![ref_of(ARC_ID)]);
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimArc),
        CommandPayload::None,
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1);
    let dimension = dimension(&app, out.objects[0]);
    assert!(matches!(dimension.kind(), DimensionKind::ArcLength { .. }));
    // ARC_ID: centre (10, 0), radius 4, start 0, sweep 1.5 -> 4*1.5.
    assert!(
        approx(dimension.measurement(), 6.0),
        "selected ARC measurement: {}",
        dimension.measurement()
    );
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
    let entity_id = EntityId(out.objects[0].0);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(entity_id)
        .is_none());
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .unwrap();
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(entity_id)
        .is_some());
    assert_ne!(revision(&app), before);
}

#[test]
pub(crate) fn dimjogged_selection_form_measures_the_radius_and_writes_on_the_active_layer() {
    let (mut app, mut session) = radial_app(0.0);
    session.selection = SelectionSet::from_refs(vec![ref_of(CIRCLE_ID)]);
    execute(
        &mut app,
        &mut session,
        CommandId::SetActiveLayer,
        CommandPayload::ActiveLayer(LayerId(3)),
    )
    .unwrap();
    let before = revision(&app);
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimJogged),
        jogged_selection_payload(),
    )
    .unwrap();
    assert_eq!(out.objects.len(), 1);
    let dimension = dimension(&app, out.objects[0]);
    match dimension.kind() {
        DimensionKind::LargeRadial { jog_angle } => {
            assert!(approx(jog_angle, std::f64::consts::FRAC_PI_4));
        }
        other => panic!("expected LargeRadial, got {other:?}"),
    }
    assert!(
        approx(dimension.measurement(), 5.0),
        "definition->chord distance: {}",
        dimension.measurement()
    );
    assert_eq!(drawn_text(&dimension), "R5");
    assert_eq!(
        display_lines(&dimension).len(),
        3,
        "radial, jog and connector"
    );
    match &dimension.definition().points {
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => {
            assert!(close(*definition, point(0.0, 0.0)));
            assert!(close(*chord, point(5.0, 0.0)));
            assert!(close(*override_center, point(12.0, 0.0)));
            assert!(close(*jog, point(8.0, 0.0)));
        }
        other => panic!("expected LargeRadial points, got {other:?}"),
    }
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(out.objects[0].0))
        .expect("the dimension entity");
    assert_eq!(entity.layer, LayerId(3), "on the active layer");
    let changes = out.changes.expect("change set");
    assert_eq!(changes.after.0, before.0 + 1, "exactly one revision bump");
    assert_eq!(changes.changes.len(), 1, "one entity");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), 1);
}

#[test]
pub(crate) fn dimjogged_explicit_form_consumes_no_selection() {
    let (mut app, mut session) = radial_app(0.0);
    session.selection = SelectionSet::new();
    let out = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::DimJogged),
        jogged_explicit_payload(),
    )
    .unwrap();
    let dimension = dimension(&app, out.objects[0]);
    assert!(matches!(
        dimension.kind(),
        DimensionKind::LargeRadial { jog_angle } if approx(jog_angle, 0.0)
    ));
    assert!(approx(dimension.measurement(), 10.0));
    assert_eq!(drawn_text(&dimension), "R10");
    match &dimension.definition().points {
        DimensionPoints::LargeRadial {
            definition,
            chord,
            override_center,
            jog,
        } => {
            assert_eq!(*definition, point(0.0, 0.0));
            assert_eq!(*chord, point(0.0, 10.0));
            assert_eq!(*override_center, point(20.0, 0.0));
            assert_eq!(*jog, point(10.0, 5.0));
        }
        other => panic!("expected LargeRadial points, got {other:?}"),
    }
}

#[test]
pub(crate) fn dimarc_and_dimjogged_refusals_are_named_and_write_nothing() {
    let (mut app, mut session) = radial_app(0.0);
    let before = revision(&app);
    let dim_arc = CommandId::Extended(ExtendedCommandId::DimArc);
    let dim_jogged = CommandId::Extended(ExtendedCommandId::DimJogged);

    // Empty selection and a non-ARC selection.
    let error = execute(&mut app, &mut session, dim_arc, CommandPayload::None).unwrap_err();
    assert!(
        format!("{error:?}").contains("dimarc.selection"),
        "{error:?}"
    );
    session.selection = SelectionSet::from_refs(vec![ref_of(LINE_ID)]);
    let error = execute(&mut app, &mut session, dim_arc, CommandPayload::None).unwrap_err();
    assert!(format!("{error:?}").contains("dimarc.not_arc"), "{error:?}");

    // Degenerate typed inputs.
    for payload in [
        CommandPayload::DimArc(Box::new(DimArcCommand {
            center: point(0.0, 0.0),
            radius: 0.0,
            start_angle: 0.0,
            end_angle: std::f64::consts::FRAC_PI_2,
        })),
        CommandPayload::DimArc(Box::new(DimArcCommand {
            center: point(0.0, 0.0),
            radius: 5.0,
            start_angle: 0.0,
            end_angle: 0.0,
        })),
    ] {
        let error = execute(&mut app, &mut session, dim_arc, payload).unwrap_err();
        assert!(
            format!("{error:?}").contains("dimarc.degenerate"),
            "{error:?}"
        );
    }

    // Bare DIMJOGGED has no typed jog parameters.
    let error = execute(&mut app, &mut session, dim_jogged, CommandPayload::None).unwrap_err();
    assert!(
        format!("{error:?}").contains("dimjogged.argument"),
        "{error:?}"
    );
    // A non-CIRCLE/ARC selection.
    session.selection = SelectionSet::from_refs(vec![ref_of(LINE_ID)]);
    let error = execute(
        &mut app,
        &mut session,
        dim_jogged,
        jogged_selection_payload(),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimjogged.not_circle_or_arc"),
        "{error:?}"
    );
    // Explicit definition == chord.
    let error = execute(
        &mut app,
        &mut session,
        dim_jogged,
        CommandPayload::DimJogged(Box::new(DimJoggedCommand {
            definition: Some(point(0.0, 0.0)),
            chord: Some(point(0.0, 0.0)),
            override_center: point(20.0, 0.0),
            jog_point: point(10.0, 5.0),
            jog_angle: 0.0,
        })),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("dimjogged.degenerate"),
        "{error:?}"
    );

    assert_eq!(revision(&app), before, "a refused command must not write");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
pub(crate) fn dimarc_and_dimjogged_are_work_only() {
    let (mut app, mut session) = radial_app(0.0);
    session.switch_mode(AppMode::Viewer).unwrap();
    let before = revision(&app);
    for (id, payload) in [
        (
            CommandId::Extended(ExtendedCommandId::DimArc),
            arc_payload(),
        ),
        (
            CommandId::Extended(ExtendedCommandId::DimJogged),
            jogged_explicit_payload(),
        ),
    ] {
        let error = execute(&mut app, &mut session, id, payload).unwrap_err();
        assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    }
    assert_eq!(revision(&app), before);
}

fn assert_definition_points_match(a: &DimensionGeometry, b: &DimensionGeometry) {
    match (a.definition().points.clone(), b.definition().points.clone()) {
        (
            DimensionPoints::ArcLength {
                center: ac,
                first_extension: af,
                second_extension: asecond,
                arc_point: aa,
                first_leader: afl,
                second_leader: asl,
            },
            DimensionPoints::ArcLength {
                center: bc,
                first_extension: bf,
                second_extension: bsecond,
                arc_point: ba,
                first_leader: bfl,
                second_leader: bsl,
            },
        ) => {
            assert!(close(ac, bc) && close(af, bf) && close(asecond, bsecond));
            assert!(close(aa, ba) && close(afl, bfl) && close(asl, bsl));
        }
        (
            DimensionPoints::LargeRadial {
                definition: ad,
                chord: ach,
                override_center: aoc,
                jog: aj,
            },
            DimensionPoints::LargeRadial {
                definition: bd,
                chord: bch,
                override_center: boc,
                jog: bj,
            },
        ) => {
            assert!(close(ad, bd) && close(ach, bch));
            assert!(close(aoc, boc) && close(aj, bj));
        }
        (a, b) => panic!("expected the same new subtype points, got {a:?} vs {b:?}"),
    }
}

#[test]
pub(crate) fn created_arc_and_jogged_dimensions_round_trip_through_dxf_and_dwg() {
    for (is_arc, format, target) in [
        (true, ExportFormat::DxfText, DxfTarget::R2018),
        (true, ExportFormat::Dwg, DxfTarget::R2018),
        (false, ExportFormat::DxfText, DxfTarget::R2018),
        (false, ExportFormat::Dwg, DxfTarget::R2018),
    ] {
        let (mut app, mut session) = radial_app(0.0);
        let (id, payload) = if is_arc {
            (
                CommandId::Extended(ExtendedCommandId::DimArc),
                arc_payload(),
            )
        } else {
            (
                CommandId::Extended(ExtendedCommandId::DimJogged),
                jogged_explicit_payload(),
            )
        };
        execute(&mut app, &mut session, id, payload).unwrap();
        let stored = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let before = stored
            .entities()
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(before.len(), 1, "one created dimension");
        let (bytes, report) = export(&ExportRequest {
            database: &stored,
            document_id: DocumentId(1),
            space: ExportSpace::Model,
            format,
            acis_version: AcisVersion::default(),
            dxf_target: target,
            limits: ExportLimits::default(),
            units: Some(UnitContext::drawing_units()),
        })
        .expect("export succeeds");
        assert!(
            report.counts.converted >= 1,
            "the created dimension is recorded as converted"
        );
        let request = ImportRequest {
            document: DocumentId(1),
            database: DatabaseId(1),
            bytes: Arc::from(bytes.into_boxed_slice()),
            limits: ImportLimits::default(),
            generation: 0,
            xref: None,
        };
        let imported = AcadrustImporter::new()
            .import(&request, &|| false)
            .expect("re-import succeeds");
        let after = imported
            .database
            .entities()
            .filter_map(|entity| match &entity.geometry {
                SemanticGeometry::Dimension(dimension) => Some((**dimension).clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(after.len(), 1, "the dimension survives as a Dimension");
        match (before[0].kind(), after[0].kind()) {
            (
                DimensionKind::ArcLength {
                    radius: ar,
                    start_angle: astart,
                    end_angle: aend,
                    is_partial: ap,
                    has_leader: ah,
                },
                DimensionKind::ArcLength {
                    radius: br,
                    start_angle: bstart,
                    end_angle: bend,
                    is_partial: bp,
                    has_leader: bh,
                },
            ) => {
                assert!(approx(ar, br), "radius survives: {ar} vs {br}");
                assert!(approx(astart, bstart) && approx(aend, bend));
                assert_eq!((ap, ah), (bp, bh));
            }
            (
                DimensionKind::LargeRadial { jog_angle: aa },
                DimensionKind::LargeRadial { jog_angle: ba },
            ) => assert!(approx(aa, ba), "jog angle survives: {aa} vs {ba}"),
            (a, b) => panic!("subtype changed across export/import: {a:?} -> {b:?}"),
        }
        assert!(
            approx(before[0].measurement(), after[0].measurement()),
            "measurement survives: {} vs {}",
            before[0].measurement(),
            after[0].measurement()
        );
        assert_definition_points_match(&before[0], &after[0]);
    }
}
