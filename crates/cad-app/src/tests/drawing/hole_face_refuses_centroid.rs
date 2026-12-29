
#[test]
fn hole_face_refuses_a_centroid_strictly_inside_a_circular_inner_loop() {
    // Concentric circles: the exact area centroid is the common centre, which
    // is strictly inside the radius-8 inner circle even though a radius-0.5
    // hole clears every boundary (distance 8 to the inner circle, 10 to the
    // outer one). Only the material-membership test refuses.
    let outer = circle_loop(p(0.0, 0.0, 1.0), 10.0);
    let inner = circle_loop(p(0.0, 0.0, 1.0), 8.0);
    let entity = face_with_loops(vec![outer, inner]);
    let (mut app, mut session, calls) = face_fixture(vec![entity]);
    select(&mut session, vec![face_of(BODY, 0, 1)]);
    let before = revision(&app);
    let error = run_hole(&mut app, &mut session, face_hole(1.0, Some(0.5)))
        .expect_err("centroid inside the circular inner loop");
    let text = refusal_text(error);
    assert!(text.starts_with("hole.face_bounds"), "{text}");
    assert!(
        text.contains("the hole (radius 0.50) does not fit inside the face boundary"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "no revision");
    assert!(!app.can_undo(&DocumentId(1)), "no undo");
    assert!(
        calls.lock().unwrap().is_empty(),
        "no kernel call before the refusal"
    );
}
