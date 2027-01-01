//! Geometry derivation and commands for the recorded model-document detail and
//! section views (`VIEWDETAIL`, `VIEWSECTION`) and the shared `VIEWUPDATE`
//! re-derivation of every recorded view kind.
//!
//! Both views are derived from the parent record's **projected view plane**:
//! the parent's recorded source entities are re-projected in the parent's
//! direction (exact `DRAWVIEW` projection, or the bounded `MAKE2D` HLR pass
//! when `HIDDEN`), and the resulting rows are clipped:
//!
//! * `VIEWDETAIL`: clipped to the disc `(center, radius)` in the parent view
//!   plane with the shared `DETAILVIEW` copy machinery (`Copies` + circle
//!   boundary: exact fully-inside circles/arcs/ellipses/splines, clipped line
//!   segments and points, sampled approximations for crossing curves), plus the
//!   circle border row.
//! * `VIEWSECTION`: the cut line `A -> B` has unit direction `t` and left
//!   normal `n = (-t.y, t.x)`. Every parent row is rigidly mapped by
//!   `p' = Rot(angle) * ((p-A)·n, -(p-A)·t)` (the cut line becomes the section
//!   view's vertical axis; `angle` is the normalized `ANGLE` in degrees) and
//!   clipped to the kept half-plane `x' >= 0` (the left side of `A -> B`) via
//!   the shared `Copies` rectangle boundary `(0, min_y-1)-(max_x+1, max_y+1)`
//!   covering the transformed rows. The result is a real 2D cut-away of the
//!   parent view's projected geometry — not a fabricated rectangle and not a
//!   3D solid half-space section with depth-aware cut faces.

use cad_db::DrawingDatabase;
use cad_domain::{CadError, CadResult, EntityId, Point3, SemanticGeometry, SpaceId, Transform3};

use crate::app_drawing_detail::Boundary;
use crate::app_drawing_detail_curves::Copies;
use crate::app_drawing_detail_geom::{clip_to_disc, point_at};
use crate::app_drawing_view_letter_scope::is_section_view_copy;
use crate::*;

use super::commit::{RecordedViewFamily, RecordedViewRequest};
use super::{geometry, layout, SourceViewKind, SourceViewRecord};

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    geometry::invalid(code, detail)
}

/// A model-space XY `LINE` geometry (the projected rows live at `z = 0`).
fn line_geometry(a: (f64, f64), b: (f64, f64)) -> SemanticGeometry {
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

/// The DXF type key of one exact-copy curve geometry.
fn exact_type_key(geometry: &SemanticGeometry) -> &'static str {
    match geometry {
        SemanticGeometry::Circle { .. } => "AcDbCircle",
        SemanticGeometry::Arc { .. } => "AcDbArc",
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse",
        SemanticGeometry::Spline { .. } => "AcDbSpline",
        SemanticGeometry::Line { .. } => "AcDbLine",
        SemanticGeometry::Polyline { .. } => "AcDbPolyline",
        SemanticGeometry::Point(_) => "AcDbPoint",
        _ => "AcDbLine",
    }
}

/// The derived visible rows of one `Copies` collection: clipped segments
/// (in source order), then points, then the exact fully-inside curves.
fn copies_into_rows(copies: &Copies) -> Vec<(String, SemanticGeometry)> {
    let mut rows = Vec::new();
    for (a, b) in &copies.segments {
        rows.push(("AcDbLine".to_string(), line_geometry(*a, *b)));
    }
    for point in &copies.points {
        rows.push((
            "AcDbPoint".to_string(),
            SemanticGeometry::Point(Point3 {
                x: point.0,
                y: point.1,
                z: 0.0,
            }),
        ));
    }
    for geometry in &copies.exact {
        rows.push((exact_type_key(geometry).to_string(), geometry.clone()));
    }
    rows
}

