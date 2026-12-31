//! GEOMAPIMAGE online-map pixels become an embedded image resource.
//!
//! The synthetic drawing is built the way acadrust's own online-map test does
//! it (`stored_class = Some(ImageStoredClass { online_map: Some(OnlineMap) })`)
//! and written with the upstream `DwgWriter`, so the import exercises the real
//! reader and the class-body route. A plain RasterImage stays on its old path.

use super::*;

use acadrust::classes::{DxfClass, ProxyFlags};
use acadrust::entities::{
    ClipBoundary, ClipMode, ClipType, ImageStoredClass, OnlineMap, RasterImage,
};
use acadrust::types::{Color, DxfVersion, Handle, Vector2, Vector3};
use acadrust::CadDocument;

/// The serde shape of `OnlineMap` (its `placement` snapshot is private to
/// acadrust), used to construct the upstream type from outside the crate.
#[derive(serde::Serialize)]
struct OnlineMapFields {
    image_body: [Vector3; 3],
    image_size: Vector2,
    image_adjust: [u8; 3],
    mark: Vector3,
    level_of_detail: u8,
    resolution: i8,
    map_type: u8,
    pixels: Vec<u8>,
    reserved: [i32; 3],
    corners: [Vector3; 4],
    copyrights: Vec<String>,
    text_color: Color,
    text_height: f64,
    reserved_handle: Handle,
    definition: Handle,
    placement: ([Vector3; 3], Vec<Vector2>),
}

fn pixel_place(place: [Vector3; 3], rows: f64, pixel: Vector2) -> Vector3 {
    place[0] + place[1] * (pixel.x + 0.5) + place[2] * (rows - pixel.y - 0.5)
}

fn online_map(image: &RasterImage, pixels: Vec<u8>, corners: [Vector3; 4]) -> OnlineMap {
    let fields = OnlineMapFields {
        image_body: [Vector3::ZERO, Vector3::UNIT_X, Vector3::UNIT_Y],
        image_size: image.size,
        image_adjust: [50, 50, 0],
        mark: Vector3::new(102.0, 52.0, 0.0),
        level_of_detail: 17,
        resolution: -1,
        map_type: 1,
        pixels,
        reserved: [4, 8, 8],
        corners,
        copyrights: vec!["© Provider".into(), "Second line".into()],
        text_color: Color::Index(7),
        text_height: 2.5,
        reserved_handle: Handle::NULL,
        definition: Handle::NULL,
        placement: (
            [image.insertion_point, image.u_vector, image.v_vector],
            image.clip_boundary.vertices.clone(),
        ),
    };
    serde_json::from_value(serde_json::to_value(fields).expect("the online-map fields serialize"))
        .expect("the serde mirror matches OnlineMap's shape")
}

/// A 4x3 `GEOMAPIMAGE` with a polygonal `Outside` clip boundary, placed at
/// (100, 50) with two-unit pixel vectors.
fn geomapimage(width: u32, height: u32, pixels: Vec<u8>) -> RasterImage {
    geomapimage_at(Vector3::new(100.0, 50.0, 0.0), width, height, pixels)
}

/// The same synthetic map at an explicit insertion point, so a drawing can
/// carry several maps without stacking them on one spot.
fn geomapimage_at(origin: Vector3, width: u32, height: u32, pixels: Vec<u8>) -> RasterImage {
    let (w, h) = (width as f64, height as f64);
    let mut image = RasterImage::new("", origin, w, h);
    image.u_vector = Vector3::new(2.0, 0.0, 0.0);
    image.v_vector = Vector3::new(0.0, 2.0, 0.0);
    image.clipping_enabled = true;
    image.clip_boundary = ClipBoundary {
        clip_type: ClipType::Polygonal,
        clip_mode: ClipMode::Outside,
        vertices: vec![
            Vector2::new(-0.5, h - 0.5),
            Vector2::new(w - 0.5, h - 0.5),
            Vector2::new(w - 0.5, -0.5),
            Vector2::new(-0.5, -0.5),
        ],
    };
    let place = [image.insertion_point, image.u_vector, image.v_vector];
    let corners = [0, 1, 2, 3].map(|k| pixel_place(place, h, image.clip_boundary.vertices[k]));
    let map = online_map(&image, pixels, corners);
    image.stored_class = Some(Box::new(ImageStoredClass {
        dxf_name: "GEOMAPIMAGE".into(),
        cpp_class_name: "AcDbGeomapImage".into(),
        type_code: 500,
        reference_forms: [None, None],
        tail: Vec::new(),
        online_map: Some(Box::new(map)),
    }));
    image
}

