//! Round 63 `FLATSHOT` options and exact projected curves.
//!
//! `FLATSHOT REPLACE` deletes the selected sources and inserts the reference in
//! the same transaction (undo restores both); `FLATSHOT EXPORT <path.dxf>`
//! produces the bounded ASCII DXF bytes through the app handoff while leaving
//! the drawing untouched; Viewer allows only EXPORT. Exact B-rep `Circle`/`Arc`
//! edges become exact `CIRCLE`/`ARC`/`ELLIPSE` members only when the whole edge
//! is visible or hidden against the display triangles; a partially occluded
//! edge keeps its sampled HLR `LINE` segments and reports
//! `flatshot.exact_edges_skipped`. The bare Round 62 contract is pinned by the
//! sibling `flatshot.rs` file.

use super::flatshot_options_helpers::*;
use super::view_curves_helpers::{close, drawing, entity, layer_entities, point3, run, sheet_app};
use super::*;

fn block_members(app: &Application, block_id: BlockId) -> Vec<DbEntity> {
    drawing(app)
        .block(block_id)
        .expect("block definition")
        .entities
        .iter()
        .map(|id| drawing(app).entity(*id).expect("member row").clone())
        .collect()
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn type_counts(members: &[DbEntity]) -> (usize, usize, usize, usize) {
    let lines = members
        .iter()
        .filter(|member| member.object.type_key == "AcDbLine")
        .count();
    let circles = members
        .iter()
        .filter(|member| member.object.type_key == "AcDbCircle")
        .count();
    let arcs = members
        .iter()
        .filter(|member| member.object.type_key == "AcDbArc")
        .count();
    let ellipses = members
        .iter()
        .filter(|member| member.object.type_key == "AcDbEllipse")
        .count();
    (lines, circles, arcs, ellipses)
}

#[test]
fn flatshot_option_parser_accepts_replace_and_export_only() {
    assert_eq!(
        parse_flatshot_argument("REPLACE", "FLATSHOT REPLACE"),
        Ok(FlatShotMode::Replace)
    );
    assert_eq!(
        parse_flatshot_argument("replace", "FLATSHOT replace"),
        Ok(FlatShotMode::Replace)
    );
    assert_eq!(
        parse_flatshot_argument("EXPORT out.dxf", "FLATSHOT EXPORT out.dxf"),
        Ok(FlatShotMode::Export {
            path: "out.dxf".into()
        })
    );
    assert_eq!(
        parse_flatshot_argument(
            "export C:\\tmp\\my view.DXF",
            "FLATSHOT EXPORT C:\\tmp\\my view.DXF"
        ),
        Ok(FlatShotMode::Export {
            path: "C:\\tmp\\my view.DXF".into()
        })
    );
    for (argument, code) in [
        ("", "flatshot.argument"),
        ("FOO", "flatshot.argument"),
        ("REPLACE REPLACE", "flatshot.argument"),
        ("REPLACE EXPORT out.dxf", "flatshot.argument"),
        ("EXPORT out.dxf extra", "flatshot.path"),
        ("EXPORT", "flatshot.path"),
        ("EXPORT out.txt", "flatshot.path"),
        ("EXPORT dir/", "flatshot.path"),
    ] {
        let error = parse_flatshot_argument(argument, &format!("FLATSHOT {argument}"))
            .expect_err("must refuse");
        assert!(
            error.contains(code),
            "{argument:?}: expected {code}, got {error}"
        );
    }
    assert!(flatshot_path_reason("out.dxf").is_none());
    assert!(flatshot_argument_reason("FLATSHOT FOO").starts_with("flatshot.argument:"));
}

#[test]
fn flatshot_replace_deletes_sources_inserts_reference_and_undo_restores_them() {
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let entity_count_before = drawing(&app).entity_count();
    let source_before = drawing(&app).entity(EntityId(10)).cloned().expect("source");

    let outcome =
        flatshot_option(&mut app, &mut session, FlatShotMode::Replace).expect("FLATSHOT REPLACE");

    assert_eq!(drawing(&app).revision(), Revision(revision_before.0 + 1));
    assert!(
        drawing(&app).entity(EntityId(10)).is_none(),
        "REPLACE deletes the selected 3D source"
    );
    let insert_id = outcome.objects[0].0;
    let insert = drawing(&app)
        .entity(EntityId(insert_id))
        .expect("insert")
        .clone();
    assert_eq!(insert.space, SpaceId::Model);
    assert_eq!(insert.layer, session.active_layer);
    assert!(matches!(insert.geometry, SemanticGeometry::Insert { .. }));
    assert_eq!(session.selection.refs().len(), 1);
    assert_eq!(session.selection.refs()[0].entity, EntityId(insert_id));
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "flatshot.replaced"),
        "{:?}",
        outcome.diagnostics
    );
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.created"));
    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    assert_eq!(
        block.entities.len(),
        8,
        "REPLACE writes the same 4 visible + 4 hidden top-view members as the bare form"
    );
    let hidden = layer_entities(drawing(&app), "FLATSHOT_HIDDEN");
    assert_eq!(hidden.len(), 4);
    assert!(drawing(&app)
        .layers()
        .any(|layer| layer.name == "FLATSHOT_HIDDEN"));

    // One undo restores the source and removes the block, reference, layers
    // and the created DASHED row.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        drawing(&app)
            .entity(EntityId(10))
            .cloned()
            .expect("source back"),
        source_before
    );
    assert!(drawing(&app).entity(EntityId(insert_id)).is_none());
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    assert_eq!(drawing(&app).entity_count(), entity_count_before);
    assert!(drawing(&app)
        .layers()
        .all(|layer| !layer.name.starts_with("FLATSHOT_")));
    assert!(drawing(&app)
        .linetypes()
        .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")));

    // Redo deletes the source again and restores the reference.
    run(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    assert!(drawing(&app).entity(EntityId(10)).is_none());
    assert!(drawing(&app).block_by_name("FLATSHOT").is_some());
}

#[test]
fn flatshot_export_writes_bounded_dxf_without_modifying_the_drawing() {
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let entity_count_before = drawing(&app).entity_count();
    let selection_before = session.selection.refs().to_vec();

    let outcome = flatshot_option(
        &mut app,
        &mut session,
        FlatShotMode::Export {
            path: "out/plate.dxf".into(),
        },
    )
    .expect("FLATSHOT EXPORT");

    // Read-only: no revision bump, no new row, no block/layer/linetype, same
    // selection; the outcome carries no changes.
    assert_eq!(drawing(&app).revision(), revision_before);
    assert_eq!(drawing(&app).entity_count(), entity_count_before);
    assert!(outcome.changes.is_none());
    assert!(outcome.objects.is_empty());
    assert_eq!(session.selection.refs(), selection_before.as_slice());
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    assert!(drawing(&app)
        .layers()
        .all(|layer| !layer.name.starts_with("FLATSHOT_")));
    assert!(drawing(&app)
        .linetypes()
        .all(|linetype| !linetype.name.eq_ignore_ascii_case("DASHED")));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.exported"));

    let output = app.take_flatshot_output().expect("DXF bytes handoff");
    assert_eq!(output.path, "out/plate.dxf");
    assert_eq!(output.visible, 4);
    assert_eq!(output.hidden, 4);
    assert_eq!(output.exact, 0);
    assert!(
        app.take_flatshot_output().is_none(),
        "the handoff is taken once"
    );
    let text = String::from_utf8(output.bytes).expect("ASCII DXF");
    assert!(
        text.starts_with("  0\r\nSECTION\r\n  2\r\nHEADER\r\n"),
        "{text:?}"
    );
    assert!(text.contains("  9\r\n$ACADVER\r\n  1\r\nAC1015\r\n"));
    assert!(text.contains("  2\r\nTABLES\r\n"));
    assert!(text.contains("  2\r\nLTYPE\r\n"));
    assert!(text.contains("  2\r\nDASHED\r\n"));
    assert!(text.contains("  49\r\n0.5\r\n"));
    assert!(text.contains("  49\r\n-0.25\r\n"));
    assert!(text.contains("  2\r\nFLATSHOT_VISIBLE\r\n"));
    assert!(text.contains("  2\r\nFLATSHOT_HIDDEN\r\n"));
    assert!(text.contains("  2\r\nENTITIES\r\n"));
    assert_eq!(
        text.matches("\r\n  0\r\nLINE\r\n").count(),
        8,
        "4 visible + 4 hidden box edges as LINE records"
    );
    assert_eq!(
        text.matches("\r\n  8\r\nFLATSHOT_HIDDEN\r\n").count(),
        4,
        "the hidden members carry the hidden layer"
    );
    assert!(
        text.matches("\r\n  6\r\nDASHED\r\n").count() >= 4,
        "hidden records name the dashed linetype"
    );
    assert!(!text.contains("BLOCKS"), "no block definition is written");
    assert!(
        text.ends_with("  0\r\nENDSEC\r\n  0\r\nEOF\r\n"),
        "{text:?}"
    );
    assert_eq!(text.matches("\r\n  0\r\nEOF\r\n").count(), 1);
}

#[test]
fn flatshot_export_refuses_bad_paths_with_zero_write_and_no_output() {
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    for path in ["out.txt", "", "dir/", "no-extension"] {
        let error = flatshot_option(
            &mut app,
            &mut session,
            FlatShotMode::Export { path: path.into() },
        )
        .expect_err("bad EXPORT path must refuse");
        let message = format!("{error}");
        assert!(message.contains("flatshot.path"), "{path:?}: {message}");
        assert!(
            message.contains("nothing was written"),
            "{path:?}: {message}"
        );
        assert_eq!(drawing(&app).revision(), revision_before);
        assert!(
            app.take_flatshot_output().is_none(),
            "{path:?}: no DXF handoff"
        );
        assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    }
}

#[test]
fn flatshot_viewer_refuses_insert_and_replace_but_allows_export() {
    let (mut app, _) = sheet_app(vec![entity(10, "AcDbSurface", box_sheet_body(), 1)]);
    let mut viewer = SessionState::new(DocumentId(1), AppMode::Viewer);
    select(&mut viewer, &[10]);
    let revision_before = drawing(&app).revision();

    let insert_error = run(
        &mut app,
        &mut viewer,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect_err("Viewer bare FLATSHOT");
    assert!(matches!(insert_error, CadError::PermissionDenied));
    let replace_error = flatshot_option(&mut app, &mut viewer, FlatShotMode::Replace)
        .expect_err("Viewer FLATSHOT REPLACE");
    assert!(matches!(replace_error, CadError::PermissionDenied));
    assert_eq!(drawing(&app).revision(), revision_before);
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());

    // EXPORT is Viewer-legal (it writes only a file, never drawing state).
    let outcome = flatshot_option(
        &mut app,
        &mut viewer,
        FlatShotMode::Export {
            path: "viewer.dxf".into(),
        },
    )
    .expect("Viewer FLATSHOT EXPORT");
    assert!(outcome.changes.is_none());
    assert_eq!(drawing(&app).revision(), revision_before);
    let output = app.take_flatshot_output().expect("export bytes");
    assert_eq!(output.path, "viewer.dxf");
    assert!(!output.bytes.is_empty());
}

#[test]
fn flatshot_top_view_exact_cylinder_writes_exact_circles_not_sampled_lines() {
    let (mut app, mut session) = sheet_app(vec![cylinder_body(10, 20.0, 20.0, 4.0, 10.0, 16)]);
    select(&mut session, &[10]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect("FLATSHOT exact cylinder");

    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.created"));
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.exact_edges_skipped"));

    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    assert_eq!(
        block.entities.len(),
        2,
        "top circle visible + bottom circle hidden; the 32 sampled rim chords are replaced"
    );
    let members = block_members(&app, block.id);
    let (lines, circles, arcs, ellipses) = type_counts(&members);
    assert_eq!((lines, circles, arcs, ellipses), (0, 2, 0, 0));
    let metadata = drawing(&app).block_metadata(block.id).expect("metadata");
    assert!(
        close(metadata.base_point.x, 20.0),
        "{:?}",
        metadata.base_point
    );
    assert!(
        close(metadata.base_point.y, 20.0),
        "{:?}",
        metadata.base_point
    );

    let visible_id = layer_id(&app, "FLATSHOT_VISIBLE");
    let hidden_id = layer_id(&app, "FLATSHOT_HIDDEN");
    let visible: Vec<DbEntity> = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    let hidden: Vec<DbEntity> = layer_entities(drawing(&app), "FLATSHOT_HIDDEN");
    assert_eq!(visible.len(), 1);
    assert_eq!(hidden.len(), 1);
    for (row, layer) in [(&visible[0], visible_id), (&hidden[0], hidden_id)] {
        assert_eq!(row.layer, layer);
        assert_eq!(row.space, SpaceId::Block(block.id));
        assert_eq!(row.object.type_key, "AcDbCircle");
        match &row.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } => {
                assert_eq!(center.z, 0.0, "paper-plane member");
                assert!(close(center.x, 20.0) && close(center.y, 20.0), "{center:?}");
                assert!(close(*radius, 4.0), "{radius}");
                assert!(close(normal.z, 1.0), "{normal:?}");
            }
            other => panic!("expected exact CIRCLE, got {other:?}"),
        }
    }
}

