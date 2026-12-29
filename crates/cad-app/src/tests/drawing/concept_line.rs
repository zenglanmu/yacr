
#[test]
fn a_concept_line_starting_on_an_existing_endpoint_does_not_split_it() {
    let (mut app, mut session) = app_without_geometry(Some(cad_domain::ApplicationDomain::Concept));
    draw_line(&mut app, &mut session, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0));
    let meeting = draw_line(&mut app, &mut session, p3(2.0, 0.0, 0.0), p3(2.0, 1.0, 0.0));
    assert!(!meeting
        .diagnostics
        .iter()
        .any(|row| row.code == "sticky.line_split"));
    let lines = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .count();
    assert_eq!(lines, 2, "an endpoint meeting is not a split");
}
