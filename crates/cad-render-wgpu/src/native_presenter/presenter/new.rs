#![allow(unused_imports, unused_macros)]
use super::*;

impl SurfaceProbePresenter {
    /// Create and configure a surface for `window` under `backend_policy`.
    ///
    /// `window` is an owning `raw-window-handle` provider (for example a Tauri
    /// window or an X11 child handle); the resulting `Surface<'static>` keeps it
    /// alive, so it must outlive nothing beyond the returned presenter.
    ///
    /// [`ProbeBackendPolicy::Vulkan`] is the historical Vulkan-only contract;
    /// [`ProbeBackendPolicy::Dx12`] fails explicitly on non-Windows targets.
    ///
    /// Uses [`DEFAULT_PREFERRED_ADAPTER_NAMES`] as the adapter preference. See
    /// [`SurfaceProbePresenter::new_with_preferred_names`] to override it.
    pub fn new<W>(
        window: W,
        width: u32,
        height: u32,
        backend_policy: ProbeBackendPolicy,
    ) -> Result<Self, ProbeError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        let preferred_names = DEFAULT_PREFERRED_ADAPTER_NAMES
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        Self::build(
            window,
            width,
            height,
            preferred_names,
            ProbePresentMode::Fifo,
            crate::gpu_time::GpuTimeConfig::disabled(),
            backend_policy,
        )
    }

    /// Create a probe with an explicit present-mode policy.
    ///
    /// [`ProbePresentMode::MailboxElseImmediate`] is the single allowed
    /// present-mode comparison; it never silently falls back.
    pub fn new_with_present_mode<W>(
        window: W,
        width: u32,
        height: u32,
        present_mode: ProbePresentMode,
        backend_policy: ProbeBackendPolicy,
    ) -> Result<Self, ProbeError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        let preferred_names = DEFAULT_PREFERRED_ADAPTER_NAMES
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        Self::build(
            window,
            width,
            height,
            preferred_names,
            present_mode,
            crate::gpu_time::GpuTimeConfig::disabled(),
            backend_policy,
        )
    }

    /// Create a probe with an explicit adapter-name preference list.
    ///
    /// Empty entries are ignored by the matcher. The list is only a preference;
    /// a machine with none of the names still gets an eligible hardware adapter
    /// under `backend_policy`.
    pub fn new_with_preferred_names<W>(
        window: W,
        width: u32,
        height: u32,
        preferred_names: &[&str],
        backend_policy: ProbeBackendPolicy,
    ) -> Result<Self, ProbeError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        let preferred_names = preferred_names
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        Self::build(
            window,
            width,
            height,
            preferred_names,
            ProbePresentMode::Fifo,
            crate::gpu_time::GpuTimeConfig::disabled(),
            backend_policy,
        )
    }

    pub(super) fn build<W>(
        window: W,
        width: u32,
        height: u32,
        preferred_names: Vec<String>,
        present_mode_request: ProbePresentMode,
        gpu_time: crate::gpu_time::GpuTimeConfig,
        backend_policy: ProbeBackendPolicy,
    ) -> Result<Self, ProbeError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        // Refuse an impossible policy before creating any GPU object: DX12
        // outside Windows is an explicit error, never a Vulkan fallback.
        backend_policy.ensure_supported()?;
        let instance = make_probe_instance(backend_policy);
        // `window` is owned for `'static`, so the surface is `Surface<'static>`
        // and keeps the window handle alive.
        let surface = instance
            .create_surface(window)
            .map_err(|error| ProbeError::SurfaceCreation(error.to_string()))?;
        Self::build_with_surface(
            instance,
            surface,
            (width, height),
            preferred_names,
            present_mode_request,
            gpu_time,
            backend_policy,
            ProbeSurfaceKind::Hwnd,
        )
    }

    /// Create a probe surface from **raw** display/window handles.
    ///
    /// This is the entry point for hosts that own a non-`Send` native widget
    /// (for example a GTK child) and therefore cannot use the safe owning
    /// constructors: the surface does **not** own the window, and its lifetime
    /// is entirely the caller's responsibility. `wgpu`'s unsafe surface creation
    /// stays inside this crate; no `wgpu` object escapes.
    ///
    /// # Safety
    ///
    /// The caller must guarantee, for the entire lifetime of the returned
    /// presenter (until it is **fully dropped**):
    ///
    /// - `display` and `window` are a **matched, live** pair identifying the
    ///   same drawable. Two backends satisfy this: an **Xlib/Xcb** pair for the
    ///   same X server/window, **or** a **Wayland** pair of the `wl_display` and
    ///   the **app-owned** `wl_surface` presented through that display. The raw
    ///   handles are not validated here, so a mismatched or stale pair is
    ///   undefined behaviour;
    /// - the native display and window stay alive and keep their identity until
    ///   the presenter is dropped: they are never destroyed, unrealized,
    ///   re-created or given a new XID, and no surface role/lifetime change
    ///   (e.g. a Wayland surface re-role) happens while it exists;
    /// - this presenter is the **single presentation owner** of that drawable:
    ///   no other GPU presenter/surface (Vulkan or DX12) writes to the same
    ///   window, and for a Wayland `wl_surface` the surface is app-owned — it is
    ///   **never** a GTK/GDK-owned surface that GDK itself attaches/commits to
    ///   (no double writer against GDK's own composition);
    /// - construction, every `frame`/`resize`, and the final drop all happen on
    ///   the host's **main thread** (the same thread that owns the native
    ///   window), matching the safe path's semantics.
    ///
    /// The returned `Surface<'static>` only *claims* `'static`; it does not keep
    /// the handles alive. Violating the above is undefined behaviour. On any
    /// error the GPU objects created so far are dropped before returning.
    pub unsafe fn new_from_raw_handles(
        display: wgpu::rwh::RawDisplayHandle,
        window: wgpu::rwh::RawWindowHandle,
        width: u32,
        height: u32,
        present_mode: ProbePresentMode,
        gpu_time: crate::gpu_time::GpuTimeConfig,
        backend_policy: ProbeBackendPolicy,
    ) -> Result<Self, ProbeError> {
        // Refuse an impossible policy before touching any native handle: DX12
        // outside Windows is an explicit error, never a Vulkan fallback.
        backend_policy.ensure_supported()?;
        let preferred_names = DEFAULT_PREFERRED_ADAPTER_NAMES
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        let instance = make_probe_instance(backend_policy);
        // SAFETY: forwarded from the caller's contract documented above.
        let surface: wgpu::Surface<'static> = unsafe {
            instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(display),
                raw_window_handle: window,
            })
        }
        .map_err(|error| ProbeError::SurfaceCreation(error.to_string()))?;
        Self::build_with_surface(
            instance,
            surface,
            (width, height),
            preferred_names,
            present_mode,
            gpu_time,
            backend_policy,
            ProbeSurfaceKind::Hwnd,
        )
    }

    /// How this surface is bound to the OS compositor (`hwnd` / `composition`).
    pub fn surface_kind(&self) -> ProbeSurfaceKind {
        self.surface_kind
    }

    /// The number of `Surface::configure` calls issued so far (see the field doc).
    pub fn configure_generation(&self) -> u64 {
        self.configure_generation.get()
    }

    /// Shared factory used by the safe and unsafe constructors.
    ///
    /// Everything after the surface exists lives here, so both paths reuse the
    /// exact same adapter selection, device request, pipeline build, present-mode
    /// choice, configure and timing code. On any error path the surface, instance
    /// and (if created) device are dropped before returning, so a failed call
    /// leaves no GPU resource behind.
    ///
    /// `size` carries the physical `(width, height)` to configure the swapchain
    /// with; it is validated against the adapter limit here, on the single path
    /// both constructors take.
    // One shared factory with an explicit parameter list (size, adapter
    // preference, present-mode policy, GPU-time config, backend policy, surface
    // kind): bundling them into a struct would only move the same arguments one
    // indirection away, and every caller passes them positionally at one site.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_with_surface(
        instance: wgpu::Instance,
        surface: wgpu::Surface<'static>,
        size: (u32, u32),
        preferred_names: Vec<String>,
        present_mode_request: ProbePresentMode,
        gpu_time_config: crate::gpu_time::GpuTimeConfig,
        backend_policy: ProbeBackendPolicy,
        surface_kind: ProbeSurfaceKind,
    ) -> Result<Self, ProbeError> {
        let (width, height) = size;
        // Defensive: the public constructors already refuse an impossible policy
        // before creating the instance, and this factory keeps that guarantee if
        // it is ever reached directly.
        backend_policy.ensure_supported()?;
        let backends = backend_policy.backends();
        eprintln!(
            "[probe] backend-policy wgpu_backend={} ({})",
            backend_policy.as_token(),
            backend_policy.summary(),
        );
        let adapters = block_on(instance.enumerate_adapters(backends));
        if adapters.is_empty() {
            return Err(ProbeError::NoVulkanAdapter(format!(
                "no adapter was enumerated for backend policy '{}' ({backends:?})",
                backend_policy.as_token()
            )));
        }
        let infos: Vec<ProbeAdapterInfo> = adapters
            .iter()
            .map(|adapter| probe_info(adapter, &surface))
            .collect();
        // Host-bring-up/evidence knob (presence-based): software-Vulkan
        // environments such as lavapipe in a VM can present the probe, while the
        // contract default keeps rejecting CPU adapters. Hardware still ranks
        // first, so the override never prefers software over a real GPU.
        let allow_cpu = allow_cpu_adapter_override();
        if allow_cpu {
            eprintln!(
                "[probe] adapter-policy {ALLOW_CPU_ADAPTER_ENV} present: CPU/software adapters are eligible (hardware still preferred)"
            );
        }
        let ranked = if allow_cpu {
            rank_probe_adapters_allow_cpu(&infos, &preferred_names, backend_policy)
        } else {
            rank_probe_adapters(&infos, &preferred_names, backend_policy)
        };
        let index = ranked.first().copied().ok_or_else(|| {
            ProbeError::NoVulkanAdapter(format!(
                "no {} {} adapter can present to the surface (policy '{}', enumerated: {})",
                backend_policy.summary(),
                if allow_cpu {
                    "hardware or CPU"
                } else {
                    "hardware"
                },
                backend_policy.as_token(),
                infos
                    .iter()
                    .map(|info| format!("{}/{}", info.backend, info.name))
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })?;
        let adapter = adapters[index].clone();
        let adapter_info = infos[index].clone();

        let capabilities = surface.get_capabilities(&adapter);
        let format =
            choose_surface_format(&capabilities.formats).ok_or(ProbeError::NoSupportedFormat)?;
        let max_dimension = adapter.limits().max_texture_dimension_2d;
        validate_size(width, height, max_dimension)?;
        let supported_msaa_samples = crate::supported_msaa_samples(&adapter);

        let negotiated = crate::headless::request_device_with_negotiated_limits(
            &adapter,
            "cad-surface-probe-device",
            gpu_time_config,
        )
        .map_err(ProbeError::DeviceRequest)?;
        let device = negotiated.device;
        let queue = negotiated.queue;
        // One-off startup diagnostic (never per frame): the negotiated capacity
        // is what explains the pulled budget in `[probe] actual-render`'s
        // `pulled=…` token, which reports the same `max_buffer_size` as
        // `budget_bytes`. A degraded line means the device fell back to the
        // WebGPU defaults and the pulled budget is 256 MiB again.
        eprintln!("[probe] device-limits {}", negotiated.limits.summary());
        // Measurement-only (ADR 0013 class 1): the explicit opt-in, what the
        // device granted, and the resulting state. Appended as an explicit token
        // so a missing feature is named rather than silently ignored.
        eprintln!(
            "[probe] gpu-time requested={:?} granted={:?} state={}",
            negotiated.gpu_time.requested,
            negotiated.gpu_time.granted,
            negotiated.gpu_time.state.as_token(),
        );

        let (pipeline, bind_group, uniform) = build_probe_pipeline(&device, format);

        let supported_present_modes = capabilities.present_modes.clone();
        let chosen_present_mode = match present_mode_request {
            ProbePresentMode::Fifo => wgpu::PresentMode::Fifo,
            ProbePresentMode::MailboxElseImmediate => {
                if supported_present_modes.contains(&wgpu::PresentMode::Mailbox) {
                    wgpu::PresentMode::Mailbox
                } else {
                    wgpu::PresentMode::Immediate
                }
            }
        };
        eprintln!(
            "[probe] present mode requested={present_mode_request:?} supported={supported_present_modes:?} chosen={chosen_present_mode:?}"
        );

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: chosen_present_mode,
            alpha_mode: alpha_mode_for(surface_kind),
            view_formats: Vec::new(),
            desired_maximum_frame_latency: 2,
        };
        let configure_started = std::time::Instant::now();
        surface.configure(&device, &config);
        let last_configure_us = configure_started.elapsed().as_micros() as u64;
        eprintln!(
            "[probe] initial configure took {last_configure_us} us surface={}",
            surface_kind.as_token()
        );

        Ok(Self {
            _instance: instance,
            surface,
            adapter: adapter_info,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            uniform,
            max_dimension,
            size: (width, height),
            preferred_names,
            backend_policy,
            supported_msaa_samples,
            present_mode_request,
            last_configure_us,
            frame_index: 0,
            stopped: false,
            texture_pipeline: None,
            texture_layout: None,
            texture_sampler: None,
            texture_bind: None,
            device_limits: negotiated.limits,
            gpu_time: negotiated.gpu_time,
            size_mismatch: SizeMismatchWait::default(),
            surface_kind,
            // The construction configure above is generation 1.
            configure_generation: std::cell::Cell::new(1),
        })
    }
}
