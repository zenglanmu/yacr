//! Format loading for the read-only viewer: `.ymodel` archive or importer bytes
//! into the authoritative [`DrawingDatabase`], then one display scene.
//!
//! The database is **retained** in the viewer session because read-only
//! selection/property inspection needs it. Nothing here mutates the document.

use std::sync::Arc;

use cad_app::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use cad_app::layers::LayerOverrideSet;
use cad_app::render_scene::build_scene_with_space_and_images;
use cad_db::store::MemorySource;
use cad_db::{DocumentStore, DrawingDatabase};
use cad_domain::{CadResult, DatabaseId, DocumentId, TaskStamp};
use cad_platform::fonts::{needs_text_shaping, requested_fonts, TextLocale};
use cad_platform::images::{load_document_image_cache, requested_images, ImageLoadReport};
use cad_representation::{FontEngine, SpaceSelection};
use cad_resources::{DecodedImageCache, ResourceLimits};
use cad_scene::SceneDelta;
use cad_store_zip::ZipDocumentStore;

use super::error::{Failure, STEP_EMPTY_SCENE, STEP_IMPORT, STEP_SCENE};
use crate::view::{fit_camera, retain_bounds, DrawingBounds};

pub const SESSION_DOCUMENT: u128 = 1;
pub const SESSION_DATABASE: u128 = 1;

#[cfg(target_arch = "wasm32")]
pub(crate) type ClockInstant = web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type ClockInstant = std::time::Instant;

/// Whether a label denotes the native `.ymodel` document archive.
///
/// The same rule the desktop host uses (`cad-host::policy::is_ymodel_name`):
/// byte suffix comparison, case-insensitive, never a path lookup.
pub fn is_ymodel_name(name: &str) -> bool {
    const SUFFIX: &[u8] = b".ymodel";
    let name = name.trim();
    name.len() >= SUFFIX.len()
        && name.as_bytes()[name.len() - SUFFIX.len()..].eq_ignore_ascii_case(SUFFIX)
}

pub fn decode_database(label: &str, bytes: &[u8]) -> Result<Arc<DrawingDatabase>, Failure> {
    if bytes.is_empty() {
        return Err(Failure::new(
            STEP_IMPORT,
            format!("{label}: the file is empty (0 bytes)"),
        ));
    }
    if is_ymodel_name(label) {
        let mut store = ZipDocumentStore::new();
        let mut source = MemorySource::new(bytes.to_vec());
        let loaded = store.read(&mut source).map_err(|error| {
            Failure::new(
                STEP_IMPORT,
                format!("{label}: {}: {}", error.marker, error.detail),
            )
        })?;
        let database = DrawingDatabase::from_snapshot(&loaded.snapshot)
            .map_err(|error| Failure::new(STEP_IMPORT, format!("{label}: {error}")))?;
        return Ok(Arc::new(database));
    }
    let drawing = FormatImporter::new()
        .import(
            &ImportRequest {
                document: DocumentId(SESSION_DOCUMENT),
                database: DatabaseId(SESSION_DATABASE),
                bytes: Arc::<[u8]>::from(bytes),
                limits: ImportLimits::default(),
                generation: 0,
                xref: None,
            },
            &|| false,
        )
        .map_err(|error| Failure::new(STEP_IMPORT, format!("{label}: {error}")))?;
    Ok(Arc::new(drawing.database))
}

/// The geometry/display half of an open, before any GPU object exists.
pub struct Loaded {
    pub database: Arc<DrawingDatabase>,
    pub delta: SceneDelta,
    /// The decoded document-owned images the delta's image batches resolve
    /// through on the GPU upload (`upload_images`).
    pub images: Arc<DecodedImageCache>,
    /// Every decoded / failed / unresolved image key of the document-image
    /// pass, surfaced as a named diagnostic instead of a silent blank.
    pub image_report: ImageLoadReport,
    pub camera: cad_app::Camera,
    pub bounds: Option<DrawingBounds>,
    pub bytes: usize,
    pub import_ms: f64,
    pub requested_fonts: Vec<String>,
    pub text_needed: bool,
    pub locale: TextLocale,
}

