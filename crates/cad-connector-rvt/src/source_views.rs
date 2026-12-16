//! RVT source view/sheet/viewport metadata -> the document source table.
//!
//! `rvt::research::views` exposes the project's own view tree. This adapter
//! records the source identity (kind, name, sheet number, parent sheet id,
//! class, 3D flag and whether a camera was readable) in the source table. A 3D
//! view whose camera **and target** are readable becomes a real Yacr named
//! view; its source row carries the name in `restore`, so the project browser
//! can dispatch the ordinary `VIEW RESTORE`.
//!
//! A plan/section/drafting view has no 3D camera but does carry its own
//! `View.plane`. Those rows carry a **derived** 2D camera and work plane in
//! `view` (minor 59), restorable through `VIEWSOURCE`. The derivation uses the
//! active crop when one is read; a crop-less view is deferred to the decoded
//! document bounds (see [`derived_view_without_crop`]). The source camera itself
//! is never stored, and the derived view is not a Revit-authored camera: view
//! range clipping, crop clipping and V/G overrides are not applied. The
//! named-view projection uses a documented 45° FOV default and a fitted plan
//! fallback (`rvt` does not expose the source FOV).

use rvt::research::views::{ViewCatalog, ViewKind};

use cad_domain::{
    Point3, SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SourceSurfaceView, ViewCamera,
    ViewProjection, WorkPlane, SOURCE_SURFACE_CAP,
};

/// Informational code: source rows were stored.
pub const DIAG_SOURCE_VIEWS_STORED: &str = "import.rvt.views.stored";
/// Informational code: `rvt` could not read the source view catalog.
pub const DIAG_SOURCE_VIEWS_UNAVAILABLE: &str = "import.rvt.views.unavailable";
/// Partial reason: the source catalog exceeded the source-row cap.
pub const DIAG_SOURCE_VIEWS_BUDGET: &str = "import.rvt.views.budget_exceeded";
/// Informational: camera-bearing source views were turned into Yacr named views.
pub const DIAG_SOURCE_VIEWS_NAMED: &str = "import.rvt.views.named";
/// Informational: plan/section/drafting source views got a derived 2D camera.
pub const DIAG_SOURCE_VIEWS_DERIVED: &str = "import.rvt.views.derived";

const MAX_TEXT: usize = 256;
/// The logical-pixel width the derived orthographic scale is fitted to.
///
/// The source record does not store a viewport size, so the importer uses the
/// same 800-logical-pixel reference as the saved-plan fallback for 3D cameras.
/// This is a fitted scale, not a Revit-authored zoom.
const DERIVED_FIT_PIXELS: f64 = 800.0;
/// Longest eye-to-target distance used for an orthographic derived view.
const DERIVED_MAX_DISTANCE_M: f64 = 1.0e6;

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
/// not stored because `rvt` 0.29.0 exposes only `m_projMethodType`/`m_projDist`,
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

/// A plan/section/drafting view whose crop region is off.
///
/// The view has a real plane but no crop extent, so its derived camera is fitted
/// to the document bounds after the geometry is decoded. The entry carries the
/// source plane and drawing scale only; no camera is invented here.
#[derive(Debug, Clone)]
pub(crate) struct SourceViewPending {
    pub(crate) id: u64,
    pub(crate) plane: rvt::research::views::ViewPlane,
    pub(crate) scale: Option<f64>,
}

impl PartialEq for SourceViewPending {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.plane.origin == other.plane.origin
            && self.plane.right == other.plane.right
            && self.plane.up == other.plane.up
            && self.plane.look == other.plane.look
            && self.scale == other.scale
    }
}

/// The source table plus the camera-bearing 3D views that can be restored.
#[derive(Debug, Clone, PartialEq)]
pub struct MappedSourceViews {
    pub table: SourceSurfaceTable,
    pub cameras: Vec<SourceViewCamera>,
    /// Crop-less view planes that need the decoded document bounds.
    pub(crate) pending: Vec<SourceViewPending>,
}

