//! Vendor display-representation data shared by every carrier.
//!
//! The WebView plugin decodes `TCH_*` bytes into primitives; the host never
//! writes them to `cad-db`. This module owns the two carrier-neutral pieces:
//!
//! * the **derived representation store** keyed by the source entity handle, and
//! * the **records frame encoder** (the WebView plugin's input ABI).
//!
//! The result-frame parser lives in [`cad_ui_core::session::vendor`] because it
//! validates the token/generation state machine; the primitive types here are what
//! the scene assembly consumes.
//!
//! # Authority
//!
//! The original `DbEntity` stays authoritative. A store entry is a display cache
//! for one source handle: picking/selection keeps the source entity id, and
//! save/export never sees these primitives. The host builds a new immutable store
//! per successful plugin pass and swaps it in; a document replacement clears it.

use std::collections::HashMap;
use std::sync::Arc;

use cad_domain::Point3;

use crate::VendorRecord;

/// Vendor wire/frame ABI version. Bumped only for a breaking layout change.
///
/// Primitive kinds 5 (block insert), 6 (general affine block reference) and 7
/// (fit-scaled block reference) are result-frame parser extensions under the
/// same ABI v1 frame layout. An older host that does not know kind 7 refuses it
/// explicitly with `vendor.unsupported_primitive: 7` instead of misreading the
/// payload.
pub const VENDOR_ABI_VERSION: u32 = 1;

/// Kind-7 anchor modes: insertion base point at `origin`, block bounding-box
/// centre in X/Y, or block bounding-box bottom-centre in X/Y. The Z anchor is
/// never shifted; `origin.z` is always preserved.
pub const BLOCK_FIT_ANCHOR_ORIGIN: u8 = 0;
pub const BLOCK_FIT_ANCHOR_CENTER_XY: u8 = 1;
pub const BLOCK_FIT_ANCHOR_BOTTOM_CENTER: u8 = 2;
/// Largest accepted kind-7 anchor mode.
pub const MAX_BLOCK_FIT_ANCHOR: u8 = BLOCK_FIT_ANCHOR_BOTTOM_CENTER;
/// Kind-7 fit flag: derive the Y scale from the fitted X scale when the block's
/// Y extent is larger than half its X extent; otherwise leave Y at unit scale.
pub const BLOCK_FIT_FLAG_Y_FOLLOW_X: u8 = 1;
/// Kind-7 fit flag: mirror the block about its local YZ plane (X sign flips).
pub const BLOCK_FIT_FLAG_MIRROR_X: u8 = 2;
/// Kind-7 fit flag: mirror the block about its local XZ plane (Y sign flips).
pub const BLOCK_FIT_FLAG_MIRROR_Y: u8 = 4;
/// Every kind-7 fit flag this host understands.
pub const BLOCK_FIT_KNOWN_FLAGS: u8 =
    BLOCK_FIT_FLAG_Y_FOLLOW_X | BLOCK_FIT_FLAG_MIRROR_X | BLOCK_FIT_FLAG_MIRROR_Y;
/// A positive target component at or below this threshold is treated as an
/// explicit scale rather than a world-size fit (the `-1` sentinel falls
/// here and leaves the axis at unit scale).
pub const BLOCK_FIT_TARGET_EPSILON: f64 = 1.0e-9;
/// A block extent at or below this threshold has no reliable size to fit
/// against; a positive target falls back to unit scale instead of dividing by
/// near-zero.
pub const BLOCK_FIT_EXTENT_EPSILON: f64 = 1.0e-6;

/// Records frame magic (`"YAND"`, little-endian).
pub const RECORDS_MAGIC: u32 = 0x5941_4e44;

/// Optional records-frame XDATA trailer magic (`"YADX"`, little-endian).
pub const RECORDS_XDATA_MAGIC: u32 = 0x5844_4159;

/// Upper bound of records copied into one frame.
pub const MAX_VENDOR_RECORDS: usize = 200_000;

/// Upper bound of one records frame.
pub const MAX_RECORDS_FRAME_BYTES: usize = 64 * 1024 * 1024;

/// Upper bound of one stream (main/text/handle) copied from a record.
pub const MAX_VENDOR_STREAM_BYTES: usize = 16 * 1024 * 1024;