fn drawing_with_images(images: Vec<RasterImage>) -> CadDocument {
    let mut doc = CadDocument::with_version(DxfVersion::AC1024);
    doc.classes.add_or_update(DxfClass {
        dxf_name: "GEOMAPIMAGE".into(),
        cpp_class_name: "AcDbGeomapImage".into(),
        application_name: "ObjectDBX Classes".into(),
        proxy_flags: ProxyFlags::NONE,
        instance_count: 1,
        was_zombie: false,
        is_an_entity: true,
        class_number: 500,
        item_class_id: 498,
        dwg_version: 0,
        maintenance_version: 0,
        unknown1: 0,
        unknown2: 0,
    });
    for image in images {
        doc.add_entity(EntityType::RasterImage(image))
            .expect("add the map image");
    }
    doc
}

fn drawing_with(image: RasterImage) -> CadDocument {
    drawing_with_images(vec![image])
}

fn import_images_with(images: Vec<RasterImage>) -> ImportedDrawing {
    let bytes = acadrust::DwgWriter::write_to_vec(&drawing_with_images(images))
        .expect("the synthetic GEOMAPIMAGE DWG writes");
    AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the synthetic GEOMAPIMAGE DWG imports")
}

fn import_with(image: RasterImage) -> ImportedDrawing {
    import_images_with(vec![image])
}

/// The expected logical name for an embedded map resource: the fixed R55
/// `geomapimage.png` collided across distinct contents, so the name is derived
/// from the content-addressed key.
fn expected_name(key: &str) -> String {
    format!("geomapimage-{key}")
}

fn png_key_and_pixels(image: &RasterImage) -> Vec<u8> {
    image
        .stored_class
        .as_ref()
        .and_then(|class| class.online_map.as_ref())
        .expect("the online map")
        .pixels
        .as_ref()
        .clone()
}

fn assert_map_metadata_reasons(reasons: &[String]) {
    let joined = reasons.join("\n");
    for needle in ["copyrights", "map_type", "level_of_detail", "resolution"] {
        assert!(
            joined.contains(needle),
            "the Partial reasons must name the unmodelled map metadata {needle:?}: {reasons:?}"
        );
    }
    assert!(
        joined.contains("GEOMAPIMAGE online map"),
        "the reasons must say which class they describe: {reasons:?}"
    );
}

