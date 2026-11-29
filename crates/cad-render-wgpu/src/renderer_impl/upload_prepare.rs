use super::*;

impl Renderer {
    /// Build resources without changing the active scene. Synchronous input and    /// device-limit validation precedes allocation; async driver failures remain
    /// covered by the render error scope/device lifecycle, not this return value.
    pub fn prepare_upload(&self, delta: &SceneDelta) -> CadResult<PreparedUpload> {
        self.prepare_upload_batches(&delta.added)
    }

    /// Stage a bounded borrowed batch slice without cloning a full scene delta.
    /// Active GPU batches are unchanged until explicit atomic commit.
    ///
    /// The GPU-memory budget is enforced here, **before** each allocation (see
    /// [`gpu_memory`]): a refusal is the recorded
    /// [`GpuMemoryRefusal`](crate::GpuMemoryRefusal) and a
    /// [`CadError::GpuFailure`] whose message names the category, the request, the
    /// accounting and the cap. Callers that want the refusal **by type** use
    /// [`Renderer::try_prepare_upload_batches`], or read
    /// [`Renderer::gpu_budget_refusal`] after this call returns.
    pub fn prepare_upload_batches(
        &self,
        batches: &[cad_scene::RenderBatch],
    ) -> CadResult<PreparedUpload> {
        self.prepare_upload_batches_inner(batches, true)
    }

    /// Stage a batch slice **without any geometry conversion**: every batch keeps
    /// legacy per-batch vertex/index buffers (no instanced line stream, merged
    /// mesh chunk or SDF conic stream).
    ///
    /// The transient overlay (cursor crosshair/pickbox, snap hints, previews,
    /// sub-element highlight) is staged this way so the overlay pass can draw it
    /// with per-batch uniforms only, without binding stream/chunk/arc slots that
    /// belong to the base. Production base batches use the converted
    /// [`Renderer::prepare_upload_batches`] path.
    pub fn prepare_upload_batches_legacy(
        &self,
        batches: &[cad_scene::RenderBatch],
    ) -> CadResult<PreparedUpload> {
        self.prepare_upload_batches_inner(batches, false)
    }

    /// Stage a batch slice, keeping an explicit [`RenderError::GpuMemory`] for a
    /// budget or out-of-memory refusal.
    ///
    /// This is the same staging work as [`Renderer::prepare_upload_batches`]; only
    /// the error type differs, so a caller can tell
    ///
    /// * [`RenderError::GpuMemory`] — refused for memory (the resident scene is
    ///   intact and still renders; retrying the same request cannot help),
    /// * [`RenderError::NotInitialized`] — no device,
    /// * [`RenderError::Frame`] — the staging request itself was invalid,
    ///
    /// apart by type instead of by message. Any other staging failure keeps the
    /// message the `CadError` path reports.
    pub fn try_prepare_upload_batches(
        &self,
        batches: &[cad_scene::RenderBatch],
    ) -> Result<PreparedUpload, RenderError> {
        match self.prepare_upload_batches_inner(batches, true) {
            Ok(prepared) => Ok(prepared),
            Err(error) => {
                // A recorded refusal is the verdict; the `CadError` is only its
                // message carrier.
                match self.gpu.gpu_memory.refusal() {
                    Some(refusal) => Err(RenderError::GpuMemory(refusal)),
                    None => Err(RenderError::Frame(error.to_string())),
                }
            }
        }
    }

    fn prepare_upload_batches_inner(
        &self,
        batches: &[cad_scene::RenderBatch],
        convert: bool,
    ) -> CadResult<PreparedUpload> {
        // Every staging attempt starts from "no refusal pending", so a stale
        // verdict can never be reported as this attempt's.
        self.clear_gpu_memory_refusal();
        let device = self
            .gpu
            .device
            .as_ref()
            .ok_or_else(|| CadError::GpuFailure("renderer not initialized".into()))?;
        let started = Instant::now();
        let class = self.classify_upload(batches, convert, device)?;
        let accelerated = self.scene.render_tier == RenderTier::Accelerated;
        let (instance_streams, batch_runs) = self.build_instance_streams(
            device,
            batches,
            &class.line_converted,
            &class.keys,
            class.max_buffer_size,
            accelerated,
        )?;
        let (mesh_chunk_buffers, batch_mesh_runs) = self.build_mesh_chunks(
            device,
            batches,
            &class.mesh_converted,
            &class.keys,
            class.max_buffer_size,
            accelerated,
        )?;
        let (arc_streams, batch_arc_runs, arc_degenerate_skips) = self.build_arc_streams(
            device,
            batches,
            &class.arc_converted,
            &class.keys,
            class.max_buffer_size,
        )?;
        let (staged, line_odd_vertex_skips, uploaded_bytes) = self.stage_batches(
            device,
            batches,
            &class.keys,
            batch_runs,
            batch_mesh_runs,
            batch_arc_runs,
            accelerated,
        )?;
        Ok(PreparedUpload {
            batches: staged,
            instances: instance_streams,
            arcs: arc_streams,
            arc_degenerate_skips,
            line_odd_vertex_skips,
            mesh_chunks: mesh_chunk_buffers,
            device_generation: self.state.device_generation,
            device: device.clone(),
            bytes: uploaded_bytes,
            elapsed_ms: started.elapsed().as_secs_f64() * 1000.0,
        })
    }
}