/// One decoded text primitive (TCH_TEXT / TCH_MTEXT).
///
/// The host shapes this with the same `FontEngine` the normal representation
/// uses; a text primitive is not written to `cad-db`.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorText {
    pub origin: Point3,
    /// World height (already multiplied by the TCH drawing scale).
    pub height: f64,
    /// Radians about `origin`.
    pub rotation: f64,
    /// MTEXT wrap width in world units; `None` keeps written line breaks only.
    pub wrap_width: Option<f64>,
    /// MTEXT attachment numbering, 1..9.
    pub attachment: u8,
    pub text: String,
}

/// One decoded display primitive, in world coordinates.
#[derive(Debug, Clone, PartialEq)]
pub enum VendorPrimitive {
    /// A connected polyline (adjacent points are joined).
    Lines(Vec<Point3>),
    /// Independent endpoint pairs (even length).
    Segments(Vec<Point3>),
    /// A circular arc with a signed sweep in radians.
    Arc {
        center: Point3,
        radius: f64,
        start: f64,
        sweep: f64,
    },
    /// A full circle.
    Circle { center: Point3, radius: f64 },
    /// Text shaped by the host font engine.
    Text(VendorText),
    /// A reference to an imported block definition, expanded by the host.
    ///
    /// The plugin sees the TCH opening's 2D block handle, never a table name;
    /// the host resolves it through `DrawingDatabase::block_by_source_handle`.
    Block {
        /// Source DWG handle of the block definition.
        block: u64,
        /// Insertion point and transform, already in world coordinates.
        origin: Point3,
        /// Per-axis scale; negative values express the TCH mirror flags.
        scale: Point3,
        /// Rotation about Z in radians.
        rotation: f64,
    },
    /// A general affine block reference (kind 6).
    ///
    /// A block-local point `p` maps to
    /// `origin + x_axis * p.x + y_axis * p.y + z_axis * p.z`; the block's
    /// insertion base point is subtracted first, so the composed placement is
    /// `origin + Basis * (p - base)`, matching the kind-5 convention. The three
    /// axis vectors are the columns of the 3x3 linear basis, which can express
    /// rotation about horizontal axes and shear that kind 5 cannot.
    BlockAffine {
        /// Source DWG handle of the block definition.
        block: u64,
        /// Translation applied after the linear basis.
        origin: Point3,
        /// Image of the block local X unit vector (first basis column).
        x_axis: Point3,
        /// Image of the block local Y unit vector (second basis column).
        y_axis: Point3,
        /// Image of the block local Z unit vector (third basis column).
        z_axis: Point3,
    },
    /// A fit-scaled block reference (kind 7).
    ///
    /// The host measures the referenced block's local geometry extent (over
    /// its expanded display fragments, after removing the insertion base point)
    /// and derives a per-axis scale:
    ///
    /// * `target_size` component `> BLOCK_FIT_TARGET_EPSILON`: fit that world
    ///   dimension, `scale = target / extent`; when the block extent on the axis
    ///   is `<= BLOCK_FIT_EXTENT_EPSILON` the scale stays `1`.
    /// * `target_size` component `<= BLOCK_FIT_TARGET_EPSILON`: use its absolute
    ///   value as an explicit scale (`-1` is the "leave unit scale" sentinel,
    ///   `0` collapses the axis).
    ///
    /// `BLOCK_FIT_FLAG_Y_FOLLOW_X` overrides the Y axis with the rule used by
    /// door/window references: `scale.y = scale.x` when
    /// `extent.x * 0.5 < extent.y`, else `1`.
    ///
    /// The linear map is a Z rotation (`rotation`) times that scale. `anchor`
    /// then translates the scaled local bounding box to `origin`:
    /// `ORIGIN` keeps the insertion base point at `origin`; `CENTER_XY` and
    /// `BOTTOM_CENTER` align the scaled X/Y bounding-box centre or bottom-centre
    /// (minimum Y) with `origin.x`/`origin.y` after rotation, leaving Z at
    /// `origin.z`. The placed block then expands through the kind-5 path.
    BlockFit {
        /// Source DWG handle of the block definition.
        block: u64,
        /// Anchor target point in world coordinates.
        origin: Point3,
        /// Desired world dimensions per local axis; non-positive components are
        /// explicit absolute scales (the `-1` sentinel leaves unit scale).
        target_size: Point3,
        /// Rotation about Z in radians.
        rotation: f64,
        /// Anchor mode: `BLOCK_FIT_ANCHOR_*`.
        anchor: u8,
        /// Fit flags: `BLOCK_FIT_FLAG_*`.
        flags: u8,
    },
}

