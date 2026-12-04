#![allow(unused_imports, unused_macros)]
use super::*;

/// How complete a presented frame is relative to the authoritative scene.
///
/// [`FrameCompleteness::CurrentScene`] means the *scene resources* are fully
/// committed and resident on the GPU — the current published scene revision and
/// its base revision have been uploaded. It is **not** a claim that every
/// progressive page of those pixels has been drawn yet: a progressive frame can
/// still be accumulating (and `current_drawing_presented` stays false until it
/// completes, via `presented_revision`).
///
/// [`FrameCompleteness::PendingOverlayInputs`] is the explicit, non-silent
/// marker for a frame that presents the **latest published** scene while newer
/// overlay inputs (cursor crosshair/pickbox, snap hints, previews, sub-element
/// highlight, grid extent) are still being prepared and uploaded. The resident
/// scene is complete and fully drawn — nothing is truncated or hidden — but the
/// newest transient overlay inputs are not on screen yet. It is never a claim
/// that the newest inputs are presented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameCompleteness {
    CurrentScene,
    PendingOverlayInputs,
}
pub struct PresentedFrame {
    pub binding: FrameBinding,
    /// Monotonic revision of the view (camera/space) that was actually rendered
    /// into this frame. Independent of the texture binding: a camera-only frame
    /// reuses the same offscreen texture identity while advancing this, so a
    /// host can tell a new camera was presented without a new texture.
    pub view_revision: u64,
    /// Whether this frame is the full current scene or the base-only navigation
    /// fallback. Never reported as `CurrentScene` while overlays are withheld.
    pub completeness: FrameCompleteness,
    pub texture: wgpu::Texture,
}
/// The requested and rendered frame versions are separate: errors never mark
/// a frame clean. UI-only frames reuse the previously drawn texture.
#[derive(Default)]
pub(crate) struct FrameInvalidation {
    requested: u64,
    rendered: Option<u64>,
}
impl FrameInvalidation {
    pub fn invalidate(&mut self) {
        self.requested += 1;
    }
    pub fn dirty(&self) -> bool {
        self.rendered != Some(self.requested)
    }
    pub fn complete(&mut self) {
        self.rendered = Some(self.requested);
    }
}
pub struct CadRenderRuntime {
    pub renderer: Option<Renderer>,
    pub lifecycle: RenderLifecycle,
    pub outcome: Option<BackendOutcome>,
    pub caps: Option<BackendCapabilities>,
    pub(crate) epoch: u64,
    pub(crate) applied_revision: Option<u64>,
    pub(crate) applied_base: Option<u64>,
    /// The exact resident CPU base the GPU last committed.
    ///
    /// An edit receipt's [`cad_app::render_scene::BaseAppend`] may only be
    /// admitted when its `predecessor` is this exact resident scene (prefix and
    /// every appended segment allocation). The strong reference also keeps those
    /// addresses alive, so a freed-and-reallocated scene cannot alias the
    /// predecessor (the same ABA guard the applied overlay uses). Reset on
    /// detach: a fresh device starts with no base.
    pub(crate) applied_base_scene: Option<ResidentScene>,
    /// The entity-flag revision the renderer last applied. A flags-only publish
    /// advances this without touching `applied_revision`/`applied_base`: the
    /// committed geometry is unchanged and only the in-stream flags delta is
    /// pushed.
    pub(crate) applied_flags_revision: Option<u64>,
    pub(crate) base_batches: usize,
    pub(crate) target_size: Option<(u32, u32)>,
    pub dirty: FrameInvalidation,
    pub diagnostic: Option<String>,
    /// Sticky one-time warning for a skipped accelerated pulled copy.
    ///
    /// Set on a **transition** into a pulled VRAM/OOM/allocation skip and cleared
    /// on a transition back to a usable decision (see
    /// [`gpu_warning_transition`]). Diagnostics-only: it never changes rendering
    /// and never overwrites [`Self::diagnostic`] — [`CadRenderRuntime::diagnostic`]
    /// returns the real failure first.
    pub(crate) gpu_warning: Option<String>,
    /// The pulled-state decision observed on the last actual render, used to
    /// detect transitions for [`Self::gpu_warning`] (never written per frame).
    pub(crate) last_pulled_state: Option<PulledState>,
    pub frames_rendered: u64,
    /// Cumulative CPU base payload releases after a committed GPU upload.
    pub cpu_payload_releases: u64,
    /// Approximate CPU bytes released by those payload releases.
    pub cpu_payload_bytes_released: u64,
    pub(crate) pending_upload: Option<PendingUpload>,
    pub presented_revision: Option<u64>,
    /// Cumulative overlay-suffix commits (suffix-only uploads). A camera-only
    /// navigation must leave this flat.
    pub(crate) overlay_suffix_commits: u64,
    /// Cumulative in-place batch overwrites applied (see
    /// [`PreparedScene::overwrites`]). Diagnostics only.
    pub(crate) batch_overwrites: u64,
    /// Cumulative publications that had to re-stage the whole base because an
    /// in-place overwrite could not be applied. Diagnostics only.
    pub(crate) batch_overwrite_fallbacks: u64,
    /// The last overwrite refusal / fallback reason, merged into the published
    /// diagnostic. `None` after a successful apply.
    pub(crate) overwrite_diagnostic: Option<String>,
    /// The renderer-owned transient cursor (ADR 0028). This is **not** scene
    /// content: it never enters `OverlayInputs`, preparation/publication or a
    /// commit. A move only stores it and invalidates the frame, so the next
    /// render writes the renderer's small instance buffer.
    pub cursor_transient: Option<cad_scene::TransientCursor>,
    /// The last committed overlay delta, retained by strong reference.
    ///
    /// An entity-only selection change republishes the scene with the **same**
    /// overlay `Arc` (the controller reuses it), so `Arc::ptr_eq` with the
    /// candidate means there is no geometry to re-upload: only the entity flags
    /// changed. Retaining the `Arc` (rather than its raw address as `usize`) is
    /// deliberate: a freed-and-reallocated `SceneDelta` could otherwise land on
    /// the same address between two applies (rapid preview/snap updates with
    /// mailbox coalescing), and the fast path would silently skip the new overlay
    /// upload and mark the stale scene current. The strong reference also keeps
    /// the address alive, so `Arc::ptr_eq` cannot observe an ABA reuse.
    pub(crate) applied_highlight: Option<Arc<SceneDelta>>,
    /// Diagnostic from the last base-change image upload (`None` when every image
    /// resolved). Kept separate from the flags diagnostic so a flags-only update
    /// does not wipe a still-relevant image diagnostic.
    pub(crate) image_diagnostic: Option<String>,
    /// Diagnostic from the last entity-flag apply: the requested refs that matched
    /// no resident whole-entity pick key. `None` when every requested ref resolved.
    pub(crate) flags_diagnostic: Option<String>,
    /// Upload bookkeeping for the waiting/upload diagnosis (counters only; they
    /// never influence behaviour).
    pub(crate) uploads_started: u64,
    pub(crate) upload_revision_resets: u64,
    pub(crate) ready_none_clears: u64,
    pub(crate) last_upload_reset: Option<&'static str>,
    /// Monotonic actual-renderer-invocation sequence.
    pub(crate) render_seq: u64,
    /// The most recent actual renderer observation, if any.
    pub(crate) pending_render_observation: Option<RenderStatsObservation>,
    /// Render sequence already handed out by `take_render_observation`.
    pub(crate) last_taken_render_seq: Option<u64>,
    /// Monotonic upload-timing sequence.
    pub(crate) upload_timing_seq: u64,
    /// The most recent upload stage-timing observation, if any.
    pub(crate) pending_upload_timing: Option<UploadTimingObservation>,
    /// Upload-timing sequence already handed out.
    pub(crate) last_taken_upload_timing_seq: Option<u64>,
    /// Compressed source bytes for on-demand texture decode (ADR-0114 P1b).
    /// Retained across attach so a device rebuild re-installs it.
    pub(crate) texture_sources: Option<cad_render_wgpu::TextureSourceMap>,
}
impl Default for CadRenderRuntime {
    fn default() -> Self {
        Self {
            renderer: None,
            lifecycle: RenderLifecycle::Detached,
            outcome: None,
            caps: None,
            epoch: 0,
            applied_revision: None,
            applied_base: None,
            applied_base_scene: None,
            applied_flags_revision: None,
            base_batches: 0,
            target_size: None,
            dirty: FrameInvalidation::default(),
            diagnostic: None,
            gpu_warning: None,
            last_pulled_state: None,
            frames_rendered: 0,
            cpu_payload_releases: 0,
            cpu_payload_bytes_released: 0,
            pending_upload: None,
            presented_revision: None,
            overlay_suffix_commits: 0,
            batch_overwrites: 0,
            batch_overwrite_fallbacks: 0,
            overwrite_diagnostic: None,
            cursor_transient: None,
            applied_highlight: None,
            image_diagnostic: None,
            flags_diagnostic: None,
            uploads_started: 0,
            upload_revision_resets: 0,
            ready_none_clears: 0,
            last_upload_reset: None,
            render_seq: 0,
            pending_render_observation: None,
            last_taken_render_seq: None,
            upload_timing_seq: 0,
            pending_upload_timing: None,
            last_taken_upload_timing_seq: None,
            texture_sources: None,
        }
    }
}
/// Whether the applied overlay `Arc` is the **same allocation** as `candidate`.
///
/// Pointer equality on a retained `Arc` — never a raw address — so a freed and
/// reallocated `SceneDelta` cannot alias the previous overlay (the ABA hazard of
/// the earlier `usize` identity).
pub(crate) fn overlay_identity_matches(
    applied: Option<&Arc<SceneDelta>>,
    candidate: &Arc<SceneDelta>,
) -> bool {
    applied.is_some_and(|previous| Arc::ptr_eq(previous, candidate))
}
/// Whether a ready scene is a **flags-only** delta over what the GPU already has.
///
/// True only when the committed scene revision is still current and no upload is
/// in flight. A `ready.revision` that is not yet applied takes the upload path:
/// its geometry has to be committed first, and it always re-pushes the flags.
/// A gate-stale scene never reaches this path; its entity flags go through
/// [`CadRenderRuntime::apply_flags_catch_up`] instead, which never touches
/// geometry.
pub(crate) fn flags_delta_applies(
    applied_revision: Option<u64>,
    applied_flags_revision: Option<u64>,
    pending_upload: bool,
    ready: &PreparedScene,
) -> bool {
    applied_flags_revision != Some(ready.flags_revision)
        && !pending_upload
        && applied_revision == Some(ready.revision)
}
/// The `flags.unresolved` diagnostic for the refs an entity-flag apply could not
/// place on a resident key, or `None` when every ref resolved.
pub(crate) fn flags_diagnostic(unmatched: &[SelectionRef]) -> Option<String> {
    if unmatched.is_empty() {
        return None;
    }
    let refs = unmatched
        .iter()
        .map(|reference| reference.entity.0.to_string())
        .collect::<Vec<_>>()
        .join(",");
    Some(format!("flags.unresolved: {refs}"))
}
/// Combine the image and flags diagnostics so a flags-only update preserves a
/// still-relevant image diagnostic instead of wiping it.
pub(crate) fn merge_diagnostics(image: Option<&str>, flags: Option<&str>) -> Option<String> {
    match (image, flags) {
        (Some(image), Some(flags)) => Some(format!("{image}; {flags}")),
        (Some(image), None) => Some(image.to_string()),
        (None, Some(flags)) => Some(flags.to_string()),
        (None, None) => None,
    }
}
/// The stable prefix of the one-time host notice for a skipped pulled copy.
///
/// The React host matches `cad_status.error.startsWith(...)` on exactly this
/// token (`apps/desktop-ui/src/host/notice.ts`), so it must not change.
pub(crate) const GPU_PULLED_VRAM_WARNING: &str = "gpu.pulled.insufficient-vram";
/// What one pulled-state observation should do to the sticky GPU warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GpuWarningDecision {
    /// The decision is unchanged: keep the latch exactly as it is (no churn).
    Unchanged,
    /// The pulled copy was skipped: latch this one-time message.
    Warn(String),
    /// The accelerated organisation is usable again or does not apply here:
    /// clear the latch.
    Clear,
}
/// Detect a pulled-state **transition** for the one-time GPU warning.
///
/// The latch changes only when the decision changes (`PulledState` equality), so
/// a lasting fallback keeps one message instead of rewriting it every frame. A
/// different skip (changed byte numbers) is a new decision and re-latches with the
/// new numbers. Pure so the transition contract is testable without a GPU.
pub(crate) fn gpu_warning_transition(
    previous: Option<&PulledState>,
    next: &PulledState,
) -> GpuWarningDecision {
    if previous == Some(next) {
        return GpuWarningDecision::Unchanged;
    }
    match next {
        PulledState::SkippedInsufficientVram {
            required_bytes,
            budget_bytes,
        }
        | PulledState::SkippedOutOfMemory {
            required_bytes,
            budget_bytes,
            ..
        }
        | PulledState::SkippedAllocationFailed {
            required_bytes,
            budget_bytes,
            ..
        } => GpuWarningDecision::Warn(format!(
            "{GPU_PULLED_VRAM_WARNING}: required={required_bytes} available={budget_bytes}"
        )),
        // `Active`/`Unavailable`/`SkippedNoConvertedGeometry`/`SkippedUnsegmentable`
        // (and any future state) clear the warning.
        _ => GpuWarningDecision::Clear,
    }
}
impl CadRenderRuntime {
    /// Uploads started from scratch (read-only memory-policy/diagnostic fact).
    pub fn uploads_started(&self) -> u64 {
        self.uploads_started
    }