/// Decode every image the document owns and build its display scene, shaping
/// text with `fonts` when present.
///
/// The browser viewer has no filesystem. Mesh base-colour textures and bundled
/// `BundledKind::Image` resources (the PNG a `GEOMAPIMAGE` online map embeds)
/// are decoded from the database bytes with the pure-Rust PNG/JPEG decoder, so
/// an `Image.file = Some(key)` becomes an `Image` fragment and a
/// [`SceneDelta::images`] entry the WebGL2 renderer uploads as a texture. A
/// file-based key the document does not carry stays in the returned
/// [`ImageLoadReport::unresolved`] and the provider draws only its frame — no
/// placeholder image is fabricated.
pub fn build_scene_with_images(
    database: &DrawingDatabase,
    stamp: TaskStamp,
    fonts: Option<Arc<FontEngine>>,
) -> CadResult<(SceneDelta, Arc<DecodedImageCache>, ImageLoadReport)> {
    let requested = requested_images(database);
    let (images, report) =
        load_document_image_cache(database, &requested, &ResourceLimits::default());
    let delta = build_scene_with_space_and_images(
        database,
        stamp,
        fonts,
        Some(images.clone()),
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
    )?;
    Ok((delta, images, report))
}

/// Stable one-line diagnostic for the document image pass, or `None` when every
/// document-owned image decoded and every referenced key was answered.
///
/// The prefix is the shared `image.unresolved` code the representation
/// provider and the renderer report; each key and its resource code follow so
/// a missing, malformed or unsupported image is never a silent blank.
pub fn image_issue(report: &ImageLoadReport) -> Option<String> {
    if report.failed.is_empty() && report.unresolved.is_empty() {
        return None;
    }
    let mut details: Vec<String> = report.failed.clone();
    details.extend(
        report
            .unresolved
            .iter()
            .map(|key| format!("{key}: no file access in this carrier")),
    );
    Some(format!(
        "image.unresolved: unsupported-resources: images: {} loaded, {} failed, {} unresolved: {}",
        report.loaded.len(),
        report.failed.len(),
        report.unresolved.len(),
        details.join("; ")
    ))
}

/// Combine two optional diagnostics, keeping both when the decode pass and the
/// GPU upload pass each reported something.
pub fn merge_issue(first: Option<String>, second: Option<String>) -> Option<String> {
    match (first, second) {
        (Some(first), Some(second)) => Some(format!("{first}; {second}")),
        (Some(first), None) => Some(first),
        (None, second) => second,
    }
}

/// Decode one drawing and build its display scene, shaping text with `fonts`
/// when the page staged a package.
pub fn load(
    bytes: &[u8],
    label: &str,
    logical: [f64; 2],
    fonts: Option<Arc<FontEngine>>,
) -> Result<Loaded, Failure> {
    let started = ClockInstant::now();
    let database = decode_database(label, bytes)?;
    build_loaded(database, bytes.len(), label, logical, fonts, started)
}

/// Finish an open from an already decoded database: discover font needs, build
/// the display scene (shaping with `fonts` when present), retain bounds and
/// fit the camera.
pub fn build_loaded(
    database: Arc<DrawingDatabase>,
    bytes: usize,
    label: &str,
    logical: [f64; 2],
    fonts: Option<Arc<FontEngine>>,
    started: ClockInstant,
) -> Result<Loaded, Failure> {
    let requested = requested_fonts(&database);
    let text_needed = needs_text_shaping(&database);
    let locale = TextLocale::from_code_page(database.code_page());
    let stamp = TaskStamp::new(DocumentId(SESSION_DOCUMENT), 0);
    let (delta, images, image_report) = build_scene_with_images(&database, stamp, fonts)
        .map_err(|error| Failure::new(STEP_SCENE, format!("{label}: {error}")))?;
    // An image-only drawing legitimately has no geometry batches: its
    // `SceneDelta::images` entries are what the renderer uploads as textures.
    if delta.added.is_empty() && delta.images.is_empty() {
        return Err(Failure::new(
            STEP_EMPTY_SCENE,
            format!("{label}: the drawing produced no draw batches"),
        ));
    }
    let bounds = retain_bounds(&database);
    let camera = fit_camera(bounds, logical);
    let import_ms = started.elapsed().as_secs_f64() * 1000.0;
    Ok(Loaded {
        database,
        delta,
        images,
        image_report,
        camera,
        bounds,
        bytes,
        import_ms,
        requested_fonts: requested,
        text_needed,
        locale,
    })
}

