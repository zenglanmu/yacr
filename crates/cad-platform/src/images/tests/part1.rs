#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

pub(crate) fn image_geometry(file: Option<&str>) -> SemanticGeometry {
    SemanticGeometry::Image {
        origin: p(0.0, 0.0),
        u: p(1.0, 0.0),
        v: p(0.0, 1.0),
        pixels: [10.0, 10.0],
        file: file.map(str::to_string),
        clip: None,
        visible: true,
        adjust: cad_domain::ImageAdjust::default(),
    }
}

pub(crate) fn entity(id: u128, geometry: SemanticGeometry, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbRasterImage".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order,
    }
}

pub(crate) fn database_with_images() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(entity(1, image_geometry(Some("logo.png")), 0))
        .unwrap();
    // A second reference to the same file must be reported once.
    builder
        .insert_entity(entity(2, image_geometry(Some("logo.png")), 1))
        .unwrap();
    // A nested compound image is still collected.
    builder
        .insert_entity(entity(
            3,
            SemanticGeometry::Compound(vec![image_geometry(Some("nested.jpg"))]),
            2,
        ))
        .unwrap();
    // An image with no key contributes nothing.
    builder
        .insert_entity(entity(4, image_geometry(None), 3))
        .unwrap();
    builder.finish().unwrap()
}

#[test]
pub(crate) fn collects_deduplicated_image_file_keys_including_compounds() {
    let db = database_with_images();
    assert_eq!(
        requested_images(&db),
        vec!["logo.png".to_string(), "nested.jpg".to_string()]
    );
}

#[test]
pub(crate) fn image_report_summary_is_stable() {
    let report = ImageLoadReport {
        requested: vec!["a.png".into()],
        loaded: vec!["a.png".into()],
        unresolved: Vec::new(),
        failed: Vec::new(),
        bytes: 16,
    };
    assert!(!report.is_empty());
    assert_eq!(
        report.summary(),
        "requested=1 loaded=1 unresolved=0 failed=0 bytes=16"
    );
    assert!(ImageLoadReport::default().is_empty());
}