/// Derive the copy rows of one `VIEWDETAIL` view: the parent projection
/// clipped to the disc `(center, radius)` in the parent view plane plus the
/// border circle. Returns empty visible rows when no parent geometry falls in
/// the disc (so the caller can refuse an empty detail view and `VIEWUPDATE`
/// can skip it).
pub(crate) fn derive_detail_rows(
    drawing: &DrawingDatabase,
    sources: &[EntityId],
    direction: &str,
    hidden: bool,
    center: [f64; 2],
    radius: f64,
) -> CadResult<geometry::DerivedView> {
    let base = geometry::derive_view_rows(drawing, sources, direction, hidden)?;
    let boundary = Boundary::Circle {
        center: (center[0], center[1]),
        radius,
    };
    let mut copies = Copies::default();
    for (_, geometry) in &base.visible {
        copies.add(geometry, &boundary);
    }
    let mut hidden_rows = Vec::new();
    for geometry in &base.hidden {
        if let SemanticGeometry::Line { start, end } = geometry {
            let (a, b) = ((start.x, start.y), (end.x, end.y));
            if let Some((lo, hi)) = clip_to_disc(a, b, (center[0], center[1]), radius) {
                hidden_rows.push(line_geometry(point_at(a, b, lo), point_at(a, b, hi)));
            }
        }
    }
    if copies.is_empty() && hidden_rows.is_empty() {
        return Ok(geometry::DerivedView {
            visible: Vec::new(),
            hidden: Vec::new(),
            stats: base.stats,
        });
    }
    let mut visible = copies_into_rows(&copies);
    visible.push((
        "AcDbCircle".to_string(),
        SemanticGeometry::Circle {
            center: Point3 {
                x: center[0],
                y: center[1],
                z: 0.0,
            },
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius,
        },
    ));
    Ok(geometry::DerivedView {
        visible,
        hidden: hidden_rows,
        stats: base.stats,
    })
}

/// The rigid parent-plane → section-plane transform
/// `p' = Rot(angle) * ((p-A)·n, -(p-A)·t)` where `t` is the unit cut line
/// direction and `n = (-t.y, t.x)` its left normal. It is a proper rotation
/// (determinant +1), so exact circles/arcs transform without reflection.
fn section_frame(start: [f64; 2], end: [f64; 2], angle_deg: f64) -> CadResult<Transform3> {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let length = dx.hypot(dy);
    if !(length.is_finite() && length > 1e-9) {
        return Err(invalid(
            "viewsection.cut",
            "VIEWSECTION needs two distinct finite cut-line endpoints in the parent view plane",
        ));
    }
    let t = (dx / length, dy / length);
    let n = (-t.1, t.0);
    let radians = angle_deg.rem_euclid(360.0).to_radians();
    let (sin, cos) = radians.sin_cos();
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = cos * n.0 + sin * t.0;
    matrix[0][1] = cos * n.1 + sin * t.1;
    matrix[1][0] = sin * n.0 - cos * t.0;
    matrix[1][1] = sin * n.1 - cos * t.1;
    matrix[0][3] = -(matrix[0][0] * start[0] + matrix[0][1] * start[1]);
    matrix[1][3] = -(matrix[1][0] * start[0] + matrix[1][1] * start[1]);
    Ok(Transform3 { matrix })
}

/// Clip one segment to the half-plane `x >= 0` (kept side of the cut line).
fn clip_x_nonnegative(a: (f64, f64), b: (f64, f64)) -> Option<((f64, f64), (f64, f64))> {
    if a.0 >= 0.0 && b.0 >= 0.0 {
        return Some((a, b));
    }
    if a.0 < 0.0 && b.0 < 0.0 {
        return None;
    }
    if (a.0 - b.0).abs() <= 1e-18 {
        return None;
    }
    let t = a.0 / (a.0 - b.0);
    let crossing = (0.0, a.1 + (b.1 - a.1) * t);
    if a.0 >= 0.0 {
        Some((a, crossing))
    } else {
        Some((crossing, b))
    }
}