/// Build a fresh display scene and decoded-image pass for an already-open
/// database (used when a lazily fetched font package arrives after the document
/// is on screen).
pub fn rebuild_scene(
    database: &DrawingDatabase,
    fonts: Option<Arc<FontEngine>>,
) -> Result<(SceneDelta, Arc<DecodedImageCache>, ImageLoadReport), Failure> {
    let stamp = TaskStamp::new(DocumentId(SESSION_DOCUMENT), 0);
    build_scene_with_images(database, stamp, fonts)
        .map_err(|error| Failure::new(STEP_SCENE, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::{DrawingDatabaseBuilder, Layer};
    use cad_domain::{BundledKind, EntityId, LayerId, ObjectId, Point3, Revision, SpaceId};

    const SYNTHETIC: &[u8] = include_bytes!("../../../../fixtures/dwg/synthetic-four-lines.dwg");

    #[test]
    fn ymodel_extension_is_matched_case_insensitively_and_without_paths() {
        assert!(is_ymodel_name("plan.ymodel"));
        assert!(is_ymodel_name(" PLAN.YMODEL "));
        assert!(!is_ymodel_name("plan.dwg"));
        assert!(!is_ymodel_name("ymodel"));
        assert!(is_ymodel_name("模型.ymodel "));
        assert!(!is_ymodel_name("模型.ymod"));
    }

    #[test]
    fn the_synthetic_drawing_loads_with_a_retained_database_and_non_empty_scene() {
        let loaded = load(SYNTHETIC, "synthetic-four-lines.dwg", [800.0, 600.0], None)
            .expect("the synthetic DWG loads");
        assert_eq!(loaded.database.entity_count(), 4);
        assert!(!loaded.delta.added.is_empty());
        assert!(loaded.bounds.is_some());
        assert!(loaded.import_ms >= 0.0);
    }

    #[test]
    fn a_ymodel_target_is_decoded_as_an_archive_not_handed_to_the_connector() {
        let error = load(b"not a zip archive", "plan.ymodel", [800.0, 600.0], None)
            .err()
            .expect("a corrupt archive is refused");
        assert_eq!(error.step, STEP_IMPORT);
        assert!(
            error.message.contains("ymodel.invalid_document"),
            "{}",
            error.message
        );
    }

    #[test]
    fn an_empty_file_is_refused_before_parsing() {
        let error = load(b"", "empty.dwg", [800.0, 600.0], None)
            .err()
            .expect("refused");
        assert_eq!(error.step, STEP_IMPORT);
    }

    // A content-addressed key shaped like the one a GEOMAPIMAGE import records
    // (`<32 hex>.png`), so the database's bundled-key rule admits it.
    const EMBEDDED_KEY: &str = "9f3a1c0d5e7b2468ace013579bdf2468.png";
    // A 2x2 RGBA PNG (red, green, blue, near-black) generated once so this test
    // needs no committed binary fixture and no `png` dev-dependency.
    const PNG_2X2: &[u8] = &[
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 6,
        0, 0, 0, 114, 182, 13, 36, 0, 0, 0, 21, 73, 68, 65, 84, 120, 218, 99, 248, 207, 192, 240,
        31, 12, 129, 244, 127, 46, 17, 185, 255, 0, 65, 113, 7, 54, 64, 169, 32, 26, 0, 0, 0, 0,
        73, 69, 78, 68, 174, 66, 96, 130,
    ];

    fn image_entity(id: u128, file: Option<&str>) -> cad_db::DbEntity {
        cad_db::DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(id),
                type_key: "AcDbRasterImage".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(id),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: cad_domain::SemanticGeometry::Image {
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                u: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                v: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                pixels: [10.0, 10.0],
                file: file.map(str::to_string),
                clip: None,
                visible: true,
                adjust: cad_domain::ImageAdjust::default(),
            },
            draw_order: 0,
        }
    }

    /// A one-image database: `file` is the entity's `Image.file`; `resource`
    /// optionally inserts the bundled `BundledKind::Image` bytes it names.
    fn database_with_image(file: Option<&str>, resource: Option<(&str, &[u8])>) -> DrawingDatabase {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        if let Some((key, bytes)) = resource {
            builder
                .insert_resource(
                    BundledKind::Image,
                    key,
                    "geomapimage.png",
                    Arc::from(bytes.to_vec().into_boxed_slice()),
                )
                .unwrap();
        }
        builder.insert_entity(image_entity(1, file)).unwrap();
        builder.finish().unwrap()
    }

    #[test]
    fn an_embedded_image_resource_becomes_a_scene_image_batch_and_decodes_to_rgba() {
        let database = Arc::new(database_with_image(
            Some(EMBEDDED_KEY),
            Some((EMBEDDED_KEY, PNG_2X2)),
        ));
        let loaded = build_loaded(
            database,
            PNG_2X2.len(),
            "geomapimage.dwg",
            [800.0, 600.0],
            None,
            ClockInstant::now(),
        )
        .expect("a database-embedded image is a drawable scene");
        // The delta carries the image draw item the renderer uploads as a quad.
        assert_eq!(loaded.delta.images.len(), 1);
        assert_eq!(loaded.delta.images[0].resource.as_str(), EMBEDDED_KEY);
        // The decoded RGBA is in the cache under the same resource key the
        // representation provider resolves `Image.file` to.
        let key = cad_resources::ResourceKey(EMBEDDED_KEY.to_string());
        let decoded = loaded
            .images
            .get(&key)
            .expect("the embedded image decodes under its resource key");
        assert_eq!((decoded.width, decoded.height), (2, 2));
        assert_eq!(&decoded.rgba[0..4], &[255, 0, 0, 255]);
        assert_eq!(&decoded.rgba[12..16], &[10, 20, 30, 255]);
        assert_eq!(loaded.image_report.loaded, vec![EMBEDDED_KEY.to_string()]);
        assert!(loaded.image_report.failed.is_empty());
        assert!(loaded.image_report.unresolved.is_empty());
        assert_eq!(image_issue(&loaded.image_report), None);
    }

    #[test]
    fn a_file_only_image_reference_is_reported_unresolved_and_never_faked() {
        let database = Arc::new(database_with_image(Some("logo.png"), None));
        let loaded = build_loaded(
            database,
            0,
            "external.dwg",
            [800.0, 600.0],
            None,
            ClockInstant::now(),
        )
        .expect("a file-only image still opens with its honest frame");
        assert!(
            loaded.delta.images.is_empty(),
            "no image quad may be fabricated without decoded bytes"
        );
        assert!(loaded.images.is_empty());
        assert_eq!(loaded.image_report.unresolved, vec!["logo.png".to_string()]);
        assert!(loaded.image_report.failed.is_empty());
        let issue = image_issue(&loaded.image_report).expect("the unresolved key is surfaced");
        assert!(issue.starts_with("image.unresolved: "), "{issue}");
        assert!(issue.contains("logo.png"), "{issue}");
    }

    #[test]
    fn merge_issue_keeps_both_diagnostics_in_order() {
        assert_eq!(merge_issue(None, None), None);
        assert_eq!(merge_issue(Some("a".into()), None), Some("a".into()));
        assert_eq!(merge_issue(None, Some("b".into())), Some("b".into()));
        assert_eq!(
            merge_issue(Some("a".into()), Some("b".into())),
            Some("a; b".into())
        );
    }

    #[test]
    fn an_undecodable_embedded_image_is_named_and_never_drawn_as_a_placeholder() {
        let broken: &[u8] = b"not really an image";
        let database = Arc::new(database_with_image(
            Some(EMBEDDED_KEY),
            Some((EMBEDDED_KEY, broken)),
        ));
        let loaded = build_loaded(
            database,
            0,
            "broken.dwg",
            [800.0, 600.0],
            None,
            ClockInstant::now(),
        )
        .expect("the rest of the drawing stays drawable");
        assert!(loaded.delta.images.is_empty());
        assert!(loaded.images.is_empty());
        assert_eq!(loaded.image_report.failed.len(), 1);
        assert!(
            loaded.image_report.failed[0].starts_with(&format!("{EMBEDDED_KEY}: ")),
            "{:?}",
            loaded.image_report.failed
        );
        assert!(loaded.image_report.unresolved.is_empty());
        let issue = image_issue(&loaded.image_report).expect("the failed image is surfaced");
        assert!(
            issue.contains(cad_resources::codes::IMAGE_UNSUPPORTED_FORMAT),
            "{issue}"
        );
    }
}
