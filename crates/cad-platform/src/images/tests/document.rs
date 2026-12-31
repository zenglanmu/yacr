#![allow(unused_imports, unused_macros)]
use super::*;

/// A content-addressed key shaped like the one a GEOMAPIMAGE import records
/// (`<32 hex>.png`), so `is_valid_bundled_key` admits it.
const EMBEDDED_KEY: &str = "9f3a1c0d5e7b2468ace013579bdf2468.png";

fn database_with_embedded_image(key: &str, bytes: Vec<u8>) -> DrawingDatabase {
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
            key,
            "geomapimage.png",
            std::sync::Arc::from(bytes.into_boxed_slice()),
        )
        .unwrap();
    builder
        .insert_entity(entity(1, image_geometry(Some(key)), 0))
        .unwrap();
    builder.finish().unwrap()
}

/// The document-owned pass needs no filesystem: a bundled `BundledKind::Image`
/// resource (a GEOMAPIMAGE online-map PNG) decodes from the database bytes into
/// the cache under its content-addressed key — the exact key the representation
/// provider resolves for `cad:Image.file`.
#[test]
pub(crate) fn embedded_image_resources_decode_without_any_file_pass() {
    use cad_resources::{ResourceKey, ResourceLimits};
    let db = database_with_embedded_image(EMBEDDED_KEY, two_by_two_png());
    let requested = requested_images(&db);
    assert_eq!(requested, vec![EMBEDDED_KEY.to_string()]);

    let (cache, report) = load_document_image_cache(&db, &requested, &ResourceLimits::default());

    assert_eq!(report.requested, vec![EMBEDDED_KEY.to_string()]);
    assert_eq!(report.loaded, vec![EMBEDDED_KEY.to_string()]);
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(report.unresolved.is_empty(), "{:?}", report.unresolved);
    assert_eq!(report.bytes, 16, "2x2 RGBA");
    assert_eq!(
        cad_resources::image_resource_key(EMBEDDED_KEY),
        Some(ResourceKey(EMBEDDED_KEY.to_string())),
        "the representation's image-key normaliser must keep the content key intact"
    );
    let decoded = cache
        .get(&ResourceKey(EMBEDDED_KEY.to_string()))
        .expect("the embedded image decodes under its resource key");
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
    assert_eq!(&decoded.rgba[12..16], &[10, 20, 30, 255]);
}

/// A file-based `Image.file` key the document does not own is an explicit
/// `unresolved` entry, not a fabricated decode: there is no filesystem here.
#[test]
pub(crate) fn a_file_reference_the_document_does_not_supply_stays_unresolved() {
    use cad_resources::ResourceLimits;
    let db = database_with_images();
    let requested = requested_images(&db);
    let (cache, report) = load_document_image_cache(&db, &requested, &ResourceLimits::default());

    assert!(report.loaded.is_empty());
    assert!(report.failed.is_empty());
    assert_eq!(
        report.unresolved,
        vec!["logo.png".to_string(), "nested.jpg".to_string()]
    );
    assert_eq!(report.requested, report.unresolved);
    assert!(cache.is_empty(), "nothing may stand in for a missing file");
}

/// Undecodable bytes of an embedded image name the key and the resource code
/// and never enter the cache.
#[test]
pub(crate) fn an_undecodable_embedded_image_is_reported_by_key_and_left_out() {
    use cad_resources::ResourceLimits;
    let db = database_with_embedded_image(EMBEDDED_KEY, b"not really a png".to_vec());
    let (cache, report) =
        load_document_image_cache(&db, &[EMBEDDED_KEY.to_string()], &ResourceLimits::default());

    assert_eq!(report.requested, vec![EMBEDDED_KEY.to_string()]);
    assert!(report.loaded.is_empty());
    assert!(report.unresolved.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(
        report.failed[0].starts_with(&format!("{EMBEDDED_KEY}: ")),
        "the failure names the key, got {:?}",
        report.failed
    );
    assert!(
        report.failed[0].contains(cad_resources::codes::IMAGE_UNSUPPORTED_FORMAT),
        "the failure carries the stable resource code, got {:?}",
        report.failed
    );
    assert!(cache.is_empty());
}

/// An embedded image over the running byte budget is refused and reported, not
/// inserted partially.
#[test]
pub(crate) fn an_over_budget_embedded_image_is_reported_and_not_cached() {
    use cad_resources::ResourceLimits;
    let db = database_with_embedded_image(EMBEDDED_KEY, two_by_two_png());
    let limits = ResourceLimits {
        // A 2x2 RGBA payload is 16 bytes; one byte of budget refuses it.
        total_bytes: 1,
        ..ResourceLimits::default()
    };
    let (cache, report) = load_document_image_cache(&db, &[EMBEDDED_KEY.to_string()], &limits);
    assert!(report.loaded.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(report.failed[0].starts_with(&format!("{EMBEDDED_KEY}: ")));
    assert!(report.failed[0].contains(cad_resources::codes::RESOURCE_OVER_BUDGET));
    assert!(cache.is_empty());
}

/// The document's own image bytes win over a same-named file reference: the
/// key is reported once, as the document's resource, never as unresolved.
#[test]
pub(crate) fn a_document_image_resource_answers_a_same_spelled_file_reference() {
    use cad_resources::ResourceLimits;
    let db = database_with_embedded_image(EMBEDDED_KEY, two_by_two_png());
    let (cache, report) =
        load_document_image_cache(&db, &[EMBEDDED_KEY.to_string()], &ResourceLimits::default());
    assert_eq!(
        report.requested,
        vec![EMBEDDED_KEY.to_string()],
        "the key is requested once, as a document resource"
    );
    assert_eq!(report.loaded, vec![EMBEDDED_KEY.to_string()]);
    assert!(report.unresolved.is_empty());
    assert_eq!(cache.len(), 1);
}