/// All primitives decoded for one source entity handle.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorEntityPrimitives {
    /// The source entity handle (DWG handle, as stored in `source_handle`).
    pub handle: u64,
    pub primitives: Vec<VendorPrimitive>,
}

/// An immutable derived-representation snapshot for one vendor pass.
///
/// `revision` is the pass token; a replacement store always carries a new one, so
/// the scene cache can detect the change without comparing every primitive.
#[derive(Debug, Clone, Default)]
pub struct VendorRepresentationStore {
    revision: u64,
    by_handle: HashMap<u64, Vec<VendorPrimitive>>,
    primitive_count: usize,
}

impl VendorRepresentationStore {
    /// Build a store from one plugin result.
    pub fn new(revision: u64, entities: Vec<VendorEntityPrimitives>) -> Self {
        let mut by_handle: HashMap<u64, Vec<VendorPrimitive>> = HashMap::new();
        let mut primitive_count = 0usize;
        for entity in entities {
            if entity.primitives.is_empty() {
                continue;
            }
            primitive_count = primitive_count.saturating_add(entity.primitives.len());
            // One entity handle per document: a duplicate is a plugin bug, and
            // merging would silently change the intended display. Keep the first
            // non-empty set and ignore a later duplicate.
            by_handle.entry(entity.handle).or_insert(entity.primitives);
        }
        Self {
            revision,
            by_handle,
            primitive_count,
        }
    }

    /// An empty snapshot for a document with no vendor primitives.
    pub fn empty(revision: u64) -> Self {
        Self {
            revision,
            ..Self::default()
        }
    }

    /// The pass token this snapshot belongs to.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Total primitives in the snapshot.
    pub fn primitive_count(&self) -> usize {
        self.primitive_count
    }

    /// The primitives for a `DbEntity::object.source_handle` (uppercase hex).
    pub fn for_source_handle(&self, handle: &str) -> Option<&[VendorPrimitive]> {
        let handle = handle.trim();
        let handle = handle
            .strip_prefix("0x")
            .or_else(|| handle.strip_prefix("0X"))
            .unwrap_or(handle);
        let handle = u64::from_str_radix(handle, 16).ok()?;
        self.by_handle.get(&handle).map(Vec::as_slice)
    }

    /// A replacement snapshot for one pass, keeping the same primitive data.
    pub fn with_revision(&self, revision: u64) -> Self {
        Self {
            revision,
            by_handle: self.by_handle.clone(),
            primitive_count: self.primitive_count,
        }
    }
}

/// Encode one ABI v1 records frame (host → plugin).
pub fn encode_records_frame(
    token: u64,
    generation: u64,
    records: &[VendorRecord],
) -> Result<Vec<u8>, String> {
    if records.len() > MAX_VENDOR_RECORDS {
        return Err("vendor.too_many_records".to_string());
    }
    let mut frame = Vec::with_capacity(28 + records.len().saturating_mul(64));
    frame.extend_from_slice(&RECORDS_MAGIC.to_le_bytes());
    frame.extend_from_slice(&VENDOR_ABI_VERSION.to_le_bytes());
    frame.extend_from_slice(&token.to_le_bytes());
    frame.extend_from_slice(&generation.to_le_bytes());
    frame.extend_from_slice(&(records.len() as u32).to_le_bytes());
    for record in records {
        let class = record.class_name.as_bytes();
        let class_len = u16::try_from(class.len()).map_err(|_| "vendor.class_name_too_long")?;
        frame.extend_from_slice(&class_len.to_le_bytes());
        frame.extend_from_slice(class);
        frame.extend_from_slice(&record.dwg_version.to_le_bytes());
        frame.push(record.source.wire_code());
        frame.extend_from_slice(&record.handle.to_le_bytes());
        push_stream(&mut frame, &record.main, record.main_bits)?;
        push_stream(&mut frame, &record.text, record.text_bits)?;
        push_stream(&mut frame, &record.handle_stream, record.handle_bits)?;
        frame.extend_from_slice(&record.main_skip_bits.to_le_bytes());
        frame.extend_from_slice(&record.text_skip_bits.to_le_bytes());
        frame.extend_from_slice(&record.handle_skip_bits.to_le_bytes());
        frame.extend_from_slice(&(record.references.len() as u32).to_le_bytes());
        for handle in &record.references {
            frame.extend_from_slice(&handle.to_le_bytes());
        }
        if frame.len() > MAX_RECORDS_FRAME_BYTES {
            return Err("vendor.records_frame_too_large".to_string());
        }
    }
    let xdata_records: Vec<&VendorRecord> = records
        .iter()
        .filter(|record| !record.xdata.is_empty())
        .collect();
    if !xdata_records.is_empty() {
        frame.extend_from_slice(&RECORDS_XDATA_MAGIC.to_le_bytes());
        frame.extend_from_slice(&VENDOR_ABI_VERSION.to_le_bytes());
        let count = u32::try_from(xdata_records.len())
            .map_err(|_| "vendor.too_many_records".to_string())?;
        frame.extend_from_slice(&count.to_le_bytes());
        for record in xdata_records {
            frame.extend_from_slice(&record.handle.to_le_bytes());
            let group_count = u32::try_from(record.xdata.len())
                .map_err(|_| "vendor.xdata_too_many_groups".to_string())?;
            frame.extend_from_slice(&group_count.to_le_bytes());
            for group in &record.xdata {
                push_bounded_string(&mut frame, &group.application)?;
                let string_count = u32::try_from(group.strings.len())
                    .map_err(|_| "vendor.xdata_too_many_strings".to_string())?;
                frame.extend_from_slice(&string_count.to_le_bytes());
                for value in &group.strings {
                    push_bounded_string(&mut frame, value)?;
                }
            }
            if frame.len() > MAX_RECORDS_FRAME_BYTES {
                return Err("vendor.records_frame_too_large".to_string());
            }
        }
    }
    Ok(frame)
}

