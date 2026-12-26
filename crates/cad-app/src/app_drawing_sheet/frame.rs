//! Paper-frame geometry shared by the drawing sheet, view, section and detail
//! commands.
//!
//! A sheet's own drawn border is the source of truth for its paper size: the
//! lower border LINE `(10, 10) -> (width - 10, 10)` gives the width and the left
//! border LINE `(10, 10) -> (10, height - 10)` gives the height (layer 0, the
//! layout's paper space; the longest matching line wins). A layout missing
//! either border falls back to the A4 size `(297, 210)`.
//!
//! Every view-area coordinate is derived from the layout's `view_region`, so
//! an A4 frame reproduces the historical `(30, 60)-(277, 190)` region and a
//! larger format (A3/A2/A1/A0) gives its views the same proportional bands on
//! more paper.

use cad_db::DrawingDatabase;
use cad_domain::{LayerId, LayoutId, SemanticGeometry, SpaceId};

/// The A4 fallback paper size (millimetres).
const A4_SIZE: (f64, f64) = (297.0, 210.0);
/// The lower-left corner of the view region on every format (millimetres).
const REGION_ORIGIN: (f64, f64) = (30.0, 60.0);
/// The A4 view region's width and height (millimetres). Band splits scale the
/// A4 offsets by the actual region's size, so A4 stays exact.
const A4_REGION: (f64, f64) = (247.0, 130.0);
/// Gutter between two view bands (millimetres).
const BAND_GUTTER: f64 = 10.0;
/// A4 left-band width of the two-band split (millimetres).
const A4_LEFT_BAND: f64 = 120.0;
/// A4 lower-left `DRAWVIEW STANDARD` height and the gap above it.
const A4_STANDARD_FRONT: f64 = 50.0;
const A4_STANDARD_GAP: f64 = 8.0;
/// A4 right-column `DETAILVIEW` band height and the gap above it, when a
/// detail shares the column with an existing second view.
const A4_DETAIL_BAND: f64 = 60.0;
const A4_DETAIL_GAP: f64 = 8.0;

/// The paper size of one layout's drawn frame.
///
/// Width comes from the longest lower border LINE `(10, 10) -> (end.x, 10)`
/// (`width = end.x + 10`); height from the longest left border LINE running
/// from `(10, 10)` to `(10, end.y)` (`height = end.y + 10`, either direction —
/// `create_sheet` draws it top-to-bottom), both on layer 0 in the layout's
/// paper space. A layout missing either border falls back to the A4 size
/// `(297, 210)`, so hand-made layouts keep the historical anchors and view
/// region.
pub(crate) fn sheet_size(drawing: &DrawingDatabase, layout: LayoutId) -> (f64, f64) {
    let mut width: Option<f64> = None;
    let mut height: Option<f64> = None;
    for entity in drawing.entities() {
        if entity.space != SpaceId::Paper(layout) || entity.layer != LayerId(0) {
            continue;
        }
        let SemanticGeometry::Line { start, end } = &entity.geometry else {
            continue;
        };
        if (start.x - 10.0).abs() <= 1e-6
            && (start.y - 10.0).abs() <= 1e-6
            && (end.y - 10.0).abs() <= 1e-6
            && end.x > 20.0
        {
            let candidate = end.x + 10.0;
            if width.is_none_or(|current| candidate > current) {
                width = Some(candidate);
            }
        }
        // The left border is stored either bottom-to-top or top-to-bottom; take
        // the far end from the `(10, 10)` corner.
        if (start.x - 10.0).abs() <= 1e-6 && (end.x - 10.0).abs() <= 1e-6 {
            let (low, high) = if start.y <= end.y {
                (start.y, end.y)
            } else {
                (end.y, start.y)
            };
            if (low - 10.0).abs() <= 1e-6 && high > 20.0 {
                let candidate = high + 10.0;
                if height.is_none_or(|current| candidate > current) {
                    height = Some(candidate);
                }
            }
        }
    }
    match (width, height) {
        (Some(width), Some(height)) => (width, height),
        _ => A4_SIZE,
    }
}

/// The paper-space view region inside a frame of `width x height` millimetres:
/// lower-left `(30, 60)` to upper-right `(width - 20, height - 20)`. A4 gives
/// the historical `(30, 60)-(277, 190)` region exactly.
pub(crate) fn view_region(width: f64, height: f64) -> ((f64, f64), (f64, f64)) {
    (REGION_ORIGIN, (width - 20.0, height - 20.0))
}

/// The view region of one layout's drawn frame, with the A4 fallback.
pub(crate) fn layout_view_region(
    drawing: &DrawingDatabase,
    layout: LayoutId,
) -> ((f64, f64), (f64, f64)) {
    let (width, height) = sheet_size(drawing, layout);
    view_region(width, height)
}

/// Horizontal two-band split `(left_max_x, right_min_x)` of a view region: the
/// main view takes the left band, a projected side/section view the right one,
/// with a `10 mm` gutter between them. The bands keep the A4 proportion, so A4
/// gives `(150, 160)` exactly and a wider sheet widens both bands.
pub(crate) fn two_band_split(region: ((f64, f64), (f64, f64))) -> (f64, f64) {
    let ((min_x, _), (max_x, _)) = region;
    let available = (max_x - min_x) - BAND_GUTTER;
    let left = available * A4_LEFT_BAND / (A4_REGION.0 - BAND_GUTTER);
    let left_max = min_x + left;
    (left_max, left_max + BAND_GUTTER)
}

/// Scale one A4 vertical offset (millimetres from the region bottom) onto the
/// actual region height.
fn band_y(region: ((f64, f64), (f64, f64)), a4_offset: f64) -> f64 {
    let ((_, min_y), (_, max_y)) = region;
    min_y + (max_y - min_y) * a4_offset / A4_REGION.1
}

