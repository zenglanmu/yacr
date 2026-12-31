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
    let (w, h) = (width as f64, height as f64);
    let mut image = RasterImage::new("", Vector3::new(100.0, 50.0, 0.0), w, h);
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

fn drawing_with(image: RasterImage) -> CadDocument {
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
    doc.add_entity(EntityType::RasterImage(image))
        .expect("add the map image");
    doc
}

fn import_with(image: RasterImage) -> ImportedDrawing {
    let bytes = acadrust::DwgWriter::write_to_vec(&drawing_with(image))
        .expect("the synthetic GEOMAPIMAGE DWG writes");
    AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("the synthetic GEOMAPIMAGE DWG imports")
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
        Some("geomapimage.png")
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
