//! Shared fixtures and assertions for the `VIEWDETAIL`/`VIEWSECTION` contract
//! tests (Round 61).

#![allow(unused_imports, unused_macros)]
use super::hidden_view_selection_helpers::{active_layout, layer_id, revision, select};
use super::view_curves_helpers::{
    close, drawing, entity, line_geometry, make_sheet, run, sheet_app,
};
use super::viewbase_helpers::*;
use super::*;

pub(crate) fn layer_entities(app: &Application, layer: LayerId) -> Vec<DbEntity> {
    let mut rows: Vec<DbEntity> = drawing(app)
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .cloned()
        .collect();
    rows.sort_by_key(|entity| entity.id.0);
    rows
}

pub(crate) fn paper_label(app: &Application, layout: LayoutId, text: &str) -> Option<DbEntity> {
    drawing(app)
        .entities()
        .find(|entity| {
            entity.space == SpaceId::Paper(layout)
                && matches!(&entity.geometry, SemanticGeometry::Text { text: value, .. } if value == text)
        })
        .cloned()
}

pub(crate) fn clip_points(clip: &[Point3]) -> Vec<(f64, f64)> {
    clip.iter().map(|point| (point.x, point.y)).collect()
}

pub(crate) fn assert_line(geometry: &SemanticGeometry, a: (f64, f64), b: (f64, f64), what: &str) {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(
                close(start.x, a.0) && close(start.y, a.1) && close(start.z, 0.0),
                "{what}: start ({}, {}, {}), expected {a:?}",
                start.x,
                start.y,
                start.z
            );
            assert!(
                close(end.x, b.0) && close(end.y, b.1) && close(end.z, 0.0),
                "{what}: end ({}, {}, {}), expected {b:?}",
                end.x,
                end.y,
                end.z
            );
        }
        other => panic!("{what}: expected a LINE, got {other:?}"),
    }
}

pub(crate) fn line_x(app: &Application, layer: LayerId) -> Vec<(f64, f64, f64, f64)> {
    layer_entities(app, layer)
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((
                if start.x < end.x { start.x } else { end.x },
                if start.x < end.x { start.y } else { end.y },
                if start.x < end.x { end.x } else { start.x },
                if start.x < end.x { end.y } else { start.y },
            )),
            _ => None,
        })
        .collect()
}

pub(crate) fn detail_input(
    center: [f64; 2],
    radius: f64,
    scale: f64,
    hidden: bool,
) -> CommandPayload {
    CommandPayload::ViewDetail(crate::ViewDetailInput {
        center,
        radius,
        scale,
        hidden,
    })
}

pub(crate) fn section_input(
    start: [f64; 2],
    end: [f64; 2],
    angle_deg: f64,
    scale: f64,
    hidden: bool,
) -> CommandPayload {
    CommandPayload::ViewSection(crate::ViewSectionInput {
        start,
        end,
        angle_deg,
        scale,
        hidden,
    })
}

pub(crate) fn run_viewdetail(
    app: &mut Application,
    session: &mut SessionState,
    center: [f64; 2],
    radius: f64,
    scale: f64,
    hidden: bool,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::ViewDetail,
        detail_input(center, radius, scale, hidden),
    )
}

pub(crate) fn run_viewsection(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
    angle_deg: f64,
    scale: f64,
    hidden: bool,
) -> CadResult<CommandOutcome> {
    run(
        app,
        session,
        CommandId::ViewSection,
        section_input(start, end, angle_deg, scale, hidden),
    )
}

/// One model-X line (0,0,0)-(10,0,0): `VIEWBASE TOP` derives the row
/// (0,0)-(10,0).
pub(crate) fn horizontal_line(id: u128) -> DbEntity {
    entity(
        id,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        1,
    )
}

/// Two horizontal model-X lines at y = 6 and y = 8 (ids 51, 52). A TOP base
/// view keeps both rows; a section cut `(0,5) -> (10,5)` maps y to x' = y - 5
/// and x to y' = -x, so the rows become vertical segments at x' = 1 and 3.
pub(crate) fn two_horizontal_lines() -> Vec<DbEntity> {
    vec![
        entity(
            51,
            "AcDbLine",
            line_geometry((0.0, 6.0, 0.0), (10.0, 6.0, 0.0)),
            1,
        ),
        entity(
            52,
            "AcDbLine",
            line_geometry((0.0, 8.0, 0.0), (10.0, 8.0, 0.0)),
            2,
        ),
    ]
}

pub(crate) fn section_layer(app: &Application) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| {
            layer.name.starts_with("SECTION_") && !layer.name.starts_with("SECTION_HIDDEN_")
        })
        .map(|layer| layer.id)
        .expect("section copy layer")
}
