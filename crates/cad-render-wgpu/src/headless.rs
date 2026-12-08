//! Native, headless wgpu path: create a software device, render offscreen,
//! read the target back to a packed RGBA image and encode it as PNG.
//!
//! Spec §5.2/§6/§8/§11/§19; audit F11 (offline `render` must not fake success)
//! and F12 (device-loss classification). The contract is frozen in
//! `docs/headless-render.md`.
//!
//! This module is **native only** (the `mod` declaration in `lib.rs` is
//! `#[cfg(not(target_arch = "wasm32"))]`). In a normal host the UI framework
//! owns the `Device`/`Queue` and hands them to [`Renderer::initialize_with_device`];
//! the headless path exists for CI/agent environments with no window, no display
//! and no host device. It creates `Instance` → `Adapter` → `Device`/`Queue` and
//! then re-uses the exact same renderer. No second event loop, no present, no
//! per-frame readback (`docs/adr/0002-gpu-ui-composition.md`).
//!
//! wgpu objects never escape this crate: callers receive the renderer through
//! the existing public API, and CLI integration goes through
//! `cad-render-wgpu` (see `docs/headless-render.md` §1.3).

#![allow(unused_imports, unused_macros)]
use crate::{BackendPreference, GpuSelection, RenderError, Renderer};
use cad_domain::{CadError, CadResult};
use std::collections::HashSet;

#[cfg(test)]
mod device_limit_tests {
    //! Contracts for [`negotiated_device_limits`] and the degraded request path.
    //!
    //! The policy tests are pure. The request-fallback tests drive the real
    //! decision function with a stand-in request closure (no GPU): they assert
    //! the *verdict* and the reported reason, not wgpu's device creation. A real
    //! `request_device` rejection cannot be produced from the shipped policy
    //! because the policy only ever asks for values the adapter advertises —
    //! the last test covers the real device path on this machine instead.

    use super::*;

    /// Synthetic adapter limits: the WebGPU floor plus the 4 GiB-ish
    /// single-allocation ceiling the desktop adapter on this machine reports.
    fn synthetic_adapter() -> wgpu::Limits {
        wgpu::Limits {
            max_buffer_size: 4_292_870_144,
            max_storage_buffer_binding_size: 4_292_870_144,
            ..Default::default()
        }
    }

    #[test]
    fn policy_never_exceeds_supported_and_raises_max_buffer_size() {
        let supported = synthetic_adapter();
        let requested = negotiated_device_limits(&supported);

        assert!(
            requested.check_limits(&supported),
            "a request must never ask for more than the adapter supports"
        );
        assert!(
            requested.max_buffer_size > wgpu::Limits::default().max_buffer_size,
            "the negotiated max_buffer_size must exceed the 256 MiB WebGPU floor"
        );
        assert_eq!(requested.max_buffer_size, supported.max_buffer_size);
        assert_eq!(
            requested.max_storage_buffer_binding_size,
            wgpu::Limits::default().max_storage_buffer_binding_size,
            "the binding limit is deliberately capped at the WebGPU default even \
             though the adapter advertises more (the documented multi-GiB cap)"
        );
        assert!(
            supported.max_storage_buffer_binding_size
                > wgpu::Limits::default().max_storage_buffer_binding_size,
            "the synthetic adapter must advertise more than the cap for this to mean anything"
        );
        // Untouched portability fields stay at their defaults.
        assert_eq!(
            requested.max_texture_dimension_2d,
            wgpu::Limits::default().max_texture_dimension_2d
        );
    }

    #[test]
    fn policy_clamps_to_a_downlevel_adapter() {
        // An adapter worse than the WebGPU floor (downlevel GL-style limits):
        // the request must still be satisfiable.
        let supported = wgpu::Limits {
            max_buffer_size: 128 << 20,
            max_storage_buffer_binding_size: 64 << 20,
            max_texture_dimension_2d: 2048,
            ..Default::default()
        };
        let requested = negotiated_device_limits(&supported);

        assert!(requested.check_limits(&supported));
        assert_eq!(requested.max_buffer_size, 128 << 20);
        assert_eq!(requested.max_storage_buffer_binding_size, 64 << 20);
        assert_eq!(requested.max_texture_dimension_2d, 2048);
    }

    #[test]
    fn binding_limit_is_capped_at_the_webgpu_default() {
        let supported = wgpu::Limits {
            max_buffer_size: 4 << 30,
            // An adapter whose binding range is far wider than the cap.
            max_storage_buffer_binding_size: 4 << 30,
            ..Default::default()
        };
        let requested = negotiated_device_limits(&supported);
        assert!(requested.check_limits(&supported));
        assert_eq!(
            requested.max_storage_buffer_binding_size,
            wgpu::Limits::default().max_storage_buffer_binding_size,
            "the cap must bound every pulled segment allocation, whatever the adapter claims"
        );
        // A binding limit below the cap is never raised.
        let low = wgpu::Limits {
            max_buffer_size: 4 << 30,
            max_storage_buffer_binding_size: 32 << 20,
            ..Default::default()
        };
        assert_eq!(
            negotiated_device_limits(&low).max_storage_buffer_binding_size,
            32 << 20
        );
    }