#[test]
fn geomapimage_online_map_pixels_become_an_embedded_png_resource() {
    let image = geomapimage(4, 3, (0..48).collect());
    let expected_pixels = png_key_and_pixels(&image);
    let req = request(Vec::new());
    let acad = CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));
    let common = image.common.clone();
    let (geometry, completeness) = builder.convert(&EntityType::RasterImage(image), &common);

    let SemanticGeometry::Image {
        origin,
        u,
        v,
        pixels,
        file,
        clip,
        visible,
        adjust,
    } = geometry
    else {
        panic!("expected an image semantic, got {geometry:?}");
    };
    let key = file.expect("the inserted legacy GEOMAPIMAGE must now name a resource key");
    assert!(
        cad_domain::is_valid_bundled_key(cad_domain::BundledKind::Image, &key),
        "{key:?} must be <32 lowercase hex>.png"
    );
    assert_eq!(key.len(), 36, "{key:?}");
    assert!(key.ends_with(".png"), "{key:?}");
    assert!(
        key[..32]
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "{key:?}"
    );

    // Placement, pixel size, clip, visibility and the display transfer keep the
    // existing RasterImage semantics.
    assert_eq!(
        origin,
        Point3 {
            x: 100.0,
            y: 50.0,
            z: 0.0
        }
    );
    assert_eq!(
        u,
        Point3 {
            x: 2.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        v,
        Point3 {
            x: 0.0,
            y: 2.0,
            z: 0.0
        }
    );
    assert_eq!(pixels, [4.0, 3.0]);
    let clip = clip.expect("clipping is enabled on the map");
    assert!(!clip.inside, "the map's ClipMode::Outside stays outside");
    assert_eq!(
        clip.vertices,
        vec![[-0.5, 2.5], [3.5, 2.5], [3.5, -0.5], [-0.5, -0.5]]
    );
    assert!(visible, "RasterImage::new sets SHOW_IMAGE");
    assert_eq!(adjust, ImageAdjust::default());

    let Completeness::Partial(reasons) = completeness else {
        panic!("a map with unmodelled metadata is Partial, got {completeness:?}");
    };
    assert_map_metadata_reasons(&reasons);
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("embedded as image resource")),
        "the verdict must say the pixels were embedded: {reasons:?}"
    );

    // The bytes are in the database under the key and decode to the exact
    // top-row-first RGBA payload (PNG CRC/IHDR checked by the real decoder).
    let db = builder.builder.finish().expect("the database builds");
    let stored = db
        .resource(cad_domain::BundledKind::Image, &key)
        .expect("the embedded image resource is stored");
    assert_eq!(
        db.resource_name(cad_domain::BundledKind::Image, &key),
        Some(expected_name(&key).as_str())
    );
    assert_eq!(
        db.resource_key_for_name(cad_domain::BundledKind::Image, &expected_name(&key)),
        Some(key.as_str()),
        "the logical name resolves back to the same content-addressed key"
    );
    let decoded = cad_resources::decode_image(stored, &cad_resources::ResourceLimits::default())
        .expect("the embedded PNG decodes");
    assert_eq!((decoded.width, decoded.height), (4, 3));
    assert_eq!(decoded.rgba.as_ref(), expected_pixels.as_slice());
}

#[test]
fn geomapimage_online_map_survives_a_dwg_round_trip_into_the_database() {
    let image = geomapimage(4, 3, (0..48).collect());
    let expected_pixels = png_key_and_pixels(&image);
    let imported = import_with(image);
    let ImportedDrawing {
        database, report, ..
    } = imported;

    let mut found = None;
    for entity in database.entities() {
        if let SemanticGeometry::Image { file, pixels, .. } = &entity.geometry {
            found = Some((file.clone(), *pixels));
        }
    }
    let (file, pixels) = found.expect("the imported map entity is an Image semantic");
    assert_eq!(pixels, [4.0, 3.0]);
    let key = file.expect("a GEOMAPIMAGE without file_path now has a resource key");
    assert!(
        cad_domain::is_valid_bundled_key(cad_domain::BundledKind::Image, &key),
        "{key:?}"
    );
    let stored = database
        .resource(cad_domain::BundledKind::Image, &key)
        .expect("the imported database carries the embedded PNG");
    let decoded = cad_resources::decode_image(stored, &cad_resources::ResourceLimits::default())
        .expect("the round-tripped PNG decodes");
    assert_eq!((decoded.width, decoded.height), (4, 3));
    assert_eq!(decoded.rgba.as_ref(), expected_pixels.as_slice());

    let messages: Vec<&str> = report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "import.geomapimage_partial")
        .map(|diagnostic| diagnostic.message.as_str())
        .collect();
    assert!(!messages.is_empty(), "{:?}", report.diagnostics);
    let reasons: Vec<String> = messages
        .iter()
        .map(|message| (*message).to_string())
        .collect();
    assert_map_metadata_reasons(&reasons);
    assert!(matches!(report.completeness, Completeness::Partial(_)));
}

