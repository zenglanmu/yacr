
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_opaque_ui_pixel_replaces_the_cad_pixel_and_transparency_keeps_it() {
        let cad = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![10, 20, 30, 255, 40, 50, 60, 255],
        };
        let ui = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![200, 100, 50, 255, 0, 0, 0, 0],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        assert_eq!(&out.pixels[0..4], &[200, 100, 50, 255]);
        assert_eq!(&out.pixels[4..8], &[40, 50, 60, 255]);
    }

    #[test]
    fn a_half_transparent_ui_pixel_is_source_over() {
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![0, 0, 0, 255],
        };
        let ui = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![255, 255, 255, 128],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        // round(255*128/255) = 128
        assert_eq!(out.pixels[0], 128);
        assert_eq!(out.pixels[3], 255);
    }

    #[test]
    fn the_webview_keeps_its_size_and_the_cad_is_placed_at_its_origin() {
        let ui = RgbaImage {
            width: 2,
            height: 1,
            pixels: vec![0, 0, 0, 0, 9, 8, 7, 255],
        };
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![10, 20, 30, 255],
        };
        let out = composite_over(&ui, &cad, (0, 0));
        assert_eq!((out.width, out.height), (2, 1), "the WebView is the canvas");
        assert_eq!(&out.pixels[0..4], &[10, 20, 30, 255], "CAD shows through");
        assert_eq!(&out.pixels[4..8], &[9, 8, 7, 255], "UI stays outside CAD");
    }

    #[test]
    fn a_nonzero_dom_rect_places_the_cad_below_the_ribbon() {
        let ui = RgbaImage {
            width: 2,
            height: 2,
            pixels: vec![1, 2, 3, 255, 1, 2, 3, 255, 0, 0, 0, 0, 9, 8, 7, 255],
        };
        let cad = RgbaImage {
            width: 1,
            height: 1,
            pixels: vec![10, 20, 30, 255],
        };
        let out = composite_over(&ui, &cad, (0, 1));
        assert_eq!(&out.pixels[0..4], &[1, 2, 3, 255], "ribbon stays UI");
        assert_eq!(&out.pixels[4..8], &[1, 2, 3, 255], "ribbon stays UI");
        assert_eq!(&out.pixels[8..12], &[10, 20, 30, 255], "CAD at its rect");
        assert_eq!(&out.pixels[12..16], &[9, 8, 7, 255], "UI beside CAD");
    }

    #[test]
    fn a_settled_page_is_identical_pixels_and_a_reveal_is_never_mistaken_for_it() {
        let base = RgbaImage {
            width: 4,
            height: 1,
            pixels: vec![
                10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 0, 0, 0, 0,
            ],
        };
        assert_eq!(changed_fraction(&base, &base.clone()), 0.0);
        // One pixel below the tolerance (a re-encode/jitter difference) does not
        // count as a change; one pixel above it does.
        let mut jitter = base.clone();
        jitter.pixels[0] = 12;
        assert_eq!(changed_fraction(&base, &jitter), 0.0);
        let mut shifted = base.clone();
        shifted.pixels[0] = 40;
        assert!((changed_fraction(&base, &shifted) - 0.25).abs() < 1e-9);
        // A different size is a full difference, never a silent pass.
        let resized = RgbaImage {
            width: 2,
            height: 2,
            pixels: base.pixels.clone(),
        };
        assert_eq!(changed_fraction(&base, &resized), 1.0);
    }

    #[test]
    fn the_capture_snapshots_only_a_settled_page_and_a_stall_refuses() {
        // Source-level ordering contract (the GTK/WebKit half needs a live
        // window): a snapshot for the report must come from the settled path,
        // that path must force a paint before it trusts the image, and a page
        // that never settles must end in the stable `fullCapture.snapshot_stalled`
        // refusal instead of a stale composite.
        // The production half was split across `capture.rs` + `paint_wait.rs`
        // to stay inside the file-size gate; scan both, never this test chunk.
        let source = concat!(
            include_str!("capture.rs"),
            "\n",
            include_str!("paint_wait.rs")
        );
        let gate = source
            .find("fn snapshot_settled_ui(")
            .expect("the settled-snapshot gate is missing");
        let gate_body = &source[gate..];
        for token in [
            "wait_for_paint(&webview, PAINT_WAIT_MS)",
            "window.present()",
            "pump_main_loop(SETTLE_STEP_MS)",
            "changed_fraction(&previous, &next)",
            "fullCapture.snapshot_stalled",
        ] {
            assert!(
                gate_body.contains(token),
                "the settled-snapshot gate is missing {token}"
            );
        }
        // Both public capture entry points must use the settled path. `source`
        // is exactly the production half (the test module lives in this chunk,
        // which is not part of the scanned text).
        let production = source;
        assert_eq!(
            production
                .matches("let ui = snapshot_settled_ui()?;")
                .count(),
            2,
            "both capture entry points must snapshot through the settled gate"
        );
        assert!(
            !production.contains("snapshot_visible_rgba()?"),
            "every reported image must come from the settled path"
        );
    }
}
