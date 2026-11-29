#![allow(unused_imports, unused_macros)]
use super::*;

/// The writer's one registry key (the descriptor's extension spelling).
pub const FORMAT_ID: &str = "ifc";
/// Stable refusal code: the job carries no known source length unit.
pub const UNITS_UNKNOWN: &str = "export.ifc.units_unknown";
/// Stable drop code: the entity's geometry is not a mesh.
pub const UNSUPPORTED_GEOMETRY: &str = "export.ifc.unsupported_geometry";
/// Stable drop code: the entity's mesh has no triangle.
pub const EMPTY_MESH: &str = "export.ifc.empty_mesh";
/// Stable drop code: the entity is outside model space (paper layout or block
/// definition), which this writer does not project.
pub const SPACE_NOT_EXPORTED: &str = "export.ifc.space_not_exported";
/// Stable conversion code: the source mesh carries per-vertex colours, which an
/// `IfcTriangulatedFaceSet` cannot represent.
pub const COLORS_DROPPED: &str = "export.ifc.colors_dropped";
/// Stable conversion code: the source mesh carries per-vertex normals, which the
/// written face set does not carry.
pub const NORMALS_DROPPED: &str = "export.ifc.normals_dropped";
/// Stable conversion code: the entity carries a layer (or display attribute),
/// which the IFC skeleton does not model.
pub const LAYERS_DROPPED: &str = "export.ifc.layers_dropped";
/// Stable conversion code: a written body's stored display-edge set has no IFC
/// channel (the written face set carries surfaces only).
pub const STORED_EDGES_NOT_WRITTEN: &str = "export.ifc.stored_edges_not_written";
/// Stable drop code: a body with stored edges and no triangle is a wire body,
/// and the IFC writer has no edge channel.
pub const WIRE_BODY_NOT_WRITTEN: &str = "export.ifc.wire_body_not_written";
/// Stable conversion code: a written mesh references a base-colour texture, which
/// the IFC skeleton does not project.
pub const TEXTURE_NOT_WRITTEN: &str = "export.ifc.texture_not_written";
/// Stable drop code: the plan executor refused the object's `Add`.
pub const ADD_REFUSED: &str = "export.ifc.add_refused";
/// Stable refusal code: the source has more meshes than the job's entity bound.
pub const ENTITY_LIMIT: &str = "export.ifc.entity_limit";
/// Stable refusal code: the source has more triangles than the job's bound.
pub const TRIANGLE_LIMIT: &str = "export.ifc.triangle_limit";
/// Stable refusal code: the executor could not write the file at all.
pub const EXECUTE_FAILED: &str = "export.ifc.execute_failed";
/// Stable refusal code: the IFC4 skeleton could not be built.
pub const SKELETON_FAILED: &str = "export.ifc.skeleton_failed";
/// The IFC4 writer behind the shared [`Exporter`] contract.
///
/// It holds only the caller's descriptor: the writer keeps no document state,
/// and every export reads the `cad-db` database it is handed.
pub struct IfcExporter {
    descriptor: &'static ConnectorDescriptor,
    /// How BIM-side property sets are written (ADR-0042 D10). Defaults to
    /// excluding `heuristic` evidence; the only place the caller can opt in is
    /// [`IfcExporter::with_bim_policy`], never a global constant.
    bim_policy: BimExportPolicy,
}
impl IfcExporter {
    /// A writer that reports `descriptor` as its connector.
    pub fn new(descriptor: &'static ConnectorDescriptor) -> Self {
        Self {
            descriptor,
            bim_policy: BimExportPolicy::default(),
        }
    }

