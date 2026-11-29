#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn per_resource_and_pixel_budgets_are_explicit() {
    let limits = ResourceLimits {
        max_bytes: 10,
        max_image_pixels: 100,
        ..ResourceLimits::default()
    };
    let mut resolver = MapResolver::new(limits.clone());
    let issue = resolver
        .grant("big.shx", Arc::from(vec![0u8; 11]), "pack")
        .unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::PerResource));
    // Image decoding is capped before allocation.
    assert!(limits.check_image_pixels(10, 10).is_ok());
    let issue = limits.check_image_pixels(11, 10).unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::ImagePixels));
    assert_eq!(issue.kind, Some(ResourceKind::Image));
}
#[test]
pub(crate) fn image_pixel_overflow_is_rejected_even_with_the_maximum_budget() {
    for max_image_pixels in [100, u64::MAX] {
        let limits = ResourceLimits {
            max_image_pixels,
            ..ResourceLimits::default()
        };
        for (width, height) in [(u64::MAX, 2), (2, u64::MAX), (u64::MAX, u64::MAX)] {
            let issue = limits.check_image_pixels(width, height).unwrap_err();
            assert_eq!(issue.code, codes::RESOURCE_SIZE_OVERFLOW);
            assert_eq!(issue.kind, Some(ResourceKind::Image));
            assert_eq!(issue.budget, Some(ResourceBudget::ImagePixels));
            // The overflow code distinguishes this lower bound from an exact count.
            assert_eq!(issue.actual, u64::MAX);
            assert_eq!(issue.limit, max_image_pixels);
            assert_eq!(issue.key, None);
        }
    }
}
#[test]
pub(crate) fn image_pixel_budget_accepts_exact_representable_limits() {
    let limits = ResourceLimits {
        max_image_pixels: 100,
        ..ResourceLimits::default()
    };
    assert_eq!(limits.check_image_pixels(10, 10), Ok(100));
    let limits = ResourceLimits {
        max_image_pixels: u64::MAX,
        ..ResourceLimits::default()
    };
    assert_eq!(limits.check_image_pixels(u64::MAX, 1), Ok(u64::MAX));
    assert_eq!(limits.check_image_pixels(3, u64::MAX / 3), Ok(u64::MAX));
}
#[test]
pub(crate) fn image_pixel_budget_preserves_zero_dimension_behavior() {
    let limits = ResourceLimits {
        max_image_pixels: 0,
        ..ResourceLimits::default()
    };
    for (width, height) in [(0, u64::MAX), (u64::MAX, 0), (0, 0)] {
        assert_eq!(limits.check_image_pixels(width, height), Ok(0));
    }
}
#[test]
pub(crate) fn representable_image_pixel_over_budget_reports_the_exact_count() {
    let limits = ResourceLimits {
        max_image_pixels: 100,
        ..ResourceLimits::default()
    };
    let issue = limits.check_image_pixels(11, 10).unwrap_err();
    assert_eq!(issue.code, codes::RESOURCE_OVER_BUDGET);
    assert_eq!(issue.kind, Some(ResourceKind::Image));
    assert_eq!(issue.budget, Some(ResourceBudget::ImagePixels));
    assert_eq!(issue.actual, 110);
    assert_eq!(issue.limit, 100);
    assert_eq!(issue.key, None);
}
#[test]
pub(crate) fn xref_recursion_limit_is_enforced() {
    let limits = ResourceLimits {
        max_xref_depth: 2,
        ..ResourceLimits::default()
    };
    assert!(limits.check_xref_depth(Some("base.dwg"), 2).is_ok());
    let issue = limits.check_xref_depth(Some("base.dwg"), 3).unwrap_err();
    assert_eq!(issue.code, codes::RESOURCE_RECURSION_LIMIT);
    assert_eq!(issue.budget, Some(ResourceBudget::XrefDepth));
    assert_eq!(issue.actual, 3);
    assert_eq!(issue.limit, 2);
}
#[test]
pub(crate) fn capability_table_does_not_claim_unsupported_categories() {
    let table = resource_capabilities();
    // Every category is described exactly once.
    for kind in [
        ResourceKind::FontTtf,
        ResourceKind::FontShx,
        ResourceKind::BigFont,
        ResourceKind::Image,
        ResourceKind::ExternalReference,
    ] {
        assert_eq!(
            table.iter().filter(|c| c.kind == kind).count(),
            1,
            "missing capability for {}",
            kind.as_str()
        );
    }
    // The old model implied every kind was supported. Xref is not implemented
    // and must say so; a bigfont face parses and can act as a fallback face but
    // has no primary+bigfont pairing, so it is Partial, never Verified. Image
    // resolution exists and PNG/JPEG decode, but only partially (other codecs /
    // fade-brightness-clip are not done), so it must not claim Verified.
    assert_eq!(
        resource_capability(ResourceKind::Image).resolve,
        SupportStatus::Verified
    );
    assert_eq!(
        resource_capability(ResourceKind::Image).decode,
        SupportStatus::Partial
    );
    assert_eq!(
        resource_capability(ResourceKind::ExternalReference).resolve,
        SupportStatus::NotImplemented
    );
    assert_eq!(
        resource_capability(ResourceKind::BigFont).decode,
        SupportStatus::Partial
    );
    assert_eq!(
        resource_capability(ResourceKind::BigFont).resolve,
        SupportStatus::Partial
    );
    assert_eq!(
        resource_capability(ResourceKind::FontShx).decode,
        SupportStatus::Partial
    );
    // Fonts are resolvable but not yet verified as fully decoded.
    assert_ne!(
        resource_capability(ResourceKind::FontTtf).decode,
        SupportStatus::Verified
    );
}
#[test]
pub(crate) fn font_plan_report_accounts_for_unresolved_and_unsupported() {
    let catalog = FontCatalog::from_json(CATALOG).unwrap();
    // Extend the catalog with an unknown-technology entry: it must not be
    // planned as if it were usable.
    let catalog_with_woff2 = FontCatalog::from_json(
        r#"[
                { "file": "simplex.shx", "name": ["simplex"], "type": "shx" },
                { "file": "modern.woff2", "name": ["modern"], "type": "woff2" }
            ]"#,
    )
    .unwrap();
    let requested = vec![
        "simplex".to_string(),
        "modern".to_string(),
        "ghost.ttf".to_string(),
    ];
    let report = plan_fonts_report(&catalog_with_woff2, &requested, DEFAULT_FONT_BASE_URL);
    assert_eq!(report.planned.len(), 1);
    assert_eq!(report.planned[0].file, "simplex.shx");
    assert_eq!(report.unresolved, vec!["ghost.ttf".to_string()]);
    assert_eq!(report.unsupported, vec!["modern".to_string()]);
    assert!(!report.is_complete());
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.code == codes::FONT_UNRESOLVED));
    assert!(report
        .issues
        .iter()
        .any(|issue| issue.code == codes::FONT_UNSUPPORTED));
    // The legacy `plan_fonts` still returns just the planned faces.
    assert_eq!(
        plan_fonts(&catalog, &requested, DEFAULT_FONT_BASE_URL).len(),
        1
    );
}

