#![allow(unused_imports, unused_macros)]
use super::*;

impl WaylandSurface {
    /// Attach to a GDK Wayland display: borrow its `wl_display` and create the
    /// registry + discovery shim. The globals are learned asynchronously (see
    /// [`Self::readiness`]); this never dispatches, flushes or round-trips.
    pub fn attach(display: &gdk::Display) -> Result<Self, String> {
        if !is_wayland_display(display) {
            return Err(WaylandHandleError::NotWayland.to_string());
        }
        // SAFETY: `display` is a live GDK Wayland display (checked just above).
        let Some(display_ptr) = (unsafe { borrowed_wl_display(display) }) else {
            return Err("GDK Wayland display has a null wl_display".into());
        };
        // SAFETY: `display_ptr` is a live borrowed wl_display; the shim only
        // queues a registry request + discovery sync and installs listeners.
        let Some(shim) = NonNull::new(unsafe { yacr_wl_shim_new(display_ptr.as_ptr()) }) else {
            return Err("failed to allocate the Wayland shim".into());
        };
        Ok(Self {
            _not_send_sync: PhantomData,
            shim,
            display: display_ptr,
            _display: display.clone(),
            child: None,
        })
    }

    /// The borrowed `wl_display` (for the renderer's raw display handle).
    pub fn display_ptr(&self) -> *mut wl_display {
        self.display.as_ptr()
    }