/// The conservative `(min_y, max_y, max_x)` extent of transformed parent rows.
/// Circles/arcs use their bounding square, ellipses their exact axis-aligned
/// support and splines their control hull (the same conservative box
/// `app_drawing_view::bounds_of` uses).
fn rows_extent(rows: &[(String, SemanticGeometry)]) -> Option<(f64, f64, f64)> {
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut grew = false;
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
            max_x = max_x.max(x);
            grew = true;
        }
    };
    for (_, geometry) in rows {
        match geometry {
            SemanticGeometry::Line { start, end } => {
                include(start.x, start.y);
                include(end.x, end.y);
            }
            SemanticGeometry::Polyline { points, .. } => {
                for point in points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Circle { center, radius, .. }
            | SemanticGeometry::Arc { center, radius, .. } => {
                include(center.x - radius, center.y - radius);
                include(center.x + radius, center.y + radius);
            }
            SemanticGeometry::Ellipse {
                center,
                major_axis,
                ratio,
                ..
            } => {
                let ratio = ratio.abs();
                let half_x = major_axis.x.hypot(major_axis.y * ratio);
                let half_y = major_axis.y.hypot(major_axis.x * ratio);
                include(center.x - half_x, center.y - half_y);
                include(center.x + half_x, center.y + half_y);
            }
            SemanticGeometry::Spline { control_points, .. } => {
                for point in control_points {
                    include(point.x, point.y);
                }
            }
            SemanticGeometry::Point(point) => include(point.x, point.y),
            _ => {}
        }
    }
    grew.then_some((min_y, max_y, max_x))
}

/// Derive the copy rows of one `VIEWSECTION` view: the parent projection
/// rigidly rotated into the section plane and clipped to the kept half-plane
/// `x' >= 0`. Returns empty visible rows when nothing survives the cut.
pub(crate) fn derive_section_rows(
    drawing: &DrawingDatabase,
    sources: &[EntityId],
    direction: &str,
    hidden: bool,
    start: [f64; 2],
    end: [f64; 2],
    angle_deg: f64,
) -> CadResult<geometry::DerivedView> {
    let base = geometry::derive_view_rows(drawing, sources, direction, hidden)?;
    let frame = section_frame(start, end, angle_deg)?;
    let mut transformed: Vec<(String, SemanticGeometry)> = Vec::new();
    for (type_key, geometry) in &base.visible {
        let mapped = cad_db::transform_geometry(geometry, &frame).map_err(|error| {
            invalid(
                "viewsection.geometry",
                format!("a parent-view row cannot be rotated into the section plane: {error}"),
            )
        })?;
        transformed.push((type_key.clone(), mapped));
    }
    let mut hidden_rows = Vec::new();
    for geometry in &base.hidden {
        if let SemanticGeometry::Line { start: s, end: e } = geometry {
            let mapped_start = frame.apply_point(*s);
            let mapped_end = frame.apply_point(*e);
            if let Some((a, b)) = clip_x_nonnegative(
                (mapped_start.x, mapped_start.y),
                (mapped_end.x, mapped_end.y),
            ) {
                hidden_rows.push(line_geometry(a, b));
            }
        }
    }
    let Some((min_y, max_y, max_x)) = rows_extent(&transformed) else {
        return Ok(geometry::DerivedView {
            visible: Vec::new(),
            hidden: hidden_rows,
            stats: base.stats,
        });
    };
    if max_x <= 1e-9 {
        return Ok(geometry::DerivedView {
            visible: Vec::new(),
            hidden: hidden_rows,
            stats: base.stats,
        });
    }
    let boundary = Boundary::Rect {
        min: (0.0, min_y - 1.0),
        max: (max_x + 1.0, max_y + 1.0),
    };
    let mut copies = Copies::default();
    for (_, geometry) in &transformed {
        copies.add(geometry, &boundary);
    }
    Ok(geometry::DerivedView {
        visible: copies_into_rows(&copies),
        hidden: hidden_rows,
        stats: base.stats,
    })
}

