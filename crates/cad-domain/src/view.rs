//! Persisted named views (`tables/views.json`, `.ymodel` minor 18).
//!
//! A named view is **document data** in AutoCAD (the `VIEW` table), so this
//! build stores it beside the drawing rather than in session state. The row
//! carries exactly what `VIEW SAVE` captures and `VIEW RESTORE` applies:
//!
//! * the viewport camera (eye/target/up and the projection),
//! * whether the viewport observed 2D or 3D, plus the 2D camera a switch back
//!   restores (the same payload [`crate`]-side `ViewMode2d3d` carries),
//! * the plan work plane,
//! * the active drawing space (model or one paper layout).
//!
//! Camera and projection types live in `cad-app` for rendering. This module is
//! the persistence DTO only: `cad-app` converts to and from its own types, so
//! `cad-db` never has to know a renderer camera and a saved document never
//! carries one.
//!
//! # Bounds and names
//!
//! [`NAMED_VIEW_CAP`] = **32** rows. Saving a 33rd is refused by name rather
//! than evicting an existing row, so the persisted table never loses a view the
//! user did not delete (undo would otherwise not be able to restore it). Names
//! are stored trimmed and resolved **exactly first, then by a unique ASCII
//! case-insensitive match**; saving an existing name replaces it and moves it to
//! the newest position. A name is never duplicated by [`NamedViewTable::save`].
//!
//! # Strictness
//!
//! The JSON codec refuses an unknown field, a missing field, an unknown enum
//! tag and a non-finite camera/work-plane value: a row this writer cannot
//! reproduce is a malformed document, not a row to skip.

#![allow(unused_imports, unused_macros)]
use std::fmt;

use serde_json::{Map, Value};

use crate::ymodel::id::PersistentIdOf;
use crate::ymodel::json;
use crate::{CadError, CadResult, Point3, SpaceId, WorkPlane};

/// Stable refusal markers.
pub mod markers {
    /// The name is empty, too long or contains a control character.
    pub const VIEW_NAME_INVALID: &str = "view.name_invalid";
    /// A camera or work-plane component is not finite / not usable.
    pub const VIEW_INVALID_CAMERA: &str = "view.invalid_camera";
    /// The projection scale or FOV is outside the accepted range.
    pub const VIEW_INVALID_PROJECTION: &str = "view.invalid_projection";
    /// The serialized table holds more rows than [`super::NAMED_VIEW_CAP`].
    pub const VIEW_TABLE_TOO_LARGE: &str = "view.table_too_large";
    /// Saving a new name would exceed [`super::NAMED_VIEW_CAP`].
    pub const VIEW_CAP_EXCEEDED: &str = "view.cap_exceeded";
    /// Two rows share a name (case-insensitively).
    pub const VIEW_DUPLICATE_NAME: &str = "view.duplicate_name";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(scale: f64) -> ViewCamera {
        ViewCamera {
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
            projection: ViewProjection::Orthographic { scale },
        }
    }

    fn view(name: &str) -> NamedView {
        NamedView {
            name: name.to_string(),
            camera: camera(1.5),
            is_3d: false,
            saved_2d_camera: camera(1.5),
            work_plane: WorkPlane {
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
            },
            space: SpaceId::Model,
            view_range: None,
        }
    }

    #[test]
    fn a_row_round_trips_through_json() {
        let mut row = view("Plan A");
        row.is_3d = true;
        row.space = SpaceId::Paper(crate::LayoutId(3));
        let json = row.to_json();
        assert_eq!(NamedView::from_json(&json).unwrap(), row);
    }

    #[test]
    fn a_named_view_range_round_trips_with_its_crop() {
        let mut row = view("Plan A");
        row.view_range = Some(ViewRange {
            top: 3.0,
            cut: 1.2,
            bottom: 0.0,
            depth: -1.2,
            crop: Some(ViewCrop {
                min_x: 0.0,
                min_y: 0.0,
                max_x: 10.0,
                max_y: 10.0,
            }),
        });
        let json = row.to_json();
        assert_eq!(NamedView::from_json(&json).unwrap(), row);
        let mut invalid = row.view_range.unwrap();
        invalid.cut = invalid.top + 1.0;
        let mut broken = view("Plan B");
        broken.view_range = Some(invalid);
        assert!(broken.validate().is_err());
    }