/// Append a UTF-8 string as `u32 byte_length` + bytes.
fn push_bounded_string(frame: &mut Vec<u8>, value: &str) -> Result<(), String> {
    let bytes = value.as_bytes();
    let length =
        u32::try_from(bytes.len()).map_err(|_| "vendor.xdata_string_too_long".to_string())?;
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(bytes);
    Ok(())
}

/// Host → plugin semantics frame magic (`"YANS"`, ADR-0030 D8).
pub const SEMANTICS_REQUEST_MAGIC: u32 = 0x5941_4e53;
/// Upper bound of one semantics frame (rows are JSON).
pub const MAX_SEMANTICS_FRAME_BYTES: usize = 32 * 1024 * 1024;
/// Upper bound of one semantics row.
pub const MAX_SEMANTICS_ROW_BYTES: usize = 1024 * 1024;
/// Upper bound of rows in one semantics frame.
pub const MAX_SEMANTICS_ROWS: usize = 200_000;

/// Encode the `tables/vendor.json` rows as one `YANS` frame.
///
/// The pass key is the row's `source.handle` (the same key as the records pass),
/// so the existing `VendorRepresentationStore`/scene lookup stays unchanged. The
/// table's `entity` id is persistence identity, not a pass key.
pub fn encode_semantics_frame(
    token: u64,
    generation: u64,
    rows: &[serde_json::Value],
) -> Result<Vec<u8>, String> {
    if rows.len() > MAX_SEMANTICS_ROWS {
        return Err("vendor.semantics.too_many_rows".to_string());
    }
    let mut frame = Vec::with_capacity(28 + rows.len().saturating_mul(256));
    frame.extend_from_slice(&SEMANTICS_REQUEST_MAGIC.to_le_bytes());
    frame.extend_from_slice(&VENDOR_ABI_VERSION.to_le_bytes());
    frame.extend_from_slice(&token.to_le_bytes());
    frame.extend_from_slice(&generation.to_le_bytes());
    frame.extend_from_slice(&(rows.len() as u32).to_le_bytes());
    for row in rows {
        let handle = row
            .get("source")
            .and_then(|source| source.get("handle"))
            .and_then(serde_json::Value::as_str)
            .and_then(parse_hex_handle)
            .ok_or_else(|| "vendor.semantics.source_handle".to_string())?;
        let bytes = serde_json::to_vec(row).map_err(|error| error.to_string())?;
        if bytes.len() > MAX_SEMANTICS_ROW_BYTES {
            return Err("vendor.semantics.row_too_large".to_string());
        }
        let length = u32::try_from(bytes.len()).map_err(|_| "vendor.semantics.row_too_large")?;
        frame.extend_from_slice(&handle.to_le_bytes());
        frame.extend_from_slice(&handle.to_le_bytes());
        frame.extend_from_slice(&length.to_le_bytes());
        frame.extend_from_slice(&bytes);
        if frame.len() > MAX_SEMANTICS_FRAME_BYTES {
            return Err("vendor.semantics.frame_too_large".to_string());
        }
    }
    Ok(frame)
}

