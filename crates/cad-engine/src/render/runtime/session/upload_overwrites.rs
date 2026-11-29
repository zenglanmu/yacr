//! In-place batch overwrite admission and the flags-only publication fast path.
//!
//! Split out of `upload.rs`; behaviour is unchanged.

use super::super::controller::PreparedScene;
use super::super::*;

impl CadRenderRuntime {
    /// Admit the prepared scene's in-place batch overwrites, returning the
    /// number applied and whether a full base re-stage is required.
    ///
    /// P4: a single-entity display update republishes the same base revision
    /// with one entity's rebuilt batches. The controller does not own the
    /// renderer, so it publishes the replacements as data; this applies them
    /// before the ordinary upload decision. Every batch is validated first, so
    /// a multi-batch entity update is all-or-nothing, and a refusal re-stages
    /// the whole base instead of keeping the old geometry.
    pub(super) fn admit_overwrites(
        &mut self,
        ready: &PreparedScene,
        base_changed: bool,
    ) -> (usize, bool) {
        let mut applied_overwrites = 0usize;
        let mut restage = false;
        match overwrite_admission(
            !ready.overwrites.is_empty(),
            base_changed,
            self.pending_upload.is_some(),
            self.applied_revision,
        ) {
            OverwriteAdmission::NotApplicable => {}
            OverwriteAdmission::FullRestage => {
                self.batch_overwrite_fallbacks += 1;
                self.overwrite_diagnostic = Some(
                    "render.batch_overwrite_refused: no resident base to overwrite in place \
                     (base change, in-flight upload or no applied scene); re-staging the base"
                        .into(),
                );
                restage = true;
            }
            OverwriteAdmission::Apply => {
                let renderer = self.renderer.as_mut().expect("ready renderer");
                let refusal = ready.overwrites.iter().find_map(|(index, batch)| {
                    renderer
                        .check_overwrite_batch(*index, batch)
                        .err()
                        .map(|refusal| (*index, refusal))
                });
                match refusal {
                    Some((index, refusal)) => {
                        self.batch_overwrite_fallbacks += 1;
                        self.overwrite_diagnostic = Some(format!(
                            "{} ({}): batch {index}: {refusal}",
                            refusal.diagnostic_code(),
                            refusal.reason()
                        ));
                        restage = true;
                    }
                    None => {
                        for (index, batch) in &ready.overwrites {
                            renderer.overwrite_batch(*index, batch).expect(
                                "the overwrite gate was validated immediately above and no state \
                                 changed in between",
                            );
                        }
                        applied_overwrites = ready.overwrites.len();
                        self.batch_overwrites += applied_overwrites as u64;
                        self.overwrite_diagnostic = None;
                    }
                }
            }
        }
        (applied_overwrites, restage)
    }

    /// Publish a scene whose base and overlay identities are unchanged: only
    /// the entity flags move, so no batch, stream or chunk is re-uploaded.
    ///
    /// An entity-only selection/hover/hidden change republishes the scene with
    /// the **same** overlay `Arc` and no base change, so there is no geometry to
    /// upload — only flags to push. This never mutates the upload pipeline.
    pub(super) fn publish_reused_overlay(
        &mut self,
        ready: &PreparedScene,
        applied_overwrites: usize,
    ) -> CadResult<()> {
        let report = self
            .renderer
            .as_mut()
            .expect("ready renderer")
            .set_entity_flags(&ready.entity_flags)?;
        self.flags_diagnostic = flags_diagnostic(&report.unmatched);
        if applied_overwrites > 0 {
            // The in-place overwrite replaced one per-batch `Arc` in the exact
            // resident base; refresh the retained identity so a later append's
            // predecessor proof compares against the scene the GPU now holds.
            self.applied_base_scene = Some(ready.base.clone());
        }
        self.applied_revision = Some(ready.revision);
        self.applied_flags_revision = Some(ready.flags_revision);
        self.applied_highlight = Some(ready.highlight.clone());
        // A flags-only update must not wipe a still-relevant image diagnostic:
        // merge rather than clear.
        self.diagnostic = merge_diagnostics(
            self.image_diagnostic.as_deref(),
            self.flags_diagnostic.as_deref(),
        );
        self.merge_overwrite_diagnostic();
        self.dirty.invalidate();
        Ok(())
    }

    /// Merge the last overwrite refusal / fallback reason into the published
    /// diagnostic, so a fallback is never silent: the host sees the stable code
    /// and the named reason even though the fallback itself drew the new
    /// geometry.
    pub(super) fn merge_overwrite_diagnostic(&mut self) {
        let Some(overwrite) = self.overwrite_diagnostic.clone() else {
            return;
        };
        self.diagnostic = Some(match self.diagnostic.take() {
            Some(existing) => format!("{existing}; {overwrite}"),
            None => overwrite,
        });
    }
}
