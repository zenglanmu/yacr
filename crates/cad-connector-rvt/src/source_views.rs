//! RVT source view/sheet/viewport metadata -> the document source table.
//!
//! `rvt::research::views` exposes the project's own view tree. This adapter
//! records **identity only** (kind, name, sheet number, parent sheet id, class,
//! 3D flag and whether a camera was readable) in the source table. A 3D view
//! whose camera **and target** are readable additionally becomes a real Yacr
//! named view; its source row carries the name in `restore`, so the project
//! browser can dispatch the ordinary `VIEW RESTORE`. The source table itself
//! never stores a camera. The named-view projection uses a documented 45° FOV
//! default and a fitted plan fallback (`rvt` does not expose the source FOV).

use rvt::research::views::{ViewCatalog, ViewKind};

use cad_domain::{
    Point3, SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SOURCE_SURFACE_CAP,
};

/// Informational code: source rows were stored.
pub const DIAG_SOURCE_VIEWS_STORED: &str = "import.rvt.views.stored";
/// Informational code: `rvt` could not read the source view catalog.
pub const DIAG_SOURCE_VIEWS_UNAVAILABLE: &str = "import.rvt.views.unavailable";
/// Partial reason: the source catalog exceeded the source-row cap.
pub const DIAG_SOURCE_VIEWS_BUDGET: &str = "import.rvt.views.budget_exceeded";
/// Informational: camera-bearing source views were turned into Yacr named views.
pub const DIAG_SOURCE_VIEWS_NAMED: &str = "import.rvt.views.named";

const MAX_TEXT: usize = 256;

/// Sanitize one source string: drop control characters and cap the length.
fn text(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_TEXT)
        .collect()
}

fn named(value: &str, fallback: impl FnOnce() -> String) -> String {
    let trimmed = text(value).trim().to_string();
    if trimmed.is_empty() {
        fallback()
    } else {
        trimmed
    }
}

/// One source 3D camera that can become a Yacr named view.
///
/// Coordinates are converted from Revit feet to metres here; the projection is
/// not stored because `rvt` 0.27.0 exposes only `m_projMethodType`/`m_projDist`,
/// not a field of view. The importer uses a documented default FOV and records
/// that fact in a diagnostic.
#[derive(Debug, Clone, PartialEq)]
pub struct SourceViewCamera {
    pub id: u64,
    pub name: String,
    pub eye: Point3,
    pub target: Point3,
    pub up: Point3,
}

/// The source table plus the camera-bearing 3D views that can be restored.
#[derive(Debug, Clone, PartialEq)]
pub struct MappedSourceViews {
    pub table: SourceSurfaceTable,
    pub cameras: Vec<SourceViewCamera>,
}

