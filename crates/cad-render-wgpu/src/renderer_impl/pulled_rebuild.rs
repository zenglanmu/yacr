use super::pulled_build_ctx::PulledBuildCtx;
use super::*;

impl Renderer {
    pub(super) fn rebuild_pulled(&mut self, fast: PulledFastPath) {
        // Bytes the currently resident pulled classes hold. Measured **before**
        // they are taken below, because the ledger keeps charging them until the
        // old handles drop and the gate nets them out of the available budget.
        let replaced_pulled_bytes = self.retained_pulled_bytes();
        // Take the previous pulled state so an admitted reuse can retain its base
        // segments; both classes are replaced below either way.
        let previous_lines = self.scene.pulled_lines.take();
        let previous_mesh = self.scene.pulled_mesh.take();
        if self.scene.render_tier != RenderTier::Accelerated {
            self.scene.pulled_state = PulledState::Unavailable;
            return;
        }
        let (Some(device), Some(queue)) = (self.gpu.device.clone(), self.gpu.queue.clone()) else {
            self.scene.pulled_state = PulledState::Unavailable;
            return;
        };
        let (Some(line_layout), Some(mesh_layout)) = (
            self.pipelines.pulled_line_storage_layout.clone(),
            self.pipelines.pulled_mesh_storage_layout.clone(),
        ) else {
            self.scene.pulled_state = PulledState::Unavailable;
            return;
        };
        let limit = self.scene.pulled_binding_limit_override.unwrap_or_else(|| {
            device
                .limits()
                .max_storage_buffer_binding_size
                .min(device.limits().max_buffer_size)
        });

        // --- capacity gate (pre-flight, before any allocation) --------------
        //
        // A whole-scene pulled organisation is one extra copy of every converted
        // instance/vertex, allocated in binding-sized segments. `create_buffer` is
        // not fallible through its return value, so an over-capacity request
        // panics through wgpu's default error handler; the gate refuses it here
        // instead and lets the universal per-run path draw the class. See
        // `pulled_budget_for` for how the budget is derived and
        // `pulled_payload_bytes` for the requirement.
        //
        // The requirement counts the **whole resident** pulled set, so a
        // prefix-retaining suffix commit is checked conservatively (it would reuse
        // its base segments instead of reallocating them). Skipping is always
        // correct — the universal path draws the same pixels — so a conservative
        // verdict only costs the accelerated organisation.
        let required_bytes = self.pulled_required_bytes();
        let device_budget_bytes = self.pulled_budget_bytes(&device.limits());
        // The **application** budget (see `gpu_memory`) governs the same extra copy:
        // the pulled organisation is a second set of buffers on top of the resident
        // per-run geometry, so an app cap that this rebuild would cross skips it
        // exactly like a device-capacity skip does — the universal per-run path
        // draws the same pixels, and the refusal is recorded (and reported through
        // `pulled_state`/`gpu_budget_refusal`) instead of failing a frame.
        //
        // `admit` is the authority: it checks `resident + required <= limit` and
        // records the refusal. Ignoring that refusal (the earlier code compared the
        // requirement against the bare limit) admitted a 2 699 194 780-byte copy
        // into a 2 058 206 528-byte-resident session under a 3 865 470 566-byte
        // cap, and the allocation then OOM'd before falling back — the measured
        // `fixtures/test-tangent-1.dwg` failure.
        //
        // The ledger total still includes the **previous** pulled charges, which
        // this rebuild replaces: `retained_pulled_bytes` sums them so the available
        // budget nets out the copy being dropped or reused. A full rebuild does
        // transiently hold both copies while it builds, so this is the optimistic
        // bound of a net replacement; the pre-flight skip is still always correct.
        let admission = self
            .gpu
            .gpu_memory
            .admit(&[(GpuMemoryCategory::Stream, required_bytes)]);
        let verdict = pulled_capacity_verdict(
            required_bytes,
            device_budget_bytes,
            admission
                .err()
                .map(|refusal| refusal.limit_bytes.unwrap_or(device_budget_bytes)),
            self.gpu.gpu_memory.used_bytes(),
            replaced_pulled_bytes,
        );
        let budget_bytes = verdict.budget_bytes;
        if !verdict.fits {
            // Drop the resident pulled classes (their buffers survive through the
            // streams' handles until the fallback replaces them, so nothing is
            // left dangling) and give every stream real per-run geometry.
            self.scene.pulled_lines = None;
            self.scene.pulled_mesh = None;
            self.invalidate_pulled_prefix();
            // The fallback allocates too, so it is fallible: a device that cannot
            // satisfy even the per-stream geometry is reported as an allocation
            // failure rather than as an over-budget pull (and never as a panic or
            // an empty success).
            self.scene.pulled_state = match self.build_line_fallback(&device, &queue) {
                Ok(()) => PulledState::SkippedInsufficientVram {
                    required_bytes,
                    budget_bytes,
                },
                Err(error) => pulled_skip_state(
                    required_bytes,
                    budget_bytes,
                    error.with_note(
                        "the universal per-run fallback could not be rebuilt after the capacity skip",
                    ),
                ),
            };
            return;
        }
        // The gate admitted the copy. An application-cap refusal recorded by
        // `admit` must not outlive a verdict that nets out the replaced pulled
        // copy and proceeds to build: `gpu_budget_refusal` would otherwise report
        // a downgrade that did not happen.
        self.clear_gpu_memory_refusal();

        // Resolve the reuse plan: the retained base segments, the resource
        // boundaries, and whether a checkpoint should be (re)established.
        let is_reuse_plan = matches!(fast, PulledFastPath::Reuse(_));
        // Derived retained boundaries: the checkpoint's for a reuse, the validated
        // prefix ownership for a full warm-up (so the warm-up still forces the
        // base boundary and can record the base ranges).
        let (derived_line, derived_mesh, boundaries_ok) = self.derived_boundaries(&fast);
        let mut establish = match &fast {
            PulledFastPath::Full { establish } => *establish,
            PulledFastPath::Reuse(_) => None,
        };
        if !boundaries_ok {
            // The ownership proof failed: do not establish a checkpoint.
            establish = None;
        }
        let checkpoint = match &fast {
            PulledFastPath::Reuse(checkpoint) if boundaries_ok => Some((**checkpoint).clone()),
            _ => None,
        };
        let is_reuse = is_reuse_plan && checkpoint.is_some();
        let reuse_line_boundary = derived_line;
        let reuse_mesh_boundary = derived_mesh;
        let mut reusable_line_segments = match (&checkpoint, previous_lines) {
            (Some(checkpoint), Some(pulled))
                if pulled.segments.len() >= checkpoint.line_segments =>
            {
                let mut segments = pulled.segments;
                let base = segments
                    .drain(..checkpoint.line_segments)
                    .collect::<Vec<_>>();
                base
            }
            _ => Vec::new(),
        };
        let mut reusable_mesh_segments = match (&checkpoint, previous_mesh) {
            (Some(checkpoint), Some(pulled))
                if pulled.segments.len() >= checkpoint.mesh_segments =>
            {
                let mut segments = pulled.segments;
                let base = segments
                    .drain(..checkpoint.mesh_segments)
                    .collect::<Vec<_>>();
                base
            }
            _ => Vec::new(),
        };
        // Diagnostics + the base ranges an established checkpoint would record.
        let mut line_base_ranges: Vec<(usize, usize)> = Vec::new();
        let mut mesh_base_ranges: Vec<(usize, usize)> = Vec::new();
        // A class that owns resources must have retained *all* of its base
        // segments; a class with no resources requires none. At least one pulled
        // class must be retained.
        let mut reuse_failed = checkpoint.as_ref().is_some_and(|checkpoint| {
            (checkpoint.instance_streams == 0 && checkpoint.mesh_chunks == 0)
                || (checkpoint.instance_streams > 0
                    && reusable_line_segments.len() < checkpoint.line_segments)
                || (checkpoint.mesh_chunks > 0
                    && reusable_mesh_segments.len() < checkpoint.mesh_segments)
        });
        if reuse_failed {
            reusable_line_segments.clear();
            reusable_mesh_segments.clear();
        }

        // --- accelerated resource build (error-scoped) ---------------------
        //
        // The whole build runs inside **two** error scopes, and the reason is
        // measured on this backend, not theoretical.
        //
        // `create_buffer` cannot fail through its return value: when the driver
        // refuses an allocation (out of memory) wgpu 30.0.1 hands back an
        // **invalid** buffer handle. The failure then arrives as a *validation*
        // error on the next use of that handle (`Buffer with
        // 'cad-pulled-line-storage' label is invalid`), and an
        // `ErrorFilter::OutOfMemory` scope does **not** capture it — it reached
        // wgpu's default handler and aborted the process (exit 101). So:
        //
        // * `Validation` is the filter that actually sees the failure this class
        //   of failure is reported as, plus the bind-group / binding-size
        //   validation errors of the resources built here;
        // * `OutOfMemory` still captures a genuine create-time OOM, which
        //   wgpu-core maps to `ErrorType::OutOfMemory` (wgpu-core-30.0.1
        //   `src/device/resource.rs:712-717` → `WebGpuError::webgpu_error_type`),
        //   so the two are reported as distinct verdicts instead of one generic
        //   failure.
        //
        // wgpu routes each error to the innermost scope with a **matching**
        // filter (`wgpu-30.0.1/src/backend/wgpu_core.rs:657-682`), so nesting the
        // two captures both without shadowing. Push order is Validation then
        // OutOfMemory; both are popped in reverse (LIFO) on every path — success,
        // per-resource abort, and captured error — and `ErrorScopeGuard` also
        // pops on drop, so an unexpected early return cannot leave the stack
        // unbalanced.
        //
        // The scope pair alone is not enough: the invalid handle must not be
        // *used* before the attempt is abandoned, because a write/bind on it is
        // the very thing that reports the failure. Every allocation is therefore
        // individually guarded (`allocate_storage_buffer` / `guarded_bind_group`)
        // and the build closure below aborts on the first one that fails.
        let validation_scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let oom_scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        // One attempt: `Err` aborts the pull at the first failed resource, before
        // anything binds or copies that resource, and leaves every partially
        // built class to be dropped below.
        let mut ctx = PulledBuildCtx {
            checkpoint: checkpoint.clone(),
            establish,
            reuse_line_boundary,
            reuse_mesh_boundary,
            reusable_line_segments,
            reusable_mesh_segments,
            line_base_ranges,
            mesh_base_ranges,
            reuse_failed,
            limit,
            unsegmentable: None,
            table_bytes_uploaded: 0,
        };
        let build: Result<(), PulledAllocationError> = (|| {
            self.build_pulled_line_class(&device, &queue, &line_layout, &mut ctx)?;
            self.build_pulled_mesh_class(&device, &queue, &mesh_layout, &mut ctx)?;
            Ok(())
        })();
        let unsegmentable = ctx.unsegmentable;
        let table_bytes_uploaded = ctx.table_bytes_uploaded;
        reuse_failed = ctx.reuse_failed;
        line_base_ranges = std::mem::take(&mut ctx.line_base_ranges);
        mesh_base_ranges = std::mem::take(&mut ctx.mesh_base_ranges);
        // Pop the scopes LIFO (OutOfMemory was pushed last). Both pops happen on
        // every path, including success, so the stack stays balanced; a captured
        // error is the device's own report of why the attempt failed.
        let oom_captured = pop_captured_error(oom_scope);
        let validation_captured = pop_captured_error(validation_scope);
        // Precedence: a real captured error names the root cause (and an OOM is
        // the root cause of a follow-on "invalid buffer" validation error), then
        // the injected test hook, then the first per-resource abort.
        let failure = match allocation_verdict(
            validation_captured,
            oom_captured,
            self.injected_pulled_oom().map(str::to_string),
        ) {
            PulledAllocationVerdict::Skip(error) => Some(error),
            PulledAllocationVerdict::Proceed => build.err(),
        };
        if let Some(mut error) = failure {
            // Discard the partial pulled state; the partial class Vecs are already
            // gone, and stream/bind-group handles from the aborted attempt die with
            // them (nothing draws between commit and the next frame).
            self.scene.pulled_lines = None;
            self.scene.pulled_mesh = None;
            self.invalidate_pulled_prefix();
            // The universal per-run path needs real geometry (see
            // `build_line_fallback`). It is guarded as well and *reported* rather
            // than panicked: a device that cannot allocate the fallback either is
            // part of the same explicit verdict, never an empty success.
            if let Err(fallback) = self.build_line_fallback(&device, &queue) {
                // A half-built fallback is not a known-valid fallback: never let a
                // later run-free suffix skip on it.
                self.scene.line_fallback_built = false;
                error = error.with_note(&format!(
                    "the universal per-run fallback also failed: {}",
                    fallback.message()
                ));
            }
            self.scene.pulled_state = pulled_skip_state(required_bytes, budget_bytes, error);
            return;
        }
        self.state.uploaded_bytes += table_bytes_uploaded;

        // A successful pulled line build repoints every stream at its segment
        // storage, so the per-stream fallback is no longer what draws the class.
        if self.scene.pulled_lines.is_some() {
            self.scene.line_fallback_built = false;
        }

        // (Re)establish or invalidate the retained-prefix checkpoint.
        // Final completion proof: the resource counts can match while a class
        // still fell back (an oversized suffix stream, or a chunk table past the
        // binding limit, drops the pulled class), which must NOT count as a reuse.
        if let Some(checkpoint) = checkpoint.as_ref() {
            if !Self::reuse_completion(
                checkpoint,
                self.scene.pulled_lines.is_some(),
                self.scene.pulled_mesh.is_some(),
                &line_base_ranges,
                &mesh_base_ranges,
            ) {
                reuse_failed = true;
            }
        }
        if reuse_failed {
            self.invalidate_pulled_prefix();
        }
        match prefix_outcome(is_reuse, reuse_failed, establish) {
            PrefixOutcome::CountReuse => self.state.pulled_prefix_reuses += 1,
            PrefixOutcome::Establish => {
                if let Some(prefix) = establish {
                    self.establish_pulled_prefix(prefix, line_base_ranges, mesh_base_ranges);
                }
            }
            PrefixOutcome::Invalidate => self.invalidate_pulled_prefix(),
        }

        // Report what the rebuild actually produced. `Active` requires at least
        // one resident converted class to be pulled; a class that exists but could
        // not be segmented is reported as such, never as success (and never as
        // "no converted geometry").
        let has_line_class = !self.scene.instance_streams.is_empty();
        let has_mesh_class = !self.scene.mesh_chunks.is_empty();
        self.scene.pulled_state = if !has_line_class && !has_mesh_class {
            PulledState::SkippedNoConvertedGeometry
        } else if (has_line_class && self.scene.pulled_lines.is_none())
            || (has_mesh_class && self.scene.pulled_mesh.is_none())
        {
            let (largest, binding) = unsegmentable.unwrap_or((required_bytes, limit));
            PulledState::SkippedUnsegmentable {
                largest_class_bytes: largest,
                binding_limit_bytes: binding,
            }
        } else {
            PulledState::Active
        };
    }
}
