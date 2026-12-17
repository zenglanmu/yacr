//! Point-cloud import / attach support shared by the format dispatcher and the
//! host command funnel.
//!
//! A point cloud is a document-owned resource (`resources/pointcloud/<key>`)
//! plus one `SemanticGeometry::PointCloud` entity referencing that content-
//! addressed key. The bytes are always stored in the database, so re-opening a
//! saved `.ymodel` never depends on the original source file still existing.
//! The representation layer decodes the cached cloud into 1-pixel display points.

use std::sync::Arc;

use cad_connector_acadrust::{ImportProgress, ImportReport, ImportedDrawing};
use cad_connector_core::{compute_identity, ImportProgressSink};
use cad_db::{
    DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, Layer, LayerAttributes,
};
use cad_domain::{
    BundledKind, CadError, CadResult, Completeness, Diagnostic, EntityCapability, EntityId,
    LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, SupportStatus, Transform3,
};
pub use cad_resources::pointcloud::PointCloudFormat;
use cad_resources::pointcloud::{
    decode_point_cloud, point_cloud_resource_key, DecodedPointCloud, POINT_CLOUD_MAX_POINTS,
};

use crate::import::{ImportPhase, ImportRequest};

/// Stored `type_key` for a point-cloud entity.
pub const POINT_CLOUD_TYPE_KEY: &str = "AcDbPointCloud";

/// One decoded + content-addressed point cloud ready to insert into a drawing.
pub struct PreparedPointCloud {
    pub format: PointCloudFormat,
    pub resource_key: String,
    pub bounds_min: Point3,
    pub bounds_max: Point3,
    pub point_count: u64,
    pub notes: Vec<String>,
    pub bytes: Arc<[u8]>,
}

/// Decode and content-address one point-cloud file's bytes.
pub fn prepare_point_cloud(
    bytes: Arc<[u8]>,
    format_hint: Option<PointCloudFormat>,
) -> CadResult<PreparedPointCloud> {
    let decoded = decode_point_cloud(&bytes, format_hint)?;
    if decoded.point_count == 0 || decoded.point_count > POINT_CLOUD_MAX_POINTS {
        return Err(CadError::InvalidInput(format!(
            "pointcloud.empty: decoded cloud has {} points",
            decoded.point_count
        )));
    }
    let resource_key = point_cloud_resource_key(&bytes, decoded.format);
    Ok(PreparedPointCloud {
        format: decoded.format,
        resource_key,
        bounds_min: decoded.bounds.0,
        bounds_max: decoded.bounds.1,
        point_count: decoded.point_count as u64,
        notes: decoded.notes.clone(),
        bytes,
    })
}

/// Map a source path/name extension to the closed point-cloud format set.
pub fn point_cloud_format_from_path(path: &str) -> Option<PointCloudFormat> {
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    match ext.as_str() {
        "las" => Some(PointCloudFormat::Las),
        "ply" => Some(PointCloudFormat::Ply),
        "pcd" => Some(PointCloudFormat::Pcd),
        "xyz" | "asc" => Some(PointCloudFormat::Xyz),
        "pts" => Some(PointCloudFormat::Pts),
        "ptx" => Some(PointCloudFormat::Ptx),
        "csv" => Some(PointCloudFormat::Csv),
        _ => None,
    }
}

/// Build the authoritative database for a standalone point-cloud open.
pub fn import_point_cloud(
    request: &ImportRequest,
    format: PointCloudFormat,
    progress: &dyn ImportProgressSink,
) -> CadResult<ImportedDrawing> {
    let started = web_time::Instant::now();
    progress.report(ImportProgress::at(ImportPhase::Reading, 0, None));
    let bytes: Arc<[u8]> = Arc::clone(&request.bytes);
    if bytes.len() > request.limits.max_file_bytes {
        return Err(CadError::InvalidInput(format!(
            "pointcloud.limit: file is {} bytes, over the {} byte import limit",
            bytes.len(),
            request.limits.max_file_bytes
        )));
    }
    let prepared = prepare_point_cloud(bytes, Some(format))?;
    progress.report(ImportProgress::at(ImportPhase::Parsing, 0, Some(1)));
    let database = build_database(request, &prepared)?;
    progress.report(ImportProgress::at(ImportPhase::Entities, 1, Some(1)));
    progress.report(ImportProgress::at(ImportPhase::Finishing, 1, Some(1)));

    let mut diagnostics = Vec::new();
    let mut partial_reasons = prepared.notes.clone();
    for note in &prepared.notes {
        diagnostics.push(Diagnostic {
            object: Some(ObjectId(1)),
            code: "pointcloud.note".into(),
            message: note.clone(),
        });
    }
    diagnostics.push(Diagnostic {
        object: Some(ObjectId(1)),
        code: "pointcloud.imported".into(),
        message: format!(
            "{}: {} points in one AcDbPointCloud entity (display/pick only; extraction and \
             measurement are not implemented)",
            prepared.format.label(),
            prepared.point_count
        ),
    });
    partial_reasons.push(
        "point cloud is display/pick only: measurement and feature extraction are not implemented"
            .into(),
    );
    let report = ImportReport {
        identity: compute_identity(&request.bytes),
        capabilities: vec![EntityCapability {
            type_key: POINT_CLOUD_TYPE_KEY.into(),
            read: SupportStatus::Verified,
            semantic: SupportStatus::Partial,
            render: SupportStatus::Verified,
            pick: SupportStatus::Partial,
            measure: SupportStatus::Unsupported,
        }],
        completeness: Completeness::Partial(partial_reasons),
        diagnostics,
        connector: Some("pointcloud"),
        parse_ms: Some(started.elapsed().as_secs_f64() * 1000.0),
        object_xdata: Vec::new(),
    };
    Ok(ImportedDrawing {
        database,
        units: cad_domain::UnitContext::drawing_units(),
        report,
        constraint_rows: Vec::new(),
        vendor_records: Vec::new(),
    })
}

