
#[test]
fn hole_face_uses_the_exact_slot_area_and_centroid() {
    let entity = face_with_loops(vec![slot_loop()]);
    let center = applied_face_hole_center(entity, 2.0, "the slot");
    assert_point_close(center, [10.0, 5.0, 1.0], "the slot");

    let (area, centroid) = loop_stats(&slot_loop(), &[]);
    assert!((area - (200.0 + 25.0 * PI)).abs() < 1e-9);
    assert!((centroid[0] - 10.0).abs() < 1e-9 && (centroid[1] - 5.0).abs() < 1e-9);
}
