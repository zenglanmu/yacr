//! Shared cast-shadow frame types (no wgpu resource ownership).
//!
//! [`ShadowPlan`] is the per-frame slot bookkeeping produced by the renderer's
//! planner; [`ShadowFrame`] is the group-2 binding a visible mesh draw uses. They
//! live at the crate root so the pure draw helpers in `plan::uniforms` can accept
//! them without reaching into the private `renderer_impl` module.

/// One frame's shadow draw bookkeeping.
///
/// `batch_slots[i]` / `chunk_slots[c]` are indices into this frame's per-object
/// shadow uniform slots (`u32::MAX` for geometry that does not cast). The visible
/// pass binds the same slot so its `light_view_proj` is exactly the matrix the
/// depth pass wrote with.
pub(crate) struct ShadowPlan {
    pub(crate) batch_slots: Vec<u32>,
    pub(crate) chunk_slots: Vec<u32>,
}

impl ShadowPlan {
    pub(crate) fn batch_slot(&self, index: usize) -> Option<u32> {
        self.batch_slots
            .get(index)
            .copied()
            .filter(|slot| *slot != u32::MAX)
    }

    pub(crate) fn chunk_slot(&self, index: usize) -> Option<u32> {
        self.chunk_slots
            .get(index)
            .copied()
            .filter(|slot| *slot != u32::MAX)
    }
}

/// The group-2 binding a visible mesh draw uses this frame.
pub(crate) struct ShadowFrame<'a> {
    pub(crate) plan: Option<&'a ShadowPlan>,
    pub(crate) active: &'a wgpu::BindGroup,
    pub(crate) disabled: &'a wgpu::BindGroup,
    pub(crate) slot_size: u32,
}

impl ShadowFrame<'_> {
    pub(crate) fn binding_for_batch(&self, index: usize) -> (&wgpu::BindGroup, u32) {
        if let Some(slot) = self.plan.and_then(|plan| plan.batch_slot(index)) {
            return (self.active, slot * self.slot_size);
        }
        (self.disabled, 0)
    }

    pub(crate) fn binding_for_chunk(&self, index: usize) -> (&wgpu::BindGroup, u32) {
        if let Some(slot) = self.plan.and_then(|plan| plan.chunk_slot(index)) {
            return (self.active, slot * self.slot_size);
        }
        (self.disabled, 0)
    }
}