    #[test]
    fn degraded_request_falls_back_to_defaults_with_the_reason() {
        let negotiated = negotiated_device_limits(&synthetic_adapter());
        let defaults = wgpu::Limits::default();
        let mut attempts: Vec<u64> = Vec::new();
        let outcome = request_with_default_fallback(&negotiated, |limits| {
            attempts.push(limits.max_buffer_size);
            if *limits == defaults {
                Ok("device-on-defaults")
            } else {
                Err("limits exceeded: max_buffer_size")
            }
        });

        let (device, degraded_reason) =
            outcome.expect("a defaults fallback must still create a device");
        assert_eq!(device, "device-on-defaults");
        assert_eq!(
            degraded_reason.as_deref(),
            Some("limits exceeded: max_buffer_size"),
            "the degraded state must carry the negotiation failure reason"
        );
        assert_eq!(
            attempts,
            vec![negotiated.max_buffer_size, defaults.max_buffer_size],
            "the fallback must retry exactly once, with the WebGPU defaults"
        );
        // The report the caller receives carries the rejected capacity.
        let report = DeviceLimitsReport {
            adapter_max_buffer_size: negotiated.max_buffer_size,
            adapter_max_storage_buffer_binding_size: negotiated.max_storage_buffer_binding_size,
            requested: negotiated.clone(),
            granted: defaults.clone(),
            degraded_reason,
        };
        assert!(report.is_degraded());
        assert_eq!(
            report.negotiated_max_buffer_size(),
            negotiated.max_buffer_size
        );
        assert_eq!(report.granted_max_buffer_size(), defaults.max_buffer_size);
        let summary = report.summary();
        assert!(summary.contains("degraded=true"));
        assert!(summary.contains(&format!(
            "requested_max_buffer_size={}",
            negotiated.max_buffer_size
        )));
        assert!(summary.contains(&format!(
            "granted_max_buffer_size={}",
            defaults.max_buffer_size
        )));
    }

    #[test]
    fn accepted_request_is_not_degraded() {
        let negotiated = negotiated_device_limits(&synthetic_adapter());
        let outcome = request_with_default_fallback(&negotiated, |_| Ok::<_, String>("device"));
        let (device, degraded_reason) = outcome.expect("an accepted request must succeed");
        assert_eq!(device, "device");
        assert_eq!(degraded_reason, None);
    }

    #[test]
    fn both_attempts_failing_is_an_explicit_error() {
        let negotiated = negotiated_device_limits(&synthetic_adapter());
        let mut attempts = 0;
        let outcome = request_with_default_fallback(&negotiated, |_| {
            attempts += 1;
            Err::<(), _>("adapter lost")
        });
        let message = outcome.expect_err("two failures must be an explicit error, not a panic");
        assert_eq!(attempts, 2);
        assert!(message.contains(&format!("max_buffer_size={}", negotiated.max_buffer_size)));
        assert!(message.contains("adapter lost"));
        assert!(message.contains("retry with wgpu defaults failed"));
    }

    #[test]
    fn real_adapter_grants_the_negotiated_max_buffer_size() {
        // Real-device contract (skipped explicitly when the machine has no
        // adapter; a skip is not a pass). This proves the negotiated request is
        // actually accepted and granted, not merely well-formed.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let backends = wgpu::Backends::VULKAN | wgpu::Backends::GL;
        let adapters = futures_lite::future::block_on(instance.enumerate_adapters(backends));
        let Some(adapter) = adapters.first() else {
            eprintln!("[device-limit-test] SKIP: no wgpu adapter; NOT a pass");
            return;
        };
        let created = match request_device_with_negotiated_limits(
            adapter,
            "cad-limit-test",
            crate::gpu_time::GpuTimeConfig::disabled(),
        ) {
            Ok(created) => created,
            Err(error) => panic!("negotiated device request failed: {error}"),
        };
        // Fence 1 (device half): the default (disabled) path requests no feature
        // and the granted set is empty.
        assert_eq!(
            created.gpu_time.requested,
            wgpu::Features::empty(),
            "the product default must request no measurement feature"
        );
        assert_eq!(created.gpu_time.granted, wgpu::Features::empty());
        assert_eq!(
            created.gpu_time.state,
            crate::gpu_time::GpuTimeState::Disabled
        );
        assert!(
            !created
                .device
                .features()
                .contains(crate::gpu_time::GPU_TIME_FEATURES),
            "a disabled measurement config must leave the device without the \
             timestamp feature set"
        );
        assert!(
            !created.limits.is_degraded(),
            "a policy request within adapter limits must not degrade: {:?}",
            created.limits.degraded_reason
        );
        assert_eq!(
            created.limits.granted_max_buffer_size(),
            adapter.limits().max_buffer_size,
            "the granted max_buffer_size must be the adapter's, not the 256 MiB floor"
        );
        assert_eq!(
            created.limits.granted.max_storage_buffer_binding_size,
            adapter
                .limits()
                .max_storage_buffer_binding_size
                .min(wgpu::Limits::default().max_storage_buffer_binding_size),
            "the granted binding limit must be the capped one, never a multi-GiB segment budget"
        );
    }
}