#[test]
fn plain_raster_image_keeps_its_old_semantics_and_embeds_nothing() {
    let image = RasterImage::new("textures/photo.png", Vector3::new(1.0, 2.0, 0.0), 8.0, 6.0);
    let req = request(Vec::new());
    let acad = CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));
    let common = image.common.clone();
    let converted = builder.convert(&EntityType::RasterImage(image.clone()), &common);
    assert_eq!(
        converted,
        raster_image_semantics(&image),
        "a plain RasterImage must convert byte-for-byte as before"
    );
    let db = builder.builder.finish().expect("the database builds");
    assert_eq!(
        db.resources().count(),
        0,
        "a plain IMAGE with no online map embeds no resource"
    );
}

#[test]
fn geomapimage_with_a_pixel_count_mismatch_is_named_partial_and_not_embedded() {
    let mut image = geomapimage(4, 3, vec![0u8; 48]);
    if let Some(map) = image
        .stored_class
        .as_mut()
        .and_then(|class| class.online_map.as_mut())
    {
        map.pixels = std::sync::Arc::new(vec![0u8; 8]);
    }
    let req = request(Vec::new());
    let acad = CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));
    let common = image.common.clone();
    let (geometry, completeness) = builder.convert(&EntityType::RasterImage(image), &common);
    let SemanticGeometry::Image { file, .. } = geometry else {
        panic!("expected an image semantic");
    };
    assert!(
        file.is_none(),
        "a mismatched pixel payload must not name a resource key"
    );
    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("pixel payload is 8 bytes") && reason.contains("RGBA")),
        "{reasons:?}"
    );
    let db = builder.builder.finish().expect("the database builds");
    assert_eq!(db.resources().count(), 0);
}

#[test]
fn geomapimage_corners_that_disagree_with_placement_are_reported() {
    let mut image = geomapimage(4, 3, vec![0u8; 48]);
    if let Some(map) = image
        .stored_class
        .as_mut()
        .and_then(|class| class.online_map.as_mut())
    {
        map.corners[2] = Vector3::new(999.0, 999.0, 0.0);
    }
    let req = request(Vec::new());
    let acad = CadDocument::new();
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));
    let common = image.common.clone();
    let (geometry, completeness) = builder.convert(&EntityType::RasterImage(image), &common);
    let SemanticGeometry::Image { file, .. } = geometry else {
        panic!("expected an image semantic");
    };
    assert!(
        file.is_some(),
        "the pixels are still embedded when only the corners disagree"
    );
    let Completeness::Partial(reasons) = completeness else {
        panic!("expected Partial, got {completeness:?}");
    };
    assert!(
        reasons
            .iter()
            .any(|reason| reason.contains("corner 2") && reason.contains("does not match")),
        "{reasons:?}"
    );
}

#[test]
fn two_different_geomapimages_in_one_drawing_embed_two_distinct_resources() {
    let first = geomapimage_at(Vector3::new(100.0, 50.0, 0.0), 4, 3, (0..48).collect());
    let second = geomapimage_at(Vector3::new(130.0, 50.0, 0.0), 4, 3, (100..148).collect());
    let expected_first = png_key_and_pixels(&first);
    let expected_second = png_key_and_pixels(&second);
    assert_ne!(
        expected_first, expected_second,
        "the two synthetic maps must differ in pixels"
    );

    let imported = import_images_with(vec![first, second]);
    let db = imported.database;
    let image = cad_domain::BundledKind::Image;
    let keys: Vec<String> = db
        .resources()
        .filter(|(kind, _, _)| *kind == image)
        .map(|(_, key, _)| key.to_string())
        .collect();
    assert_eq!(keys.len(), 2, "both maps embed their own PNG: {keys:?}");
    assert_ne!(keys[0], keys[1]);

    let mut files: Vec<String> = Vec::new();
    for entity in db.entities() {
        if let SemanticGeometry::Image { file, pixels, .. } = &entity.geometry {
            assert_eq!(pixels, &[4.0, 3.0]);
            files.push(
                file.clone()
                    .expect("each map entity names its embedded resource key"),
            );
        }
    }
    assert_eq!(files.len(), 2, "both map entities imported");
    files.sort();
    let mut expected_keys = keys.clone();
    expected_keys.sort();
    assert_eq!(
        files, expected_keys,
        "each entity's Image.file is one of the two stored keys"
    );

    let mut decoded_payloads: Vec<Vec<u8>> = Vec::new();
    for key in &keys {
        let stored = db
            .resource(image, key)
            .expect("the image resource is stored");
        let decoded =
            cad_resources::decode_image(stored, &cad_resources::ResourceLimits::default())
                .expect("each embedded PNG decodes");
        assert_eq!((decoded.width, decoded.height), (4, 3));
        let payload = decoded.rgba.to_vec();
        decoded_payloads.push(payload);
        let name = db
            .resource_name(image, key)
            .expect("each resource has a logical name");
        assert_eq!(
            name,
            expected_name(key),
            "the logical name is derived from the key, never the fixed R55 name"
        );
        assert_eq!(db.resource_key_for_name(image, name), Some(key.as_str()));
    }
    decoded_payloads.sort();
    let mut expected_payloads = vec![expected_first, expected_second];
    expected_payloads.sort();
    assert_eq!(
        decoded_payloads, expected_payloads,
        "each resource decodes to its own map's RGBA pixels"
    );
}