    /// Write BIM property sets the document only marked `heuristic`.
    ///
    /// The default (`false`) keeps unverified values out of the file and
    /// reports them (`export.ifc.bim.unverified_skipped`): a guessed value in
    /// an IFC file would be read as if the author had declared it.
    pub fn with_bim_policy(mut self, policy: BimExportPolicy) -> Self {
        self.bim_policy = policy;
        self
    }
}
impl Connector for IfcExporter {
    fn descriptor(&self) -> &'static ConnectorDescriptor {
        self.descriptor
    }
}
impl Exporter for IfcExporter {
    fn descriptor(&self) -> &'static ConnectorDescriptor {
        self.descriptor
    }

    fn format_id(&self) -> &'static str {
        FORMAT_ID
    }

    fn export(&self, format_id: &'static str, job: &ExportJob<'_>) -> CadResult<ExportOutput> {
        // The registry key must name what this writer actually writes: another
        // key would stamp a descriptor into the report that does not describe
        // the bytes, so the mismatch is refused by name.
        if format_id != FORMAT_ID {
            return Err(CadError::Unsupported(format!(
                "export.{format_id}.mismatched_descriptor: exporter writes {FORMAT_ID}"
            )));
        }
        let units = job.units.ok_or_else(|| {
            CadError::Unsupported(format!(
                "{UNITS_UNKNOWN}: the export job carries no unit context, and the IFC4 skeleton is \
                 SI metres; the source length unit must be known rather than assumed"
            ))
        })?;
        let factor = metre_factor(units)?;

        let mut drops = Vec::<DropRecord>::new();
        let mut attributes = AttributeLoss::default();
        let meshes = collect_meshes(job, factor, &mut drops, &mut attributes)?;
        // Zero meshes is a valid outcome: the skeleton below is a complete IFC4
        // project on its own, so an empty database writes a skeleton-only file
        // and reports `Complete` (there is no geometry to lose). That is
        // deliberately different from the SKP writer, which refuses an empty
        // model because a `.skp` with no geometry says nothing.
        //
        // A database with neither BIM data nor relation edges takes the
        // original path below: same plan, same bytes, same report. Only a
        // database that actually carries BIM semantics goes through `bim`, so
        // existing output is untouched (ADR-0042 D10). A relation table alone
        // is BIM semantics too (its endpoints may be entity-keyed), and the BIM
        // plan writes the identical bytes for a document without BIM elements.
        let planned =
            if job.database.bim_elements().is_empty() && job.database.bim_relations().is_empty() {
                plain_plan(&meshes)?
            } else {
                bim::plan(job.database, &meshes, self.bim_policy)?
            };

        let mut bytes = Vec::new();
        let written = execute(&planned.skeleton_bytes, &planned.plan, &mut bytes)
            .map_err(|error| CadError::Unsupported(format!("{EXECUTE_FAILED}: {error}")))?;

        // One refusal is one mesh the executor did not write. It is recorded by
        // name, never dropped silently.
        let mut gid_index = BTreeMap::new();
        for (index, global_id) in planned.element_ids.iter().enumerate() {
            gid_index.insert(global_id.encode(), index);
        }
        let mut refused_meshes = 0usize;
        for refusal in &written.refusals {
            let object = match &refusal.object {
                ObjectRef::Guid(guid) => gid_index.get(guid).map(|&index| &meshes[index]),
                // `ObjectRef` is `#[non_exhaustive]`; the keys this writer
                // passes are always GlobalIds, and an id-keyed refusal is not
                // tied to a source entity here.
                _ => None,
            };
            if object.is_some() {
                refused_meshes += 1;
            }
            drops.push(DropRecord {
                object: object.map(|mesh| mesh.object),
                type_key: object.map(|mesh| mesh.type_key.clone()),
                code: ADD_REFUSED,
                message: format!(
                    "IFC plan executor refused {}: {}",
                    object.map_or("an added object", |mesh| mesh.type_key.as_str()),
                    refusal.reason
                ),
            });
        }

        // A BIM plan also adds storeys, which are not source meshes: counting
        // `written.added` would report them as exact geometry. `exact` is
        // therefore the number of meshes the executor wrote.
        let exact = if planned.bim {
            meshes.len().saturating_sub(refused_meshes)
        } else {
            written.added
        };
        let report = compat_report(
            exact,
            &drops,
            &attributes,
            &planned.bim_entries,
            bytes.len(),
        );
        Ok(ExportOutput { bytes, report })
    }
}
/// One source entity the writer projects as an IFC mesh.
pub(crate) struct CollectedMesh {
    pub(crate) object: ObjectId,
    /// The element row's id: where its BIM side data is looked up.
    pub(crate) entity: EntityId,
    /// The `cad-db` type key, written as the object's `Name` when non-empty.
    pub(crate) type_key: String,
    /// Positions in metres, already converted at this boundary.
    pub(crate) positions: Vec<[f64; 3]>,
    pub(crate) triangles: Vec<[u32; 3]>,
}
/// One entity that is not in the output, and why.
pub(crate) struct DropRecord {
    /// The source object, when the drop is tied to one.
    pub(crate) object: Option<ObjectId>,
    pub(crate) type_key: Option<String>,
    pub(crate) code: &'static str,
    pub(crate) message: String,
}
/// Source attributes the IFC skeleton cannot carry.
///
/// Unlike a [`DropRecord`], the geometry itself **is** written: only the
/// attribute is lost, so each non-zero count becomes one `Partial` conversion
/// entry and moves the report to `Completeness::Partial` (never `Missing`).
#[derive(Default)]
pub(crate) struct AttributeLoss {
    /// Meshes whose `Mesh::colors` is non-empty.
    pub(crate) colours: usize,
    /// Meshes whose `Mesh::normals` is non-empty.
    pub(crate) normals: usize,
    /// Entities on a non-zero layer or carrying a display attribute.
    pub(crate) layers: usize,
    /// Written meshes that reference a document base-colour texture.
    ///
    /// Kept per entity because the message names both the source entity and the
    /// texture key; the loss itself is one conversion per affected mesh.
    pub(crate) textures: Vec<TextureLoss>,
    /// Written bodies whose stored display-edge set is not in the IFC file.
    ///
    /// Kept per entity because the message names the entity, its polyline count
    /// and its real segment count; the loss itself is one conversion per
    /// affected body.
    pub(crate) stored_edges: Vec<StoredEdgeLoss>,
}
/// One written mesh whose base-colour texture is not in the IFC file.
pub(crate) struct TextureLoss {
    pub(crate) object: ObjectId,
    pub(crate) type_key: String,
    pub(crate) key: String,
}
/// One written body whose stored display-edge set is not in the IFC file.
///
/// The triangles **are** written as an `IfcTriangulatedFaceSet`; the stored
/// edge polylines have no representation, so this stays a `Partial` conversion
/// and never counts as a drop.
pub(crate) struct StoredEdgeLoss {
    pub(crate) object: ObjectId,
    pub(crate) type_key: String,
    /// Number of stored edge polylines (`BodyDisplay::edges.len()`).
    pub(crate) polylines: usize,
    /// Total stored segments, `Σ(polyline.len() − 1)`.
    pub(crate) segments: usize,
}
impl AttributeLoss {
    /// One conversion entry per kind that actually occurred: an absent attribute
    /// never invents an entry.
    ///
    /// `dropped` holds the entities the file does not contain at all: a texture
    /// on one of them is part of that drop and is never reported twice.
    pub(crate) fn entries(&self, dropped: &BTreeSet<ObjectId>) -> Vec<CompatEntry> {
        let mut entries = Vec::new();
        if self.colours > 0 {
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: COLORS_DROPPED.to_string(),
                message: format!(
                    "per-vertex colours on {} mesh(es) are not written: an \
                     IfcTriangulatedFaceSet carries positions and triangles only",
                    self.colours
                ),
            });
        }
        if self.normals > 0 {
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: NORMALS_DROPPED.to_string(),
                message: format!(
                    "per-vertex normals on {} mesh(es) are not written: the face set's \
                     normals are derived by the reader",
                    self.normals
                ),
            });
        }
        if self.layers > 0 {
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: LAYERS_DROPPED.to_string(),
                message: format!(
                    "layers or display attributes on {} entity(ies) are not written: the \
                     IFC skeleton has no layer or style projection",
                    self.layers
                ),
            });
        }
        // One entry per written mesh that references a texture: the face set is
        // written, the texture is not. An entity the file does not contain at all
        // was already reported as a drop, so its texture is not reported again.
        for loss in &self.textures {
            if dropped.contains(&loss.object) {
                continue;
            }
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: Some(loss.object),
                type_key: Some(loss.type_key.clone()),
                status: SupportStatus::Partial,
                code: TEXTURE_NOT_WRITTEN.to_string(),
                message: format!(
                    "entity #{} ({}) references base-colour texture \"{}\", which the IFC \
                     skeleton has no texture projection for; the mesh geometry was written \
                     without it",
                    loss.object.0, loss.type_key, loss.key
                ),
            });
        }
        // One entry per written body that carries stored display edges: the
        // face set is written, the edge set is not. An entity the file does not
        // contain at all was already reported as a drop, so its edge loss is not
        // reported again.
        for loss in &self.stored_edges {
            if dropped.contains(&loss.object) {
                continue;
            }
            entries.push(CompatEntry {
                connector: "ifc",
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: Some(loss.object),
                type_key: Some(loss.type_key.clone()),
                status: SupportStatus::Partial,
                code: STORED_EDGES_NOT_WRITTEN.to_string(),
                message: format!(
                    "entity #{} ({}) carries {} stored display edge segment(s); IFC writes \
                     surfaces only, so the stored edge set was not written ({} stored \
                     polyline(s))",
                    loss.object.0, loss.type_key, loss.segments, loss.polylines
                ),
            });
        }
        entries
    }
}
/// Whether an entity carries layer/display information the IFC skeleton drops.
///
/// The comparison is on the display attributes themselves, not the whole record:
/// `geometry_source`/`linetype_scale` are storage provenance, not a layer
/// attribute a user chose.
pub(crate) fn carries_layer_attributes(
    entity: &cad_db::DbEntity,
    database: &cad_db::DrawingDatabase,
) -> bool {
    if entity.layer.0 != 0 {
        return true;
    }
    let attributes = database.entity_render_attributes(entity.id);
    let defaults = cad_db::EntityRenderAttributes::default();
    attributes.color != defaults.color
        || attributes.transparency != defaults.transparency
        || attributes.lineweight != defaults.lineweight
        || attributes.linetype != defaults.linetype
}
/// The metre factor of the job's source unit, or a named refusal.
///
/// `Unit::DrawingUnits` is not a length unit: nothing states how large one unit
/// is, so it is refused rather than guessed.
pub(crate) fn metre_factor(units: &UnitContext) -> CadResult<f64> {
    match &units.source {
        Unit::Millimeter => Ok(0.001),
        Unit::Centimeter => Ok(0.01),
        Unit::Meter => Ok(1.0),
        Unit::Inch => Ok(0.0254),
        Unit::Foot => Ok(0.3048),
        Unit::DrawingUnits => Err(CadError::Unsupported(format!(
            "{UNITS_UNKNOWN}: the source unit is drawing units, which state no length; the IFC4 \
             skeleton is SI metres, so the source unit must be known rather than assumed"
        ))),
    }
}
/// The number of segments in a set of stored display-edge polylines.
///
/// One polyline of `n` points is `n − 1` segments (a stored edge polyline has
/// at least two points; the saturating subtraction keeps a defensive zero for a
/// hand-built shorter one instead of underflowing).
pub(crate) fn count_edge_segments<T>(polylines: &[Vec<T>]) -> usize {
    polylines
        .iter()
        .map(|polyline| polyline.len().saturating_sub(1))
        .sum()
}