    #[test]
    fn the_table_preserves_order_and_resolves_names_case_insensitively() {
        let mut table = NamedViewTable::new();
        assert!(!table.save(view("First")).unwrap());
        assert!(!table.save(view("Second")).unwrap());
        assert!(table.save(view("second")).unwrap());
        let names: Vec<&str> = table.views().map(|view| view.name.as_str()).collect();
        assert_eq!(names, vec!["First", "second"]);
        assert_eq!(table.resolve("SECOND").unwrap().name, "second");
        assert!(table.remove("FIRST").is_some());
        assert!(table.remove("first").is_none());
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn the_table_refuses_a_new_name_at_the_cap_without_evicting() {
        let mut table = NamedViewTable::new();
        for index in 0..NAMED_VIEW_CAP {
            table.save(view(&format!("V{index}"))).unwrap();
        }
        assert_eq!(table.len(), NAMED_VIEW_CAP);
        assert!(matches!(
            table.save(view("NEW")),
            Err(NamedViewError::Invalid(markers::VIEW_CAP_EXCEEDED, _))
        ));
        assert_eq!(table.len(), NAMED_VIEW_CAP);
        assert!(table.resolve("V0").is_some(), "no existing row was evicted");
        assert!(table.resolve("NEW").is_none());
        // Replacing an existing name still works at the cap.
        assert!(table.save(view("V0")).unwrap());
    }

    #[test]
    fn decoding_refuses_duplicates_unknown_fields_and_an_oversized_table() {
        let rows = vec![view("A").to_json(), view("a").to_json()];
        assert_eq!(
            NamedViewTable::from_json(&rows).unwrap_err(),
            NamedViewError::Invalid(
                markers::VIEW_DUPLICATE_NAME,
                "row 1: the name `a` is stored more than once".into()
            )
        );

        let mut json = view("A").to_json();
        json["extra"] = Value::from(1);
        assert!(NamedViewTable::from_json(&[json]).is_err());

        let too_many: Vec<Value> = (0..=NAMED_VIEW_CAP)
            .map(|index| view(&format!("V{index}")).to_json())
            .collect();
        assert!(matches!(
            NamedViewTable::from_json(&too_many).unwrap_err(),
            NamedViewError::Invalid(markers::VIEW_TABLE_TOO_LARGE, _)
        ));
    }

    #[test]
    fn a_non_finite_or_degenerate_camera_is_refused() {
        let mut row = view("Bad");
        row.camera.eye.x = f64::NAN;
        assert!(row.validate().is_err());

        let mut row = view("Bad");
        row.camera.up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        assert!(row.validate().is_err());

        let mut row = view("Bad");
        row.camera.projection = ViewProjection::Orthographic { scale: 0.0 };
        assert!(row.validate().is_err());
    }
}
mod decode_camera;
mod named_view_cap;
mod source_surface;
mod view_range;
pub(crate) use decode_camera::{
    decode_camera, decode_space, decode_work_plane, space_to_json, take_u64, work_plane_to_json,
};
pub(crate) use named_view_cap::{
    camera_to_json, invalid, take, take_number, take_point, take_string, validate_camera,
    validate_work_plane, with_context,
};
pub use named_view_cap::{
    NamedView, NamedViewError, NamedViewTable, ViewCamera, ViewProjection,
    MAX_NAMED_VIEW_NAME_CHARS, NAMED_VIEW_CAP,
};
pub use source_surface::{
    SourceSurface, SourceSurfaceKind, SourceSurfaceTable, SourceSurfaceView, SOURCE_SURFACE_CAP,
};
pub use view_range::{ViewCrop, ViewRange, VIEW_RANGE_INVALID};
