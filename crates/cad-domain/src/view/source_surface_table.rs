
#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u64, kind: SourceSurfaceKind, name: &str) -> SourceSurface {
        SourceSurface {
            id,
            kind,
            name: name.into(),
            number: None,
            parent: None,
            class: Some("DBView3d".into()),
            is_3d: Some(matches!(kind, SourceSurfaceKind::View)),
            has_camera: matches!(kind, SourceSurfaceKind::View),
            source: "rvt".into(),
            restore: None,
            view: None,
        }
    }

    #[test]
    fn a_source_surface_table_round_trips_through_json() {
        let mut sheet = row(20, SourceSurfaceKind::Sheet, "Mechanical");
        sheet.number = Some("M100".into());
        sheet.is_3d = None;
        sheet.has_camera = false;
        let mut viewport = row(21, SourceSurfaceKind::Viewport, "1");
        viewport.parent = Some(20);
        viewport.is_3d = None;
        viewport.has_camera = false;
        let table = SourceSurfaceTable::from_rows(vec![
            row(10, SourceSurfaceKind::View, "3D Duct"),
            sheet,
            viewport,
        ])
        .expect("table");
        let json = table.to_json();
        let decoded = SourceSurfaceTable::from_json(&json).expect("decode");
        assert_eq!(decoded, table);
        assert_eq!(decoded.resolve(20).unwrap().number.as_deref(), Some("M100"));
        assert_eq!(decoded.resolve(21).unwrap().parent, Some(20));
    }

    #[test]
    fn a_viewport_is_never_a_camera_view_and_a_sheet_needs_its_number() {
        let mut viewport = row(21, SourceSurfaceKind::Viewport, "1");
        viewport.has_camera = true;
        assert!(viewport.validate().is_err());
        let mut sheet = row(20, SourceSurfaceKind::Sheet, "Mechanical");
        sheet.is_3d = None;
        sheet.has_camera = false;
        assert!(sheet.validate().is_err());
        sheet.number = Some("M100".into());
        sheet.validate().expect("numbered sheet");
    }

    #[test]
    fn a_minor_58_row_without_the_view_field_decodes_as_no_derived_camera() {
        let mut json = row(10, SourceSurfaceKind::View, "3D Duct").to_json();
        json.as_object_mut().expect("object").remove("view");
        let decoded = SourceSurface::from_json(&json).expect("pre-59 row");
        assert!(decoded.view.is_none());
    }

    #[test]
    fn duplicate_source_ids_and_unknown_fields_are_refused() {
        let rows = vec![
            row(10, SourceSurfaceKind::View, "A"),
            row(10, SourceSurfaceKind::View, "B"),
        ];
        assert!(SourceSurfaceTable::from_rows(rows).is_err());
        let mut json = row(10, SourceSurfaceKind::View, "A").to_json();
        json["future"] = Value::from(1);
        assert!(SourceSurface::from_json(&json).is_err());
    }

    fn derived() -> SourceSurfaceView {
        use crate::{Point3, ViewProjection};
        SourceSurfaceView {
            camera: ViewCamera {
                eye: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 10.0,
                },
                target: Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                up: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                projection: ViewProjection::Orthographic { scale: 0.01 },
            },
            work_plane: WorkPlane {
                origin: Point3 {
                    x: 1.0,
                    y: 2.0,
                    z: 0.0,
                },
                u: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                v: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
            },
        }
    }

    #[test]
    fn a_derived_view_round_trips_and_cannot_coexist_with_a_restore_link() {
        let mut plan = row(30, SourceSurfaceKind::View, "Level 1");
        plan.class = Some("DBViewPlan".into());
        plan.is_3d = Some(false);
        plan.has_camera = false;
        plan.view = Some(derived());
        let table = SourceSurfaceTable::from_rows(vec![plan]).expect("table");
        let decoded = SourceSurfaceTable::from_json(&table.to_json()).expect("decode");
        assert_eq!(decoded, table);
        assert!(matches!(
            decoded.resolve(30).unwrap().view.unwrap().camera.projection,
            crate::ViewProjection::Orthographic { .. }
        ));

        let mut both = row(31, SourceSurfaceKind::View, "Both");
        both.restore = Some("Named".into());
        both.view = Some(derived());
        assert!(both.validate().is_err());

        let mut sheet = row(32, SourceSurfaceKind::Sheet, "S");
        sheet.number = Some("A1".into());
        sheet.is_3d = None;
        sheet.has_camera = false;
        sheet.view = Some(derived());
        assert!(sheet.validate().is_err());
    }
}