/// The three clips of `DRAWVIEW STANDARD` `(top, front, right)` on a region:
/// top upper-left, front lower-left and right the full-height right band. A4
/// gives `((30,118)-(150,190))`, `((30,60)-(150,110))` and `((160,60)-(277,190))`
/// exactly.
pub(crate) fn standard_view_clips(
    region: ((f64, f64), (f64, f64)),
) -> [((f64, f64), (f64, f64)); 3] {
    let ((min_x, min_y), (max_x, max_y)) = region;
    let (left_max, right_min) = two_band_split(region);
    let top_min_y = band_y(region, A4_STANDARD_FRONT + A4_STANDARD_GAP);
    let front_max_y = band_y(region, A4_STANDARD_FRONT);
    [
        ((min_x, top_min_y), (left_max, max_y)),
        ((min_x, min_y), (left_max, front_max_y)),
        ((right_min, min_y), (max_x, max_y)),
    ]
}

/// Vertical split `(lower_max_y, upper_min_y)` of the right column when a
/// `DETAILVIEW` shares it with an existing second view: the second view keeps
/// the upper band and the detail takes the lower band, separated by the A4
/// gutter. A4 gives `(120, 128)` exactly.
pub(crate) fn detail_band_split(region: ((f64, f64), (f64, f64))) -> (f64, f64) {
    let lower_max_y = band_y(region, A4_DETAIL_BAND);
    let upper_min_y = band_y(region, A4_DETAIL_BAND + A4_DETAIL_GAP);
    (lower_max_y, upper_min_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Layout};
    use cad_domain::{DatabaseId, EntityId, ObjectId, Point3, Revision};

    fn line(a: (f64, f64), b: (f64, f64)) -> SemanticGeometry {
        SemanticGeometry::Line {
            start: Point3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            end: Point3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
        }
    }

    fn frame_size(width: f64, height: f64) -> (f64, f64) {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_layout(Layout {
                id: LayoutId(1),
                name: "Frame".into(),
                viewports: Vec::new(),
            })
            .unwrap();
        for (index, (a, b)) in [
            ((10.0, 10.0), (width - 10.0, 10.0)),
            ((width - 10.0, 10.0), (width - 10.0, height - 10.0)),
            ((width - 10.0, height - 10.0), (10.0, height - 10.0)),
            ((10.0, height - 10.0), (10.0, 10.0)),
        ]
        .into_iter()
        .enumerate()
        {
            let id = EntityId(index as u128 + 1);
            builder
                .insert_entity(DbEntity {
                    object: DbObject {
                        id: ObjectId(id.0),
                        type_key: "AcDbLine".into(),
                        revision: Revision(0),
                        source_handle: None,
                    },
                    id,
                    layer: LayerId(0),
                    space: SpaceId::Paper(LayoutId(1)),
                    geometry: line(a, b),
                    draw_order: index as i64,
                })
                .unwrap();
        }
        let drawing = builder.finish().unwrap();
        sheet_size(&drawing, LayoutId(1))
    }

    #[test]
    fn sheet_size_derives_every_iso_format_from_the_frame() {
        for (width, height) in [
            (297.0, 210.0),
            (420.0, 297.0),
            (594.0, 420.0),
            (841.0, 594.0),
            (1189.0, 841.0),
        ] {
            assert_eq!(
                frame_size(width, height),
                (width, height),
                "{width}x{height}"
            );
        }
    }

    #[test]
    fn sheet_size_falls_back_to_a4_without_a_complete_frame() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        builder
            .insert_layout(Layout {
                id: LayoutId(1),
                name: "Manual".into(),
                viewports: Vec::new(),
            })
            .unwrap();
        // Bottom border only: height is missing, so the whole size falls back.
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(1),
                layer: LayerId(0),
                space: SpaceId::Paper(LayoutId(1)),
                geometry: line((10.0, 10.0), (410.0, 10.0)),
                draw_order: 0,
            })
            .unwrap();
        let drawing = builder.finish().unwrap();
        assert_eq!(sheet_size(&drawing, LayoutId(1)), (297.0, 210.0));
    }

    #[test]
    fn a4_region_and_band_splits_keep_the_historical_values() {
        let region = view_region(297.0, 210.0);
        assert_eq!(region, ((30.0, 60.0), (277.0, 190.0)));
        assert_eq!(two_band_split(region), (150.0, 160.0));
        assert_eq!(
            standard_view_clips(region),
            [
                ((30.0, 118.0), (150.0, 190.0)),
                ((30.0, 60.0), (150.0, 110.0)),
                ((160.0, 60.0), (277.0, 190.0)),
            ]
        );
        assert_eq!(detail_band_split(region), (120.0, 128.0));
    }

    #[test]
    fn a3_region_is_larger_and_keeps_the_lower_left_origin() {
        let region = view_region(420.0, 297.0);
        assert_eq!(region, ((30.0, 60.0), (400.0, 277.0)));
        let (left_max, right_min) = two_band_split(region);
        assert!(left_max > 150.0 && left_max < 400.0, "{left_max}");
        assert!((right_min - left_max - 10.0).abs() < 1e-9);
        assert!(right_min < 400.0);
        let [(_, (top_max_x, _)), _, ((right_min_x, _), (right_max_x, right_max_y))] =
            standard_view_clips(region);
        assert!((top_max_x - left_max).abs() < 1e-9);
        assert!((right_min_x - right_min).abs() < 1e-9);
        assert_eq!((right_max_x, right_max_y), (400.0, 277.0));
        let (lower_max, upper_min) = detail_band_split(region);
        assert!(lower_max > 120.0, "{lower_max}");
        assert!((upper_min - lower_max - 8.0 * 217.0 / 130.0).abs() < 1e-9);
    }
}