/// Map a `rvt` view catalog into the document's source-surface table.
///
/// Every view/sheet/viewport is recorded when it has a usable name; a sheet
/// without a number, or a row that would exceed the cap, is a refusal from
/// [`SourceSurfaceTable::from_rows`] rather than a silent truncation. A 3D view
/// with a readable camera **and** target also contributes a `SourceViewCamera`;
/// a camera without a target stays informational.
pub fn map_catalog(catalog: &ViewCatalog) -> Result<MappedSourceViews, String> {
    let mut rows = Vec::new();
    let mut cameras = Vec::new();
    let mut used_names = std::collections::BTreeSet::new();
    for view in &catalog.views {
        // Sheets are emitted from `catalog.sheets`, which always carries the
        // sheet number; the same `DBViewDrafting` record also appears here.
        if matches!(view.kind, ViewKind::Sheet) {
            continue;
        }
        let camera = view
            .viewer
            .as_ref()
            .and_then(|viewer| viewer.camera.as_ref());
        let has_camera = camera.is_some();
        let base_name = named(&view.name, || format!("view {}", view.id));
        let mut restore = None;
        if matches!(view.kind, ViewKind::ThreeD) {
            if let Some(target) = camera.and_then(|camera| camera.target) {
                let camera = camera.expect("checked above");
                let name = unique_name(&format!("RVT · {base_name}"), view.id, &mut used_names);
                let eye = metres(camera.eye);
                let target = metres(target);
                let up = direction(camera.up);
                cameras.push(SourceViewCamera {
                    id: view.id,
                    name: name.clone(),
                    eye,
                    target,
                    up,
                });
                restore = Some(name);
            }
        }
        rows.push(SourceSurface {
            id: view.id,
            kind: SourceSurfaceKind::View,
            name: base_name,
            number: None,
            parent: None,
            class: Some(text(&view.class)),
            is_3d: Some(matches!(view.kind, ViewKind::ThreeD)),
            has_camera,
            source: "rvt".into(),
            restore,
        });
    }
    for sheet in &catalog.sheets {
        rows.push(SourceSurface {
            id: sheet.id,
            kind: SourceSurfaceKind::Sheet,
            name: named(&sheet.name, || format!("sheet {}", sheet.id)),
            number: Some(text(sheet.number.trim())),
            parent: None,
            class: Some("Sheet".into()),
            is_3d: None,
            has_camera: false,
            source: "rvt".into(),
            restore: None,
        });
    }
    for viewport in &catalog.viewports {
        // Every view carries an internal viewport with no sheet; only a placed
        // viewport (a real `m_ownerDBViewId` sheet) belongs in the sheet tree.
        let Some(sheet_id) = viewport.sheet_id else {
            continue;
        };
        let view_name = viewport
            .view_id
            .and_then(|id| catalog.view(id))
            .map(|view| view.name.as_str())
            .unwrap_or("");
        let name = if viewport.detail_number.trim().is_empty() {
            named(view_name, || format!("Viewport {}", viewport.id))
        } else {
            text(viewport.detail_number.trim())
        };
        rows.push(SourceSurface {
            id: viewport.id,
            kind: SourceSurfaceKind::Viewport,
            name,
            number: None,
            parent: Some(sheet_id),
            class: Some("Viewport".into()),
            is_3d: None,
            has_camera: false,
            source: "rvt".into(),
            restore: None,
        });
    }
    rows.sort_by_key(|row| row.id);
    cameras.sort_by_key(|camera| camera.id);
    if rows.len() > SOURCE_SURFACE_CAP {
        return Err(format!(
            "{DIAG_SOURCE_VIEWS_BUDGET}: the source view tree has {} rows, over the \
             {SOURCE_SURFACE_CAP}-row cap",
            rows.len()
        ));
    }
    let table = SourceSurfaceTable::from_rows(rows).map_err(|error| error.to_string())?;
    Ok(MappedSourceViews { table, cameras })
}

fn metres(value: [f64; 3]) -> Point3 {
    Point3 {
        x: value[0] * 0.3048,
        y: value[1] * 0.3048,
        z: value[2] * 0.3048,
    }
}

fn direction(value: [f64; 3]) -> Point3 {
    Point3 {
        x: value[0],
        y: value[1],
        z: value[2],
    }
}

/// A named-view name unique within this import. A duplicate source name gets
/// its source id appended; the display row keeps the source name.
fn unique_name(base: &str, id: u64, used: &mut std::collections::BTreeSet<String>) -> String {
    let mut name = base.to_string();
    if used.contains(&name) {
        name = format!("{base} [{id}]");
    }
    while used.contains(&name) {
        name.push('\'');
    }
    used.insert(name.clone());
    name
}

/// Turn camera-bearing 3D source views into real Yacr named views.
///
/// The source camera's eye/target/up are real (converted to metres). `rvt`
/// 0.27.0 exposes only `m_projMethodType`/`m_projDist`, not a field of view, so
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
    use rvt::research::views::{Camera, Sheet, View, ViewKind, Viewer, Viewport};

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
            camera: Some(Camera {
                eye: [0.0, 0.0, 10.0],
                target: Some([0.0, 0.0, 0.0]),
                up: [0.0, 1.0, 0.0],
                look: [0.0, 0.0, -1.0],
                projection_method: 1,
                projection_distance: 0.1,
            }),
        });
        catalog
            .views
            .push(view(10, ViewKind::Plan, "Level 1", "DBViewPlan"));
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