    /// The effective diagnostic: the real failure first, then the sticky GPU
    /// warning. The warning never overwrites a real render/controller diagnostic.
    pub fn diagnostic(&self) -> Option<String> {
        self.diagnostic.clone().or_else(|| self.gpu_warning.clone())
    }

    /// The sticky GPU warning alone (see [`Self::gpu_warning`]).
    ///
    /// Kept separate from [`Self::diagnostic`] so a status reader can report the
    /// real failure and the warning with the right priorities. `None` when the
    /// pulled organisation is usable or no renderer has reported yet.
    pub fn gpu_warning(&self) -> Option<String> {
        self.gpu_warning.clone()
    }

    /// Whether applying `ready` needs a **full** CPU base stage (an unadmitted
    /// append, a device re-attach, or a refused in-place overwrite).
    ///
    /// Mirrors [`admit_base_append`]/[`overwrite_admission`] so the released
    /// payload check runs before any renderer mutation. An admitted append needs
    /// only its freshly built tail, so a released prefix is not an error.
    pub(crate) fn base_stage_needs_full_payload(&self, ready: &PreparedScene) -> bool {
        let base_changed = self.applied_base != Some(ready.base_revision);
        if base_changed {
            return admit_base_append(
                matches!(self.lifecycle, RenderLifecycle::Ready { .. }),
                self.applied_base,
                ready.base_revision,
                self.applied_base_scene.as_ref(),
                ready.base_append.as_ref(),
                self.base_batches,
                ready.base.batch_len(),
            )
            .is_none();
        }
        !ready.overwrites.is_empty()
            && matches!(
                overwrite_admission(
                    true,
                    false,
                    self.pending_upload.is_some(),
                    self.applied_revision,
                ),
                OverwriteAdmission::FullRestage
            )
    }

    /// Drop a partially staged upload before a forced base rebuild.
    ///
    /// The partial pieces stage into `PreparedUpload` and would otherwise be
    /// published after the rebuild with the old scene identity.
    pub fn abort_pending_upload(&mut self) {
        self.pending_upload = None;
    }

    /// Release the committed base's CPU geometry once the GPU owns it.
    ///
    /// Gated on a ready device, a committed scene, and no in-flight upload. The
    /// release is visible to every clone because the scene's `BatchSet`s are
    /// shared; identity and append admission do not change. Returns the
    /// approximate bytes released (`None` when nothing was released).
    pub fn release_committed_base_payload(&mut self) -> Option<usize> {
        if !matches!(self.lifecycle, RenderLifecycle::Ready { .. })
            || self.pending_upload.is_some()
            || self.applied_revision.is_none()
            || self.applied_base.is_none()
        {
            return None;
        }
        let released = self.applied_base_scene.as_ref()?.release_payload();
        if released > 0 {
            self.cpu_payload_releases = self.cpu_payload_releases.saturating_add(1);
            self.cpu_payload_bytes_released = self
                .cpu_payload_bytes_released
                .saturating_add(released as u64);
        }
        (released > 0).then_some(released)
    }
}
