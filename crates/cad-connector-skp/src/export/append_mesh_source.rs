#![allow(unused_imports, unused_macros)]
use super::*;

impl Report {
    /// Append one triangle-bearing source to the merged run.
    pub(crate) fn append_mesh_source(
        &mut self,
        source: &SourceGeometry<'_>,
        scale: &dyn Fn(&cad_domain::Point3) -> [f64; 3],
        run: &mut MergedRun,
    ) -> CadResult<()> {
        let vertices: Vec<[f64; 3]> = source.mesh.vertices.iter().map(scale).collect();
        Self::check_finite(source, &vertices)?;
        let mut local_faces: Vec<(Vec<u32>, [f64; 3])> =
            Vec::with_capacity(source.mesh.triangles.len());
        let mut boundary: Vec<(u32, u32)> = Vec::new();
        let mut boundary_seen: std::collections::HashSet<(u32, u32)> =
            std::collections::HashSet::new();
        let mut degenerate = 0usize;
        for triangle in &source.mesh.triangles {
            let ring = [triangle[0], triangle[1], triangle[2]];
            if ring.iter().any(|index| *index as usize >= vertices.len()) {
                return Err(CadError::Invariant(format!(
                    "export.skp.invalid_triangle: object {} references {ring:?} of {}",
                    source.object.0,
                    vertices.len()
                )));
            }
            let a = vertices[ring[0] as usize];
            let b = vertices[ring[1] as usize];
            let c = vertices[ring[2] as usize];
            let Some(normal) = write::triangle_normal(a, b, c) else {
                degenerate += 1;
                continue;
            };
            local_faces.push((ring.to_vec(), normal));
            // `skpwright` refuses a face ring without the edges that close it,
            // so every face boundary becomes one `MeshEdge` per unique
            // undirected vertex pair (shared edges are written once).
            for corner in 0..3 {
                let (a, b) = (ring[corner], ring[(corner + 1) % 3]);
                let ends = (a.min(b), a.max(b));
                if boundary_seen.insert(ends) {
                    boundary.push(ends);
                }
            }
        }
        if degenerate > 0 {
            self.dropped += 1;
            let message = format!(
                "{}: {degenerate} of {} triangles are degenerate (zero area) and were dropped",
                source.type_key,
                source.mesh.triangles.len()
            );
            self.reasons.push(message.clone());
            self.entries.push(CompatEntry {
                connector: self.connector,
                direction: ReportDirection::Export,
                level: FidelityLevel::L1,
                object: Some(source.object),
                type_key: Some(source.type_key.to_string()),
                status: SupportStatus::Unsupported,
                code: DEGENERATE_TRIANGLE.to_string(),
                message,
            });
        }
        if local_faces.is_empty() {
            // Nothing survived: contribute no vertices and no run content. The
            // body wrote no surface geometry, so it must not also claim the
            // stored-edge loss collected up front — that would report a loss for
            // an entity whose triangles never reached the file, double-counting
            // the drop.
            self.stored_edge_losses
                .retain(|(object, _)| *object != source.object);
            return Ok(());
        }
        let base = run.append_vertices(vertices)?;
        for (ring, normal) in local_faces {
            run.faces.push(skpwright::MeshFace {
                pid: 0,
                outer: ring.iter().map(|index| index + base).collect(),
                holes: Vec::new(),
                normal,
                front_material: None,
                back_material: None,
                hidden: false,
                casts_shadows: true,
                receives_shadows: true,
                layer: 0,
                texture: None,
            });
        }
        for (a, b) in boundary {
            run.push_edge(base + a, base + b);
        }
        self.sources_written += 1;
        if degenerate == 0 {
            self.exact += 1;
        }
        // The faces are written; a base-colour texture has no carrier here.
        if let Some(key) = source.mesh.texture.as_deref() {
            self.texture_losses.push((
                source.object,
                format!(
                    "entity #{} ({}) references base-colour texture \"{key}\", which the \
                     SketchUp writer does not carry; the faces were written without it",
                    source.object.0, source.type_key
                ),
            ));
        }
        Ok(())
    }

