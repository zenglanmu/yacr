#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn explode_multileader_produces_leader_lines_text_and_arrow_mesh() {
    // AutoCAD's MLEADER explosion yields leader lines, the arrow object and the
    // annotation as MTEXT. This build derives exactly those display pieces:
    // straight path segments and the dogleg become LINEs, the arrowhead is its
    // triangle MESH (no 2D-solid variant exists), and the text becomes MTEXT.
    let style = MLeaderStyleValues {
        path_type: MLeaderPathType::StraightLineSegments,
        enable_landing: true,
        enable_dogleg: true,
        landing_distance: 2.0,
        landing_gap: 0.1,
        arrowhead_size: 0.5,
        text_height: 0.2,
        text_style: StyleId(0),
        text_style_name: "Standard".into(),
        text_font: None,
        scale_factor: 1.0,
        text_angle_type: MLeaderTextAngle::Horizontal,
    };
    let leader = MultiLeaderGeometry::created(
        style,
        "Standard".into(),
        2,
        point(0.0, 0.0),
        point(10.0, 0.0),
        "Hello leader".into(),
    )
    .expect("a valid created leader");
    let display = leader.display().to_vec();
    let (mut app, mut session) = single_app(
        SemanticGeometry::MultiLeader(Box::new(leader)),
        "AcDbMultiLeader",
    );
    let source = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(1))
        .cloned()
        .expect("the multileader source");
    select_one(&mut app, &mut session, 1);
    explode(&mut app, &mut session).unwrap();

    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "the multileader source is deleted"
    );
    let produced = model_geometry(&app);
    assert!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Line { .. }))
            .count()
            >= 2,
        "the path segment and the dogleg are LINEs: {produced:?}"
    );
    assert_eq!(
        produced
            .iter()
            .filter(|(_, geometry)| matches!(geometry, SemanticGeometry::Mesh(_)))
            .count(),
        1,
        "one arrowhead triangle mesh"
    );
    let (text_id, text) = produced
        .iter()
        .find_map(|(id, geometry)| match geometry {
            SemanticGeometry::Text { text, .. } => Some((*id, text.clone())),
            _ => None,
        })
        .expect("the annotation text is produced");
    assert_eq!(text, "Hello leader");
    let text_entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(text_id)
        .cloned()
        .expect("the produced text");
    assert_eq!(
        text_entity.object.type_key, "AcDbMText",
        "the leader annotation is MTEXT"
    );
    assert_eq!(
        produced.len(),
        display.len(),
        "the polyline path becomes one LINE per straight segment"
    );
    for (id, _) in &produced {
        let entity = app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(*id)
            .cloned()
            .expect("the produced entity");
        assert_eq!(entity.layer, source.layer);
        assert_eq!(entity.space, source.space);
        assert_eq!(entity.draw_order, source.draw_order);
    }
    assert_eq!(undo_depth(&app), 1);
}