    /// Read the shim's raw facts (no decision).
    pub fn facts(&self) -> ShimFacts {
        let shim = self.shim.as_ptr();
        // SAFETY: `shim` is live for the duration of these pure accessor reads.
        unsafe {
            let failure = {
                let raw = yacr_wl_shim_failure(shim);
                if raw.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(raw).to_string_lossy().into_owned()
                }
            };
            ShimFacts {
                hard_failed: yacr_wl_shim_hard_failed(shim) != 0,
                failure,
                discovery_done: yacr_wl_shim_discovery_done(shim) != 0,
                display_error: yacr_wl_shim_display_error(shim),
                has_compositor: yacr_wl_shim_has_compositor(shim) != 0,
                has_subcompositor: yacr_wl_shim_has_subcompositor(shim) != 0,
                compositor_version: yacr_wl_shim_compositor_version(shim),
                subcompositor_version: yacr_wl_shim_subcompositor_version(shim),
            }
        }
    }

    /// Current global readiness (explicit pending / ready / failed).
    pub fn readiness(&self) -> SubsurfaceReadiness {
        classify_readiness(&self.facts())
    }

    /// Pre-presentation health: is the native surface still safe to draw into?
    ///
    /// `current_parent` is the GDK toplevel `wl_surface` read *now* (via
    /// [`toplevel_surface_ptr`]); it is compared against the retained child parent.
    pub fn health(&self, current_parent: Option<NonNull<wl_surface>>) -> NativeHealth {
        let retained = self
            .child
            .as_ref()
            .map(|child| child.parent.as_ptr() as usize);
        classify_health(
            &self.readiness(),
            retained,
            current_parent.map(|parent| parent.as_ptr() as usize),
        )
    }

    /// Ensure an app-owned child surface exists under `window`'s `wl_surface`.
    ///
    /// **Non-destructive:** if a child already exists for a *different* (replaced)
    /// parent, this destroys nothing and returns [`EnsureChild::ParentReplaced`].
    /// The bridge must detect that via [`Self::health`] and perform the ordered
    /// release (presenter first) before calling again. Requires
    /// [`SubsurfaceReadiness::Ready`].
    pub fn ensure_child(
        &mut self,
        window: &gdk::Window,
        x: i32,
        y: i32,
        buffer_scale: i32,
    ) -> Result<EnsureChild, String> {
        if !matches!(self.readiness(), SubsurfaceReadiness::Ready { .. }) {
            return Err("wayland globals are not ready".into());
        }
        // SAFETY: the caller holds a live GDK Wayland toplevel window; the
        // returned surface is borrowed and kept alive by the `ChildSurface` ref.
        let parent = unsafe { borrowed_wl_surface(window) }
            .ok_or_else(|| WaylandHandleError::NoSurface.to_string())?;
        if let Some(child) = self.child.as_ref() {
            if child.parent == parent {
                return Ok(EnsureChild::Current);
            }
            // A presenter may still be drawing into the retained child: never
            // destroy it here.
            return Ok(EnsureChild::ParentReplaced);
        }
        let scale = buffer_scale.max(1);
        // SAFETY: `self.shim` is live; `parent` is a live borrowed wl_surface.
        // The shim always places the child below the parent (DOM-on-top is the
        // only production arrangement; there is no mode switch).
        let rc =
            unsafe { yacr_wl_shim_create_child(self.shim.as_ptr(), parent.as_ptr(), x, y, scale) };
        if rc != 0 {
            return Err(shim_failure(self.shim));
        }
        // SAFETY: the shim just created the child surface.
        let Some(surface) = NonNull::new(unsafe { yacr_wl_shim_child_surface(self.shim.as_ptr()) })
        else {
            return Err("child wl_surface is null after creation".into());
        };
        debug_assert_ne!(
            surface.as_ptr(),
            parent.as_ptr(),
            "child and parent wl_surface must be distinct"
        );
        self.child = Some(ChildSurface {
            parent,
            surface,
            position: (x, y),
            buffer_scale: scale,
            _window: window.clone(),
        });
        // Queue invalidation through GDK so the GTK-owned parent commits; the
        // parent commit is what applies `place_below` + parent-relative position.
        // This re-runs for every generation (a replaced parent recreates the
        // child), so the stacking request is never lost on rebuild.
        window.invalidate_rect(None, true);
        eprintln!(
            "[dom-on-top] wayland arrangement=apply child={:p} parent={:p} place_below=parent desync=true empty_input=true parent_commit=GTK-invalidation composite=NOT_VERIFIED",
            surface.as_ptr(), parent.as_ptr(),
        );
        Ok(EnsureChild::Created)
    }

    /// The app-owned child `wl_surface`, if it exists.
    pub fn child_surface(&self) -> Option<NonNull<wl_surface>> {
        self.child.as_ref().map(|child| child.surface)
    }

    /// Update the logical position / integer buffer scale of the existing child.
    ///
    /// Returns `Ok(true)` when something actually changed. `set_buffer_scale` is
    /// child state applied on the child's next commit (the Vulkan present);
    /// `set_position` is **parent-relative double-buffered state applied on the
    /// parent's next commit**, so the caller must request a GTK toplevel
    /// `queue_draw` (the app never commits the GDK surface itself).
    pub fn update_layout(&mut self, x: i32, y: i32, buffer_scale: i32) -> Result<bool, String> {
        let shim = self.shim;
        let Some(child) = self.child.as_mut() else {
            return Ok(false);
        };
        let mut changed = false;
        if child.position != (x, y) {
            // SAFETY: `shim` is live and owns the child.
            if unsafe { yacr_wl_shim_set_position(shim.as_ptr(), x, y) } != 0 {
                return Err(shim_failure(shim));
            }
            child.position = (x, y);
            changed = true;
        }
        let scale = buffer_scale.max(1);
        if child.buffer_scale != scale {
            // SAFETY: `shim` is live and owns the child.
            if unsafe { yacr_wl_shim_set_buffer_scale(shim.as_ptr(), scale) } != 0 {
                return Err(shim_failure(shim));
            }
            child.buffer_scale = scale;
            changed = true;
        }
        Ok(changed)
    }

    /// Re-assert the empty input region on the existing child (click-through to
    /// the DOM surfaces below). A missing child is a no-op.
    pub fn reassert_empty_input(&mut self) -> Result<(), String> {
        let shim = self.shim;
        if self.child.is_none() {
            return Ok(());
        }
        // SAFETY: `shim` is live and owns the child.
        if unsafe { yacr_wl_shim_set_empty_input(shim.as_ptr()) } != 0 {
            return Err(shim_failure(shim));
        }
        Ok(())
    }

    /// Destroy the child `wl_surface`/`wl_subsurface` (idempotent).
    ///
    /// Must be called **after** the GPU presenter is released and **before** the
    /// GDK parent is unrealized.
    pub fn release_child(&mut self) {
        self.destroy_child();
    }

    fn destroy_child(&mut self) {
        if self.child.is_none() {
            return;
        }
        // SAFETY: `self.shim` is live; the shim owns/destroys the child tree.
        unsafe { yacr_wl_shim_destroy_child(self.shim.as_ptr()) };
        self.child = None;
    }
}
impl Drop for WaylandSurface {
    fn drop(&mut self) {
        // The shim destroys a pending discovery callback and any child before
        // freeing itself, so nothing can reach the freed userdata.
        // SAFETY: `self.shim` is a live shim owned by this struct, freed once.
        unsafe { yacr_wl_shim_free(self.shim.as_ptr()) };
    }
}
/// Read the shim's failure string (never fails; empty until a failure).
pub(crate) fn shim_failure(shim: NonNull<yacr_wl_shim>) -> String {
    // SAFETY: `shim` is live; the returned pointer is a NUL-terminated string
    // owned by the shim and valid for the duration of the call.
    let raw = unsafe { yacr_wl_shim_failure(shim.as_ptr()) };
    if raw.is_null() {
        return "wayland shim failure (no detail)".into();
    }
    // SAFETY: non-null, NUL-terminated per the shim contract.
    unsafe { CStr::from_ptr(raw) }
        .to_string_lossy()
        .into_owned()
}
