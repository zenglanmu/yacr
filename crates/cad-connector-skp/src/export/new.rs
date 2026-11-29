#![allow(unused_imports, unused_macros)]
use super::*;

impl Report {
    pub(crate) fn new(connector: &'static str) -> Self {
        Report {
            connector,
            entries: Vec::new(),
            capabilities: Vec::new(),
            dropped: 0,
            exact: 0,
            sources_seen: 0,
            sources_written: 0,
            reasons: Vec::new(),
            flattened: false,
            colours_dropped: false,
            normals_dropped: false,
            free_edges_written: 0,
            zero_length_edges: 0,
            texture_losses: Vec::new(),
            texture_count: 0,
            stored_edge_losses: Vec::new(),
            stored_edge_count: 0,
        }
    }

    /// Select the writable sources and record every drop.
    ///
    /// A geometry that is neither a non-empty `Mesh` nor a `Body3d` with a
    /// non-empty display mesh or display edge set is dropped by name; a
    /// non-model-space entity is dropped for its space (the writer has no paper
    /// space).
    pub(crate) fn collect<'db>(&mut self, job: &'db ExportJob<'_>) -> Vec<SourceGeometry<'db>> {
        let mut sources = Vec::new();
        for entity in job.database.entities() {
            if entity.space != cad_domain::SpaceId::Model {
                self.drop_entity(
                    entity,
                    PAPER_SPACE_DROPPED,
                    format!("{:?} space is not written", entity.space),
                );
                continue;
            }
            let (mesh, edges): (&cad_domain::Mesh, &[Vec<cad_domain::Point3>]) = match &entity
                .geometry
            {
                cad_domain::SemanticGeometry::Mesh(mesh) if !mesh.triangles.is_empty() => {
                    (mesh, &[])
                }
                cad_domain::SemanticGeometry::Body3d(body)
                    if !body.display.mesh.triangles.is_empty() =>
                {
                    // The triangles are written; the stored display edges
                    // are not, so they are reported per entity instead of
                    // being dropped silently (ADR-0049 §2).
                    if !body.display.edges.is_empty() {
                        self.stored_edge_losses
                            .push((entity.object.id, body.display.edges.len()));
                    }
                    (&body.display.mesh, &[])
                }
                cad_domain::SemanticGeometry::Body3d(body) if !body.display.edges.is_empty() => {
                    // A wire-only body: its display polylines become free
                    // SketchUp edges in the merged run.
                    (&body.display.mesh, body.display.edges.as_slice())
                }
                // A body with neither triangles nor display edges (and every
                // other geometry) has no SketchUp representation at all.
                _ => {
                    self.drop_entity(
                        entity,
                        UNSUPPORTED_GEOMETRY,
                        "no SketchUp mesh or display-edge representation".to_string(),
                    );
                    continue;
                }
            };
            let attributes = job.database.entity_render_attributes(entity.id);
            if entity.layer.0 != 0 || attributes.color != cad_db::EntityColor::ByLayer {
                self.flattened = true;
            }
            if !mesh.colors.is_empty() {
                self.colours_dropped = true;
            }
            if !mesh.normals.is_empty() {
                self.normals_dropped = true;
            }
            sources.push(SourceGeometry {
                object: entity.object.id,
                type_key: &entity.object.type_key,
                mesh,
                edges,
            });
        }
        self.sources_seen = sources.len();
        sources
    }

    fn drop_entity(&mut self, entity: &cad_db::DbEntity, code: &str, detail: String) {
        self.drop_source(entity.object.id, &entity.object.type_key, code, detail);
    }

    /// Record one named `Unsupported` drop for a source entity.
    ///
    /// Shared by the collection stage (no representation at all) and the build
    /// stage (a wire body whose segments are all zero-length): either way the
    /// entity wrote nothing, so it must count as `dropped` — never `exact`, and
    /// never a silent omission behind a `Partial` note.
    pub(crate) fn drop_source(
        &mut self,
        object: cad_domain::ObjectId,
        type_key: &str,
        code: &str,
        detail: String,
    ) {
        self.dropped += 1;
        let message = format!("{type_key}: {detail}");
        self.reasons.push(message.clone());
        self.entries.push(CompatEntry {
            connector: self.connector,
            direction: ReportDirection::Export,
            level: FidelityLevel::L1,
            object: Some(object),
            type_key: Some(type_key.to_string()),
            status: SupportStatus::Unsupported,
            code: code.to_string(),
            message,
        });
    }