fn parse_hex_handle(text: &str) -> Option<u64> {
    let text = text.trim();
    if text.is_empty() || text.len() > 16 {
        return None;
    }
    u64::from_str_radix(text, 16).ok()
}

fn push_stream(frame: &mut Vec<u8>, bytes: &[u8], bits: u32) -> Result<(), String> {
    if bytes.len() > MAX_VENDOR_STREAM_BYTES {
        return Err("vendor.stream_too_long".to_string());
    }
    let length = u32::try_from(bytes.len()).map_err(|_| "vendor.stream_too_long")?;
    frame.extend_from_slice(&bits.to_le_bytes());
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(bytes);
    Ok(())
}

/// The revision used by an empty snapshot (no pass).
pub const EMPTY_REVISION: u64 = 0;

/// Convenience: an `Arc`-wrapped empty snapshot.
pub fn empty_store() -> Arc<VendorRepresentationStore> {
    Arc::new(VendorRepresentationStore::empty(EMPTY_REVISION))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{VendorRecord, VendorSource, VendorXData};

    fn record(handle: u64) -> VendorRecord {
        VendorRecord {
            class_name: "TCH_WALL".to_string(),
            handle,
            dwg_version: 1027,
            source: VendorSource::UnknownEntity,
            main: vec![0x06],
            main_bits: 8,
            text: Vec::new(),
            text_bits: 0,
            handle_stream: Vec::new(),
            handle_bits: 0,
            main_skip_bits: 0,
            text_skip_bits: 0,
            handle_skip_bits: 0,
            references: Vec::new(),
            xdata: Vec::new(),
        }
    }

    #[test]
    fn the_store_is_keyed_by_source_handle_and_keeps_the_pass_revision() {
        let store = VendorRepresentationStore::new(
            7,
            vec![VendorEntityPrimitives {
                handle: 0x2c,
                primitives: vec![VendorPrimitive::Lines(vec![
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    },
                ])],
            }],
        );
        assert_eq!(store.revision(), 7);
        assert_eq!(store.primitive_count(), 1);
        assert_eq!(store.for_source_handle("2C").map(|p| p.len()), Some(1));
        assert_eq!(store.for_source_handle("0x2c").map(|p| p.len()), Some(1));
        assert_eq!(store.for_source_handle("2D"), None);
    }

    #[test]
    #[ignore]
    fn write_real_fixture_records_frame() {
        let Ok(path) = std::env::var("YACR_TEST_DWG") else {
            return;
        };
        use cad_connector_acadrust::Importer as _;
        let bytes = std::fs::read(path).expect("read fixture");
        let request = cad_connector_acadrust::ImportRequest {
            document: cad_domain::DocumentId(1),
            database: cad_domain::DatabaseId(1),
            bytes: std::sync::Arc::from(bytes),
            limits: cad_connector_acadrust::ImportLimits::default(),
            generation: 0,
            xref: None,
        };
        let drawing = cad_connector_acadrust::AcadrustImporter::new()
            .import(&request, &|| false)
            .expect("import");
        let frame = encode_records_frame(1, 1, &drawing.vendor_records).expect("frame");
        let candidates = [
            std::path::PathBuf::from("/tmp/yacr-vendor-frame.bin"),
            std::env::temp_dir().join("yacr-vendor-frame.bin"),
        ];
        let written = candidates
            .iter()
            .find(|candidate| std::fs::write(candidate, &frame).is_ok());
        eprintln!(
            "vendor records={} frame_bytes={} written={:?}",
            drawing.vendor_records.len(),
            frame.len(),
            written
        );
    }

    #[test]
    fn a_records_frame_is_the_stable_v3_header() {
        let frame = encode_records_frame(3, 3, &[record(0x2c)]).expect("encodes");
        assert_eq!(&frame[0..4], &RECORDS_MAGIC.to_le_bytes());
        assert_eq!(&frame[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        assert_eq!(&frame[8..16], &3u64.to_le_bytes());
        assert_eq!(&frame[16..24], &3u64.to_le_bytes());
        assert_eq!(&frame[24..28], &1u32.to_le_bytes());
    }

    #[test]
    fn xdata_is_an_optional_trailer_after_the_records() {
        let plain = record(0x2c);
        let plain_frame =
            encode_records_frame(3, 3, std::slice::from_ref(&plain)).expect("plain frame");
        assert!(!plain_frame
            .windows(4)
            .any(|window| window == RECORDS_XDATA_MAGIC.to_le_bytes()));

        let mut tagged = plain;
        tagged.xdata = vec![VendorXData {
            application: "PIPE-SERIAL".to_string(),
            strings: vec!["7".to_string()],
        }];
        let frame = encode_records_frame(3, 3, &[tagged]).expect("tagged frame");
        assert_eq!(&frame[..plain_frame.len()], &plain_frame[..]);
        assert_eq!(&frame[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        let trailer = &frame[plain_frame.len()..];
        assert_eq!(&trailer[0..4], &RECORDS_XDATA_MAGIC.to_le_bytes());
        assert_eq!(&trailer[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        assert_eq!(&trailer[8..12], &1u32.to_le_bytes());
        assert_eq!(&trailer[12..20], &0x2cu64.to_le_bytes());
        assert_eq!(&trailer[20..24], &1u32.to_le_bytes());
        assert_eq!(&trailer[24..28], &11u32.to_le_bytes());
        assert_eq!(&trailer[28..39], b"PIPE-SERIAL");
        assert_eq!(&trailer[39..43], &1u32.to_le_bytes());
        assert_eq!(&trailer[43..47], &1u32.to_le_bytes());
        assert_eq!(&trailer[47..48], b"7");
        assert_eq!(trailer.len(), 48);
    }

    /// The host publishes the mode-selected snapshot (`plan` in 2D, the
    /// high-revision `spatial` store in 3D) and picking reads that same
    /// snapshot. A ray at the spatial wall's world height hits through the
    /// spatial geometry and misses through the flat plan geometry — proving 3D
    /// picking follows the selected 3D snapshot instead of the plan cache.
    #[test]
    fn spatial_snapshot_drives_picking_at_world_height() {
        use crate::picking::pick_ray_with_vendor;
        use crate::vendor::{VendorEntityPrimitives, VendorPrimitive, VendorRepresentationStore};
        use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
        use cad_domain::{
            DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry,
            SpaceId,
        };

        let mut building = DrawingDatabaseBuilder::new(DatabaseId(1));
        building
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        building
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbEntity".into(),
                    revision: Revision(0),
                    source_handle: Some("2C".into()),
                },
                id: EntityId(1),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Opaque {
                    type_key: "TCH_WALL".into(),
                    version: 0,
                    payload: Vec::new(),
                },
                draw_order: 0,
            })
            .unwrap();
        let database = building.finish().unwrap();
        let document = DocumentId(1);
        let options = cad_spatial::PickOptions::new(0.05).unwrap();
        let vertical = |z: f64| {
            VendorPrimitive::Lines(vec![
                Point3 { x: 0.0, y: -1.0, z },
                Point3 { x: 0.0, y: 1.0, z },
            ])
        };
        let store = |revision: u64, z: f64| {
            VendorRepresentationStore::new(
                revision,
                vec![VendorEntityPrimitives {
                    handle: 0x2c,
                    primitives: vec![vertical(z)],
                }],
            )
        };
        let plan = store(7, 0.0);
        let spatial = store(7 | (1u64 << 63), 3000.0);
        let ray = |z: f64| cad_domain::Ray3 {
            origin: Point3 { x: 0.0, y: 0.0, z },
            direction: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let plan_ray = ray(0.0);
        let spatial_ray = ray(3000.0);
        let hit = |store: &VendorRepresentationStore, ray: &cad_domain::Ray3| {
            pick_ray_with_vendor(&database, document, ray, &options, Some(store))
                .unwrap()
                .hit
                .map(|hit| hit.source.entity)
        };

        assert_eq!(
            hit(&plan, &plan_ray),
            Some(EntityId(1)),
            "2D picks the plan snapshot"
        );
        assert_eq!(
            hit(&plan, &spatial_ray),
            None,
            "the plan primitive is flat at z=0 and does not reach the 3D height"
        );
        assert_eq!(
            hit(&spatial, &spatial_ray),
            Some(EntityId(1)),
            "3D picks through the spatial snapshot at the wall's world height"
        );
        assert_eq!(
            hit(&spatial, &plan_ray),
            None,
            "the spatial snapshot does not fall back to the flat plan primitive"
        );
    }
}