#[test]
fn flatshot_top_view_exact_half_arc_writes_an_exact_arc() {
    let (mut app, mut session) =
        sheet_app(vec![flat_half_arc_body(10, point3(2.0, 3.0, 0.0), 5.0, 16)]);
    select(&mut session, &[10]);
    run(
        &mut app,
        &mut session,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect("FLATSHOT exact arc");

    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    let members = block_members(&app, block.id);
    let (lines, circles, arcs, ellipses) = type_counts(&members);
    assert_eq!((lines, circles, arcs, ellipses), (0, 0, 1, 0));
    let visible = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].object.type_key, "AcDbArc");
    match &visible[0].geometry {
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            assert!(close(center.x, 2.0) && close(center.y, 3.0), "{center:?}");
            assert!(close(normal.z, 1.0));
            assert!(close(*radius, 5.0), "{radius}");
            assert!(close(*start, 0.0), "{start}");
            assert!(close(*sweep, std::f64::consts::PI), "{sweep}");
        }
        other => panic!("expected exact ARC, got {other:?}"),
    }
    assert!(layer_entities(drawing(&app), "FLATSHOT_HIDDEN").is_empty());
    let metadata = drawing(&app).block_metadata(block.id).expect("metadata");
    assert!(
        close(metadata.base_point.x, 2.0),
        "{:?}",
        metadata.base_point
    );
    assert!(
        close(metadata.base_point.y, 5.5),
        "{:?}",
        metadata.base_point
    );
}

