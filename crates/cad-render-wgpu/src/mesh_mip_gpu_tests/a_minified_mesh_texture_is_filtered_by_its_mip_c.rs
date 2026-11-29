#![allow(unused_imports, unused_macros)]
use super::*;

/// The regression fence for the reported defect: noise sampled at a 64×
/// minification must land on its footprint average **with** the uploaded mip
/// chain, and must not without it.
///
/// Both runs use the renderer's production sampler
/// (`Renderer::mesh_sampler`) and differ in exactly one thing: the texture's
/// `mip_level_count`. Noise is the honest fixture here — a periodic pattern is
/// averaged exactly by a driver's anisotropic taps, so it cannot show what a
/// missing mip level costs.
#[test]
pub(crate) fn a_minified_mesh_texture_is_filtered_by_its_mip_chain() {
    let Some(gpu) = gpu_or_skip("mip chain minification") else {
        return;
    };
    let renderer = init(&gpu);
    let sampler = renderer
        .mesh_sampler()
        .expect("an initialized renderer owns the mesh sampler");
    let (pattern, linear_mean) = noise_pattern(MIP_TEXTURE_SIZE);
    // The footprint average of black/white noise is its linear mean, encoded the
    // way an `Rgba8UnormSrgb` target stores it.
    let expected = srgb_byte(linear_mean) as u8;

    let mipped = sample_minified(&gpu, sampler, &pattern, Some(MipRole::SrgbColour));
    let one_level = sample_minified(&gpu, sampler, &pattern, None);

    let mipped_deviation = mean_deviation(&mipped, expected);
    let one_level_deviation = mean_deviation(&one_level, expected);
    eprintln!(
        "[mesh-pbr-gpu] mip chain: {factor:.0}x minification, expected grey \
         {expected}, mip mean deviation {mipped_deviation:.1}, one-level mean \
         deviation {one_level_deviation:.1}",
        factor = f64::from(MIP_TEXTURE_SIZE / MIP_TARGET_SIZE),
    );

    assert!(
        mipped_deviation < 6.0,
        "the mip path must sample the footprint average (grey {expected}), \
         got mean deviation {mipped_deviation:.1}"
    );
    assert!(
        one_level_deviation > 10.0,
        "the one-level texture must alias at this minification (this is the \
         defect the mip chain fixes), got mean deviation \
         {one_level_deviation:.1}"
    );
    assert!(
        one_level_deviation > mipped_deviation * 3.0,
        "the mip chain must remove measurably more aliasing than level 0 alone: \
         mip {mipped_deviation:.1} vs one-level {one_level_deviation:.1}"
    );
}
#[test]
pub(crate) fn the_mesh_texture_upload_reports_every_mip_level() {
    let Some(gpu) = gpu_or_skip("mesh texture mip accounting") else {
        return;
    };
    let mut renderer = init(&gpu);
    let mut batch = pbr_quad([0.0, 0.0, 1.0], unit_uvs(), scalar(0.0, 0.5, [0.0; 3]));
    batch.texture = Some(ResourceKey(BASE_KEY.to_owned()));
    renderer
        .prepare_upload_batches(std::slice::from_ref(&batch))
        .and_then(|staged| renderer.commit_upload(staged, 0))
        .expect("commit the PBR scene");

    let mut cache = DecodedImageCache::new();
    let side = 256u32;
    cache
        .insert(
            ResourceKey(BASE_KEY.to_owned()),
            DecodedImage {
                width: side,
                height: side,
                rgba: Arc::from(checkerboard(side, 4).as_slice()),
            },
            &ResourceLimits::default(),
        )
        .expect("the fixture texture fits the resource budget");
    let report = renderer
        .upload_mesh_textures(&[ResourceKey(BASE_KEY.to_owned())], &cache)
        .expect("upload the mesh texture");

    let level_zero = u64::from(side) * u64::from(side) * 4;
    let chain = mipped_rgba8_bytes(side, side);
    eprintln!(
        "[mesh-pbr-gpu] mip accounting: report.bytes={}, level 0={level_zero}, chain={chain}",
        report.bytes
    );
    assert!(
        report.bytes >= chain,
        "the report must count every level, not just level 0: {} vs chain {chain}",
        report.bytes
    );
    assert!(
        report.bytes > level_zero + level_zero / 4,
        "a mip-chained upload must be ~1/3 larger than level 0 alone: \
         {} vs {level_zero}",
        report.bytes
    );
}
