#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn has_document_textures_is_the_companion_to_requested_images() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let empty = builder.finish().unwrap();
    assert!(requested_images(&empty).is_empty());
    assert!(!has_document_textures(&empty));

    let with_texture = database_with_texture(TEXTURE_KEY, two_by_two_png());
    assert!(
        requested_images(&with_texture).is_empty(),
        "a mesh texture is not a file reference"
    );
    assert!(
        has_document_textures(&with_texture),
        "the 'any images?' branch must fire for a texture-only document"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn document_textures_decode_into_the_cache_without_a_file() {
    use cad_resources::ResourceLimits;
    let db = database_with_texture(TEXTURE_KEY, two_by_two_png());
    // A drawing directory that does not exist proves nothing was read from
    // disk: the bytes are database state.
    let missing = std::path::Path::new("/definitely/not/a/drawing/dir");
    let (cache, report) = local::load_image_cache_for_document(
        &db,
        &[],
        Some(missing),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(report.requested, vec![TEXTURE_KEY.to_string()]);
    assert_eq!(report.loaded, vec![TEXTURE_KEY.to_string()]);
    assert!(report.unresolved.is_empty());
    assert!(report.failed.is_empty());
    assert_eq!(report.bytes, 16, "2x2 RGBA");
    let decoded = cache
        .get(&cad_resources::ResourceKey(TEXTURE_KEY.to_string()))
        .expect("the mesh decode key is the batch's ResourceKey");
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn embedded_image_resources_decode_into_the_cache_without_a_file() {
    use cad_resources::{ResourceKey, ResourceLimits};
    const KEY: &str = "9f3a1c0d5e7b2468ace013579bdf2468.png";
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(7));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_resource(
            cad_domain::BundledKind::Image,
            KEY,
            "geomapimage.png",
            std::sync::Arc::from(two_by_two_png().into_boxed_slice()),
        )
        .unwrap();
    let db = builder.finish().unwrap();
    // A missing drawing directory proves nothing came from disk: the image
    // resource is document state, like a mesh texture.
    let missing = std::path::Path::new("/definitely/not/a/drawing/dir");
    let (cache, report) = local::load_image_cache_for_document(
        &db,
        &[KEY.to_string()],
        Some(missing),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(report.requested, vec![KEY.to_string()]);
    assert_eq!(report.loaded, vec![KEY.to_string()]);
    assert!(report.unresolved.is_empty());
    assert!(report.failed.is_empty());
    assert_eq!(
        cad_resources::image_resource_key(KEY),
        Some(ResourceKey(KEY.to_string())),
        "the representation's image-key normaliser must keep the content key intact"
    );
    let decoded = cache
        .get(&ResourceKey(KEY.to_string()))
        .expect("the embedded image decodes under its resource key");
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn an_undecodable_document_texture_is_reported_by_key_and_left_out() {
    use cad_resources::ResourceLimits;
    let db = database_with_texture(TEXTURE_KEY, b"not really a png".to_vec());
    let (cache, report) =
        local::load_image_cache_for_document(&db, &[], None, None, &ResourceLimits::default())
            .expect("one bad texture must not fail the whole load");

    assert_eq!(report.requested, vec![TEXTURE_KEY.to_string()]);
    assert!(report.loaded.is_empty());
    assert!(report.unresolved.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(
        report.failed[0].starts_with(&format!("{TEXTURE_KEY}: ")),
        "the failure names the key, got {:?}",
        report.failed
    );
    assert!(
        cache.is_empty(),
        "no placeholder may stand in for an undecodable texture"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn an_over_budget_document_texture_is_reported_and_not_cached() {
    use cad_resources::ResourceLimits;
    let db = database_with_texture(TEXTURE_KEY, two_by_two_png());
    let limits = ResourceLimits {
        // A 2x2 RGBA payload is 16 bytes; one byte of budget refuses it.
        total_bytes: 1,
        ..ResourceLimits::default()
    };
    let (cache, report) =
        local::load_image_cache_for_document(&db, &[], None, None, &limits).unwrap();
    assert!(report.loaded.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(report.failed[0].starts_with(&format!("{TEXTURE_KEY}: ")));
    assert!(cache.is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn a_document_texture_wins_over_a_same_named_file_reference() {
    use cad_resources::{ResourceKey, ResourceLimits};
    let dir = scratch("doc-texture-wins");
    // A file under the exact same logical key, with different pixels.
    std::fs::write(dir.join(TEXTURE_KEY), encode_png(1, 1, &[9, 9, 9, 255])).unwrap();
    let db = database_with_texture(TEXTURE_KEY, two_by_two_png());

    let (cache, report) = local::load_image_cache_for_document(
        &db,
        &[TEXTURE_KEY.to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(
        report.requested,
        vec![TEXTURE_KEY.to_string()],
        "the key is requested once, as a document texture"
    );
    assert_eq!(report.loaded, vec![TEXTURE_KEY.to_string()]);
    let decoded = cache.get(&ResourceKey(TEXTURE_KEY.to_string())).unwrap();
    assert_eq!(
        (decoded.width, decoded.height),
        (2, 2),
        "the document bytes win over the same-named file"
    );
    assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn without_document_textures_the_report_is_identical_to_the_file_only_pass() {
    use cad_resources::ResourceLimits;
    let dir = scratch("doc-texture-parity");
    std::fs::write(dir.join("logo.png"), encode_png(1, 1, &[1, 2, 3, 255])).unwrap();
    let requested = vec!["logo.png".to_string(), "../escape.png".to_string()];
    let db = database_with_images(); // no textures

    let (file_cache, file_report) =
        local::load_image_cache(&requested, Some(&dir), None, &ResourceLimits::default()).unwrap();
    let (doc_cache, doc_report) = local::load_image_cache_for_document(
        &db,
        &requested,
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(
        doc_report, file_report,
        "the document-aware pass must not change the file-based report"
    );
    assert_eq!(doc_cache.len(), file_cache.len());
    assert!(!has_document_textures(&db));
    let _ = std::fs::remove_dir_all(&dir);
}
