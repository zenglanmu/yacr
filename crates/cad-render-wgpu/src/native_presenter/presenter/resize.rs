#![allow(unused_imports, unused_macros)]
use super::*;

impl SurfaceProbePresenter {
    /// Reconfigure the surface for a new physical size.
    ///
    /// Both dimensions must be non-zero and within the adapter's texture limit;
    /// otherwise an explicit [`ProbeError`] is returned instead of a configure
    /// panic. A no-op resize leaves the surface untouched.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), ProbeError> {
        validate_size(width, height, self.max_dimension)?;
        if (width, height) == self.size {
            return Ok(());
        }
        self.config.width = width;
        self.config.height = height;
        let started = std::time::Instant::now();
        self.surface.configure(&self.device, &self.config);
        self.configure_generation
            .set(self.configure_generation.get() + 1);
        self.last_configure_us = started.elapsed().as_micros() as u64;
        eprintln!(
            "[probe] resize configure {width}x{height} took {} us",
            self.last_configure_us
        );
        self.size = (width, height);
        Ok(())
    }

    /// Wall-clock microseconds of the most recent `Surface::configure`.
    pub fn last_configure_us(&self) -> u64 {
        self.last_configure_us
    }

    /// Render and present one probe frame with the given marker offset.
    ///
    /// `marker_offset` must be finite; it is wrapped into `[0, 1)` and used to
    /// translate the colour block, so frames are visually distinguishable without
    /// any readback. A recoverable `Outdated` acquire is retried once after a
    /// reconfigure; every other acquire failure is returned explicitly. Drawing
    /// after [`SurfaceProbePresenter::stop`] returns [`ProbeError::Stopped`].
    pub fn frame(&mut self, marker_offset: f32) -> Result<ProbeFrameStats, ProbeError> {
        let frame_started = std::time::Instant::now();
        if self.stopped {
            return Err(ProbeError::Stopped);
        }
        let marker = sanitize_marker(marker_offset)?;
        let (width, height) = self.size;
        let mut timings = ProbeStageTimings::default();

        // Params uniform: resolution (vec2, 8 bytes) + marker (f32) + pad (f32).
        let mut params = [0u8; 16];
        params[0..4].copy_from_slice(&(width as f32).to_le_bytes());
        params[4..8].copy_from_slice(&(height as f32).to_le_bytes());
        params[8..12].copy_from_slice(&marker.to_le_bytes());
        let stage = std::time::Instant::now();
        self.queue.write_buffer(&self.uniform, 0, &params);
        timings.write_buffer_us = stage.elapsed().as_micros() as u64;

        let acquire_started = std::time::Instant::now();
        let mut configure_us = 0u64;
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            // `Outdated` is recoverable: the documented remedy is to reconfigure
            // and acquire again. Bound it to a single retry so a persistent
            // mismatch still fails explicitly rather than looping.
            wgpu::CurrentSurfaceTexture::Outdated => {
                let stage = std::time::Instant::now();
                self.surface.configure(&self.device, &self.config);
                // A fresh swapchain: hal re-issues `SetContent`, so a
                // DirectComposition host must commit this generation too.
                self.configure_generation
                    .set(self.configure_generation.get() + 1);
                configure_us += stage.elapsed().as_micros() as u64;
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(frame)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    wgpu::CurrentSurfaceTexture::Outdated => {
                        return Err(ProbeError::Acquire("outdated"))
                    }
                    wgpu::CurrentSurfaceTexture::Timeout => {
                        return Err(ProbeError::Acquire("timeout"))
                    }
                    wgpu::CurrentSurfaceTexture::Occluded => {
                        return Err(ProbeError::Acquire("occluded"))
                    }
                    wgpu::CurrentSurfaceTexture::Lost => {
                        return Err(ProbeError::DeviceLost(
                            "surface lost; rebuild the presenter".into(),
                        ))
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        return Err(ProbeError::Acquire("validation"))
                    }
                }
            }
            wgpu::CurrentSurfaceTexture::Timeout => return Err(ProbeError::Acquire("timeout")),
            wgpu::CurrentSurfaceTexture::Occluded => return Err(ProbeError::Acquire("occluded")),
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err(ProbeError::DeviceLost(
                    "surface lost; rebuild the presenter".into(),
                ))
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(ProbeError::Acquire("validation"))
            }
        };
        timings.acquire_us = acquire_started.elapsed().as_micros() as u64;
        timings.configure_us = configure_us;

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cad-surface-probe-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cad-surface-probe-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.02,
                            g: 0.03,
                            b: 0.05,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
        }
        let stage = std::time::Instant::now();
        self.queue.submit(Some(encoder.finish()));
        timings.submit_us = stage.elapsed().as_micros() as u64;

        let stage = std::time::Instant::now();
        if let Some(error) = collect_error_scope_bounded(&self.device, scope, SCOPE_COLLECT_BUDGET)
        {
            // `frame` is dropped without present, which discards the swapchain
            // image; the error is surfaced rather than hidden.
            return Err(ProbeError::Frame(format!(
                "probe frame rejected by GPU validation: {error}"
            )));
        }
        timings.scope_pop_us = stage.elapsed().as_micros() as u64;

        timings.present_us = self.present_in_scope(frame)?;

        self.frame_index += 1;
        timings.total_us = frame_started.elapsed().as_micros() as u64;
        Ok(ProbeFrameStats {
            frame_index: self.frame_index,
            marker_offset: marker,
            surface_size: (width, height),
            timings,
        })
    }

    /// Clone the device/queue this presenter uses.
    ///
    /// A host uses this to attach its own session to the **same** device (the
    /// app gets `wgpu` types through this crate's re-exports, so it needs no
    /// direct `wgpu` dependency).
    pub fn device_queue(&self) -> (wgpu::Device, wgpu::Queue) {
        (self.device.clone(), self.queue.clone())
    }

    /// The MSAA sample counts this adapter supports for the CAD render formats.
    /// The host hands this to
    /// [`Renderer::set_supported_msaa_samples`](crate::Renderer::set_supported_msaa_samples).
    pub fn supported_msaa_samples(&self) -> Vec<u32> {
        self.supported_msaa_samples.clone()
    }

    /// Present a native CAD texture directly on the surface (no CPU readback, no
    /// extra CAD surface, no second event loop).
    ///
    /// `texture` must live on the **same device** as this presenter; the app
    /// guarantees that by attaching its session through [`Self::device_queue`].
    /// The bind group is cached by `key`; a changed `device_epoch`,
    /// `texture_revision` or `size` rebinds. Validation (format/usage/size) and
    /// any GPU validation error are explicit [`ProbeError`]s.
    pub fn present_texture(
        &mut self,
        texture: &wgpu::Texture,
        key: NativeTextureKey,
    ) -> Result<ProbeFrameStats, ProbeError> {
        let frame_started = std::time::Instant::now();
        if self.stopped {
            return Err(ProbeError::Stopped);
        }
        validate_texture_key(&key, self.max_dimension)?;
        validate_texture(texture, &key)?;
        // The blit draws this texture across the WHOLE surface with a
        // fullscreen triangle and no aspect correction (see `TEXTURE_SHADER`),
        // so a texture whose size disagrees with the configured surface size
        // would be stretched anisotropically (a defect observed as ~1.24x
        // vertical stretch when the native drawing area did not match the React
        // DOM CAD rect). Reject it explicitly instead of presenting a distorted
        // frame.
        //
        // A disagreement is not necessarily a defect: the texture size is
        // DOM-derived and rounded while the surface size is allocation-derived
        // and integral, so a mid-resize tick (or a fractional DOM rect at
        // `scale >= 2`) can disagree for a frame or two. The wait tolerates the
        // first `SIZE_MISMATCH_WAIT_TICKS - 1` consecutive disagreements, reported
        // as `TextureNotReady` (the caller waits, exactly like the "no frame"
        // path); the disagreement that reaches the limit is the explicit error
        // below. The texture is never presented either way.
        //
        // Do NOT "fix" this by rendering the texture at the surface size: that
        // keeps the image square but misaligns every pointer event, which maps
        // through the DOM CAD rect, not the native surface. The correct remedy
        // is to make the native drawing area match the DOM rect (the GTK bridge
        // layout does that); this guard only turns a residual disagreement into
        // an explicit error rather than a silent stretch.
        if key.size != self.size {
            let message = format!(
                "native texture {}x{} does not match the {}x{} surface; refusing to stretch it \
                 (the native drawing area must match the DOM CAD rect)",
                key.size.0, key.size.1, self.size.0, self.size.1
            );
            return Err(if self.size_mismatch.record_mismatch() {
                ProbeError::TextureNotReady(message)
            } else {
                ProbeError::TextureInvalid(message)
            });
        }
        self.size_mismatch.record_match();
        let mut timings = ProbeStageTimings::default();

        let stage = std::time::Instant::now();
        self.ensure_texture_bind_group(texture, &key);
        timings.write_buffer_us = stage.elapsed().as_micros() as u64;

        let (frame, configure_us) = self.acquire_frame()?;
        timings.acquire_us = frame_started.elapsed().as_micros() as u64;
        timings.configure_us = configure_us;

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("cad-texture-encoder"),
            });
        {
            let pipeline = self
                .texture_pipeline
                .as_ref()
                .ok_or_else(|| ProbeError::Frame("texture pipeline missing".into()))?;
            let bind = self
                .texture_bind
                .as_ref()
                .map(|(_, _, bind)| bind)
                .ok_or_else(|| ProbeError::Frame("texture bind group missing".into()))?;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cad-texture-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
        let stage = std::time::Instant::now();
        self.queue.submit(Some(encoder.finish()));
        timings.submit_us = stage.elapsed().as_micros() as u64;

        let stage = std::time::Instant::now();
        if let Some(error) = collect_error_scope_bounded(&self.device, scope, SCOPE_COLLECT_BUDGET)
        {
            return Err(ProbeError::Frame(format!(
                "native texture frame rejected by GPU validation: {error}"
            )));
        }
        timings.scope_pop_us = stage.elapsed().as_micros() as u64;

        timings.present_us = self.present_in_scope(frame)?;

        self.frame_index += 1;
        timings.total_us = frame_started.elapsed().as_micros() as u64;
        Ok(ProbeFrameStats {
            frame_index: self.frame_index,
            marker_offset: 0.0,
            surface_size: self.size,
            timings,
        })
    }

    /// Present `frame` inside its **own present-time validation scope**.
    ///
    /// Why a scope here at all: wgpu 30's `Queue::present` returns `()`, so an
    /// `Ok` present status is discarded by the API (there is nothing to check),
    /// while a present-time validation error would otherwise be delivered to the
    /// *uncaptured* error handler — a panic. Present failures must be explicit
    /// (AGENTS.md 铁律 2/6), so the call runs inside a validation scope and a
    /// failure becomes [`ProbeError::Frame`] with the GPU's own message. This is
    /// not a workaround: it is the only channel wgpu 30 exposes for present-time
    /// validation failures.
    ///
    /// The earlier scope in the frame paths stays: it gates the **encoded**
    /// frame, so a frame that already failed validation is dropped instead of
    /// being presented at all.
    pub(crate) fn present_in_scope(&self, frame: wgpu::SurfaceTexture) -> Result<u64, ProbeError> {
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let stage = std::time::Instant::now();
        self.queue.present(frame);
        let present_us = stage.elapsed().as_micros() as u64;
        if let Some(error) = collect_error_scope_bounded(&self.device, scope, SCOPE_COLLECT_BUDGET)
        {
            return Err(ProbeError::Frame(format!(
                "present rejected: GPU validation error: {error}"
            )));
        }
        Ok(present_us)
    }

    /// Acquire a surface frame, retrying once after a reconfigure on `Outdated`.
    /// Returns the frame and the microseconds spent reconfiguring.
    pub(crate) fn acquire_frame(&self) -> Result<(wgpu::SurfaceTexture, u64), ProbeError> {
        let mut configure_us = 0u64;
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated => {
                let stage = std::time::Instant::now();
                self.surface.configure(&self.device, &self.config);
                configure_us += stage.elapsed().as_micros() as u64;
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(frame)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
                    wgpu::CurrentSurfaceTexture::Outdated => {
                        return Err(ProbeError::Acquire("outdated"))
                    }
                    wgpu::CurrentSurfaceTexture::Timeout => {
                        return Err(ProbeError::Acquire("timeout"))
                    }
                    wgpu::CurrentSurfaceTexture::Occluded => {
                        return Err(ProbeError::Acquire("occluded"))
                    }
                    wgpu::CurrentSurfaceTexture::Lost => {
                        return Err(ProbeError::DeviceLost(
                            "surface lost; rebuild the presenter".into(),
                        ))
                    }
                    wgpu::CurrentSurfaceTexture::Validation => {
                        return Err(ProbeError::Acquire("validation"))
                    }
                }
            }
            wgpu::CurrentSurfaceTexture::Timeout => return Err(ProbeError::Acquire("timeout")),
            wgpu::CurrentSurfaceTexture::Occluded => return Err(ProbeError::Acquire("occluded")),
            wgpu::CurrentSurfaceTexture::Lost => {
                return Err(ProbeError::DeviceLost(
                    "surface lost; rebuild the presenter".into(),
                ))
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(ProbeError::Acquire("validation"))
            }
        };
        Ok((frame, configure_us))
    }
}