#[test]
fn identical_geomapimage_pixels_reuse_one_resource_idempotently() {
    let first = geomapimage_at(Vector3::new(100.0, 50.0, 0.0), 4, 3, (0..48).collect());
    let second = geomapimage_at(Vector3::new(130.0, 50.0, 0.0), 4, 3, (0..48).collect());
    let expected = png_key_and_pixels(&first);
    let imported = import_images_with(vec![first, second]);
    let db = imported.database;
    let image = cad_domain::BundledKind::Image;
    let resources: Vec<(String, Vec<u8>)> = db
        .resources()
        .filter(|(kind, _, _)| *kind == image)
        .map(|(_, key, bytes)| (key.to_string(), bytes.to_vec()))
        .collect();
    assert_eq!(
        resources.len(),
        1,
        "identical pixels share one content-addressed resource"
    );
    let (key, stored) = &resources[0];
    let decoded = cad_resources::decode_image(stored, &cad_resources::ResourceLimits::default())
        .expect("the shared PNG decodes");
    assert_eq!(decoded.rgba.as_ref(), expected.as_slice());
    assert_eq!(
        db.resource_name(image, key),
        Some(expected_name(key).as_str())
    );
    let files: Vec<String> = db
        .entities()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Image { file, .. } => file.clone(),
            _ => None,
        })
        .collect();
    assert_eq!(
        files,
        vec![key.clone(), key.clone()],
        "both entities point at the single shared key"
    );
}

#[test]
fn embedded_geomapimage_resource_names_survive_a_snapshot_round_trip() {
    let first = geomapimage_at(Vector3::new(100.0, 50.0, 0.0), 4, 3, (0..48).collect());
    let second = geomapimage_at(Vector3::new(130.0, 50.0, 0.0), 4, 3, (100..148).collect());
    let imported = import_images_with(vec![first, second]);
    let db = imported.database;
    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("the database snapshots");
    let hydrated =
        cad_db::DrawingDatabase::from_snapshot(&snapshot).expect("the snapshot hydrates");
    let image = cad_domain::BundledKind::Image;
    let mut checked = 0;
    for (kind, key, bytes) in db.resources() {
        if kind != image {
            continue;
        }
        checked += 1;
        let name = db
            .resource_name(kind, key)
            .expect("the original database names the resource");
        assert_eq!(
            hydrated.resource(kind, key).map(|stored| &stored[..]),
            Some(&bytes[..]),
            "the payload survives the snapshot"
        );
        assert_eq!(
            hydrated.resource_name(kind, key),
            Some(name),
            "the logical name read back is identical"
        );
        assert_eq!(
            hydrated.resource_key_for_name(kind, name),
            Some(key),
            "the name still resolves to the same key"
        );
    }
    assert_eq!(checked, 2, "both distinct map resources round-trip");
}
