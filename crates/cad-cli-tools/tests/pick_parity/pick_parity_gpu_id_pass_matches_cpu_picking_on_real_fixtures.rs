#![allow(unused_imports, unused_macros)]
use super::*;

/// Real-DWG parity between the GPU id pass and CPU picking.
///
/// `#[ignore]`d like the other real-DWG/real-GPU harnesses: run it explicitly
/// (see the module docs). It asserts nothing about a zero conflict count — a
/// conflict is reported, never hidden, and CPU picking stays the fallback by
/// design.
#[test]
#[ignore = "real DWG + real GPU parity harness; run explicitly"]
pub(crate) fn gpu_id_pass_matches_cpu_picking_on_real_fixtures() {
    let fixtures = fixture_paths();
    if fixtures.is_empty() {
        eprintln!("skipping: no DWG fixtures found (see fixtures/ or YACR_PICK_PARITY_DWGS)");
        return;
    }
    let gpu = match create_headless_gpu(BackendPreference::Auto) {
        Ok(gpu) => gpu,
        Err(error) => {
            eprintln!("skipping: no wgpu adapter: {error}");
            return;
        }
    };
    let (width, height) = (640u32, 480u32);
    let mut reports = Vec::new();
    for path in &fixtures {
        match run_fixture(path, &gpu, width, height) {
            Ok(parity) => {
                report(&parity);
                reports.push(parity);
            }
            Err(error) => eprintln!("skipping {}: {error}", path.display()),
        }
    }
    if reports.is_empty() {
        eprintln!("skipping: no fixture produced a comparable scene");
        return;
    }

    // Where both sides hit, they must agree far more often than not, and every
    // disagreement must be explainable as a ranking difference (both entities are
    // under the pixel, the two stages order them differently). A disagreement the
    // CPU cannot reproduce at all is *not* smoothed over: it is printed above and
    // fails here, so a real mis-pick can never pass silently. CPU picking stays
    // the fallback by design regardless.
    for parity in &reports {
        assert_eq!(
            parity.unexplained, 0,
            "{}: {} conflict(s) could not be reproduced by the CPU at all (see the report)",
            parity.path, parity.unexplained
        );
        // Where both sides hit, the GPU's entity must be reproducible by the CPU
        // at that pixel (either an exact match or a `ranking` disagreement). This
        // is the property the id pass actually has to satisfy; the exact-match
        // rate is printed above and is *not* asserted, because equal-depth ties
        // and tolerance ranking legitimately order the two stages differently.
        let mutual = parity.overall.agree + parity.overall.conflict;
        if mutual > 0 {
            let reproducible = parity.overall.agree
                + parity
                    .conflicts
                    .iter()
                    .filter(|conflict| conflict.kind == "ranking")
                    .count();
            let rate = reproducible as f64 / mutual as f64;
            assert!(
                rate >= 0.95,
                "{}: GPU entity reproducible by the CPU at only {rate:.3} of mutual-hit pixels",
                parity.path
            );
        }
    }
}
