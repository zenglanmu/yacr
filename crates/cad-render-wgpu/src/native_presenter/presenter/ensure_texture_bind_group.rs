#![allow(unused_imports, unused_macros)]
use super::*;

impl SurfaceProbePresenter {
    /// Build the textured pipeline on first use and (re)bind the CAD texture.
    /// The bind group is cached by the full [`NativeTextureKey`].
    pub(super) fn ensure_texture_bind_group(
        &mut self,
        texture: &wgpu::Texture,
        key: &NativeTextureKey,
    ) {
        // Reuse only when BOTH the key and the texture identity match: the key
        // alone is not unique across engine sessions, and `wgpu::Texture`
        // equality is a stable identity comparison.
        let reusable = self
            .texture_bind
            .as_ref()
            .is_some_and(|(cached_key, cached_texture, _)| {
                binding_cache_is_reusable(cached_key, key, cached_texture == texture)
            });
        if reusable {
            return;
        }
        if self.texture_pipeline.is_none() {
            let (pipeline, layout, sampler) =
                build_texture_pipeline(&self.device, self.config.format);
            self.texture_pipeline = Some(pipeline);
            self.texture_layout = Some(layout);
            self.texture_sampler = Some(sampler);
        }
        let layout = self
            .texture_layout
            .as_ref()
            .expect("texture layout exists once the pipeline is built");
        let sampler = self
            .texture_sampler
            .as_ref()
            .expect("texture sampler exists once the pipeline is built");
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("cad-texture-bind-group"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        self.texture_bind = Some((*key, texture.clone(), bind));
    }

    /// Drop the cached native-texture bind group.
    ///
    /// A host calls this when it replaces the render session or after a failure,
    /// so a later frame can never reuse a binding that belongs to a dead device
    /// or a different document.
    pub fn clear_binding_cache(&mut self) {
        self.texture_bind = None;
    }

    /// Stop drawing. Subsequent [`SurfaceProbePresenter::frame`] calls return
    /// [`ProbeError::Stopped`]. Rebuilding requires a new presenter.
    pub fn stop(&mut self) {
        self.stopped = true;
    }

    /// Whether [`SurfaceProbePresenter::stop`] has been called.
    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// The adapter the probe selected (backend, name, device type, driver).
    pub fn adapter(&self) -> &ProbeAdapterInfo {
        &self.adapter
    }

    /// The negotiated device limits and whether the fallback to WebGPU defaults
    /// was taken (see [`crate::headless::DeviceLimitsReport`]).
    pub fn device_limits(&self) -> &crate::headless::DeviceLimitsReport {
        &self.device_limits
    }

    /// The measurement-only feature negotiation (ADR 0013 class 1): what the
    /// opt-in requested, what the device granted, and the explicit state.
    pub fn gpu_time(&self) -> &crate::gpu_time::GpuTimeReport {
        &self.gpu_time
    }

    /// The configured surface texture format.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// The current surface size, in physical pixels.
    pub fn surface_size(&self) -> (u32, u32) {
        self.size
    }

    /// The configured present mode.
    pub fn present_mode(&self) -> wgpu::PresentMode {
        self.config.present_mode
    }

    /// The requested present-mode policy (as constructed).
    pub fn present_mode_request(&self) -> ProbePresentMode {
        self.present_mode_request
    }

    /// The adapter-name preference list, as constructed.
    pub fn preferred_adapter_names(&self) -> &[String] {
        &self.preferred_names
    }

    /// The backend policy this presenter was constructed with.
    pub fn backend_policy(&self) -> ProbeBackendPolicy {
        self.backend_policy
    }
}
impl std::fmt::Debug for SurfaceProbePresenter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SurfaceProbePresenter")
            .field("adapter", &self.adapter)
            .field("surface_format", &self.config.format)
            .field("surface_size", &self.size)
            .field("present_mode", &self.config.present_mode)
            .field("backend_policy", &self.backend_policy)
            .field("frame_index", &self.frame_index)
            .field("stopped", &self.stopped)
            .finish_non_exhaustive()
    }
}
