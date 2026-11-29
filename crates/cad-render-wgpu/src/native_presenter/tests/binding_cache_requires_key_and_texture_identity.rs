#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn binding_cache_requires_key_and_texture_identity() {
    let a = NativeTextureKey {
        device_epoch: 1,
        texture_revision: 1,
        size: (64, 64),
    };
    let b = NativeTextureKey {
        device_epoch: 1,
        texture_revision: 1,
        size: (64, 64),
    };
    // Same key + same texture -> reusable.
    assert!(binding_cache_is_reusable(&a, &b, true));
    // Same key + different texture identity -> NOT reusable (the collision
    // the key alone cannot detect).
    assert!(!binding_cache_is_reusable(&a, &b, false));
    let c = NativeTextureKey {
        device_epoch: 2,
        texture_revision: 1,
        size: (64, 64),
    };
    assert!(!binding_cache_is_reusable(&a, &c, true));
}
#[test]
pub(crate) fn texture_key_validation() {
    assert!(validate_texture_key(
        &NativeTextureKey {
            device_epoch: 0,
            texture_revision: 0,
            size: (0, 10)
        },
        8192
    )
    .is_err());
    assert!(validate_texture_key(
        &NativeTextureKey {
            device_epoch: 0,
            texture_revision: 0,
            size: (9000, 10)
        },
        8192
    )
    .is_err());
    assert!(validate_texture_key(
        &NativeTextureKey {
            device_epoch: 1,
            texture_revision: 2,
            size: (960, 439)
        },
        8192
    )
    .is_ok());
}
#[test]
pub(crate) fn texture_format_support_is_explicit() {
    for format in [
        wgpu::TextureFormat::Rgba8UnormSrgb,
        wgpu::TextureFormat::Bgra8UnormSrgb,
        wgpu::TextureFormat::Rgba8Unorm,
        wgpu::TextureFormat::Bgra8Unorm,
    ] {
        assert!(
            texture_format_is_supported(format),
            "{format:?} must be supported"
        );
    }
    assert!(!texture_format_is_supported(
        wgpu::TextureFormat::Rgba16Float
    ));
    assert!(!texture_format_is_supported(
        wgpu::TextureFormat::Depth32Float
    ));
}
#[test]
pub(crate) fn texture_shader_is_valid_wgsl() {
    // The shared blit shader (native presenter + wasm canvas presenter).
    let module =
        naga::front::wgsl::parse_str(crate::blit::TEXTURE_SHADER).expect("texture shader parses");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    validator
        .validate(&module)
        .expect("texture shader validates");
    assert!(module
        .entry_points
        .iter()
        .any(|e| e.name == "vs_main" && e.stage == naga::ShaderStage::Vertex));
    assert!(module
        .entry_points
        .iter()
        .any(|e| e.name == "fs_main" && e.stage == naga::ShaderStage::Fragment));
}
#[test]
pub(crate) fn validate_size_rejects_zero_dimensions() {
    assert_eq!(
        validate_size(0, 100, 8192),
        Err(ProbeError::InvalidSize {
            width: 0,
            height: 100
        })
    );
    assert_eq!(
        validate_size(100, 0, 8192),
        Err(ProbeError::InvalidSize {
            width: 100,
            height: 0
        })
    );
}
#[test]
pub(crate) fn validate_size_rejects_over_limit() {
    assert_eq!(
        validate_size(9000, 100, 8192),
        Err(ProbeError::SizeExceedsLimit {
            width: 9000,
            height: 100,
            limit: 8192
        })
    );
    assert_eq!(
        validate_size(100, 8193, 8192),
        Err(ProbeError::SizeExceedsLimit {
            width: 100,
            height: 8193,
            limit: 8192
        })
    );
}
#[test]
pub(crate) fn validate_size_accepts_boundary_and_unit() {
    assert_eq!(validate_size(1, 1, 8192), Ok(()));
    assert_eq!(
        validate_size(8192, 8192, 8192),
        Ok(()),
        "the adapter limit itself is allowed"
    );
}
#[test]
pub(crate) fn sanitize_marker_rejects_non_finite() {
    assert!(matches!(
        sanitize_marker(f32::NAN),
        Err(ProbeError::InvalidMarker(value)) if value.is_nan()
    ));
    assert!(matches!(
        sanitize_marker(f32::INFINITY),
        Err(ProbeError::InvalidMarker(_))
    ));
    assert!(matches!(
        sanitize_marker(f32::NEG_INFINITY),
        Err(ProbeError::InvalidMarker(_))
    ));
}
#[test]
pub(crate) fn sanitize_marker_wraps_into_unit_range() {
    assert_eq!(sanitize_marker(0.25), Ok(0.25));
    assert_eq!(sanitize_marker(1.25), Ok(0.25));
    assert_eq!(sanitize_marker(-0.25), Ok(0.75));
    assert_eq!(sanitize_marker(0.0), Ok(0.0));
}
/// P5 gate F2 (transient): a native-texture/surface size disagreement that
/// clears within a couple of ticks is a wait, not an error — so a mid-resize
/// frame (or a DOM-derived size rounded one pixel off the integer allocation)
/// never surfaces a user-visible "present failed".
#[test]
pub(crate) fn a_transient_size_disagreement_waits_instead_of_erroring() {
    let mut wait = SizeMismatchWait::default();
    assert!(
        wait.record_mismatch(),
        "the first disagreeing tick must wait (not ready yet)"
    );
    assert_eq!(wait.consecutive(), 1);
    assert!(
        wait.record_mismatch(),
        "the second disagreeing tick must still wait"
    );
    assert_eq!(wait.consecutive(), 2);

    // The resize settles: the next present matches, so the wait is over and a
    // later transient starts its own bounded budget.
    wait.record_match();
    assert_eq!(wait.consecutive(), 0);
    assert!(
        wait.record_mismatch(),
        "a fresh transient after a matching present must wait again"
    );
}
/// P5 gate F2 (persistent): a disagreement that does not clear stops being a
/// wait; the guard surfaces the explicit error it exists for, so a genuine
/// drawing-area/surface mismatch still fails loudly.
#[test]
pub(crate) fn a_persistent_size_disagreement_becomes_an_explicit_error() {
    let mut wait = SizeMismatchWait::default();
    let mut waited = 0;
    let mut errored = false;
    for _ in 0..SIZE_MISMATCH_WAIT_TICKS {
        if wait.record_mismatch() {
            waited += 1;
        } else {
            errored = true;
        }
    }
    assert_eq!(
        waited,
        SIZE_MISMATCH_WAIT_TICKS - 1,
        "the wait is bounded (it does not swallow a persistent mismatch)"
    );
    assert!(
        errored,
        "the persistent mismatch is an explicit error on the {}th tick",
        SIZE_MISMATCH_WAIT_TICKS
    );
    assert!(
        !wait.record_mismatch(),
        "it stays an error while it persists"
    );
    assert_eq!(wait.consecutive(), SIZE_MISMATCH_WAIT_TICKS + 1);
}
/// The composition path is not cosmetic: it is the only surface kind that
/// composites a `WS_CHILD` under a transparent top-level window on Windows, and
/// it must request the composite-alpha mode that
/// `CreateSwapChainForComposition` is specified for. `Auto` maps to
/// `DXGI_ALPHA_MODE_UNSPECIFIED`, which is not a valid composition alpha mode, so
/// pinning this pairing keeps a future refactor from silently regressing it.
#[test]
pub(crate) fn surface_kind_selects_its_composite_alpha_mode_and_token() {
    assert_eq!(
        alpha_mode_for(ProbeSurfaceKind::Hwnd),
        wgpu::CompositeAlphaMode::Auto,
        "an HWND chain keeps wgpu's automatic (opaque) choice"
    );
    assert_eq!(
        alpha_mode_for(ProbeSurfaceKind::Composition),
        wgpu::CompositeAlphaMode::PreMultiplied,
        "a CreateSwapChainForComposition chain must not be UNSPECIFIED"
    );
    assert_ne!(
        alpha_mode_for(ProbeSurfaceKind::Hwnd),
        alpha_mode_for(ProbeSurfaceKind::Composition)
    );
    // The ready line's `surface=` token is the evidence vocabulary.
    assert_eq!(ProbeSurfaceKind::Hwnd.as_token(), "hwnd");
    assert_eq!(ProbeSurfaceKind::Composition.as_token(), "composition");
}
