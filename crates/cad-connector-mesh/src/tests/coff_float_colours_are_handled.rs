#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn coff_float_colours_are_handled() {
    let bytes = "COFF\n3 1 0\n\
0 0 0 0.5 0.25 0.75\n\
1 0 0 0.9 0.1 0.2\n\
0 1 0 0.0 1.0 0.5\n\
3 0 1 2\n";
    let drawing = OffImporter::new()
        .import(&request(bytes.as_bytes()), &|| false)
        .expect("float COFF imports");
    assert_eq!(one_mesh(&drawing).colors[0], [128, 64, 191]);
}
#[test]
pub(crate) fn ambiguous_off_colours_are_dropped_with_a_diagnostic() {
    let bytes = "COFF\n3 1 0\n\
0 0 0 0 0 1\n\
1 0 0 0 1 0\n\
0 1 0 1 0 0\n\
3 0 1 2\n";
    let drawing = OffImporter::new()
        .import(&request(bytes.as_bytes()), &|| false)
        .expect("geometry still imports");
    assert!(one_mesh(&drawing).colors.is_empty());
    assert!(codes(&drawing).contains(&off::DIAG_COLORS_DROPPED));
}
#[test]
pub(crate) fn partial_vertex_colours_are_dropped_with_a_diagnostic() {
    // The first vertex has no colour, the rest do: the mesh cannot carry a
    // partial per-vertex list, so all colours are dropped and reported.
    let bytes = "COFF\n3 1 0\n\
0 0 0\n\
1 0 0 255 0 0\n\
0 1 0 0 255 0\n\
3 0 1 2\n";
    let drawing = OffImporter::new()
        .import(&request(bytes.as_bytes()), &|| false)
        .expect("geometry still imports");
    assert!(one_mesh(&drawing).colors.is_empty());
    assert!(codes(&drawing).contains(&off::DIAG_COLORS_DROPPED));
}
#[test]
pub(crate) fn partial_colour_triple_is_rejected() {
    // Four tokens is `x y z <one colour channel>`: not a valid vertex line.
    let bytes = "OFF\n3 1 0\n0 0 0\n1 0 0\n0 1 0 255\n3 0 1 2\n";
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_MALFORMED_HEADER);
}
#[test]
pub(crate) fn off_alpha_and_face_colour_are_reported_as_dropped() {
    let bytes = "COFF\n3 1 0\n\
0 0 0 255 0 0 128\n\
1 0 0 0 255 0 128\n\
0 1 0 0 0 255 128\n\
3 0 1 2 7\n";
    let drawing = OffImporter::new()
        .import(&request(bytes.as_bytes()), &|| false)
        .expect("COFF imports");
    let codes = codes(&drawing);
    assert!(codes.contains(&off::DIAG_ALPHA_DROPPED));
    assert!(codes.contains(&off::DIAG_FACE_COLOR_NOT_IMPORTED));
    assert_eq!(one_mesh(&drawing).colors.len(), 3);
}
#[test]
pub(crate) fn unknown_off_variant_is_refused_by_stable_code() {
    let bytes = OFF_TRI.replacen("OFF", "NOFF", 1);
    // Detection routes the known family to the OFF adapter, where it refuses.
    assert_eq!(
        cad_connector_core::detect_format(bytes.as_bytes()),
        cad_connector_core::DrawingFormat::Off
    );
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_VARIANT_REFUSED);
    for variant in ["STOFF", "4OFF", "CNOFF"] {
        let bytes = format!("{variant}\n3 1 0\n0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n");
        corrupt_with(&off_error(bytes.as_bytes()), off::ERR_VARIANT_REFUSED);
    }
}
#[test]
pub(crate) fn off_truncated_file_is_corrupt_naming_the_shortfall() {
    let bytes = "OFF\n5 1 0\n0 0 0\n1 0 0\n";
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_TRUNCATED);
}
#[test]
pub(crate) fn off_trailing_data_is_corrupt() {
    let bytes = format!("{OFF_TRI}garbage\n");
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_TRAILING_DATA);
}
#[test]
pub(crate) fn off_non_finite_coordinate_is_corrupt() {
    let bytes = OFF_TRI.replace("0 0 0", "nan 0 0");
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_NON_FINITE);
}
#[test]
pub(crate) fn off_out_of_range_index_is_corrupt() {
    let bytes = OFF_TRI.replace("3 0 1 2", "3 0 1 3");
    corrupt_with(&off_error(bytes.as_bytes()), off::ERR_INDEX_RANGE);
}
#[test]
pub(crate) fn off_short_face_is_reported_partial() {
    let bytes = "OFF\n3 2 0\n0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n2 0 1\n";
    let drawing = OffImporter::new()
        .import(&request(bytes.as_bytes()), &|| false)
        .expect("the valid face still imports");
    assert_eq!(one_mesh(&drawing).triangles.len(), 1);
    assert!(codes(&drawing).contains(&off::DIAG_FACE_TOO_FEW_VERTICES));
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
#[test]
pub(crate) fn off_limits_are_invalid_input_with_real_counts() {
    let mut by_faces = request(OFF_FIXTURE);
    by_faces.limits.max_mesh_faces = Some(2);
    invalid_with(
        &OffImporter::new()
            .import(&by_faces, &|| false)
            .map(|_| ())
            .expect_err("face limit must reject"),
        &["3", "2"],
    );

    let mut by_indices = request(OFF_FIXTURE);
    by_indices.limits.max_mesh_face_indices = Some(8);
    invalid_with(
        &OffImporter::new()
            .import(&by_indices, &|| false)
            .map(|_| ())
            .expect_err("index limit must reject"),
        &["9", "8"],
    );
}
#[test]
pub(crate) fn off_cancellation_is_honoured() {
    assert!(matches!(
        OffImporter::new().import(&request(OFF_TRI.as_bytes()), &|| true),
        Err(CadError::Cancelled)
    ));
}