/// Re-derive the rows of any recorded view kind for `VIEWUPDATE`.
pub(crate) fn derive_record_rows(
    drawing: &DrawingDatabase,
    sources: &[EntityId],
    record: &SourceViewRecord,
) -> CadResult<geometry::DerivedView> {
    match &record.kind {
        SourceViewKind::Base | SourceViewKind::Projected => {
            geometry::derive_view_rows(drawing, sources, &record.direction, record.hidden)
        }
        SourceViewKind::Detail { center, radius, .. } => derive_detail_rows(
            drawing,
            sources,
            &record.direction,
            record.hidden,
            *center,
            *radius,
        ),
        SourceViewKind::Section {
            start, end, angle, ..
        } => derive_section_rows(
            drawing,
            sources,
            &record.direction,
            record.hidden,
            *start,
            *end,
            *angle,
        ),
    }
}

/// The budget refusal code of one recorded view's kind.
pub(crate) fn view_kind_budget_code(record: &SourceViewRecord) -> &'static str {
    match &record.kind {
        SourceViewKind::Detail { .. } => "viewdetail.budget",
        SourceViewKind::Section { .. } => "viewsection.budget",
        _ => "viewbase.budget",
    }
}

/// Whether `record` is an eligible parent of a recorded detail/section view.
fn is_source_parent(record: &SourceViewRecord) -> bool {
    matches!(
        &record.kind,
        SourceViewKind::Base | SourceViewKind::Projected
    )
}

/// The parent of `VIEWDETAIL`/`VIEWSECTION`: the selected entity on a recorded
/// base/projected view layer of this sheet (all selections from the same
/// view), or — with no selection — the sheet's only recorded base/projected
/// view. A detail/section view is never an eligible parent.
fn resolve_derived_parent(
    session: &SessionState,
    command: &Command,
    drawing: &DrawingDatabase,
    records: &[SourceViewRecord],
    command_name: &str,
    code_prefix: &str,
) -> CadResult<SourceViewRecord> {
    let parent_code = format!("{code_prefix}.parent");
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        let eligible: Vec<&SourceViewRecord> = records
            .iter()
            .filter(|record| is_source_parent(record))
            .collect();
        if let [only] = eligible.as_slice() {
            return Ok((*only).clone());
        }
        return Err(invalid(
            &parent_code,
            format!(
                "{command_name} needs one selected recorded base/projected view-layer entity or \
                 exactly one recorded base/projected view on the sheet; found {} recorded \
                 base/projected views and no selection",
                eligible.len()
            ),
        ));
    }
    let mut parent: Option<&SourceViewRecord> = None;
    for reference in &references {
        if reference.document != command.document {
            return Err(invalid(
                &format!("{code_prefix}.foreign_document"),
                "the selected view belongs to another document",
            ));
        }
        if reference.sub_element.is_some() || !reference.instance.0.is_empty() {
            return Err(invalid(
                &parent_code,
                format!(
                    "{command_name} reads whole view-layer entity rows, never a block member or \
                     sub-element"
                ),
            ));
        }
        let Some(entity) = drawing.entity(reference.entity) else {
            return Err(invalid(
                &parent_code,
                format!(
                    "selected entity {} does not exist any more",
                    reference.entity.0
                ),
            ));
        };
        let Some(record) = records.iter().find(|record| {
            record.visible_layer == entity.layer || record.hidden_layer == Some(entity.layer)
        }) else {
            return Err(invalid(
                &parent_code,
                format!(
                    "selected entity {} is not on a recorded source-view layer of this sheet",
                    entity.id.0
                ),
            ));
        };
        if !is_source_parent(record) {
            return Err(invalid(
                &parent_code,
                format!(
                    "selected entity {} is on a recorded detail/section view layer; \
                     {command_name} takes a base/projected view as parent",
                    entity.id.0
                ),
            ));
        }
        match parent {
            Some(existing) if existing.visible_layer != record.visible_layer => {
                return Err(invalid(
                    &parent_code,
                    format!(
                        "select view-layer entities from one recorded base/projected view only \
                         ({command_name})"
                    ),
                ));
            }
            Some(_) => {}
            None => parent = Some(record),
        }
    }
    parent.cloned().ok_or_else(|| {
        invalid(
            &parent_code,
            format!(
                "{command_name} needs one selected recorded base/projected view-layer entity or \
                 exactly one recorded base/projected view on the sheet"
            ),
        )
    })
}