#[test]
fn flatshot_tilted_exact_circle_writes_an_exact_ellipse() {
    let (mut app, mut session) =
        sheet_app(vec![flat_circle_body(10, point3(2.0, 3.0, 0.0), 4.0, 24)]);
    set_isometric_camera(&mut app);
    select(&mut session, &[10]);
    run(
        &mut app,
        &mut session,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect("FLATSHOT tilted exact circle");

    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    let members = block_members(&app, block.id);
    let (lines, circles, arcs, ellipses) = type_counts(&members);
    assert_eq!((lines, circles, arcs, ellipses), (0, 0, 0, 1));
    let visible = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].object.type_key, "AcDbEllipse");
    let sqrt2 = 2.0_f64.sqrt();
    let sqrt6 = 6.0_f64.sqrt();
    let expected_center = (1.0 / sqrt2, -5.0 / sqrt6);
    match &visible[0].geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            ..
        } => {
            assert!(
                close(center.x, expected_center.0) && close(center.y, expected_center.1),
                "center {:?} want {expected_center:?}",
                center
            );
            assert_eq!(center.z, 0.0);
            assert!(close(normal.z, 1.0));
            let major = major_axis.x.hypot(major_axis.y);
            assert!(close(major, 4.0), "major length {major}");
            assert!(
                close(*ratio, 1.0 / 3.0_f64.sqrt()),
                "ISO foreshortening ratio {ratio}"
            );
        }
        other => panic!("expected exact ELLIPSE, got {other:?}"),
    }
    assert!(layer_entities(drawing(&app), "FLATSHOT_HIDDEN").is_empty());
    let metadata = drawing(&app).block_metadata(block.id).expect("metadata");
    assert!(
        close(metadata.base_point.x, expected_center.0),
        "{:?}",
        metadata.base_point
    );
    assert!(
        close(metadata.base_point.y, expected_center.1),
        "{:?}",
        metadata.base_point
    );
}

