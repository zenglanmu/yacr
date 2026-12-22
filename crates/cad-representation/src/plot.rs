//! Pure plot-layout planning: map a paper-space sheet onto a pixel canvas.
//!
//! This module has no GPU, no window and no database dependency at call time.
//! It takes the physical sheet described by a
//! [`cad_db::PlotSettingsRecord`], the margins, rotation, the plot scale and a
//! requested output size, and produces a [`PlotPage`]: the pixel canvas plus the
//! affine transform that maps a paper-space point (in millimetres) onto that
//! canvas.
//!
//! The paper-space geometry itself comes from
//! [`crate::layout::build_paper_space`], which already applies each viewport's
//! model→paper transform (for example 1:100). This planner therefore does the
//! *second* half of the job: paper millimetres → pixels, honouring the sheet
//! size, margins, rotation and a plot scale that zooms the sheet content.
//!
//! The split is deliberate: the viewport scale is a property of the drawing
//! (stored per viewport), while the plot scale is a property of the output
//! request. Keeping them separate means a 1:100 viewport plots correctly whether
//! the requested page is a 300 dpi A4 or a 150 dpi A3.

#![allow(unused_imports, unused_macros)]
use cad_db::{PlotPaperUnits, PlotRotation, PlotSettingsRecord};
use cad_domain::{CadError, CadResult, Point3};

