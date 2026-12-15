#![allow(unused_imports, unused_macros)]
use super::*;

/// A read-only description of a wgpu adapter, with stable lowercase strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterInfo {
    /// Stable lowercase backend name: `"vulkan"`, `"gl"`, `"metal"`, `"dx12"`
    /// `"webgpu"` or `"noop"`.
    pub backend: String,
    /// Adapter/driver-reported name (for example `"llvmpipe (LLVM 21.1.8, 128 bits)"`).
    pub name: String,
    /// Stable lowercase device type: `"cpu"`, `"integrated_gpu"`,
    /// `"discrete_gpu"`, `"virtual_gpu"` or `"other"`.
    pub device_type: String,
    /// Driver name.
    pub driver: String,
    /// Free-form driver info string.
    pub driver_info: String,
}
/// An owned headless wgpu session: the device/queue the renderer draws with and
/// the adapter it came from.
pub struct HeadlessGpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: AdapterInfo,
}
/// The backends a preference is allowed to use.
///
/// Native `Auto`/`WebGpu` accept the platform's native backends: Vulkan and GL
/// on Linux/Windows (Vulkan preferred when both are present), Metal on macOS
/// (the only backend wgpu compiles there). `WebGl2` is restricted to GL.
pub(crate) fn backends_for(preference: BackendPreference) -> wgpu::Backends {
    match preference {
        BackendPreference::WebGl2 => wgpu::Backends::GL,
        BackendPreference::Auto | BackendPreference::WebGpu => {
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            {
                wgpu::Backends::METAL
            }
            #[cfg(not(any(target_os = "macos", target_os = "ios")))]
            {
                wgpu::Backends::VULKAN | wgpu::Backends::GL
            }
        }
    }
}
/// Backend priority used to pick one adapter deterministically.
pub(crate) fn backend_priority(preference: BackendPreference) -> &'static [wgpu::Backend] {
    match preference {
        BackendPreference::WebGl2 => &[wgpu::Backend::Gl],
        BackendPreference::Auto | BackendPreference::WebGpu => {
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            {
                &[wgpu::Backend::Metal]
            }
            #[cfg(not(any(target_os = "macos", target_os = "ios")))]
            {
                &[wgpu::Backend::Vulkan, wgpu::Backend::Gl]
            }
        }
    }
}
pub(crate) fn make_instance(preference: BackendPreference) -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = backends_for(preference);
    // Let the backend police its own memory budget: 80 % of it makes resource
    // creation start returning OOM (which this crate classifies explicitly) and
    // 95 % loses the device to memory pressure instead of the process dying. See
    // `gpu_memory::memory_budget_thresholds` for the wgpu doc this comes from.
    crate::gpu_memory::apply_memory_budget_thresholds(&mut desc);
    wgpu::Instance::new(desc)
}
pub(crate) fn device_type_str(device_type: wgpu::DeviceType) -> &'static str {
    match device_type {
        wgpu::DeviceType::Cpu => "cpu",
        wgpu::DeviceType::IntegratedGpu => "integrated_gpu",
        wgpu::DeviceType::DiscreteGpu => "discrete_gpu",
        wgpu::DeviceType::VirtualGpu => "virtual_gpu",
        wgpu::DeviceType::Other => "other",
    }
}
/// Convert wgpu's adapter description into our stable, owned form.
///
/// The wgpu type is qualified because it collides with [`AdapterInfo`].
pub(crate) fn adapter_info(info: &wgpu::AdapterInfo) -> AdapterInfo {
    AdapterInfo {
        backend: info.backend.to_str().to_string(),
        name: info.name.clone(),
        device_type: device_type_str(info.device_type).to_string(),
        driver: info.driver.clone(),
        driver_info: info.driver_info.clone(),
    }
}
/// The limits a device was asked for, the limits it granted, and whether the
/// negotiated request had to be abandoned for the WebGPU defaults.
///
/// This is the *reporting* half of device-limit negotiation
/// ([`negotiated_device_limits`]); it is plain data, so a host can log or
/// inspect it without touching `wgpu` handles. `requested` is the negotiated
/// policy: on the degraded path it is the request that **failed**, which is why
/// the report keeps both `requested` and `granted` instead of one value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceLimitsReport {
    /// The adapter's own `max_buffer_size` (single-allocation ceiling).
    pub adapter_max_buffer_size: u64,
    /// The adapter's own `max_storage_buffer_binding_size`.
    pub adapter_max_storage_buffer_binding_size: u64,
    /// Limits requested in the first `request_device` attempt.
    pub requested: wgpu::Limits,
    /// Limits the live device reports after creation.
    pub granted: wgpu::Limits,
    /// `None` when the negotiated request succeeded. `Some(wgpu error text)`
    /// when it failed and the device was created with [`wgpu::Limits::default`]
    /// instead — an explicit degraded state, never a silent one.
    pub degraded_reason: Option<String>,
}
impl DeviceLimitsReport {
    /// `max_buffer_size` the negotiation asked for.
    ///
    /// On the degraded path this is the value that was rejected, i.e. the
    /// capacity the negotiation *tried* to obtain; `granted` is what is really
    /// usable.
    pub fn negotiated_max_buffer_size(&self) -> u64 {
        self.requested.max_buffer_size
    }