#[test]
fn flatshot_partially_occluded_exact_circle_keeps_sampled_lines_and_reports_the_skip() {
    let (mut app, mut session) = sheet_app(vec![half_occluded_circle_body(
        10,
        point3(0.0, 0.0, 0.0),
        5.0,
        32,
    )]);
    select(&mut session, &[10]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect("FLATSHOT partially occluded");

    let skipped: Vec<_> = outcome
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "flatshot.exact_edges_skipped")
        .collect();
    assert_eq!(skipped.len(), 1, "{:?}", outcome.diagnostics);
    assert!(
        skipped[0].message.contains("1 exact"),
        "{}",
        skipped[0].message
    );

    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    let members = block_members(&app, block.id);
    let (lines, circles, arcs, ellipses) = type_counts(&members);
    assert_eq!(
        (circles, arcs, ellipses),
        (0, 0, 0),
        "a mixed-visibility edge emits no exact curve"
    );
    assert!(lines > 0);
    assert!(
        !layer_entities(drawing(&app), "FLATSHOT_VISIBLE").is_empty(),
        "the visible half stays as sampled LINEs"
    );
    assert!(
        !layer_entities(drawing(&app), "FLATSHOT_HIDDEN").is_empty(),
        "the occluded half stays as hidden sampled LINEs"
    );
    // The occluder's own boundary edges are still visible sampled lines.
    assert!(layer_entities(drawing(&app), "FLATSHOT_VISIBLE")
        .iter()
        .all(|row| row.object.type_key == "AcDbLine"));
}