/// Build a one-entity database for an already decoded point cloud. Used both by
/// standalone open and by `POINTCLOUDATTACH` (whose host layer inserts the
/// resource first and then creates the entity through the command path).
pub fn build_database(
    request: &ImportRequest,
    prepared: &PreparedPointCloud,
) -> CadResult<cad_db::DrawingDatabase> {
    let mut builder = DrawingDatabaseBuilder::new(request.database);
    let layer = LayerId(0);
    builder.insert_layer(Layer {
        id: layer,
        name: "0".into(),
        visible: true,
    })?;
    builder.set_layer_attributes(layer, LayerAttributes::default())?;
    builder.insert_resource(
        BundledKind::PointCloud,
        &prepared.resource_key,
        &prepared.resource_key,
        Arc::clone(&prepared.bytes),
    )?;
    let geometry = SemanticGeometry::PointCloud {
        resource: Some(prepared.resource_key.clone()),
        transform: Transform3::identity(),
        bounds_min: prepared.bounds_min,
        bounds_max: prepared.bounds_max,
        point_count: prepared.point_count,
        visible: true,
    };
    let object = ObjectId(1);
    let id = EntityId(1);
    builder.insert_entity(DbEntity {
        object: DbObject {
            id: object,
            type_key: POINT_CLOUD_TYPE_KEY.into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    })?;
    builder.set_entity_render_attributes(id, EntityRenderAttributes::default())?;
    builder.finish()
}

/// Build the `SemanticGeometry::PointCloud` placed in the drawing by
/// `POINTCLOUDATTACH`: local cloud coordinates map through the active UCS basis
/// and optional local origin/scale.
pub fn placed_point_cloud(
    prepared: &PreparedPointCloud,
    plane: &cad_domain::WorkPlane,
    origin: Point3,
    scale: f64,
) -> CadResult<SemanticGeometry> {
    if !scale.is_finite() || scale <= 0.0 {
        return Err(CadError::InvalidInput(
            "pointcloudattach.invalid_scale: the point-cloud scale must be finite and > 0".into(),
        ));
    }
    if ![origin.x, origin.y, origin.z]
        .into_iter()
        .all(f64::is_finite)
    {
        return Err(CadError::InvalidInput(
            "pointcloudattach.invalid_origin: the insertion origin must be finite".into(),
        ));
    }
    plane.validate()?;
    // world = UCS(origin_ucs + local * scale)
    let scale_t = Transform3::scale(scale);
    let translate_t = Transform3::translation(origin);
    let transform = plane
        .transform()
        .matrix_mul(&translate_t.matrix_mul(&scale_t));
    Ok(SemanticGeometry::PointCloud {
        resource: Some(prepared.resource_key.clone()),
        transform,
        bounds_min: prepared.bounds_min,
        bounds_max: prepared.bounds_max,
        point_count: prepared.point_count,
        visible: true,
    })
}

/// Decode every point-cloud resource a database references into one cache.
pub fn point_cloud_cache_for_database(
    drawing: &cad_db::DrawingDatabase,
) -> cad_resources::pointcloud::DecodedPointCloudCache {
    let mut cache = cad_resources::pointcloud::DecodedPointCloudCache::new();
    for entity in drawing.entities() {
        let SemanticGeometry::PointCloud {
            resource: Some(key),
            ..
        } = &entity.geometry
        else {
            continue;
        };
        let resource_key = cad_resources::ResourceKey(key.clone());
        if cache.get(&resource_key).is_some() {
            continue;
        }
        let Some(bytes) = drawing.resource(BundledKind::PointCloud, key) else {
            continue;
        };
        let hint = point_cloud_format_from_path(key);
        if let Ok(decoded) = decode_point_cloud(bytes, hint) {
            cache.insert(resource_key, decoded);
        }
    }
    cache
}

/// Convenience for tests/hosts: decoded cloud for a point-cloud resource key.
pub fn decoded_point_cloud(
    drawing: &cad_db::DrawingDatabase,
    key: &str,
) -> Option<DecodedPointCloud> {
    let bytes = drawing.resource(BundledKind::PointCloud, key)?;
    let hint = point_cloud_format_from_path(key);
    decode_point_cloud(bytes, hint).ok()
}