/// A 2x2 RGBA PNG, generated so the test needs no committed binary fixture.
pub(crate) fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(rgba).unwrap();
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn scratch(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("yacr-image-test-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn valid_png_decodes_and_lands_in_the_cache_under_its_sanitized_key() {
    use cad_resources::{ResourceKey, ResourceLimits};
    let dir = scratch("valid");
    let pixels: Vec<u8> = vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 10, 20, 30, 255,
    ];
    std::fs::write(dir.join("Logo.PNG"), encode_png(2, 2, &pixels)).unwrap();

    let (cache, report) = local::load_image_cache(
        &["Logo.PNG".to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(report.requested, vec!["Logo.PNG".to_string()]);
    assert_eq!(report.loaded, vec!["Logo.PNG".to_string()]);
    assert!(report.unresolved.is_empty());
    assert!(report.failed.is_empty());
    assert_eq!(report.bytes, 16);
    let key = ResourceKey::sanitize("Logo.PNG");
    assert_eq!(key.as_str(), "logo.png");
    let decoded = cache.get(&key).expect("decoded image is cached");
    assert_eq!((decoded.width, decoded.height), (2, 2));
    assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn missing_file_is_reported_and_never_inserted() {
    use cad_resources::ResourceLimits;
    let dir = scratch("missing");
    let (cache, report) = local::load_image_cache(
        &["absent.png".to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();
    assert_eq!(report.unresolved, vec!["absent.png".to_string()]);
    assert!(report.loaded.is_empty());
    assert!(report.failed.is_empty());
    assert!(cache.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn undecodable_file_is_reported_as_failed_not_loaded() {
    use cad_resources::ResourceLimits;
    let dir = scratch("undecodable");
    std::fs::write(dir.join("broken.png"), b"not really a png").unwrap();
    let (cache, report) = local::load_image_cache(
        &["broken.png".to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();
    assert!(report.unresolved.is_empty());
    assert!(report.loaded.is_empty());
    assert_eq!(report.failed.len(), 1);
    assert!(report.failed[0].starts_with("broken.png: "));
    assert!(cache.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn path_escape_is_rejected_before_any_read() {
    use cad_resources::ResourceLimits;
    let parent = scratch("escape");
    let drawing = parent.join("drawing");
    std::fs::create_dir_all(&drawing).unwrap();
    // A real file outside the drawing directory that must never be loaded.
    std::fs::write(parent.join("secret.png"), encode_png(1, 1, &[9, 9, 9, 255])).unwrap();

    let (cache, report) = local::load_image_cache(
        &["../secret.png".to_string(), "/etc/passwd".to_string()],
        Some(&drawing),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();
    assert_eq!(
        report.unresolved,
        vec!["../secret.png".to_string(), "/etc/passwd".to_string()]
    );
    assert!(report.loaded.is_empty());
    assert!(cache.is_empty());
    let _ = std::fs::remove_dir_all(&parent);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn drawing_directory_wins_over_the_explicit_images_directory() {
    use cad_resources::{ResourceKey, ResourceLimits};
    let drawing = scratch("root-drawing");
    let pack = scratch("root-pack");
    // Same logical key in both roots: the drawing-relative file must win.
    std::fs::write(drawing.join("logo.png"), encode_png(1, 1, &[1, 2, 3, 255])).unwrap();
    std::fs::write(pack.join("logo.png"), encode_png(1, 1, &[4, 5, 6, 255])).unwrap();

    let (cache, report) = local::load_image_cache(
        &["logo.png".to_string()],
        Some(&drawing),
        Some(&pack),
        &ResourceLimits::default(),
    )
    .unwrap();
    assert_eq!(report.loaded, vec!["logo.png".to_string()]);
    let decoded = cache
        .get(&ResourceKey::sanitize("logo.png"))
        .expect("cached");
    assert_eq!(&decoded.rgba[0..4], &[1, 2, 3, 255]);
    let _ = std::fs::remove_dir_all(&drawing);
    let _ = std::fs::remove_dir_all(&pack);
}

/// Two references with the same base name but different directories must
/// produce distinct keys and both survive in the cache (R6: no silent
/// collision).
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn same_base_name_in_two_directories_keeps_distinct_keys() {
    use cad_resources::{image_resource_key, ResourceLimits};
    let dir = scratch("collision");
    std::fs::create_dir_all(dir.join("a")).unwrap();
    std::fs::create_dir_all(dir.join("b")).unwrap();
    std::fs::write(
        dir.join("a").join("logo.png"),
        encode_png(1, 1, &[1, 2, 3, 255]),
    )
    .unwrap();
    std::fs::write(
        dir.join("b").join("logo.png"),
        encode_png(1, 1, &[4, 5, 6, 255]),
    )
    .unwrap();

    let (cache, report) = local::load_image_cache(
        &["a/logo.png".to_string(), "b/logo.png".to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();

    assert_eq!(
        report.loaded,
        vec!["a/logo.png".to_string(), "b/logo.png".to_string()]
    );
    assert_eq!(cache.len(), 2, "both textures must be cached separately");
    let a = image_resource_key("a/logo.png").unwrap();
    let b = image_resource_key("b/logo.png").unwrap();
    assert_ne!(a, b);
    assert_eq!(&cache.get(&a).unwrap().rgba[0..4], &[1, 2, 3, 255]);
    assert_eq!(&cache.get(&b).unwrap().rgba[0..4], &[4, 5, 6, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The stored key is lowercased but the filesystem may be case-sensitive:
/// `Textures/Logo.PNG` must resolve for a `textures/logo.png` request.
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn case_insensitive_components_resolve_a_differently_cased_file() {
    use cad_resources::image_resource_key;
    use cad_resources::ResourceLimits;
    let dir = scratch("case-insensitive");
    std::fs::create_dir_all(dir.join("Textures")).unwrap();
    std::fs::write(
        dir.join("Textures").join("Logo.PNG"),
        encode_png(1, 1, &[7, 8, 9, 255]),
    )
    .unwrap();

    let (cache, report) = local::load_image_cache(
        &["textures/logo.png".to_string()],
        Some(&dir),
        None,
        &ResourceLimits::default(),
    )
    .unwrap();
    assert_eq!(report.loaded, vec!["textures/logo.png".to_string()]);
    assert!(report.unresolved.is_empty(), "{:?}", report.unresolved);
    let decoded = cache
        .get(&image_resource_key("textures/logo.png").unwrap())
        .expect("the case-insensitive scan filled the lowercased key");
    assert_eq!(&decoded.rgba[0..4], &[7, 8, 9, 255]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A control character or a `..` escape is never attempted.
#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn control_character_and_traversal_keys_are_rejected() {
    use cad_resources::ResourceLimits;
    let dir = scratch("unsafe-keys");
    for key in ["../secret.png", "a/\u{1}b.png", "a/../b.png"] {
        let (cache, report) = local::load_image_cache(
            &[key.to_string()],
            Some(&dir),
            None,
            &ResourceLimits::default(),
        )
        .unwrap();
        assert_eq!(report.unresolved, vec![key.to_string()], "{key:?}");
        assert!(report.loaded.is_empty(), "{key:?}");
        assert!(cache.is_empty(), "{key:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn candidates_prefer_the_binary_side_images_dir() {
    let exe = std::path::Path::new("/opt/yacr/bin/yacr-linux");
    let candidates = local::image_dir_candidates(exe);
    assert_eq!(
        candidates[0],
        std::path::PathBuf::from("/opt/yacr/bin/images")
    );
    assert_eq!(candidates[1], std::path::PathBuf::from("/opt/yacr/images"));
    let app_exe = std::path::Path::new("/opt/Yacr.app/Contents/MacOS/yacr-macos");
    let app_candidates = local::image_dir_candidates(app_exe);
    assert_eq!(
        app_candidates[2],
        std::path::PathBuf::from("/opt/Yacr.app/Contents/Resources/images")
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
pub(crate) fn explicit_missing_image_dir_is_an_error_not_a_silent_fallback() {
    let missing = std::path::Path::new("/definitely/not/an/image/dir");
    let result =
        local::resolve_image_dir(Some(missing), std::path::Path::new("/opt/yacr/bin/yacr"));
    assert!(matches!(result, Err(cad_domain::CadError::InvalidInput(_))));
}

// --- document-owned mesh textures (ADR-0038 D3/D10) ---------------------

/// A canonical content-addressed key: 32 lowercase hex + `.png`.
pub(crate) const TEXTURE_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png";

pub(crate) fn database_with_texture(key: &str, bytes: Vec<u8>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_texture(key, std::sync::Arc::from(bytes))
        .expect("a canonical key with non-empty bytes");
    builder.finish().unwrap()
}

pub(crate) fn two_by_two_png() -> Vec<u8> {
    encode_png(
        2,
        2,
        &[
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 10, 20, 30, 255,
        ],
    )
}
