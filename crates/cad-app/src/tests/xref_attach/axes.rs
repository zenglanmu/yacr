//! Per-axis scale and three-dimensional insertion contracts for `-XREF ATTACH`.
//!
//! `SCALE sx sy sz` applies independent factors and `INSERT x y z` places the
//! reference on a Z coordinate; the transform stays
//! `T(insertion x, y, z) · Rz(rotation) · S(sx, sy, sz)`. The original
//! one-value `SCALE s` and two-value `INSERT x y` spellings keep their uniform
//! and `Z = 0` meaning. Every invalid per-axis scale or Z coordinate refuses
//! before any row, revision or undo entry is written.

use super::*;
use cad_domain::Point3;

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn attach_honors_per_axis_scale_and_z_insertion() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let mut request = spec("SITE", "site.dxf");
    request.scale = [2.0, 3.0, 0.5];
    request.rotation_degrees = 90.0;
    request.insertion = [10.0, 20.0, 30.0];
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("per-axis attach succeeds");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome.changes.is_some());

    let attached = diagnostic(&outcome, "xref.attached");
    assert!(
        attached.message.contains("(10, 20, 30)"),
        "{}",
        attached.message
    );
    assert!(
        attached.message.contains("scale (2, 3, 0.5)"),
        "{}",
        attached.message
    );
    assert!(
        attached.message.contains("rotation 90 deg"),
        "{}",
        attached.message
    );
    let axes = diagnostic(&outcome, "xref.attach_scale_axes");
    assert!(axes.message.contains("per-axis scale"), "{}", axes.message);
    assert!(axes.message.contains("(2, 3, 0.5)"), "{}", axes.message);
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|entry| entry.code != "xref.attach_scale_uniform"),
        "a non-uniform attach is not reported as uniform"
    );

    let drawing = db_of(&app);
    let row = drawing.external_reference("SITE").expect("row");
    let block_id = row.block.expect("block");
    let transform = insert_transform(drawing, block_id);
    // T(10,20,30) · Rz(90deg) · S(2,3,0.5):
    //   origin -> insertion point
    //   +X -> +Y scaled by 2, then placed
    //   +Y -> -X scaled by 3, then placed
    //   +Z -> +Z scaled by 0.5, then placed
    assert_point_near(
        transform.apply_point(point(0.0, 0.0, 0.0)),
        point(10.0, 20.0, 30.0),
    );
    assert_point_near(
        transform.apply_point(point(1.0, 0.0, 0.0)),
        point(10.0, 22.0, 30.0),
    );
    assert_point_near(
        transform.apply_point(point(0.0, 1.0, 0.0)),
        point(7.0, 20.0, 30.0),
    );
    assert_point_near(
        transform.apply_point(point(0.0, 0.0, 1.0)),
        point(10.0, 20.0, 30.5),
    );

    // The placement transform persists verbatim in the snapshot.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_transform = insert_transform(&reopened, block_id);
    assert_point_near(
        reopened_transform.apply_point(point(1.0, 0.0, 0.0)),
        point(10.0, 22.0, 30.0),
    );
    assert_point_near(
        reopened_transform.apply_point(point(0.0, 0.0, 1.0)),
        point(10.0, 20.0, 30.5),
    );

    // One undo removes the placement and the new rows, like the uniform form.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).external_reference("SITE").is_none());
    assert!(db_of(&app).block(block_id).is_none());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn attach_uniform_spelling_fills_all_three_axes() {
    let (mut app, mut session) = empty_host();
    let mut request = spec("SITE", "site.dxf");
    request.scale = [2.0, 2.0, 2.0];
    request.insertion = [1.0, 2.0, 0.0];
    let outcome = attach(
        &mut app,
        &mut session,
        &request,
        &[("site.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("uniform attach succeeds");
    let attached = diagnostic(&outcome, "xref.attached");
    assert!(
        attached.message.contains("uniform scale 2"),
        "{}",
        attached.message
    );
    assert!(
        attached.message.contains("(1, 2, 0)"),
        "{}",
        attached.message
    );
    let uniform = diagnostic(&outcome, "xref.attach_scale_uniform");
    assert!(
        uniform.message.contains("uniform factor applied to X/Y/Z"),
        "{}",
        uniform.message
    );
    assert!(uniform.message.contains("(2)"), "{}", uniform.message);
    assert!(
        outcome
            .diagnostics
            .iter()
            .all(|entry| entry.code != "xref.attach_scale_axes"),
        "a uniform attach is not reported as per-axis"
    );
    let drawing = db_of(&app);
    let block_id = drawing
        .external_reference("SITE")
        .and_then(|row| row.block)
        .expect("block");
    let transform = insert_transform(drawing, block_id);
    assert_point_near(
        transform.apply_point(point(1.0, 0.0, 0.0)),
        point(3.0, 2.0, 0.0),
    );
    assert_point_near(
        transform.apply_point(point(0.0, 0.0, 1.0)),
        point(1.0, 2.0, 2.0),
    );
}

#[test]
fn attach_refuses_invalid_per_axis_scales_and_z_insertion_with_zero_writes() {
    let (mut app, mut session) = empty_host();
    let before = revision(&app);
    let files = [("site.dxf", referenced_line_dxf("5.0"))];
    let scale_cases: [([f64; 3], &'static str); 7] = [
        ([0.0, 2.0, 3.0], "xref.attach_invalid_scale"),
        ([2.0, 0.0, 3.0], "xref.attach_invalid_scale"),
        ([2.0, 3.0, 0.0], "xref.attach_invalid_scale"),
        ([-1.0, 2.0, 3.0], "xref.attach_invalid_scale"),
        ([f64::NAN, 1.0, 1.0], "xref.attach_invalid_scale"),
        ([1.0, f64::INFINITY, 1.0], "xref.attach_invalid_scale"),
        ([1.0, 1.0, 2.0e6], "xref.attach_invalid_scale"),
    ];
    for (scale, expected) in scale_cases {
        let mut request = spec("SITE", "site.dxf");
        request.scale = scale;
        let error = attach(
            &mut app,
            &mut session,
            &request,
            &files,
            Some("/drawings/host.dxf"),
        )
        .expect_err("invalid per-axis scale refuses");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{scale:?}: {text}");
        assert_eq!(revision(&app), before, "{scale:?}");
        assert_eq!(undo_depth(&app), 0, "{scale:?}");
        assert!(db_of(&app).external_reference("SITE").is_none());
        assert!(db_of(&app).block_by_name("SITE").is_none());
    }
    let insert_cases: [([f64; 3], &'static str); 3] = [
        ([0.0, 0.0, f64::NAN], "xref.attach_invalid_insert"),
        ([0.0, 0.0, f64::INFINITY], "xref.attach_invalid_insert"),
        ([f64::NAN, 0.0, 0.0], "xref.attach_invalid_insert"),
    ];
    for (insertion, expected) in insert_cases {
        let mut request = spec("SITE", "site.dxf");
        request.insertion = insertion;
        let error = attach(
            &mut app,
            &mut session,
            &request,
            &files,
            Some("/drawings/host.dxf"),
        )
        .expect_err("invalid insertion Z refuses");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{insertion:?}: {text}");
        assert_eq!(revision(&app), before, "{insertion:?}");
        assert_eq!(undo_depth(&app), 0, "{insertion:?}");
        assert!(db_of(&app).external_reference("SITE").is_none());
        assert!(db_of(&app).block_by_name("SITE").is_none());
    }
}