/// The parent record's source ids, refused by name when a source no longer
/// exists or is no longer an exact body / drawable top-model row.
fn validate_parent_sources(
    drawing: &DrawingDatabase,
    parent: &SourceViewRecord,
    code_prefix: &str,
) -> CadResult<Vec<EntityId>> {
    let code = format!("{code_prefix}.source");
    let mut sources = Vec::with_capacity(parent.sources.len());
    for id in &parent.sources {
        let Some(entity) = drawing.entity(*id) else {
            return Err(invalid(
                &code,
                format!(
                    "the parent view source entity {} no longer exists; run VIEWUPDATE on the \
                     parent view first",
                    id.0
                ),
            ));
        };
        if entity.space != SpaceId::Model
            || !crate::app_drawing_detail_curves::is_model_source_layer(drawing, entity.layer)
        {
            return Err(invalid(
                &code,
                format!(
                    "the parent view source entity {} is no longer a top-model row; run \
                     VIEWUPDATE on the parent view first",
                    id.0
                ),
            ));
        }
        if let Some((refusal, reason)) = geometry::source_refusal(entity) {
            return Err(invalid(
                &code,
                format!("{reason} ({refusal}); run VIEWUPDATE on the parent view first"),
            ));
        }
        sources.push(*id);
    }
    if sources.is_empty() {
        return Err(invalid(
            &code,
            "the parent view has no recorded source entities",
        ));
    }
    Ok(sources)
}

/// The next free detail-view letter on the active sheet: one past the active
/// recorded detail views of the sheet (A, B, …); `DETAILVIEW`/`VIEWDETAIL`
/// cannot share a sheet because the layouts are mutually exclusive, and the
/// existing `DETAILVIEW` letters are per sheet too.
fn next_detail_record_letter(records: &[SourceViewRecord]) -> CadResult<char> {
    let count = records
        .iter()
        .filter(|record| matches!(&record.kind, SourceViewKind::Detail { .. }))
        .count();
    if count > 25 {
        return Err(invalid(
            "viewdetail.letter",
            "this sheet already has 26 detail-view labels; the detail letter limit is A-Z",
        ));
    }
    Ok((b'A' + count as u8) as char)
}

/// The next free section letter: the existing `SECTIONVIEW` document-wide rule
/// (viewport-owned `SECTION_<id>` copy layers on any sheet, paired with their
/// frozen `CUTMARK_<id + 1>` marker), so the two section commands share one
/// A-Z sequence.
fn next_section_record_letter(drawing: &DrawingDatabase) -> CadResult<char> {
    let count = drawing
        .layers()
        .filter(|layer| {
            drawing
                .layouts()
                .any(|layout| is_section_view_copy(drawing, layout, layer))
        })
        .count();
    if count > 25 {
        return Err(invalid(
            "viewsection.letter",
            "this document already has 26 section labels; the section letter limit is A-Z",
        ));
    }
    Ok((b'A' + count as u8) as char)
}

fn validate_view_scale(scale: f64, code_prefix: &str) -> CadResult<f64> {
    if !(scale.is_finite() && scale > 0.0 && scale <= 1000.0) {
        return Err(invalid(
            &format!("{code_prefix}.scale"),
            format!("the view scale must be finite, greater than 0 and at most 1000; got {scale}"),
        ));
    }
    Ok(scale)
}

