
/// Turn camera-bearing 3D source views into real Yacr named views.
///
/// The source camera's eye/target/up are real (converted to metres). `rvt`
/// 0.29.0 exposes only `m_projMethodType`/`m_projDist`, not a field of view, so
/// the created camera uses the documented default 45° vertical FOV; the caller
/// records that fact in a diagnostic. `saved_2d_camera` is a fitted top view
/// used only when switching back to plan, not a claim about the Revit view.
/// A camera that fails validation is skipped and counted, never approximated.
pub fn named_views(
    cameras: &[SourceViewCamera],
    bounds: Option<(Point3, Point3)>,
) -> Result<(cad_domain::NamedViewTable, Vec<u64>), String> {
    use cad_domain::{NamedView, NamedViewTable, ViewCamera, ViewProjection, WorkPlane};

    let (min, max) = bounds.unwrap_or((
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 10.0,
        },
    ));
    let center_x = (min.x + max.x) * 0.5;
    let center_y = (min.y + max.y) * 0.5;
    let extent = (max.x - min.x).max(max.y - min.y).max(1.0);
    let plan = ViewCamera {
        eye: Point3 {
            x: center_x,
            y: center_y,
            z: max.z + extent * 0.1,
        },
        target: Point3 {
            x: center_x,
            y: center_y,
            z: min.z,
        },
        up: Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        projection: ViewProjection::Orthographic {
            scale: extent / 800.0,
        },
    };
    let work_plane = WorkPlane {
        origin: Point3 {
            x: 0.0,
            y: 0.0,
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
    };
    let mut table = NamedViewTable::new();
    let mut skipped = Vec::new();
    for camera in cameras {
        let view = NamedView {
            name: camera.name.clone(),
            camera: ViewCamera {
                eye: camera.eye,
                target: camera.target,
                up: camera.up,
                projection: ViewProjection::Perspective {
                    vertical_fov_radians: std::f64::consts::FRAC_PI_4,
                },
            },
            is_3d: true,
            saved_2d_camera: plan,
            work_plane,
            space: cad_domain::SpaceId::Model,
            view_range: None,
            // An imported source view has no session visibility row; the
            // imported hidden set starts empty.
            hidden: None,
        };
        if view.validate().is_err() {
            skipped.push(camera.id);
            continue;
        }
        table.save(view).map_err(|error| format!("{error}"))?;
    }
    Ok((table, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rvt::research::views::{
        Camera, CropBox, CropSides, Sheet, View, ViewKind, ViewPlane, Viewer, Viewport,
    };

    fn view(id: u64, kind: ViewKind, name: &str, class: &str) -> View {
        View {
            id,
            class: class.into(),
            kind,
            name: name.into(),
            description: None,
            scale: None,
            plane: None,
            viewer: None,
            view_range: None,
            template_id: None,
            is_template: None,
            sheet_number: None,
        }
    }

    #[test]
    fn views_sheets_and_viewports_map_to_metadata_rows() {
        let mut catalog = ViewCatalog::default();
        let mut three_d = view(11, ViewKind::ThreeD, "3D Duct", "DBView3d");
        three_d.viewer = Some(Viewer {
            crop_center: None,
            crop: None,
            reflected: None,
            frame: None,
            camera: Some(Camera {
                eye: [0.0, 0.0, 10.0],
                target: Some([0.0, 0.0, 0.0]),
                up: [0.0, 1.0, 0.0],
                look: [0.0, 0.0, -1.0],
                projection_method: 1,
                projection_distance: 0.1,
            }),
        });
        let mut plan = view(10, ViewKind::Plan, "Level 1", "DBViewPlan");
        // `m_viewDir` points toward the viewer: +Z for a floor plan, so the
        // derived camera looks down (-Z) and its eye is above the target.
        plan.plane = Some(ViewPlane {
            origin: [1.0, 2.0, 3.0],
            right: [1.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
            look: [0.0, 0.0, 1.0],
        });
        plan.viewer = Some(Viewer {
            crop_center: Some([0.0, 0.0]),
            crop: Some(CropBox {
                x_min: -10.0,
                x_max: 10.0,
                y_min: -5.0,
                y_max: 5.0,
                z_min: 0.0,
                z_max: 3.0,
                active: CropSides {
                    x_min: true,
                    x_max: true,
                    y_min: true,
                    y_max: true,
                    z_min: true,
                    z_max: true,
                },
            }),
            reflected: None,
            frame: None,
            camera: None,
        });
        catalog.views.push(plan);
        catalog.views.push(three_d);
        let mut sheet = view(20, ViewKind::Sheet, "Mechanical", "DBViewSheet");
        sheet.sheet_number = Some("M100".into());
        catalog.views.push(sheet);
        catalog.sheets.push(Sheet {
            id: 20,
            number: "M100".into(),
            name: "Mechanical".into(),
            date: None,
            drawn_by: None,
            checked_by: None,
            designed_by: None,
            approved_by: None,
            issue_date: None,
            scheduled: None,
            viewport_ids: vec![21],
            revision_ids: Vec::new(),
            parameters: std::collections::BTreeMap::new(),
        });
        catalog.viewports.push(Viewport {
            id: 21,
            sheet_id: Some(20),
            view_id: Some(10),
            detail_number: "1".into(),
            offset: None,
            scale: None,
            orientation: None,
            label_origin: None,
            label_length: None,
            center: None,
            crop: None,
            title_visible: None,
            extension_line: None,
            title_family: None,
        });

        let mapped = map_catalog(&catalog).expect("map");
        assert_eq!(
            mapped.cameras.len(),
            1,
            "only the 3D view with a target restores"
        );
        assert_eq!(mapped.cameras[0].name, "RVT · 3D Duct");
        assert!((mapped.cameras[0].eye.z - 3.048).abs() < 1e-12);
        let table = &mapped.table;
        let rows = table.rows();
        assert_eq!(rows.len(), 4, "3 views/sheets + 1 viewport");
        let duct = table.resolve(11).expect("3d view");
        assert_eq!(duct.kind, SourceSurfaceKind::View);
        assert_eq!(duct.is_3d, Some(true));
        assert!(duct.has_camera);
        assert_eq!(duct.restore.as_deref(), Some("RVT · 3D Duct"));
        let plan = table.resolve(10).expect("plan view");
        assert_eq!(plan.is_3d, Some(false));
        assert!(!plan.has_camera);
        assert!(plan.restore.is_none());
        let derived = plan
            .view
            .expect("a plan with a plane and crop is restorable");
        match derived.camera.projection {
            cad_domain::ViewProjection::Orthographic { scale } => {
                assert!(scale.is_finite() && scale > 0.0);
            }
            _ => panic!("a derived source view is orthographic"),
        }
        // The view origin (1, 2, 3) ft is (0.3048, 0.6096, 0.9144) m; the crop
        // centre is 0, so the target is the origin.
        assert!((derived.camera.target.x - 0.3048).abs() < 1e-12);
        assert!((derived.camera.target.y - 0.6096).abs() < 1e-12);
        assert!((derived.camera.target.z - 0.9144).abs() < 1e-12);
        assert!((derived.work_plane.origin.z - 0.9144).abs() < 1e-12);
        assert!(
            derived.camera.eye.z > derived.camera.target.z,
            "a plan's camera eye is above the target (top view), not below it"
        );
        let sheet = table.resolve(20).expect("sheet");
        assert_eq!(sheet.kind, SourceSurfaceKind::Sheet);
        assert_eq!(sheet.number.as_deref(), Some("M100"));
        let viewport = table.resolve(21).expect("viewport");
        assert_eq!(viewport.kind, SourceSurfaceKind::Viewport);
        assert_eq!(viewport.parent, Some(20));
        assert_eq!(viewport.name, "1");

        let (named, skipped) = named_views(&mapped.cameras, None).expect("named views");
        assert!(skipped.is_empty());
        assert_eq!(named.len(), 1);
        let saved = named.resolve("RVT · 3D Duct").expect("named view");
        assert!(saved.is_3d);
        match saved.camera.projection {
            cad_domain::ViewProjection::Perspective {
                vertical_fov_radians,
            } => assert!((vertical_fov_radians - std::f64::consts::FRAC_PI_4).abs() < 1e-12),
            _ => panic!("a source 3D view must stay perspective"),
        }
    }
}