#[test]
fn flatshot_mixes_exact_curves_with_sampled_box_lines() {
    let (mut app, mut session) = sheet_app(vec![
        entity(10, "AcDbSurface", box_sheet_body(), 1),
        cylinder_body(11, 30.0, 20.0, 4.0, 10.0, 16),
    ]);
    select(&mut session, &[10, 11]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::FlatShot,
        CommandPayload::None,
    )
    .expect("FLATSHOT mixed sources");

    let block = drawing(&app)
        .block_by_name("FLATSHOT")
        .expect("FLATSHOT block")
        .clone();
    let members = block_members(&app, block.id);
    let (lines, circles, arcs, ellipses) = type_counts(&members);
    assert_eq!(
        (lines, circles, arcs, ellipses),
        (8, 2, 0, 0),
        "box: 4 visible + 4 hidden LINEs; cylinder: 1 visible + 1 hidden CIRCLE"
    );
    assert_eq!(members.len(), 10);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.created"));
    // Bounds: box 0..10 in X/Y plus the cylinder circle (26..34, 16..24).
    let metadata = drawing(&app).block_metadata(block.id).expect("metadata");
    assert!(
        close(metadata.base_point.x, 17.0),
        "{:?}",
        metadata.base_point
    );
    assert!(
        close(metadata.base_point.y, 12.0),
        "{:?}",
        metadata.base_point
    );
    let visible = layer_entities(drawing(&app), "FLATSHOT_VISIBLE");
    let hidden = layer_entities(drawing(&app), "FLATSHOT_HIDDEN");
    assert_eq!(
        visible
            .iter()
            .filter(|row| row.object.type_key == "AcDbCircle")
            .count(),
        1
    );
    assert_eq!(
        hidden
            .iter()
            .filter(|row| row.object.type_key == "AcDbCircle")
            .count(),
        1
    );
}