    /// Turn the selected sources into the **single** merged `skpwright` model.
    ///
    /// `metres_per_unit` scales the database's source units into the metres
    /// `skpwright` expects. Every source shares one root run because the pinned
    /// writer only authors the first root run (`build26.rs`), which is why the
    /// run's vertex and triangle indices carry a running base.
    pub(crate) fn build_model(
        &mut self,
        sources: &[SourceGeometry<'_>],
        metres_per_unit: f64,
    ) -> CadResult<skpwright::Model> {
        let mut run = MergedRun::default();
        let scale = |point: &cad_domain::Point3| {
            [
                point.x * metres_per_unit,
                point.y * metres_per_unit,
                point.z * metres_per_unit,
            ]
        };
        for source in sources {
            if source.mesh.triangles.is_empty() {
                self.append_wire_source(source, &scale, &mut run)?;
            } else {
                self.append_mesh_source(source, &scale, &mut run)?;
            }
        }
        self.free_edges_written = run.free_edges;
        if self.flattened {
            let message = "layers, materials and colours are flattened: every face is written on \
                           the default tag with no material"
                .to_string();
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Unverified,
                code: LAYER_MATERIAL_FLATTENED.to_string(),
                message,
            });
        }
        // Per-vertex attributes have no SketchUp face carrier. Each is reported
        // once, and only when a written source mesh actually carried it.
        if self.colours_dropped {
            let message = "per-vertex colours are dropped: a SketchUp face is coloured by its \
                           material, and this writer assigns none"
                .to_string();
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: COLORS_DROPPED.to_string(),
                message,
            });
        }
        if self.normals_dropped {
            let message = "per-vertex normals are dropped: every written face gets its own \
                           unit Newell normal from its vertices"
                .to_string();
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: NORMALS_DROPPED.to_string(),
                message,
            });
        }
        // The geometry is written; only the base-colour texture is not. One
        // entry per affected source entity, naming the entity and the key.
        let losses = std::mem::take(&mut self.texture_losses);
        for (object, message) in &losses {
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: Some(*object),
                type_key: None,
                status: SupportStatus::Partial,
                code: TEXTURE_NOT_WRITTEN.to_string(),
                message: message.clone(),
            });
        }
        self.texture_count = losses.len();
        // The triangles were written and their boundaries were regenerated as
        // `MeshEdge`s; a mesh-bearing body's stored edge *set/segmentation* is
        // not copied. One entry per affected source entity, real segment count.
        let edge_losses = std::mem::take(&mut self.stored_edge_losses);
        for (object, segments) in &edge_losses {
            let message = format!(
                "entity #{} carries {segments} stored display edge segment(s); its triangles \
                 are written and the writer does not copy the stored edge set or its \
                 segmentation — it regenerates each written triangle's boundary as MeshEdges, so \
                 a face-ring boundary edge survives as a triangle boundary while loose or \
                 separately segmented stored edges do not",
                object.0
            );
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: Some(*object),
                type_key: None,
                status: SupportStatus::Partial,
                code: STORED_EDGES_NOT_WRITTEN.to_string(),
                message,
            });
        }
        self.stored_edge_count = edge_losses.len();
        // One root run is a grouping loss, not a geometry loss: the sources are
        // merged because the writer cannot author a second root run.
        if self.sources_written > 1 {
            let message = format!(
                "{} source entities written into one SketchUp geometry run; per-entity \
                 grouping is not preserved",
                self.sources_written
            );
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: ENTITY_GROUPING_FLATTENED.to_string(),
                message,
            });
        }
        // A free display edge is a polyline segment, not a SketchUp edge record
        // with curve identity, flags, material or layer.
        if self.free_edges_written > 0 {
            let message = format!(
                "{} free display edge segment(s) were written as plain MeshEdges: curve/arc \
                 identity, per-edge soft/smooth/hidden flags, material and layer are not \
                 representable from a display polyline",
                self.free_edges_written
            );
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: EDGE_SEMANTICS_NOT_WRITTEN.to_string(),
                message,
            });
        }
        if self.zero_length_edges > 0 {
            let message = format!(
                "{} zero-length display edge segment(s) were skipped: both endpoints coincide, \
                 which cannot be a SketchUp edge",
                self.zero_length_edges
            );
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: None,
                type_key: None,
                status: SupportStatus::Partial,
                code: ZERO_LENGTH_EDGE.to_string(),
                message,
            });
        }
        let model = match run.into_run() {
            Some(run) => skpwright::Model {
                geometry: vec![run],
                ..Default::default()
            },
            None => skpwright::Model::default(),
        };
        Ok(model)
    }
}