#[cfg(test)]
mod adapter_selection_tests {
    use super::*;

    fn info(backend: &str, device_type: &str) -> AdapterInfo {
        AdapterInfo {
            backend: backend.into(),
            name: format!("{backend}-{device_type}"),
            device_type: device_type.into(),
            driver: "test".into(),
            driver_info: String::new(),
        }
    }

    const VULKAN: wgpu::Backend = wgpu::Backend::Vulkan;
    const GL: wgpu::Backend = wgpu::Backend::Gl;

    #[test]
    fn auto_prefers_discrete_on_hybrid_machines() {
        let list = vec![
            info("vulkan", "integrated_gpu"),
            info("vulkan", "discrete_gpu"),
        ];
        assert_eq!(
            choose_adapter_index(&list, &[VULKAN, GL], GpuSelection::Auto),
            Some(1),
            "dual-GPU default must prefer the discrete GPU"
        );
        // `high` is the explicit spelling of the same discrete-first default.
        assert_eq!(
            choose_adapter_index(&list, &[VULKAN, GL], GpuSelection::HighPerformance),
            Some(1)
        );
    }

    #[test]
    fn high_prefers_discrete_and_low_prefers_integrated() {
        let list = vec![
            info("vulkan", "integrated_gpu"),
            info("vulkan", "discrete_gpu"),
            info("vulkan", "cpu"),
        ];
        for selection in [GpuSelection::Auto, GpuSelection::HighPerformance] {
            assert_eq!(
                choose_adapter_index(&list, &[VULKAN], selection),
                Some(1),
                "{selection:?} must prefer the discrete GPU"
            );
        }
        assert_eq!(
            choose_adapter_index(&list, &[VULKAN], GpuSelection::LowPower),
            Some(0)
        );
    }

    #[test]
    fn missing_preferred_kind_falls_back_within_backend() {
        let list = vec![info("vulkan", "integrated_gpu"), info("vulkan", "cpu")];
        for selection in [GpuSelection::Auto, GpuSelection::HighPerformance] {
            assert_eq!(
                choose_adapter_index(&list, &[VULKAN], selection),
                Some(0),
                "no discrete adapter: fall back to the first Vulkan adapter"
            );
        }
        assert_eq!(
            choose_adapter_index(&list, &[VULKAN], GpuSelection::LowPower),
            Some(0)
        );
    }

    #[test]
    fn preference_never_promotes_a_lower_priority_backend() {
        // Only GL is present; the Vulkan slot is empty, so GL is chosen whole.
        let list = vec![info("gl", "cpu"), info("gl", "discrete_gpu")];
        for selection in [GpuSelection::Auto, GpuSelection::HighPerformance] {
            assert_eq!(
                choose_adapter_index(&list, &[VULKAN, GL], selection),
                Some(1),
                "{selection:?} still prefers the discrete adapter inside the available backend"
            );
        }
        assert_eq!(
            choose_adapter_index(&list, &[VULKAN, GL], GpuSelection::LowPower),
            Some(0),
            "no integrated adapter inside the available backend: fall back to its first adapter"
        );
    }

    #[test]
    fn empty_list_is_none() {
        assert_eq!(
            choose_adapter_index(&[], &[VULKAN, GL], GpuSelection::Auto),
            None
        );
    }

    #[test]
    fn parse_and_as_str_round_trip() {
        for value in ["auto", "high", "low"] {
            let parsed = GpuSelection::parse(value).unwrap();
            assert_eq!(parsed.as_str(), value);
        }
        assert_eq!(GpuSelection::parse("discrete"), None);
        assert_eq!(GpuSelection::default(), GpuSelection::Auto);
    }
}
mod adapter_info;
mod choose_adapter_index;
pub(crate) use adapter_info::{
    adapter_info, backend_priority, backends_for, device_type_str, make_instance,
    request_with_default_fallback,
};
pub use adapter_info::{
    create_headless_gpu, create_headless_gpu_with, create_headless_gpu_with_gpu_time,
    enumerate_adapters, negotiated_device_limits, request_device_with_negotiated_limits,
    AdapterInfo, DeviceLimitsReport, HeadlessGpu, NegotiatedDevice,
};
pub(crate) use choose_adapter_index::choose_adapter_index;
// The readback/PNG half is shared with the live capture path; re-exported here
// so the native headless callers keep their existing `headless::{..}` paths.
pub use crate::capture::{encode_png, RgbaImage};