#[test]
fn flatshot_export_carries_the_same_exact_circle_geometry() {
    let (mut app, mut session) = sheet_app(vec![cylinder_body(10, 20.0, 20.0, 4.0, 10.0, 16)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let outcome = flatshot_option(
        &mut app,
        &mut session,
        FlatShotMode::Export {
            path: "cylinder.dxf".into(),
        },
    )
    .expect("FLATSHOT EXPORT exact cylinder");
    assert_eq!(drawing(&app).revision(), revision_before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "flatshot.exported"));
    let output = app.take_flatshot_output().expect("DXF bytes");
    assert_eq!((output.visible, output.hidden, output.exact), (1, 1, 2));
    let text = String::from_utf8(output.bytes).expect("ASCII DXF");
    assert_eq!(
        text.matches("\r\n  0\r\nCIRCLE\r\n").count(),
        2,
        "one visible + one hidden exact CIRCLE record"
    );
    assert_eq!(text.matches("\r\n  0\r\nLINE\r\n").count(), 0);
    assert!(text.contains("\r\n  8\r\nFLATSHOT_VISIBLE\r\n"));
    assert!(text.contains("\r\n  8\r\nFLATSHOT_HIDDEN\r\n"));
    assert!(text.contains("\r\n  6\r\nDASHED\r\n"));
    assert!(
        text.contains("\r\n 40\r\n4.0\r\n"),
        "exact radius in the DXF: {text}"
    );
}

#[test]
fn flatshot_replace_refuses_over_budget_without_deleting_the_source() {
    // 2001 display edges exceed MAX_HIDDEN_EDGES; the shared HLR pass refuses
    // before any candidate mutation, so REPLACE deletes nothing.
    let edges: Vec<Vec<Point3>> = (0..=crate::app_drawing_view_hlr::MAX_HIDDEN_EDGES)
        .map(|index| {
            let x = index as f64;
            vec![point3(x, 0.0, 0.0), point3(x + 0.5, 0.0, 0.0)]
        })
        .collect();
    let body = SemanticGeometry::Body3d(Box::new(Body3d {
        kind: BodyKind::Wire,
        exact: BodyExact::Unavailable {
            reason: "budget fixture".into(),
        },
        display: BodyDisplay {
            mesh: Mesh::default(),
            edges,
            tolerance: None,
            precision: Precision::Analytic,
            completeness: Completeness::Complete,
        },
    }));
    let (mut app, mut session) = sheet_app(vec![entity(10, "AcDbBody", body, 1)]);
    select(&mut session, &[10]);
    let revision_before = drawing(&app).revision();
    let error = flatshot_option(&mut app, &mut session, FlatShotMode::Replace)
        .expect_err("over-budget REPLACE must refuse");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert_eq!(drawing(&app).revision(), revision_before);
    assert!(
        drawing(&app).entity(EntityId(10)).is_some(),
        "source survives a refused REPLACE"
    );
    assert!(drawing(&app).block_by_name("FLATSHOT").is_none());
    assert!(app.take_flatshot_output().is_none());
}
