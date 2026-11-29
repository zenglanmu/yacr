use super::*;

/// Conversion lists and per-batch validation decided before any allocation.
pub(super) struct UploadClassification {
    pub(super) line_converted: Vec<ConvertedLine>,
    pub(super) mesh_converted: Vec<usize>,
    pub(super) arc_converted: Vec<ConvertedArc>,
    #[allow(dead_code)]
    pub(super) converted_mask: Vec<bool>,
    pub(super) keys: Vec<u32>,
    pub(super) max_buffer_size: u64,
}

impl Renderer {
    /// Classify which batches convert, allocate their pick keys and run the
    /// synchronous validity/limit gate. No GPU resource is created here.
    pub(super) fn classify_upload(
        &self,
        batches: &[cad_scene::RenderBatch],
        convert: bool,
        device: &wgpu::Device,
    ) -> CadResult<UploadClassification> {
        // Which batches convert to the instanced line path and which to the
        // flat-merge mesh path this upload. Computed before validation so the
        // device-limit check uses the true upload stride per path. `convert ==
        // false` (the overlay path) keeps every batch legacy.
        let line_converted = if convert {
            convert_line_batches(batches, self.scene.line_instancing, self.scene.mesh_merging)
        } else {
            Vec::new()
        };
        let mesh_converted: Vec<usize> = if convert && self.scene.mesh_merging {
            batches
                .iter()
                .enumerate()
                .filter(|(_, batch)| mesh_batch_is_mergeable(batch))
                .map(|(index, _)| index)
                .collect()
        } else {
            Vec::new()
        };
        let mut converted_mask = vec![false; batches.len()];
        for source in &line_converted {
            converted_mask[source.batch] = true;
        }
        for &index in &mesh_converted {
            converted_mask[index] = true;
        }
        // SDF conic batches (slice B): every opaque `Conics` batch converts.
        let arc_converted = if convert {
            convert_arc_batches(batches)
        } else {
            Vec::new()
        };
        if !convert {
            // A conic has no legacy per-batch draw path (its geometry lives only
            // in the SDF instance stream), so a legacy overlay conic would be a
            // silent drop. Reject it explicitly; overlays are line/mesh batches.
            if batches.iter().any(|batch| {
                batch.topology == RenderTopology::Conics
                    && classify_alpha(batch.alpha) != AlphaClass::Invisible
            }) {
                return Err(CadError::InvalidInput(
                    "conic overlay batch has no legacy per-batch draw path".into(),
                ));
            }
        }
        for source in &arc_converted {
            converted_mask[source.batch] = true;
        }
        // Allocate one renderer pick key per staged batch (see `PickTable`). The
        // keys are monotonic within a device generation and never reused, so
        // independently staged pieces (see `PreparedUpload::append`) cannot
        // collide even though neither knows the other's ordinal. Exhaustion is
        // reported as an invalid-input error rather than silently wrapping onto a
        // key that would resolve to the wrong entity.
        let mut keys = Vec::with_capacity(batches.len());
        for _ in 0..batches.len() {
            let key = self.state.pick_key_counter.fetch_add(1, Ordering::Relaxed);
            if key == PICK_KEY_NONE || key > MAX_PICK_KEYS {
                return Err(CadError::InvalidInput(
                    "renderer pick key space exhausted (too many batches uploaded \
                     without a full scene clear)"
                        .into(),
                ));
            }
            keys.push(key);
        }
        let cap = self.scene.max_instances_per_stream.max(1);
        let mesh_cap = self.scene.max_vertices_per_mesh_stream.max(3);
        let max_buffer_size = device.limits().max_buffer_size;
        for (index, batch) in batches.iter().enumerate() {
            // Conservative *estimates* of the largest single buffer this batch can
            // produce, used only as an early gate. A converted batch uploads
            // 56-byte instances (one per segment) or 44-byte merged vertices (one
            // per stored triangle vertex) and 4-byte merged indices, never the
            // legacy 12 B/vertex; a batch over a cap is split, so the largest
            // single vertex/instance buffer stays within the cap. These bounds are
            // deliberately loose (an overlay's segment count uses the
            // `3·triangles/2` edge bound, not `vertices/2`); the *authoritative*
            // size checks are the per-stream/per-chunk guards at upload below
            // (`bytes.len() > max_buffer_size`), which see the real buffer
            // payloads after the cap split.
            let vertex_bytes: u64 = if converted_mask[index] {
                let instance_bytes = if self.scene.mesh_merging && mesh_batch_is_mergeable(batch) {
                    batch
                        .vertices
                        .len()
                        .min(mesh_cap)
                        .saturating_mul(MESH_VERTEX_STRIDE as usize) as u64
                } else {
                    0
                };
                // A `Lines` batch has `vertices/2` segments; a mesh edge overlay
                // has one segment per edge and `edges <= 3·triangles` before
                // dedup, so `3·triangles/2` upper-bounds its segments. Take the
                // larger bound.
                let segments =
                    (batch.vertices.len() / 2).max(batch.indices.len().saturating_mul(3) / 2);
                let line_bytes = segments
                    .min(cap)
                    .saturating_mul(LINE_INSTANCE_STRIDE as usize)
                    as u64;
                instance_bytes + line_bytes
            } else {
                // A texture batch also uploads its UV0 stream (8 B per vertex).
                (batch.vertices.len() as u64).saturating_mul(12)
                    + (batch.uvs.len() as u64).saturating_mul(8)
            };
            if batch.topology == RenderTopology::Conics
                && classify_alpha(batch.alpha) == AlphaClass::Transparent
            {
                // The SDF conic pipeline is opaque-only and `draw_batch` has no
                // conic arm, so a transparent conic batch would be drawn by the
                // transparent pass and silently rasterise nothing. Reject it
                // loudly (iron rule #2: never a silent drop); the provider never
                // emits one today. (An `alpha <= 0` conic is already reported as
                // invisible and is not drawn at all.)
                return Err(CadError::InvalidInput(
                    "transparent conic batch has no supported draw path".into(),
                ));
            }
            if batch.vertices.len() > u32::MAX as usize
                || batch.indices.len() > u32::MAX as usize / 3
                || vertex_bytes > max_buffer_size
                || batch.indices.len().saturating_mul(24) as u64 > max_buffer_size
                || batch
                    .indices
                    .iter()
                    .flatten()
                    .any(|i| *i as usize >= batch.vertices.len())
                || batch.vertices.iter().flatten().any(|v| !v.is_finite())
                // The wireframe positions are drawn as they are stored, so a
                // non-finite edge coordinate is as invalid as a non-finite
                // vertex (refuse the batch, never upload NaN geometry).
                || batch.edges.iter().flatten().any(|v| !v.is_finite())
                // UV0 is either absent or exactly one finite pair per vertex, and
                // a batch that references a texture must carry it (ADR-0038 D8);
                // a violation is refused here rather than bound as a wrong-layout
                // buffer.
                || (!batch.uvs.is_empty() && batch.uvs.len() != batch.vertices.len())
                || (batch.texture.is_some() && batch.uvs.len() != batch.vertices.len())
                || batch.uvs.iter().flatten().any(|component| !component.is_finite())
                // A PBR channel set must be finite and in range, and a PBR texture
                // samples UV0, so it requires one finite pair per vertex
                // (ADR-0039 D6). The scene sanitiser normally guarantees this; a
                // hand-built batch that violates it is refused, never bound as a
                // wrong-layout buffer.
                || batch.pbr.as_ref().is_some_and(|pbr| {
                    !pbr_is_uploadable(pbr)
                        || (pbr.has_textures() && batch.uvs.len() != batch.vertices.len())
                })
                // A conic batch carries f64 semantic records, not vertices; guard
                // its own buffer size and finiteness.
                || (batch.topology == RenderTopology::Conics
                    && ((batch.conics.len() as u64)
                        .saturating_mul(ARC_INSTANCE_STRIDE as u64)
                        > max_buffer_size
                        || batch.conics.iter().any(|conic| {
                            !(conic.center.x.is_finite()
                                && conic.center.y.is_finite()
                                && conic.center.z.is_finite()
                                && conic.major.x.is_finite()
                                && conic.major.y.is_finite()
                                && conic.major.z.is_finite()
                                && conic.minor.x.is_finite()
                                && conic.minor.y.is_finite()
                                && conic.minor.z.is_finite()
                                && conic.start.is_finite()
                                && conic.sweep.is_finite())
                        })))
            {
                return Err(CadError::InvalidInput(
                    "invalid or over-limit GPU batch".into(),
                ));
            }
        }

        Ok(UploadClassification {
            line_converted,
            mesh_converted,
            arc_converted,
            converted_mask,
            keys,
            max_buffer_size,
        })
    }
}

/// Whether a scene PBR record is safe to upload (ADR-0039 D6).
///
/// Every scalar must be finite and inside `[0, 1]`; the scene sanitiser normally
/// guarantees it (`cad-db` is the authority), and this is the last-line defensive
/// gate for a hand-built batch. A violation refuses the batch rather than clamping
/// or uploading a NaN into the shader.
fn pbr_is_uploadable(pbr: &cad_scene::RenderPbr) -> bool {
    let unit = |value: f32| value.is_finite() && (0.0..=1.0).contains(&value);
    unit(pbr.metallic)
        && unit(pbr.roughness)
        && unit(pbr.occlusion_strength)
        && pbr.emissive.iter().copied().all(unit)
}
