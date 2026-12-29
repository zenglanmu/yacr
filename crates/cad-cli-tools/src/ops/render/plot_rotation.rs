
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// The raster plot's paper→renderer transform is the same quarter-turn map
    /// the vector writers use: paper stays y-up in renderer space, so each
    /// rotation sends the A4 corners to the expected y-up pixel corners, and
    /// the result JSON reports the exact stored degrees.
    #[test]
    fn plot_rotation_quarter_turns_map_paper_to_render_and_report_degrees() {
        let db = synthetic_plot_database();
        let layout = db.layouts().next().expect("synthetic layout");
        let base = db.plot_settings_for(layout.id);
        // A4 at 254 dpi is exactly 10 px/mm: portrait 2100 x 2970, landscape
        // 2970 x 2100. Expected corners are in y-up renderer space.
        let cases = [
            (
                cad_db::PlotRotation::None,
                (2100.0, 2970.0),
                (0.0, 0.0),
                (2100.0, 2970.0),
                0.0,
            ),
            (
                cad_db::PlotRotation::Degrees90,
                (2970.0, 2100.0),
                (2970.0, 0.0),
                (0.0, 2100.0),
                90.0,
            ),
            (
                cad_db::PlotRotation::Degrees180,
                (2100.0, 2970.0),
                (2100.0, 2970.0),
                (0.0, 0.0),
                180.0,
            ),
            (
                cad_db::PlotRotation::Degrees270,
                (2970.0, 2100.0),
                (0.0, 2100.0),
                (2970.0, 0.0),
                270.0,
            ),
        ];
        for (rotation, canvas, origin, top_right, degrees) in cases {
            let mut record = base.clone();
            record.rotation = rotation;
            let page = cad_representation::plan_plot_for_record(
                &record,
                cad_representation::PlotTarget::Dpi(254.0),
            )
            .unwrap();
            assert_eq!(
                (page.width as f64, page.height as f64),
                canvas,
                "{rotation:?} canvas"
            );
            let transform = paper_to_render_transform(&page);
            let map = |x: f64, y: f64| {
                let m = transform.matrix;
                (
                    m[0][0] * x + m[0][1] * y + m[0][3],
                    m[1][0] * x + m[1][1] * y + m[1][3],
                )
            };
            let (x, y) = map(0.0, 0.0);
            assert!(
                (x - origin.0).abs() < 0.01 && (y - origin.1).abs() < 0.01,
                "{rotation:?} origin: ({x}, {y}) != {origin:?}"
            );
            let (x, y) = map(210.0, 297.0);
            assert!(
                (x - top_right.0).abs() < 0.01 && (y - top_right.1).abs() < 0.01,
                "{rotation:?} top-right: ({x}, {y}) != {top_right:?}"
            );
            let json = paper_json(&record, &page);
            assert_eq!(json["rotation_degrees"], degrees);
            assert_eq!(json["width"], 210.0);
            assert_eq!(json["height"], 297.0);
        }
    }
}
