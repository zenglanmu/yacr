#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn the_same_written_model_without_a_texture_reports_nothing_texture_related() {
    // Negative control: the same quad with a plain solid material and no §4v
    // placement is a solid-coloured preview mesh, and no texture diagnostic
    // may appear.
    let model = written_model(
        skpwright::Material::Solid {
            name: "Plain".into(),
            rgba: [30, 60, 90, 255],
            opacity: 1.0,
            colorize_type: 0,
        },
        None,
    );
    let bytes = write_and_reread(&model);
    let drawing = SkpImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the written solid imports");

    assert_eq!(drawing.database.entities().count(), 1);
    let entity = drawing.database.entities().next().expect("the entity");
    let mesh = preview_mesh(entity);
    assert!(mesh.uvs.is_empty(), "a solid has no UV set");
    assert!(mesh.texture.is_none(), "a solid names no texture");
    assert_eq!(
        drawing.database.textures().count(),
        0,
        "an untextured model registers no document asset"
    );

    let codes = codes_of(&drawing);
    for code in [
        DIAG_TEXTURES_NOT_SAMPLED,
        DIAG_UV_UNAVAILABLE,
        DIAG_TEXTURE_UNAVAILABLE,
        DIAG_BACK_TEXTURE_NOT_IMPORTED,
    ] {
        assert!(
            !codes.contains(&code),
            "{code} does not belong to an untextured model; got {codes:?}"
        );
    }
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}