use crate::layout::{viewport_transform, ViewportState, ViewportTransform};

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::{PlotMargins, PlotPaperUnits, PlotProvenance, PlotSettingsRecord, PlotType};
    use cad_domain::{LayoutId, Transform3};

    fn a4(rotation: PlotRotation, margins: PlotMargins) -> PlotSettingsRecord {
        PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A4_(210.00_x_297.00_MM)".into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins,
            rotation,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: PlotProvenance::Imported,
        }
    }

    #[test]
    fn a4_at_300_dpi_has_the_expected_canvas() {
        let record = a4(PlotRotation::None, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        // 210 mm = 8.2677 in * 300 = 2480 px; 297 mm = 11.6929 in * 300 = 3508 px.
        assert_eq!(page.width, 2480);
        assert_eq!(page.height, 3508);
        assert!((page.dpi - 300.0).abs() < 1e-9);
        assert!((page.pixels_per_mm - 300.0 / 25.4).abs() < 1e-12);
        assert_eq!(page.rotation_degrees, 0.0);
        assert_eq!(page.printable_mm, (210.0, 297.0));
    }

    #[test]
    fn a4_rotation_90_swaps_the_canvas() {
        let record = a4(PlotRotation::Degrees90, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        // 297 mm across → 3508 px wide; 210 mm down → 2480 px high.
        assert_eq!(page.width, 3508);
        assert_eq!(page.height, 2480);
        assert_eq!(page.rotation_degrees, 90.0);
    }

    #[test]
    fn a4_rotation_90_maps_corners_correctly() {
        let record = a4(PlotRotation::Degrees90, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(72.0)).unwrap();
        // Paper is y-up; the canvas is y-down. A counter-clockwise 90° rotation
        // of the portrait sheet into a landscape canvas sends the paper's
        // bottom-left origin (0,0) to the canvas's bottom-right corner and the
        // paper's top-right (210,297) to the canvas's top-left corner.
        let (x, y) = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!((x - page.width as f64).abs() < 1.0, "x={x}");
        assert!((y - page.height as f64).abs() < 1.0, "y={y}");
        let (x, y) = page.map_paper_point(Point3 {
            x: 210.0,
            y: 297.0,
            z: 0.0,
        });
        assert!(x.abs() < 1.0, "x={x}");
        assert!(y.abs() < 1.0, "y={y}");
        // The sheet centre maps to the canvas centre at any rotation.
        let (cx, cy) = page.map_paper_point(Point3 {
            x: 105.0,
            y: 148.5,
            z: 0.0,
        });
        assert!((cx - page.width as f64 / 2.0).abs() < 1.0, "cx={cx}");
        assert!((cy - page.height as f64 / 2.0).abs() < 1.0, "cy={cy}");
    }

    #[test]
    fn a4_rotation_180_keeps_the_sheet_size_and_turns_content_half_way_round() {
        let record = a4(PlotRotation::Degrees180, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        // A half turn keeps portrait A4 at 210 x 297 mm: 2480 x 3508 px.
        assert_eq!((page.width, page.height), (2480, 3508));
        assert_eq!(page.rotation_degrees, 180.0);
        // Bottom-left goes to top-right and top-right to bottom-left (y-down
        // canvas).
        let (x, y) = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!((x - page.width as f64).abs() < 1.0, "x={x}");
        assert!(y.abs() < 1.0, "y={y}");
        let (x, y) = page.map_paper_point(Point3 {
            x: 210.0,
            y: 297.0,
            z: 0.0,
        });
        assert!(x.abs() < 1.0, "x={x}");
        assert!((y - page.height as f64).abs() < 1.0, "y={y}");
        let (cx, cy) = page.map_paper_point(Point3 {
            x: 105.0,
            y: 148.5,
            z: 0.0,
        });
        assert!((cx - page.width as f64 / 2.0).abs() < 1.0, "cx={cx}");
        assert!((cy - page.height as f64 / 2.0).abs() < 1.0, "cy={cy}");
    }

    #[test]
    fn a4_rotation_270_swaps_the_canvas_and_turns_content_clockwise() {
        let record = a4(PlotRotation::Degrees270, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        // 270° is the landscape canvas like 90°, but the content turns the
        // other way: paper bottom-left (0,0) lands at the canvas top-left.
        assert_eq!((page.width, page.height), (3508, 2480));
        assert_eq!(page.rotation_degrees, 270.0);
        let (x, y) = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!(x.abs() < 1.0, "x={x}");
        assert!(y.abs() < 1.0, "y={y}");
        let (x, y) = page.map_paper_point(Point3 {
            x: 210.0,
            y: 297.0,
            z: 0.0,
        });
        assert!((x - page.width as f64).abs() < 1.0, "x={x}");
        assert!((y - page.height as f64).abs() < 1.0, "y={y}");
        // The 270° frame is the 90° frame rotated half a turn: every paper
        // point lands at the opposite corner of the same landscape canvas.
        let (x90, y90) = plan_plot(
            &a4(PlotRotation::Degrees90, PlotMargins::default()),
            PlotScale::ONE_TO_ONE,
            PlotTarget::Dpi(300.0),
        )
        .unwrap()
        .map_paper_point(Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        });
        let (x270, y270) = page.map_paper_point(Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        });
        assert!(
            (x270 - (page.width as f64 - x90)).abs() < 1.0,
            "x270={x270}, x90={x90}"
        );
        assert!(
            (y270 - (page.height as f64 - y90)).abs() < 1.0,
            "y270={y270}, y90={y90}"
        );
    }

    #[test]
    fn rotation_zero_keeps_the_paper_y_axis_flipped_into_the_y_down_canvas() {
        let record = a4(PlotRotation::None, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        assert_eq!((page.width, page.height), (2480, 3508));
        assert_eq!(page.rotation_degrees, 0.0);
        // Paper is y-up: its bottom-left origin is the canvas bottom-left
        // (y-down row height), and its top-right is the canvas top-right.
        let (x, y) = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!(x.abs() < 1.0, "x={x}");
        assert!((y - page.height as f64).abs() < 1.0, "y={y}");
        let (x, y) = page.map_paper_point(Point3 {
            x: 210.0,
            y: 297.0,
            z: 0.0,
        });
        assert!((x - page.width as f64).abs() < 1.0, "x={x}");
        assert!(y.abs() < 1.0, "y={y}");
        let (low_x, low_y) = page.map_paper_point(Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        });
        let (high_x, high_y) = page.map_paper_point(Point3 {
            x: 10.0,
            y: 40.0,
            z: 0.0,
        });
        // Increasing paper y moves *up* the page: smaller canvas row.
        assert!((low_x - high_x).abs() < 1e-6);
        assert!(high_y < low_y, "low_y={low_y}, high_y={high_y}");
    }

    #[test]
    fn margins_are_excluded_from_the_printable_area() {
        // 10 mm margins all round: printable 190 x 277 mm.
        let record = a4(PlotRotation::None, PlotMargins::uniform(10.0));
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(254.0)).unwrap();
        assert_eq!(page.printable_mm, (190.0, 277.0));
        // At exactly 10 px/mm the printable area is 1900 x 2770.
        assert!((page.pixels_per_mm - 10.0).abs() < 1e-9);
        // The canvas is the printable region itself (the unprintable border is
        // not part of the output), so 190 x 277 mm at 10 px/mm.
        assert_eq!(page.width, 1900);
        assert_eq!(page.height, 2770);
    }

    #[test]
    fn one_to_one_hundred_scale_shrinks_content_by_one_hundred() {
        let record = a4(PlotRotation::None, PlotMargins::default());
        let scale = PlotScale {
            numerator: 1.0,
            denominator: 100.0,
        };
        let page = plan_plot(&record, scale, PlotTarget::Dpi(100.0)).unwrap();
        // The full sheet is drawn at 1/100, so it occupies 2.1 x 2.97 mm on the
        // canvas; at ~3.937 px/mm the canvas is ~8 x 12 px.
        let ppm = 100.0 / 25.4;
        assert!((page.pixels_per_mm - ppm).abs() < 1e-9);
        assert_eq!(page.width, (210.0 / 100.0 * ppm).round() as u32);
        assert_eq!(page.height, (297.0 / 100.0 * ppm).round() as u32);
        // Two paper points 1000 mm apart are 10 paper mm apart after the 1:100
        // scale, so the pixel distance is 10 * ppm.
        let a = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        let b = page.map_paper_point(Point3 {
            x: 1000.0,
            y: 0.0,
            z: 0.0,
        });
        assert!(((b.0 - a.0) - 10.0 * ppm).abs() < 1e-6, "dx={}", b.0 - a.0);
    }

    #[test]
    fn one_to_one_hundred_viewport_maps_a_model_point_to_the_expected_pixel() {
        // A 1:100 viewport: paper 0.01 per model unit. A model span of 1000
        // units is 10 paper mm, independent of the canvas DPI.
        let record = a4(PlotRotation::None, PlotMargins::default());
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(254.0)).unwrap();
        let viewport = crate::layout::ViewportTransform {
            paper_clip: crate::layout::PaperClip::rect([0.0, 0.0], [100.0, 50.0]),
            paper_corners: [
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 100.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 100.0,
                    y: 50.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 50.0,
                    z: 0.0,
                },
            ],
            paper_center: [50.0, 25.0],
            paper_half: [50.0, 25.0],
            model_anchor: Point3 {
                x: 10.0,
                y: 20.0,
                z: 0.0,
            },
            paper_per_model: 0.01,
            to_paper: {
                let mut m = Transform3::identity().matrix;
                m[0][0] = 0.01;
                m[1][1] = 0.01;
                m[0][3] = 50.0 - 0.01 * 10.0;
                m[1][3] = 25.0 - 0.01 * 20.0;
                Transform3 { matrix: m }
            },
            to_model: Transform3::identity(),
        };
        let origin = page
            .map_model_point(
                &viewport,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
            )
            .unwrap();
        let thousand = page
            .map_model_point(
                &viewport,
                Point3 {
                    x: 1000.0,
                    y: 0.0,
                    z: 0.0,
                },
            )
            .unwrap();
        let expected = 10.0 * page.pixels_per_mm; // 10 paper mm at 254 dpi (10 px/mm)
        assert!(((thousand.0 - origin.0) - expected).abs() < 1e-6);
        assert!((thousand.1 - origin.1).abs() < 1e-6);
    }

    #[test]
    fn pixels_target_fits_and_centres_the_sheet() {
        let record = a4(PlotRotation::None, PlotMargins::default());
        let page = plan_plot(
            &record,
            PlotScale::ONE_TO_ONE,
            PlotTarget::Pixels {
                width: 1000,
                height: 1000,
            },
        )
        .unwrap();
        assert_eq!((page.width, page.height), (1000, 1000));
        // A4 is portrait, so the fit is limited by height: 1000 / 297 px/mm.
        let ppm = 1000.0 / 297.0;
        assert!((page.pixels_per_mm - ppm).abs() < 1e-9);
        // The sheet is centred horizontally: its left edge is at (1000 - 210*ppm)/2.
        let (x, _) = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        assert!((x - (1000.0 - 210.0 * ppm) / 2.0).abs() < 1e-6, "x={x}");
    }

    #[test]
    fn zero_margins_that_leave_no_area_are_rejected() {
        let record = a4(PlotRotation::None, PlotMargins::uniform(200.0));
        assert!(matches!(
            plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)),
            Err(CadError::InvalidInput(_))
        ));
    }

    #[test]
    fn pixel_paper_units_are_rejected_without_a_dpi() {
        let mut record = a4(PlotRotation::None, PlotMargins::default());
        record.paper_units = PlotPaperUnits::Pixels;
        assert!(matches!(
            plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)),
            Err(CadError::Unsupported(_))
        ));
    }

    #[test]
    fn inch_paper_is_converted_to_millimetres() {
        let mut record = a4(PlotRotation::None, PlotMargins::default());
        record.paper_units = PlotPaperUnits::Inches;
        record.paper_width = 8.5;
        record.paper_height = 11.0;
        let page = plan_plot(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(300.0)).unwrap();
        // 8.5 in * 25.4 = 215.9 mm; 11 in = 279.4 mm; at 300 dpi = 2550 x 3300.
        assert_eq!(page.printable_mm.0.round(), 216.0);
        assert_eq!(page.printable_mm.1.round(), 279.0);
        assert_eq!((page.width, page.height), (2550, 3300));
    }

    #[test]
    fn a_missing_layout_defaults_to_an_explicit_a4_page() {
        let db = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1))
            .finish()
            .unwrap();
        // No layout inserted, but the default resolver still works by id and
        // marks the provenance.
        let record = db.plot_settings_for(LayoutId(42));
        assert!(matches!(
            record.provenance,
            PlotProvenance::DefaultPage { .. }
        ));
        let page = plan_plot_for_record(&record, PlotTarget::Dpi(300.0)).unwrap();
        assert_eq!((page.width, page.height), (2480, 3508));
    }

    #[test]
    fn arbitrary_rotation_is_supported() {
        let record = a4(PlotRotation::None, PlotMargins::default());
        // 45°: the paper x-axis unit direction is (cos45, -sin45) in the y-down
        // canvas, so one paper mm moves by ~0.707 px_per_mm in both axes.
        let page =
            plan_plot_rotated(&record, PlotScale::ONE_TO_ONE, PlotTarget::Dpi(72.0), 45.0).unwrap();
        assert_eq!(page.rotation_degrees, 45.0_f64);
        let a = page.map_paper_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        });
        let b = page.map_paper_point(Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        });
        let expected = std::f64::consts::FRAC_1_SQRT_2 * page.pixels_per_mm;
        assert!((b.0 - a.0 - expected).abs() < 1e-6, "dx={}", b.0 - a.0);
        assert!((b.1 - a.1 + expected).abs() < 1e-6, "dy={}", b.1 - a.1);
        assert!(page.width > 0 && page.height > 0);
        assert!(page.paper_to_pixel.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn rotation_is_normalized_into_range() {
        assert_eq!(normalize_degrees(-90.0), 270.0);
        assert_eq!(normalize_degrees(450.0), 90.0);
        assert_eq!(normalize_degrees(360.0), 0.0);
    }
}
mod mm_per_inch;
pub use mm_per_inch::{
    describe, layout_plot_scale, map_model_through_stored_viewport, map_model_through_viewport,
    normalize_degrees, plan_plot, plan_plot_for_record, plan_plot_rotated, rotation_degrees,
    to_millimetres, PlotPage, PlotScale, PlotTarget, MM_PER_INCH,
};
