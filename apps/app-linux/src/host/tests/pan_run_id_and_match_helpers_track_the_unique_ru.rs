#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn pan_run_id_and_match_helpers_track_the_unique_run() {
    assert_eq!(
        parse_pan_run_id(r#""started run=1 rect=0,203,926,266 dur=8000""#),
        Some(1)
    );
    assert_eq!(
        parse_pan_run_id("started run=7 rect=0,203,1,1 dur=8000"),
        Some(7)
    );
    assert_eq!(parse_pan_run_id("no-element"), None);
    assert_eq!(parse_pan_run_id(r#""tiny-rect:1x1""#), None);

    let report = PanReport {
        run_id: 1,
        ..PanReport::default()
    };
    // No expected id yet: accept.
    assert!(pan_report_matches_run(None, &report));
    // Matching id: accept. A different id: reject (stale/foreign report).
    assert!(pan_report_matches_run(Some(1), &report));
    assert!(!pan_report_matches_run(Some(2), &report));
}
#[test]
pub(crate) fn process_exit_status_maps_a_driver_failure_to_non_zero() {
    // A default/manual run or a passing driver exits 0.
    assert_eq!(resolve_process_exit(None), 0);
    assert_eq!(resolve_process_exit(Some(0)), 0);
    // An explicit bounded failure must reach the OS, never be silently 0.
    assert_eq!(resolve_process_exit(Some(3)), 3);
}
#[test]
pub(crate) fn postload_pan_step_is_bounded_and_never_fakes_a_pass() {
    use PostloadPanAction as A;
    use PostloadPanPhase as P;
    // Waiting for the requested drawing: start, keep waiting, or bounded fail.
    assert_eq!(
        postload_pan_step(P::WaitingReady, true, false, false, false, false, false),
        A::StartGesture
    );
    assert_eq!(
        postload_pan_step(P::WaitingReady, false, false, false, false, false, false),
        A::None
    );
    assert_eq!(
        postload_pan_step(P::WaitingReady, false, false, false, false, true, false),
        A::Fail
    );
    // Gesture in flight: poll, begin final on completion, fail on a concurrent
    // resize or the overall bound.
    assert_eq!(
        postload_pan_step(P::Gesture, false, false, false, false, false, false),
        A::PollReport
    );
    assert_eq!(
        postload_pan_step(P::Gesture, false, true, false, false, false, false),
        A::BeginFinal
    );
    assert_eq!(
        postload_pan_step(P::Gesture, false, true, false, true, false, false),
        A::Fail
    );
    assert_eq!(
        postload_pan_step(P::Gesture, false, false, false, false, true, false),
        A::Fail
    );
    // Final wait: finish only on the final frame; otherwise bounded failure.
    assert_eq!(
        postload_pan_step(P::AwaitingFinal, false, false, true, false, false, false),
        A::Finish
    );
    assert_eq!(
        postload_pan_step(P::AwaitingFinal, false, false, false, false, false, true),
        A::Fail
    );
    assert_eq!(
        postload_pan_step(P::AwaitingFinal, false, false, false, true, false, false),
        A::Fail
    );
    // Terminal phases are inert.
    assert_eq!(
        postload_pan_step(P::Finished, true, true, true, true, true, true),
        A::None
    );
    assert_eq!(
        postload_pan_step(P::Failed, true, true, true, true, true, true),
        A::None
    );
}
#[test]
pub(crate) fn the_tick_geometry_uses_the_render_size_authority_not_the_gtk_allocation() {
    // Reported 5K/scale=2 Flatpak failure: a fractional CAD rect inside an
    // integral GTK allocation. The tick must hand the surface the same physical
    // size the render session allocates, not `allocation × scale`, or the
    // presenter refuses every frame and the CAD region stays transparent.
    let rect = cad_ui_core::layout::CadMetrics {
        x: 0.4,
        y: 0.6,
        width: 1925.6,
        height: 822.5,
        dpr: 2.0,
        sequence: 1,
    };
    let (logical, scale, dom, physical) = cad_render_geometry(Some(rect), 2);
    assert_eq!(logical, [1926.0, 824.0]);
    assert_eq!(scale, 2.0);
    // dpr == parent scale here, so CSS and GTK logical coincide; the converted
    // rect covers the fractional hole: floor(0.4/0.6) = 0, ceil(1926.0/823.1) =
    // 1926/824.
    assert_eq!(dom, Some((0.0, 0.0, 1926.0, 824.0)));
    // The covered rect is 1926x824 GTK logical = 3852x1648 device px (already
    // integers, so no further alignment is needed). An odd buffer would be a
    // fatal `wl_surface` error 2, not a per-frame failure.
    assert_eq!(physical, (3852, 1648));
    assert_eq!(
        cad_engine::render::render_target_size(logical, scale),
        physical,
        "the render target must be exactly the configured buffer size"
    );
    // No rect is an explicit wait (`0x0`), never a guessed size.
    assert_eq!(cad_render_geometry(None, 2).3, (0, 0));
    // A degenerate dpr is clamped here exactly as the render path uses it.
    let degenerate = cad_ui_core::layout::CadMetrics { dpr: 0.0, ..rect };
    assert_eq!(cad_render_geometry(Some(degenerate), 2).1, 0.1);
}
#[test]
pub(crate) fn scale_two_odd_cad_size_becomes_a_legal_wayland_buffer() {
    // 2026-11-12 real 5K run: dom 1981.6x822.6 at scale 2 -> 3963x1645, which
    // Mutter rejected as `invalid_size` for `buffer_scale` 2.
    let rect = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 174.8,
        width: 1981.6,
        height: 822.6,
        dpr: 2.0,
        sequence: 1,
    };
    let (logical, physical) = cad_surface_geometry(&rect, 2);
    // Cover rect: floor(174.8) = 174, ceil(1981.6) = 1982, ceil(174.8+822.6) =
    // 998 -> 824 tall, all device-integral at scale 2.
    assert_eq!(physical, (3964, 1648));
    assert_eq!(logical, [1982.0, 824.0]);
    assert_eq!(
        cad_engine::render::render_target_size(logical, 2.0),
        physical
    );
    let aligned = aligned_metrics(rect, logical);
    assert_eq!((aligned.width, aligned.height), (1982.0, 824.0));
    assert_eq!((aligned.x, aligned.y), (0.0, 174.8));
}
#[test]
pub(crate) fn webview_dpr_maps_css_to_device_geometry() {
    // 2026-11-12 real 5K host: devicePixelRatio 2.5, GDK scale 2, text scaling 1.25.
    let rect = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 174.8,
        width: 1981.6,
        height: 822.6,
        dpr: 2.5,
        sequence: 1,
    };
    assert!((css_to_gtk(2.5, 2) - 1.25).abs() < 1e-9);
    let (logical, scale, dom_gtk, physical) = cad_render_geometry(Some(rect), 2);
    assert_eq!(scale, 2.5);
    assert_eq!(physical, (4954, 2058));
    assert!((logical[0] - 1981.6).abs() < 1e-3);
    assert!((logical[1] - 823.2).abs() < 1e-3);
    assert_eq!(
        cad_engine::render::render_target_size(logical, scale),
        physical
    );
    // The hole is 218.5..1246.75 GTK-logical; the converted rect covers it
    // (floor 218, ceil 1247).
    let dom = dom_gtk.expect("converted rect");
    assert_eq!(dom, (0.0, 218.0, 2477.0, 1029.0));
    // Margins come from the same converted rect, so GTK's allocation is that
    // rect's size — never one pixel short (which failed the guard and presented
    // nothing).
    let margins = gtk_margins((2477.0, 1354.0), gtk_rect(&rect, 1.25));
    assert_eq!(
        margins,
        cad_ui_core::layout::ViewportInsets {
            top: 218,
            bottom: 107,
            start: 0,
            end: 0
        }
    );
    let allocated = 1354 - margins.top - margins.bottom;
    assert_eq!(allocated, 1029);
    assert_eq!(margins.top + allocated + margins.bottom, 1354);
    // The allocation covers the fractional hole (218.5..1246.75).
    assert!(margins.top as f32 <= 174.8_f32 * 1.25);
    assert!((margins.top + allocated) as f32 >= (174.8_f32 + 822.6) * 1.25);
}
#[test]
pub(crate) fn text_scaling_page_zoom_is_converted_not_treated_as_gtk_logical() {
    // Reproduced locally: text-scaling-factor 1.25 => dpr 1.25, GDK scale 1,
    // CSS rect 1482.4x541.8 in a 1853x1003 GTK container.
    let rect = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 174.8,
        width: 1482.4,
        height: 541.8,
        dpr: 1.25,
        sequence: 1,
    };
    let (logical, scale, dom_gtk, physical) = cad_render_geometry(Some(rect), 1);
    assert_eq!(scale, 1.25);
    // Covered rect: top floor(218.5) = 218, bottom ceil(895.75) = 896 -> 678
    // tall; width ceil(1853.00003 − ε) = 1853 (the epsilon keeps the f32-exact
    // value from gaining a pixel).
    assert_eq!(physical, (1853, 678));
    assert!((logical[0] - 1482.4).abs() < 1e-6);
    assert!((logical[1] - 542.4).abs() < 1e-6);
    assert_eq!(
        cad_engine::render::render_target_size(logical, scale),
        physical
    );
    let dom = dom_gtk.expect("converted rect");
    assert_eq!(dom, (0.0, 218.0, 1853.0, 678.0));
    // Margins from the converted rect: the allocation is exactly the converted
    // height 678 (the old scaled-CSS-inset path gave 676 and the drawing-area
    // guard then failed).
    let margins = gtk_margins((1853.0, 1003.0), gtk_rect(&rect, 1.25));
    assert_eq!(
        margins,
        cad_ui_core::layout::ViewportInsets {
            top: 218,
            bottom: 107,
            start: 0,
            end: 0
        }
    );
    let allocated = 1003 - margins.top - margins.bottom;
    assert_eq!(allocated, 678);
    // No gdk/dpr gap is the identity.
    assert!((css_to_gtk(2.0, 2) - 1.0).abs() < 1e-9);
    assert!((css_to_gtk(f64::NAN, 2) - 1.0).abs() < 1e-9);
}
#[test]
pub(crate) fn css_insets_use_the_css_viewport_not_the_gtk_container() {
    // The CSS viewport is the GTK container / ratio; using the GTK container
    // directly produced margins end=371 for a CAD rect that spans the viewport.
    use cad_ui_core::layout::{insets_from, CadMetrics};
    let rect = CadMetrics {
        x: 0.0,
        y: 174.8,
        width: 1482.4,
        height: 541.8,
        dpr: 1.25,
        sequence: 1,
    };
    let css = insets_from(&rect, 1482.4, 802.4);
    assert_eq!(
        css,
        cad_ui_core::layout::ViewportInsets {
            top: 175,
            bottom: 86,
            start: 0,
            end: 0
        }
    );
}
#[test]
pub(crate) fn gtk_margins_and_the_drawing_area_guard_agree_at_every_ratio() {
    // The margins and the frame path's drawing-area guard share one conversion:
    // the margins are the covered rect's integer size, the trailing inset absorbs
    // the remainder, so the GTK allocation equals that size (a 1 px shortfall
    // failed the guard and presented nothing), and the sum reproduces the
    // container exactly for a rect that fits.
    for ratio in [1.0_f64, 1.25, 1.5, 2.5] {
        for container in [(1853.0_f32, 1003.0_f32), (2477.0, 1354.0), (960.0, 600.0)] {
            for (x, y) in [(0.0_f32, 0.0_f32), (300.0, 174.8)] {
                for (w, h) in [(1482.4_f32, 541.8_f32), (1981.6, 822.6), (960.0, 480.0)] {
                    let metrics = cad_ui_core::layout::CadMetrics {
                        x,
                        y,
                        width: w,
                        height: h,
                        dpr: ratio as f32,
                        sequence: 1,
                    };
                    let gtk = gtk_rect(&metrics, ratio);
                    let margins = gtk_margins(container, gtk);
                    // The converted rect is integer-valued: the margins are it.
                    assert_eq!(gtk.0, gtk.0.floor(), "left is floored");
                    assert_eq!(gtk.1, gtk.1.floor(), "top is floored");
                    assert_eq!(gtk.2, gtk.2.floor(), "width is integral");
                    assert_eq!(gtk.3, gtk.3.floor(), "height is integral");
                    let width = gtk.2 as i32;
                    let height = gtk.3 as i32;
                    let close = |a: f32, b: f32| (a - b).abs() <= 1.0;
                    assert!(
                        close(margins.start as f32, gtk.0),
                        "x {ratio} {container:?}"
                    );
                    assert!(close(margins.top as f32, gtk.1), "y {ratio} {container:?}");
                    assert!(close(width as f32, gtk.2), "w {ratio} {container:?}");
                    assert!(close(height as f32, gtk.3), "h {ratio} {container:?}");
                    // A rect that does not fit the container is clamped at zero by
                    // the tracker before it is ever applied; only a fitting rect
                    // must reproduce the container exactly — and then the guard's
                    // deltas are exactly zero (one rounding, not two).
                    let fits = margins.start + width <= container.0.ceil() as i32
                        && margins.top + height <= container.1.ceil() as i32;
                    if fits {
                        assert_eq!(
                            margins.top + height + margins.bottom,
                            container.1.ceil() as i32,
                            "vertical margins must add up at {ratio} {container:?}"
                        );
                        assert_eq!(
                            margins.start + width + margins.end,
                            container.0.ceil() as i32,
                            "horizontal margins must add up at {ratio} {container:?}"
                        );
                        let allocated = (
                            container.0.ceil() as i32 - margins.start - margins.end,
                            container.1.ceil() as i32 - margins.top - margins.bottom,
                        );
                        assert_eq!(allocated, (width, height), "allocation is the rect");
                    }
                }
            }
        }
    }
}
#[test]
pub(crate) fn the_converted_rect_covers_the_fractional_dom_hole() {
    // Real 5K numbers: the hole is 218.5..1246.75 GTK-logical at ratio 1.25.
    let rect = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 174.8,
        width: 1981.6,
        height: 822.6,
        dpr: 2.5,
        sequence: 1,
    };
    let gtk = gtk_rect(&rect, 1.25);
    assert_eq!(gtk, (0.0, 218.0, 2477.0, 1029.0));
    assert!(gtk.1 <= 174.8_f32 * 1.25, "leading edge covers the hole");
    assert!(
        gtk.1 + gtk.3 >= (174.8_f32 + 822.6) * 1.25,
        "trailing edge covers the hole"
    );
    let margins = gtk_margins((2477.0, 1354.0), gtk);
    assert_eq!(margins.top + gtk.3 as i32 + margins.bottom, 1354);
    // f32-exact sizes must not gain a pixel from the cover rounding.
    let exact = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 0.0,
        width: 1981.6,
        height: 822.6,
        dpr: 2.5,
        sequence: 1,
    };
    assert_eq!(gtk_rect(&exact, 1.25).2, 2477.0);
    let exact_local = cad_ui_core::layout::CadMetrics {
        x: 0.0,
        y: 0.0,
        width: 1482.4,
        height: 541.8,
        dpr: 1.25,
        sequence: 1,
    };
    assert_eq!(gtk_rect(&exact_local, 1.25).2, 1853.0);
}
#[test]
pub(crate) fn layout_revalidates_when_the_container_bounds_change_without_a_new_sequence() {
    let a = (960.0_f32, 553.0_f32);
    let b = (1200.0_f32, 800.0_f32);
    // First decision: no prior bounds -> re-validate (never a strict accept
    // against unknown/zero bounds).
    assert!(layout_needs_revalidate(false, None, a));
    // A generation change always re-validates.
    assert!(layout_needs_revalidate(true, Some(a), a));
    // The container resized under an unchanged DOM rect (no new sequence):
    // still re-validate, so the cached rect is re-checked against the new
    // container instead of replaying stale insets.
    assert!(layout_needs_revalidate(false, Some(a), b));
    // Same container + same generation: a strict `accept` (which rejects a
    // stale sequence and therefore does not re-apply/re-flood).
    assert!(!layout_needs_revalidate(false, Some(a), a));
}
