#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn revcloud_rectangular_polygonal_and_freehand_build_the_documented_rings() {
    let (mut app, mut session) = app_with_entities(Vec::new());

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Rectangular {
                first: point(0.0, 0.0),
                second: point(4.0, 4.0),
                reverse: false,
            },
            arc_length: Some(1.0),
        }),
    )
    .expect("rectangular cloud");
    let rect = outcome.objects[0].0;
    let (points, bulges, closed) = stored_polyline(&app, rect);
    assert!(closed && points.len() == 16);
    assert!(bulges.iter().all(|bulge| *bulge > 0.0));

    execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Polygonal {
                points: vec![
                    point(10.0, 0.0),
                    point(14.0, 0.0),
                    point(14.0, 4.0),
                    point(10.0, 4.0),
                ],
                closed: true,
                reverse: true,
            },
            arc_length: Some(1.0),
        }),
    )
    .expect("polygonal cloud");
    let polygonal = find_last_cloud(&app, rect);
    let (_, polygonal_bulges, polygonal_closed) = stored_polyline(&app, polygonal);
    assert!(polygonal_closed);
    assert!(
        polygonal_bulges.iter().all(|bulge| *bulge < 0.0),
        "reverse flips the arc side"
    );

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Freehand {
                points: vec![point(20.0, 0.0), point(24.0, 0.0), point(24.0, 4.0)],
                closed: false,
                reverse: false,
            },
            arc_length: Some(1.0),
        }),
    )
    .expect("freehand open cloud");
    let (points, _, closed) = stored_polyline(&app, outcome.objects[0].0);
    assert!(!closed);
    assert!(points.len() > 3);
}
pub(crate) fn find_last_cloud(app: &Application, except: u128) -> u128 {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| entity.id.0 != except)
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Polyline { .. }))
        .map(|entity| entity.id.0)
        .max()
        .expect("the polygonal cloud")
}
#[test]
pub(crate) fn revcloud_modify_adds_points_and_opens_the_picked_side() {
    let (mut app, mut session) = app_with_entities(Vec::new());
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Rectangular {
                first: point(0.0, 0.0),
                second: point(4.0, 4.0),
                reverse: false,
            },
            arc_length: Some(1.0),
        }),
    )
    .unwrap();
    let target = outcome.objects[0].0;
    let before = state(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Modify {
                target: ref_of(target),
                add_points: vec![point(2.0, 2.0)],
                erase_side: point(0.0, 0.0),
            },
            arc_length: Some(1.0),
        }),
    )
    .expect("Modify rewrites the cloud");
    assert_eq!(outcome.objects, vec![ObjectId(target)]);
    let (_, _, closed) = stored_polyline(&app, target);
    assert!(!closed, "erasing a side opens the cloud");
    assert_eq!(revision(&app).0, before.0 .0 + 1);
    assert_eq!(undo_depth(&app), before.1 + 1);
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .unwrap();
    let (_, _, closed) = stored_polyline(&app, target);
    assert!(closed, "undo restores the closed cloud");
}
#[test]
pub(crate) fn revcloud_refuses_calligraphy_and_bad_arc_lengths_without_writing() {
    let (mut app, mut session) = application_with_document();
    let before = state(&app);
    let message = refusal(
        execute(
            &mut app,
            &mut session,
            CommandId::RevisionCloud,
            cloud_payload(RevisionCloudOptions {
                mode: RevisionCloudMode::Style(RevCloudStyle::Calligraphy),
                arc_length: None,
            }),
        )
        .unwrap_err(),
    );
    assert!(message.contains("revcloud.style_unsupported"), "{message}");
    assert_untouched(&app, before);

    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let before = state(&app);
    let message = refusal(
        execute(
            &mut app,
            &mut session,
            CommandId::RevisionCloud,
            cloud_payload(RevisionCloudOptions {
                mode: RevisionCloudMode::Object,
                arc_length: Some(0.0),
            }),
        )
        .unwrap_err(),
    );
    assert!(message.contains("revcloud.invalid_arc_length"), "{message}");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn revcloud_refuses_a_line_and_a_multi_selection_without_writing() {
    let (mut app, mut session) = app_with_entities(vec![ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(4.0, 0.0),
        },
    )]);
    select(&mut app, &mut session, &[1]);
    let before = state(&app);
    let message = refusal(
        execute(
            &mut app,
            &mut session,
            CommandId::RevisionCloud,
            object_payload(),
        )
        .unwrap_err(),
    );
    assert!(message.contains("revcloud.not_convertible"), "{message}");
    assert_untouched(&app, before);

    let (mut app, mut session) = application_with_document();
    let first = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap()
    .objects[0]
        .0;
    let second = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(10.0, 10.0), point(14.0, 13.0)]),
    )
    .unwrap()
    .objects[0]
        .0;
    select(&mut app, &mut session, &[first, second]);
    let before = state(&app);
    let message = refusal(
        execute(
            &mut app,
            &mut session,
            CommandId::RevisionCloud,
            object_payload(),
        )
        .unwrap_err(),
    );
    assert!(message.contains("revcloud.selection"), "{message}");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn revcloud_rejects_a_wrong_payload_without_writing() {
    let (mut app, mut session) = application_with_document();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    select(&mut app, &mut session, &[created.objects[0].0]);
    let before = state(&app);
    let message = refusal(
        execute(
            &mut app,
            &mut session,
            CommandId::RevisionCloud,
            CommandPayload::Points(vec![point(0.0, 0.0)]),
        )
        .unwrap_err(),
    );
    assert!(message.contains("revcloud.payload"), "{message}");
    assert_untouched(&app, before);
}
#[test]
pub(crate) fn revcloud_bulge_arcs_really_bulge_outward() {
    let (mut app, mut session) = application_with_document();
    let created = execute(
        &mut app,
        &mut session,
        CommandId::CreateRectangle,
        CommandPayload::Points(vec![point(0.0, 0.0), point(4.0, 3.0)]),
    )
    .unwrap();
    let entity = created.objects[0].0;
    select(&mut app, &mut session, &[entity]);
    execute(
        &mut app,
        &mut session,
        CommandId::RevisionCloud,
        cloud_payload(RevisionCloudOptions {
            mode: RevisionCloudMode::Object,
            arc_length: Some(1.0),
        }),
    )
    .unwrap();
    let (points, bulges, _) = stored_polyline(&app, entity);
    let centre = point(2.0, 1.5);
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    for index in 0..points.len() {
        let start = points[index];
        let end = points[(index + 1) % points.len()];
        let chord_mid = Point3 {
            x: (start.x + end.x) * 0.5,
            y: (start.y + end.y) * 0.5,
            z: (start.z + end.z) * 0.5,
        };
        let Some(SemanticGeometry::Arc {
            center,
            radius,
            start: arc_start,
            sweep,
            ..
        }) = bulge_arc_geometry(start, end, bulges[index], normal)
        else {
            panic!("a 0.5 bulge is an arc");
        };
        let middle = arc_start + sweep * 0.5;
        let arc_mid = Point3 {
            x: center.x + radius * middle.cos(),
            y: center.y + radius * middle.sin(),
            z: centre.z,
        };
        let chord_distance = (chord_mid.x - centre.x).hypot(chord_mid.y - centre.y);
        let arc_distance = (arc_mid.x - centre.x).hypot(arc_mid.y - centre.y);
        assert!(
            arc_distance >= chord_distance,
            "edge {index} must not bulge inward"
        );
    }
}