/// Map a `rvt` view catalog into the document's source-surface table.
///
/// Every view/sheet/viewport is recorded when it has a usable name; a sheet
/// without a number, or a row that would exceed the cap, is a refusal from
/// [`SourceSurfaceTable::from_rows`] rather than a silent truncation. A 3D view
/// with a readable camera **and** target also contributes a `SourceViewCamera`;
/// a camera without a target stays informational. A plan/section/drafting view
/// with a readable plane contributes a derived 2D camera (or a pending entry
/// when its crop is off and the document bounds are not known yet).
pub fn map_catalog(catalog: &ViewCatalog) -> Result<MappedSourceViews, String> {
    let mut rows = Vec::new();
    let mut cameras = Vec::new();
    let mut pending = Vec::new();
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
        // Only a canonical world-XY plan can use the 2D render path. Sections,
        // elevations and drafting views need an orthographic 3D projection this
        // renderer does not have (the 3D path is perspective-only), so they stay
        // informational rather than opening as a wrong plan.
        let mut derived = None;
        if is_canonical_plan(view) {
            derived = derived_view(view);
            let crop_off = view
                .viewer
                .as_ref()
                .and_then(|viewer| viewer.crop)
                .is_none();
            if derived.is_none() && crop_off {
                if let Some(plane) = view.plane {
                    pending.push(SourceViewPending {
                        id: view.id,
                        plane,
                        scale: view.scale,
                    });
                }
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
            view: derived,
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
            view: None,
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
            view: None,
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
    Ok(MappedSourceViews {
        table,
        cameras,
        pending,
    })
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

fn unit(value: [f64; 3]) -> Option<Point3> {
    let length = (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt();
    if !length.is_finite() || length <= 1e-12 {
        return None;
    }
    Some(Point3 {
        x: value[0] / length,
        y: value[1] / length,
        z: value[2] / length,
    })
}

/// The camera looking direction from a view plane's `m_viewDir`.
///
/// `View.plane.look` is `m_viewDir`, which points **toward the viewer** (the
/// rvt reader calls it "the stored looking direction is reversed"). A camera's
/// looking direction is its negation, so a floor plan (`m_viewDir = +Z`) is
/// rendered top-down rather than from below.
fn camera_look(value: [f64; 3]) -> Option<Point3> {
    let look = unit(value)?;
    Some(Point3 {
        x: -look.x,
        y: -look.y,
        z: -look.z,
    })
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// Whether this source view is a canonical world-XY plan.
///
/// The 2D render path is an axis-aligned `Camera2d` that looks down `-Z`; it
/// cannot rotate, mirror or tilt the view. Therefore only a `DBViewPlan` whose
/// plane is the canonical world basis (`right = +X`, `up = +Y`,
/// `m_viewDir = +Z`) can be opened exactly. A reflected ceiling plan (which the
/// 2D path cannot flip) and every section/elevation/drafting view stay
/// informational: the 3D path is perspective-only, and a perspective or
/// finite-distance orthographic approximation would deform edges relative to a
/// true 2D drawing.
fn is_canonical_plan(view: &rvt::research::views::View) -> bool {
    if !matches!(view.kind, ViewKind::Plan) {
        return false;
    }
    if view.viewer.as_ref().and_then(|viewer| viewer.reflected) == Some(true) {
        return false;
    }
    let Some(plane) = view.plane.as_ref() else {
        return false;
    };
    const EPS: f64 = 1e-6;
    let close = |value: f64, expected: f64| (value - expected).abs() <= EPS;
    close(plane.right[0], 1.0)
        && close(plane.right[1], 0.0)
        && close(plane.right[2], 0.0)
        && close(plane.up[0], 0.0)
        && close(plane.up[1], 1.0)
        && close(plane.up[2], 0.0)
        && close(plane.look[0], 0.0)
        && close(plane.look[1], 0.0)
        && close(plane.look[2], 1.0)
}

/// Derive a 2D orthographic camera and work plane from a source view's own
/// plane and active crop region.
///
/// The target is the crop centre on the view plane; the orthographic scale is
/// fitted to an 800-logical-pixel reference because the source record carries
/// no viewport size. A view without a readable plane or an active crop box is
/// left informational rather than given an invented extent. This is a derived
/// view: the source view range, crop clipping, V/G overrides and sheet content
/// are **not** applied.
fn derived_view(view: &rvt::research::views::View) -> Option<SourceSurfaceView> {
    let plane = view.plane.as_ref()?;
    let crop = view.viewer.as_ref().and_then(|viewer| viewer.crop)?;
    let right = unit(plane.right)?;
    let up = unit(plane.up)?;
    let look = camera_look(plane.look)?;
    if dot(up, look).abs() > 0.999 {
        return None;
    }
    let [cx, cy] = crop.center();
    let origin = metres(plane.origin);
    // The crop box is in view coordinates relative to the view plane origin.
    let target = Point3 {
        x: origin.x + right.x * cx * 0.3048 + up.x * cy * 0.3048,
        y: origin.y + right.y * cx * 0.3048 + up.y * cy * 0.3048,
        z: origin.z + right.z * cx * 0.3048 + up.z * cy * 0.3048,
    };
    let width = (crop.x_max - crop.x_min).abs();
    let height = (crop.y_max - crop.y_min).abs();
    let extent = width.max(height) * 0.3048;
    if !extent.is_finite() || extent <= 1e-9 {
        return None;
    }
    let scale = extent / DERIVED_FIT_PIXELS;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let distance = (extent * 10.0).clamp(1.0, DERIVED_MAX_DISTANCE_M);
    let camera = ViewCamera {
        eye: Point3 {
            x: target.x - look.x * distance,
            y: target.y - look.y * distance,
            z: target.z - look.z * distance,
        },
        target,
        up,
        projection: ViewProjection::Orthographic { scale },
    };
    Some(SourceSurfaceView {
        camera,
        work_plane: WorkPlane {
            origin: target,
            u: right,
            v: up,
        },
    })
}

/// Derive a 2D camera for a crop-less source view from the decoded bounds.
///
/// The bounds centre is projected onto the source view's plane (so a plan keeps
/// the level's z and a section stays on its vertical plane) and the orthographic
/// scale fits the model into the same 800-logical-pixel reference. Without
/// bounds the view falls back to its own origin and the drawing scale at a
/// 96-DPI reference. This is a fitted fallback, not a Revit-authored zoom.
pub(crate) fn derived_view_without_crop(
    pending: &SourceViewPending,
    bounds: Option<(Point3, Point3)>,
) -> Option<SourceSurfaceView> {
    let right = unit(pending.plane.right)?;
    let up = unit(pending.plane.up)?;
    let look = camera_look(pending.plane.look)?;
    if dot(up, look).abs() > 0.999 {
        return None;
    }
    let origin = metres(pending.plane.origin);
    let (target, extent) = match bounds {
        Some((min, max)) => {
            let center = Point3 {
                x: (min.x + max.x) * 0.5,
                y: (min.y + max.y) * 0.5,
                z: (min.z + max.z) * 0.5,
            };
            // Project the bounds centre onto the view plane.
            let offset = dot(
                Point3 {
                    x: center.x - origin.x,
                    y: center.y - origin.y,
                    z: center.z - origin.z,
                },
                look,
            );
            let target = Point3 {
                x: center.x - look.x * offset,
                y: center.y - look.y * offset,
                z: center.z - look.z * offset,
            };
            let extent = (max.x - min.x)
                .abs()
                .max((max.y - min.y).abs())
                .max((max.z - min.z).abs());
            (target, extent)
        }
        None => (origin, 0.0),
    };
    let scale = if extent.is_finite() && extent > 1e-9 {
        extent / DERIVED_FIT_PIXELS
    } else {
        // The drawing scale's reciprocal at a 96-DPI reference.
        let reciprocal = pending
            .scale
            .filter(|scale| scale.is_finite() && *scale > 0.0)
            .unwrap_or(0.01);
        (0.0254 / 96.0) / reciprocal
    };
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let distance = (extent.max(1.0) * 10.0).clamp(1.0, DERIVED_MAX_DISTANCE_M);
    let camera = ViewCamera {
        eye: Point3 {
            x: target.x - look.x * distance,
            y: target.y - look.y * distance,
            z: target.z - look.z * distance,
        },
        target,
        up,
        projection: ViewProjection::Orthographic { scale },
    };
    Some(SourceSurfaceView {
        camera,
        work_plane: WorkPlane {
            origin: target,
            u: right,
            v: up,
        },
    })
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