impl Application {
    /// `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`: record one
    /// detail view of a circular region of the selected (or only) recorded
    /// base/projected view on the active paper sheet.
    pub(crate) fn view_detail(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::ViewDetail(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "viewdetail.payload",
                    "VIEWDETAIL takes a ViewDetailInput payload",
                ))
            }
        };
        let [cx, cy] = input.center;
        if !(cx.is_finite() && cy.is_finite()) {
            return Err(invalid(
                "viewdetail.center",
                "VIEWDETAIL needs finite disc centre coordinates in the parent view plane",
            ));
        }
        let radius = input.radius;
        if !(radius.is_finite() && radius > 0.0 && radius <= 10_000.0) {
            return Err(invalid(
                "viewdetail.radius",
                "VIEWDETAIL needs a positive radius of at most 10000 parent-view units",
            ));
        }
        let scale = validate_view_scale(input.scale, "viewdetail")?;
        let drawing = self.drawing(command.document)?.clone();
        let placement = layout::placement(
            session,
            command,
            &drawing,
            &self.drawing_view_records,
            "VIEWDETAIL",
        )?;
        let parent = resolve_derived_parent(
            session,
            command,
            &drawing,
            &placement.records,
            "VIEWDETAIL",
            "viewdetail",
        )?;
        let sources = validate_parent_sources(&drawing, &parent, "viewdetail")?;
        let derived = derive_detail_rows(
            &drawing,
            &sources,
            &parent.direction,
            input.hidden,
            [cx, cy],
            radius,
        )?;
        if derived.visible.is_empty() && derived.hidden.is_empty() {
            return Err(invalid(
                "viewdetail.empty",
                format!(
                    "the detail disc at ({cx}, {cy}) with radius {radius} contains no \
                     parent-view geometry"
                ),
            ));
        }
        let letter = next_detail_record_letter(&placement.records)?;
        let label = format!("DETAIL {letter}");
        self.add_recorded_view(RecordedViewRequest {
            command,
            placement,
            command_name: "VIEWDETAIL",
            code_prefix: "viewdetail",
            direction: parent.direction.as_str(),
            scale,
            hidden: input.hidden,
            sources: sources.as_slice(),
            parent: Some(parent.visible_layer),
            label: label.as_str(),
            family: RecordedViewFamily::Detail {
                center: [cx, cy],
                radius,
                letter,
            },
            derived,
        })
    }

    /// `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`:
    /// record one section view of the parent recorded base/projected view.
    pub(crate) fn view_section(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::ViewSection(input) => input.clone(),
            _ => {
                return Err(invalid(
                    "viewsection.payload",
                    "VIEWSECTION takes a ViewSectionInput payload",
                ))
            }
        };
        let [x1, y1] = input.start;
        let [x2, y2] = input.end;
        if !(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite())
            || !((x2 - x1).hypot(y2 - y1) > 1e-9)
        {
            return Err(invalid(
                "viewsection.cut",
                "VIEWSECTION needs two distinct finite cut-line endpoints in the parent view \
                 plane",
            ));
        }
        if !input.angle_deg.is_finite() {
            return Err(invalid(
                "viewsection.argument",
                "VIEWSECTION needs a finite ANGLE in degrees",
            ));
        }
        let angle = input.angle_deg.rem_euclid(360.0);
        let scale = validate_view_scale(input.scale, "viewsection")?;
        let drawing = self.drawing(command.document)?.clone();
        let placement = layout::placement(
            session,
            command,
            &drawing,
            &self.drawing_view_records,
            "VIEWSECTION",
        )?;
        let parent = resolve_derived_parent(
            session,
            command,
            &drawing,
            &placement.records,
            "VIEWSECTION",
            "viewsection",
        )?;
        let sources = validate_parent_sources(&drawing, &parent, "viewsection")?;
        let derived = derive_section_rows(
            &drawing,
            &sources,
            &parent.direction,
            input.hidden,
            [x1, y1],
            [x2, y2],
            angle,
        )?;
        if derived.visible.is_empty() && derived.hidden.is_empty() {
            return Err(invalid(
                "viewsection.empty",
                "the section view has no drawable parent-view geometry on the kept side of the \
                 cut line",
            ));
        }
        let letter = next_section_record_letter(&drawing)?;
        let label = format!("SECTION {letter}-{letter}");
        self.add_recorded_view(RecordedViewRequest {
            command,
            placement,
            command_name: "VIEWSECTION",
            code_prefix: "viewsection",
            direction: parent.direction.as_str(),
            scale,
            hidden: input.hidden,
            sources: sources.as_slice(),
            parent: Some(parent.visible_layer),
            label: label.as_str(),
            family: RecordedViewFamily::Section {
                start: [x1, y1],
                end: [x2, y2],
                angle,
                letter,
            },
            derived,
        })
    }
}