// --- Raster image decoding and cache (lane L13) ---
/// A 1x1 red JPEG produced with Pillow 12.1.1:
/// `Image.new('RGB', (1, 1), (255, 0, 0)).save(f, format='JPEG', quality=1,
/// optimize=True)`. Embedded as bytes so the test is self-contained and needs no
/// committed binary fixture (and hence no fixtures-manifest entry).
pub(crate) const JPEG_1X1_RED: &[u8] = &[
    0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, 0x4A, 0x46, 0x49, 0x46, 0x00, 0x01, 0x01, 0x00, 0x00, 0x01,
    0x00, 0x01, 0x00, 0x00, 0xFF, 0xDB, 0x00, 0x43, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xDB, 0x00, 0x43, 0x01, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xC0,
    0x00, 0x11, 0x08, 0x00, 0x01, 0x00, 0x01, 0x03, 0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11,
    0x01, 0xFF, 0xC4, 0x00, 0x15, 0x00, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0xFF, 0xC4, 0x00, 0x14, 0x10, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xC4,
    0x00, 0x15, 0x01, 0x01, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x01, 0x03, 0xFF, 0xC4, 0x00, 0x14, 0x11, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xDA, 0x00, 0x0C, 0x03,
    0x01, 0x00, 0x02, 0x11, 0x03, 0x11, 0x00, 0x3F, 0x00, 0x90, 0x02, 0x8F, 0xFF, 0xD9,
];
pub(crate) fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(rgba).unwrap();
    }
    out
}
#[test]
pub(crate) fn image_format_detects_png_and_jpeg_magic_bytes() {
    assert_eq!(
        ImageFormat::detect(&encode_png(1, 1, &[0, 0, 0, 0])),
        Some(ImageFormat::Png)
    );
    assert_eq!(ImageFormat::detect(JPEG_1X1_RED), Some(ImageFormat::Jpeg));
    // A real but unsupported container, and empty input.
    assert_eq!(ImageFormat::detect(b"GIF89a"), None);
    assert_eq!(ImageFormat::detect(&[]), None);
}
#[test]
pub(crate) fn png_round_trips_to_rgba8() {
    let pixels: Vec<u8> = vec![
        255, 0, 0, 255, // top-left red
        0, 255, 0, 255, // top-right green
        0, 0, 255, 255, // bottom-left blue
        10, 20, 30, 255, // bottom-right arbitrary
    ];
    let png = encode_png(2, 2, &pixels);
    let image = decode_image(&png, &ResourceLimits::default()).unwrap();
    assert_eq!(image.width, 2);
    assert_eq!(image.height, 2);
    assert_eq!(image.rgba.len(), 16);
    // PNG is lossless: exact known pixels come back.
    assert_eq!(&image.rgba[0..4], &[255, 0, 0, 255]);
    assert_eq!(&image.rgba[4..8], &[0, 255, 0, 255]);
    assert_eq!(&image.rgba[8..12], &[0, 0, 255, 255]);
    assert_eq!(&image.rgba[12..16], &[10, 20, 30, 255]);
}
#[test]
pub(crate) fn png_grayscale_expands_to_rgba() {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, 1, 1);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[128]).unwrap();
    }
    let image = decode_image(&out, &ResourceLimits::default()).unwrap();
    assert_eq!(&*image.rgba, &[128, 128, 128, 255]);
}
#[test]
pub(crate) fn jpeg_fixture_decodes_to_rgba() {
    let image = decode_image(JPEG_1X1_RED, &ResourceLimits::default()).unwrap();
    assert_eq!((image.width, image.height), (1, 1));
    assert_eq!(image.rgba.len(), 4);
    // JPEG is lossy: red dominates but is not exact; alpha is fully opaque.
    assert!(image.rgba[0] > 200, "red={}", image.rgba[0]);
    assert!(image.rgba[1] < 32, "green={}", image.rgba[1]);
    assert!(image.rgba[2] < 64, "blue={}", image.rgba[2]);
    assert_eq!(image.rgba[3], 255);
}
#[test]
pub(crate) fn decode_rejects_unsupported_and_malformed_bytes_without_panicking() {
    // GIF is a real container this crate does not decode.
    let issue = decode_image(b"GIF89a not an image", &ResourceLimits::default()).unwrap_err();
    assert_eq!(issue.code, codes::IMAGE_UNSUPPORTED_FORMAT);
    assert_eq!(issue.kind, Some(ResourceKind::Image));

    // Truncated PNG: valid signature, no IHDR/IDAT.
    let issue = decode_image(
        &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A],
        &ResourceLimits::default(),
    )
    .unwrap_err();
    assert_eq!(issue.code, codes::IMAGE_DECODE_FAILED);
    assert_eq!(issue.kind, Some(ResourceKind::Image));

    // Truncated JPEG: SOI then junk.
    let issue =
        decode_image(&[0xFF, 0xD8, 0x00, 0x01, 0x02], &ResourceLimits::default()).unwrap_err();
    assert_eq!(issue.code, codes::IMAGE_DECODE_FAILED);
}
#[test]
pub(crate) fn decode_rejects_over_pixel_budget_from_the_header() {
    let png = encode_png(2, 2, &[0u8; 16]);
    let limits = ResourceLimits {
        max_image_pixels: 3,
        ..ResourceLimits::default()
    };
    let issue = decode_image(&png, &limits).unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::ImagePixels));
    assert_eq!(issue.kind, Some(ResourceKind::Image));
    assert_eq!(issue.actual, 4);
    assert_eq!(issue.limit, 3);
}
#[test]
pub(crate) fn decode_rejects_decoded_payload_over_the_total_byte_budget() {
    // 2x2 RGBA is 16 decoded bytes.
    let png = encode_png(2, 2, &[0u8; 16]);
    let limits = ResourceLimits {
        total_bytes: 8,
        ..ResourceLimits::default()
    };
    let issue = decode_image(&png, &limits).unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::TotalBytes));
    assert_eq!(issue.kind, Some(ResourceKind::Image));
    assert_eq!(issue.actual, 16);
    assert_eq!(issue.limit, 8);
}
#[test]
pub(crate) fn decoded_image_cache_round_trips_and_enforces_total_bytes() {
    let mut cache = DecodedImageCache::new();
    let image = decode_image(&encode_png(1, 1, &[1, 2, 3, 4]), &ResourceLimits::default()).unwrap();
    let key = ResourceKey::sanitize("textures/logo.png");
    assert!(cache.get(&key).is_none());
    cache
        .insert(key.clone(), image.clone(), &ResourceLimits::default())
        .unwrap();
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.used_bytes(), 4);
    let cached = cache.get(&key).unwrap();
    assert_eq!(&*cached.rgba, &*image.rgba);
    assert_eq!((cached.width, cached.height), (1, 1));

    // Re-inserting the same key replaces rather than double-counting.
    cache
        .insert(key.clone(), image.clone(), &ResourceLimits::default())
        .unwrap();
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.used_bytes(), 4);

    // A second image that would push the total over the cap is rejected and the
    // cache is left untouched.
    let limits = ResourceLimits {
        total_bytes: 6,
        ..ResourceLimits::default()
    };
    let other = ResourceKey::sanitize("textures/other.png");
    let issue = cache.insert(other.clone(), image, &limits).unwrap_err();
    assert_eq!(issue.budget, Some(ResourceBudget::TotalBytes));
    assert_eq!(issue.kind, Some(ResourceKind::Image));
    assert_eq!(issue.actual, 8);
    assert_eq!(issue.limit, 6);
    assert!(cache.get(&other).is_none());
    assert_eq!(cache.used_bytes(), 4);
}