    /// `max_buffer_size` the live device actually allows.
    pub fn granted_max_buffer_size(&self) -> u64 {
        self.granted.max_buffer_size
    }

    /// Whether the device fell back to the WebGPU defaults.
    pub fn is_degraded(&self) -> bool {
        self.degraded_reason.is_some()
    }

    /// Single-line, whitespace-free token for probe logs and status lines.
    ///
    /// Shape:
    /// `adapter_max_buffer_size=… requested_max_buffer_size=…
    /// granted_max_buffer_size=… requested_max_storage_buffer_binding_size=…
    /// granted_max_storage_buffer_binding_size=… degraded=… reason=…`
    /// (`reason` is `-` when not degraded; spaces in wgpu error text become
    /// underscores so the line stays one token per field).
    pub fn summary(&self) -> String {
        let reason = match &self.degraded_reason {
            None => "-".to_string(),
            Some(reason) => reason.split_whitespace().collect::<Vec<_>>().join("_"),
        };
        format!(
            "adapter_max_buffer_size={} requested_max_buffer_size={} \
             granted_max_buffer_size={} \
             requested_max_storage_buffer_binding_size={} \
             granted_max_storage_buffer_binding_size={} degraded={} reason={}",
            self.adapter_max_buffer_size,
            self.requested.max_buffer_size,
            self.granted.max_buffer_size,
            self.requested.max_storage_buffer_binding_size,
            self.granted.max_storage_buffer_binding_size,
            self.is_degraded(),
            reason,
        )
    }
}
/// A device created by [`request_device_with_negotiated_limits`], with the
/// negotiation report attached.
pub struct NegotiatedDevice {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub limits: DeviceLimitsReport,
    /// Measurement-only feature negotiation (ADR 0013 class 1). `Disabled` on the
    /// product configuration; see [`crate::gpu_time`].
    pub gpu_time: crate::gpu_time::GpuTimeReport,
}
/// The single policy for the limits this crate asks a device for.
///
/// **Why this exists.** `wgpu::Limits::default()` is the WebGPU *portability*
/// floor, not the hardware's capability: its `max_buffer_size` is 256 MiB even
/// when the adapter reports ~4 GiB (`VkPhysicalDeviceLimits::
/// maxMemoryAllocationSize`). The renderer derives its whole-scene pulled
/// budget from the **device's** `max_buffer_size` (see
/// `Renderer::pulled_budget_bytes`), so requesting the defaults silently capped
/// every real drawing's accelerated organisation at 256 MiB and skipped it —
/// a capacity limit created by the request, not by the GPU. Measured on the
/// acceptance machine (Vulkan, NVIDIA Quadro P620): adapter and negotiated
/// `max_buffer_size` are both 4 292 870 144 B, which is what lets the
/// complex-test pulled payload (2 281 858 648 B) fit the budget gate.
///
/// **Policy.** Start from [`wgpu::Limits::default`] clamped *down* to what the
/// adapter accepts ([`wgpu::Limits::or_worse_values_from`], for downlevel
/// adapters that are worse than the WebGPU floor), then raise exactly one
/// field: `max_buffer_size` = the adapter's reported value.
///
/// * `max_buffer_size` is the driver's **per-allocation ceiling**; it reserves
///   nothing and cannot make a smaller allocation fail, so no artificial cap is
///   applied. Raising it is what lets the capacity gate see real capacity. The
///   renderer's own budget policy (one `max_buffer_size` of additional memory
///   for the pulled organisation) and its pre-flight gate are unchanged.
/// * `max_storage_buffer_binding_size` is deliberately **left at the WebGPU
///   default (128 MiB)** even though this machine's adapter advertises
///   2 147 483 644 B. This cap is evidence-based, not theoretical: the pulled
///   segment limit is `min(max_storage_buffer_binding_size, max_buffer_size)`,
///   so raising this field makes the segmenter emit multi-GiB **single**
///   allocations. A real-host run of `fixtures/complex-test.dwg` with the
///   raised binding limit created such a ~2 GiB segment and the allocation
///   failed during a pulled *rebuild* (the retained prefix's old segments are
///   still alive while the replacement set is allocated). wgpu 30.0.1 then
///   returns an invalid buffer handle for the failed `create_buffer`, and the
///   following `Queue::write_buffer` is reported as a **validation** error — a
///   kind an `ErrorFilter::OutOfMemory` scope does not capture — so it reached
///   wgpu's default handler and aborted the process
///   (`Buffer with 'cad-pulled-line-storage' label is invalid`). With the
///   binding limit at the default the same rebuild succeeds: the allocations
///   are 128 MiB-sized and the driver reclaims the old segments as they are
///   dropped. The cost is more pulled segments (draw calls) for the same
///   payload; **no pixel changes**. This bound is what makes negotiation
///   *safe* on this class of 4 GiB adapter; behaviour beyond this machine is
///   not claimed.
///
/// Every other limit stays at the WebGPU default: nothing in this crate reads
/// them beyond the portability floor, and requesting more would grant
/// capabilities no code uses (and could fail on adapters that do not offer
/// them). Capability negotiation (features, storage-buffer availability) is a
/// separate decision and deliberately untouched.
pub fn negotiated_device_limits(supported: &wgpu::Limits) -> wgpu::Limits {
    let mut limits = wgpu::Limits::default().or_worse_values_from(supported);
    limits.max_buffer_size = supported.max_buffer_size;
    limits
}
/// Try `request(negotiated)`; on failure retry `request(defaults)` and report
/// the first error as the degraded reason.
///
/// Pure decision logic: the caller supplies the actual device request, so the
/// fallback/verdict path is unit-testable without a GPU. Returning `Err` means
/// **both** requests failed; the message carries both errors and the negotiated
/// `max_buffer_size`, and the caller maps it to its own error type (never a
/// panic, never a device-less success).
pub(crate) fn request_with_default_fallback<D, E: std::fmt::Display>(
    negotiated: &wgpu::Limits,
    mut request: impl FnMut(&wgpu::Limits) -> Result<D, E>,
) -> Result<(D, Option<String>), String> {
    match request(negotiated) {
        Ok(value) => Ok((value, None)),
        Err(error) => {
            let reason = error.to_string();
            match request(&wgpu::Limits::default()) {
                Ok(value) => Ok((value, Some(reason))),
                Err(fallback_error) => Err(format!(
                    "device request failed with negotiated limits (max_buffer_size={}): {reason}; \
                     retry with wgpu defaults failed: {fallback_error}",
                    negotiated.max_buffer_size
                )),
            }
        }
    }
}
/// Create a device asking for [`negotiated_device_limits`] and the measurement
/// feature set implied by `gpu_time` (ADR 0013 class 1).
///
/// Infallible **in effect**: if the negotiated request is rejected, the device
/// is created with [`wgpu::Limits::default`] and [`DeviceLimitsReport`] carries
/// the negotiated `max_buffer_size` plus the rejection reason (degraded state).
/// Only a failure of *both* attempts is an `Err`; nothing here panics and a
/// degraded creation is never reported as if the negotiation had succeeded.
///
/// `gpu_time` is the explicit measurement opt-in. Disabled ⇒ no feature is
/// requested (the product default). Enabled ⇒ the timestamp feature set is
/// requested **only** when the adapter supports it, and the granted/requested
/// sets plus the resulting state are carried on [`NegotiatedDevice::gpu_time`].
pub fn request_device_with_negotiated_limits(
    adapter: &wgpu::Adapter,
    label: &str,
    gpu_time: crate::gpu_time::GpuTimeConfig,
) -> Result<NegotiatedDevice, String> {
    let supported = adapter.limits();
    let requested = negotiated_device_limits(&supported);
    let gpu_time_report = crate::gpu_time::negotiate_gpu_time(adapter.features(), gpu_time);
    // ADR-0114 P4: request the multi-draw-count feature only when the adapter
    // advertises it. Native cluster culling needs it for a compacted indirect
    // draw; a carrier without it keeps the explicit CPU fallback (the selected
    // LOD level draws whole). This is a capability, not a measurement opt-in.
    let multi_draw = adapter
        .features()
        .contains(wgpu::Features::MULTI_DRAW_INDIRECT_COUNT);
    let required_features = if multi_draw {
        gpu_time_report.granted | wgpu::Features::MULTI_DRAW_INDIRECT_COUNT
    } else {
        gpu_time_report.granted
    };
    let descriptor = |limits: &wgpu::Limits| wgpu::DeviceDescriptor {
        label: Some(label),
        required_features,
        required_limits: limits.clone(),
        ..Default::default()
    };
    let ((device, queue), degraded_reason) = request_with_default_fallback(&requested, |limits| {
        futures_lite::future::block_on(adapter.request_device(&descriptor(limits)))
    })?;
    let report = DeviceLimitsReport {
        adapter_max_buffer_size: supported.max_buffer_size,
        adapter_max_storage_buffer_binding_size: supported.max_storage_buffer_binding_size,
        requested,
        granted: device.limits(),
        degraded_reason,
    };
    Ok(NegotiatedDevice {
        device,
        queue,
        limits: report,
        gpu_time: gpu_time_report,
    })
}
/// Enumerate adapters visible to wgpu (for diagnostics). Empty when no adapter
/// is available; that empty list is itself the honest answer.
pub fn enumerate_adapters(preference: BackendPreference) -> Vec<AdapterInfo> {
    let instance = make_instance(preference);
    futures_lite::future::block_on(instance.enumerate_adapters(backends_for(preference)))
        .iter()
        .map(|adapter| adapter_info(&adapter.get_info()))
        .collect()
}
/// Create a headless device with `Auto` adapter selection.
///
/// `Auto`/`WebGpu` prefer Vulkan, then GL; `WebGl2` restricts to GL. Returns
/// [`CadError::GpuFailure`] when no adapter matches or the device request fails;
/// it never returns a device-less success and never panics on this path.
pub fn create_headless_gpu(preference: BackendPreference) -> CadResult<HeadlessGpu> {
    create_headless_gpu_with(preference, GpuSelection::Auto)
}
/// Create a headless device, preferring a GPU kind through [`GpuSelection`]
/// within the active backend. `GpuSelection::Auto` keeps the historical
/// deterministic first-adapter order.
///
/// The measurement-only GPU-time opt-in is **off** here (the CLI/headless caller
/// has no environment gate); see [`create_headless_gpu_with_gpu_time`].
pub fn create_headless_gpu_with(
    preference: BackendPreference,
    gpu: GpuSelection,
) -> CadResult<HeadlessGpu> {
    create_headless_gpu_with_gpu_time(preference, gpu, crate::gpu_time::GpuTimeConfig::disabled())
        .map(|(gpu, _report)| gpu)
}
/// [`create_headless_gpu_with`] with an explicit measurement-only GPU-time opt-in
/// (ADR 0013 class 1).
///
/// Returns the device **and** the measurement negotiation report (requested /
/// granted features and the explicit state), so a caller can tell whether the
/// feature was granted without a second probe. The product/CLI path uses
/// [`create_headless_gpu_with`], which defaults the flag off.
pub fn create_headless_gpu_with_gpu_time(
    preference: BackendPreference,
    gpu: GpuSelection,
    gpu_time: crate::gpu_time::GpuTimeConfig,
) -> CadResult<(HeadlessGpu, crate::gpu_time::GpuTimeReport)> {
    let instance = make_instance(preference);
    let adapters =
        futures_lite::future::block_on(instance.enumerate_adapters(backends_for(preference)));
    if adapters.is_empty() {
        return Err(CadError::GpuFailure(format!(
            "no wgpu adapter available for preference {preference:?}"
        )));
    }

    let infos: Vec<AdapterInfo> = adapters
        .iter()
        .map(|a| adapter_info(&a.get_info()))
        .collect();
    let index =
        choose_adapter_index(&infos, backend_priority(preference), gpu).ok_or_else(|| {
            CadError::GpuFailure(format!(
                "no adapter matched preference {preference:?} (found {})",
                infos
                    .iter()
                    .map(|i| i.backend.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })?;
    let adapter = adapters[index].clone();

    let info = infos[index].clone();
    let negotiated =
        request_device_with_negotiated_limits(&adapter, "cad-headless-device", gpu_time)
            .map_err(|e| CadError::GpuFailure(format!("wgpu device request failed: {e}")))?;
    // The headless path has no probe stdout contract, and a CLI success must not
    // write to stderr, so the only headless signal is the **degraded** case: an
    // explicit warning rather than a silent fallback to the 256 MiB defaults.
    if let Some(reason) = &negotiated.limits.degraded_reason {
        eprintln!(
            "[probe] device-limits degraded: negotiated limits rejected, using wgpu defaults \
             ({}); reason={reason}",
            negotiated.limits.summary()
        );
    }

    Ok((
        HeadlessGpu {
            device: negotiated.device,
            queue: negotiated.queue,
            adapter: info,
        },
        negotiated.gpu_time,
    ))
}