    /// Append one wire-only source's display polylines as free edges.
    ///
    /// Each polyline keeps its own vertices (no welding to mesh vertices or
    /// other polylines); N points become N-1 segments with the interior indices
    /// shared. A polyline that retraces an endpoint pair writes that pair once.
    /// A source that contributes **no** writable segment is a dropped entity
    /// ([`WIRE_BODY_NO_WRITABLE_EDGES`]), not an inexact write.
    pub(crate) fn append_wire_source(
        &mut self,
        source: &SourceGeometry<'_>,
        scale: &dyn Fn(&cad_domain::Point3) -> [f64; 3],
        run: &mut MergedRun,
    ) -> CadResult<()> {
        let mut scaled: Vec<[f64; 3]> = Vec::new();
        let mut segments: Vec<(usize, usize)> = Vec::new();
        let mut zero_length = 0usize;
        for polyline in source.edges {
            let offset = scaled.len();
            let points: Vec<[f64; 3]> = polyline.iter().map(scale).collect();
            Self::check_finite(source, &points)?;
            scaled.extend(points.iter().copied());
            let mut seen: std::collections::HashSet<CoordinatePair> =
                std::collections::HashSet::new();
            for index in 0..points.len().saturating_sub(1) {
                if polyline[index] == polyline[index + 1] {
                    zero_length += 1;
                    continue;
                }
                if !seen.insert(coordinate_pair(points[index], points[index + 1])) {
                    continue;
                }
                segments.push((offset + index, offset + index + 1));
            }
        }
        self.zero_length_edges += zero_length;
        if segments.is_empty() {
            // Nothing writable contributed: every segment was zero-length (or a
            // polyline had a single point). The entity writes no edge at all, so
            // it is a **drop** in addition to the zero-length note: leaving it
            // out of `dropped` would let a document of such bodies export an
            // empty model behind a `Partial` note only.
            self.drop_source(
                source.object,
                source.type_key,
                WIRE_BODY_NO_WRITABLE_EDGES,
                "entity carries only zero-length display edge segments; no edge was written"
                    .to_string(),
            );
            return Ok(());
        }
        let base = run.append_vertices(scaled)?;
        for (a, b) in segments {
            let a = u32::try_from(a).map_err(|_| {
                write::refusal(
                    MODEL_REJECTED,
                    "the merged geometry run holds more than u32::MAX vertices",
                )
            })?;
            let b = u32::try_from(b).map_err(|_| {
                write::refusal(
                    MODEL_REJECTED,
                    "the merged geometry run holds more than u32::MAX vertices",
                )
            })?;
            if run.push_edge(base + a, base + b) {
                run.free_edges += 1;
            }
        }
        self.sources_written += 1;
        // A retraced duplicate pair is dropped by coordinate normalization: the
        // written edge set is unchanged, so that case stays exact. A skipped
        // zero-length segment is real geometry lost, so the source is not exact.
        if zero_length == 0 {
            self.exact += 1;
        }
        Ok(())
    }

    /// Refuse a source whose scaled vertices are not finite.
    fn check_finite(source: &SourceGeometry<'_>, vertices: &[[f64; 3]]) -> CadResult<()> {
        if let Some(bad) = vertices
            .iter()
            .position(|v| v.iter().any(|c| !c.is_finite()))
        {
            return Err(write::refusal(
                MODEL_REJECTED,
                format!(
                    "object {} vertex {bad} is not finite after unit conversion",
                    source.object.0
                ),
            ));
        }
        Ok(())
    }

    /// Refuse by name when the model exceeds the job's explicit budgets.
    ///
    /// `max_output_entities` budgets **collected source entities** (every source
    /// `collect` selected, whether or not it later writes geometry); the merged
    /// model is always one geometry run, so counting runs would hide a blow-up.
    pub(crate) fn check_limits(
        &self,
        job: &ExportJob<'_>,
        model: &skpwright::Model,
    ) -> CadResult<()> {
        let entities = self.sources_seen;
        if entities > job.limits.max_output_entities {
            return Err(write::refusal(
                LIMITS_EXCEEDED,
                format!(
                    "{entities} source entities over the {} entity budget",
                    job.limits.max_output_entities
                ),
            ));
        }
        let triangles: usize = model.geometry.iter().map(|run| run.mesh.faces.len()).sum();
        if triangles > job.limits.max_output_triangles {
            return Err(write::refusal(
                LIMITS_EXCEEDED,
                format!(
                    "{triangles} triangles over the {} triangle budget",
                    job.limits.max_output_triangles
                ),
            ));
        }
        Ok(())
    }

    pub(crate) fn finish_counts(&self, bytes: usize) -> CompatCounts {
        CompatCounts {
            exact: self.exact,
            // One conversion per attribute kind actually lost, plus one per
            // affected body whose stored edge set was not copied (so multiple
            // affected bodies count once each, not as a single boolean), plus
            // the merged-run grouping loss and each free-edge note.
            converted: usize::from(self.colours_dropped)
                + usize::from(self.normals_dropped)
                + self.texture_count
                + self.stored_edge_count
                + usize::from(self.sources_written > 1)
                + usize::from(self.free_edges_written > 0)
                + usize::from(self.zero_length_edges > 0),
            dropped: self.dropped,
            bytes,
        }
    }

    /// The report: `Missing` on any drop, `Partial` on notes only, else
    /// `Complete`.
    pub(crate) fn finish(self, counts: CompatCounts) -> CompatReport {
        let completeness = if counts.dropped > 0 {
            Completeness::Missing(self.reasons)
        } else if !self.entries.is_empty() {
            Completeness::Partial(self.reasons)
        } else {
            Completeness::Complete
        };
        CompatReport {
            connector: self.connector,
            direction: ReportDirection::Export,
            level: FidelityLevel::L1,
            counts,
            entries: self.entries,
            capabilities: self.capabilities,
            completeness,
        }
    }
}
