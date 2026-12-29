
#[test]
fn hole_face_form_refuses_bad_token_shapes_values_and_feature_values() {
    for (argument, code) in [
        ("FACE", "hole.invalid_payload"),
        ("FACE 8", "hole.invalid_payload"),
        ("FACE 8 6 7", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14 2 3", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14 90 1", "hole.invalid_payload"),
        ("FACE 8 6 CBORE 14 2 CSINK 16 90", "hole.invalid_payload"),
        ("FACE 8 6 CSINK 14 90 CBORE 16 2", "hole.invalid_payload"),
        ("FACE x 6", "hole.invalid_payload"),
        ("FACE 8 y", "hole.invalid_payload"),
        ("FACE 0 6", "hole.diameter"),
        ("FACE -2 6", "hole.diameter"),
        ("FACE 8 0", "hole.depth"),
        ("FACE 8 -2", "hole.depth"),
        ("FACE 8 1000001", "hole.depth"),
        ("FACE 8 6 CBORE x 2", "hole.counterbore_diameter"),
        ("FACE 8 6 CBORE 0 2", "hole.counterbore_diameter"),
        ("FACE 8 6 CBORE 14 0", "hole.counterbore_depth"),
        ("FACE 8 6 CBORE 14 1000001", "hole.counterbore_depth"),
        ("FACE 8 6 CSINK x 90", "hole.countersink_diameter"),
        ("FACE 8 6 CSINK 0 90", "hole.countersink_diameter"),
        ("FACE 8 6 CSINK 14 x", "hole.countersink_angle"),
        ("FACE 8 6 CSINK 14 0", "hole.countersink_angle"),
        ("POINT 8 6 FACE 14 2", "hole.invalid_payload"),
        ("FACE POINT 8 6", "hole.invalid_payload"),
    ] {
        let error = parse_hole_argument(argument).expect_err(argument);
        assert!(error.starts_with(code), "{argument}: {error}");
    }
    for argument in ["FACE 8 6 7", "FACE 8 6 CBORE 14", "FACE 8 6 CSINK 14 90 1"] {
        let shape = parse_hole_argument(argument).expect_err(argument);
        assert!(
            shape.contains("HOLE FACE needs")
                && shape.contains("CBORE <diameter> <depth>")
                && shape.contains("CSINK <diameter> <angle>"),
            "the face-form refusal names the form and its options: {shape}"
        );
    }
}
