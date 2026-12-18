#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// Insert one single-line TEXT into model space on the session's active layer
    /// (ADR 0019 decision F.1, P7a).
    ///
    /// The payload is the **construction input** — the captured insertion point,
    /// the typed text and the height — exactly like `CreateCircle`/`CreatePoint`,
    /// so a caller never has to pre-build a `SemanticGeometry::Text` to run the
    /// command. Every refusal changes nothing:
    ///
    /// * an empty or whitespace-only text (`tool.text_empty` semantics);
    /// * more than [`MAX_TOOL_TEXT_CHARS`] characters, counted in **characters**
    ///   (not bytes), matching the capture bound;
    /// * a text containing `\r`/`\n` (`text.single_line_newline`): an `AcDbText`
    ///   does not interpret `\P`, so storing a multi-line draft here produced an
    ///   entity that rendered over several lines and could never be re-edited by
    ///   `TEXTEDIT`. MTEXT is the multi-line channel;
    /// * a non-finite position, or a non-finite/non-positive height;
    /// * a missing active layer (the shared create funnel).
    ///
    /// The **style** is the session's current `TEXTSTYLE` text style (the
    /// `Standard` default, the `StyleId(0)` entry as the documented fallback) and
    /// its first resource key becomes the
    /// font key, so the stored text is drawn with the style's face; the resolution
    /// is [`resolve_created_text_style`], the same one MTEXT creation uses. The
    /// **alignment** is the style default (left/baseline): the `Style` table
    /// carries no alignment and TEXT creation has no justify prompt, so a
    /// per-invocation alignment would be an invented value. The **rotation** is
    /// the session typed channel
    /// ([`crate::draw_tool::ToolParameter::TextRotation`], degrees, default `0`),
    /// resolved by [`text_rotation_radians`] and stored in the domain's radians:
    /// the payload carries no rotation field, so the channel is the only source
    /// and nothing invents a second one. A single-line text is always on the `+Z`
    /// plane through its insertion point — there is no plane input to be
    /// non-`+Z` and nothing is projected.
    ///
    /// The entity goes through the shared [`Self::commit_new_entity`] funnel: one
    /// `AcDbText` entity, one transaction, one undo step, active-layer check
    /// intact.
    pub(crate) fn create_text(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::Text {
            position,
            text,
            height,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "CreateText needs a Text { position, text, height } payload".into(),
            ));
        };
        if !is_finite_point(*position) {
            return Err(CadError::InvalidInput(
                "CreateText position must be finite".into(),
            ));
        }
        if text.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "tool.text_empty: CreateText needs a non-empty, non-whitespace text".into(),
            ));
        }
        let characters = text.chars().count();
        if characters > MAX_TOOL_TEXT_CHARS {
            return Err(CadError::InvalidInput(format!(
                "tool.text_too_long: CreateText allows at most {MAX_TOOL_TEXT_CHARS} characters, \
                 got {characters}"
            )));
        }
        // TEXT is single-line: a draft with a line break would be stored as an
        // `AcDbText` the renderer draws over several lines and `TEXTEDIT` then
        // refuses. Refuse it here instead of storing a value we cannot edit.
        if has_line_break(text) {
            return Err(single_line_newline_error("CreateText"));
        }
        if !height.is_finite() || *height <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "CreateText height must be finite and positive, got {height}"
            )));
        }
        // The style is resolved from the authoritative drawing, never fabricated:
        // the session's current `TEXTSTYLE` token by name, else the documented
        // `StyleId(0)` fallback, else no
        // style at all (the import path's own convention). The resolution is
        // shared with MTEXT creation so the two cannot disagree.
        let (style, font) = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            resolve_created_text_style(document.drawing.as_ref(), session)
        };
        let geometry = SemanticGeometry::Text {
            text: text.clone(),
            position: *position,
            style,
            height: *height,
            // The `Text` payload deliberately carries no rotation (adding one
            // would be a second construction input), so the session typed channel
            // `textRotation` is the single source: degrees in, radians stored, one
            // conversion. A session at its default stores `0.0`, exactly as
            // before the parameter existed.
            rotation: text_rotation_radians(session)?,
            font,
            // Style defaults: the `Style` table has no alignment column and TEXT
            // creation has no justify prompt.
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            // Single-line TEXT creation has no width prompt.
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        };
        self.commit_new_entity(session, command, geometry, "create text")
    }
}
/// The minimum separation (world units) for two polyline vertices to count as
/// distinct. Below this a capture is a repeated single point and has no segment.
pub(crate) const MIN_POLYLINE_VERTEX_SEPARATION: f64 = 1e-12;
/// Build a straight-segment open polyline from a captured point list.
///
/// The single construction/validation point shared by both payload arms, so the
/// UI and programmatic paths cannot drift. Refuses explicitly (never a silent
/// fix-up) when there are fewer than two points, any point is non-finite, or
/// fewer than two vertices are distinct.
pub(crate) fn polyline_geometry(points: Vec<Point3>, width: f64) -> CadResult<SemanticGeometry> {
    if points.len() < 2 {
        return Err(CadError::InvalidInput(
            "CreatePolyline needs at least two points".into(),
        ));
    }
    if !points.iter().all(|point| is_finite_point(*point)) {
        return Err(CadError::InvalidInput(
            "CreatePolyline points must all be finite".into(),
        ));
    }
    let first = points[0];
    let has_distinct_vertex = points
        .iter()
        .any(|point| distance(first, *point) > MIN_POLYLINE_VERTEX_SEPARATION);
    if !has_distinct_vertex {
        return Err(CadError::InvalidInput(
            "CreatePolyline needs at least two distinct points".into(),
        ));
    }
    if !width.is_finite() || width < 0.0 {
        return Err(CadError::InvalidInput(
            "polyline.width_invalid: CreatePolyline needs a finite non-negative width".into(),
        ));
    }
    let bulges = vec![0.0; points.len()];
    Ok(SemanticGeometry::Polyline {
        points,
        bulges,
        closed: false,
        width,
    })
}
/// The typed `polylineWidth` tool parameter as the uniform PLINE width.
///
/// The channel already refuses a negative/non-finite set, so this re-checks the
/// value it reads (a session default or a future wiring bug must never store an
/// unrepresentable width) and names `polyline.width_invalid` otherwise.
pub(crate) fn polyline_width_from_session(session: &SessionState) -> CadResult<f64> {
    let width = session
        .tool_parameter(ToolParameter::PolylineWidth)
        .number()
        .ok_or_else(|| {
            CadError::InvalidInput(
                "polyline.width_invalid: the polylineWidth parameter must be a number".into(),
            )
        })?;
    if !width.is_finite() || width < 0.0 {
        return Err(CadError::InvalidInput(format!(
            "polyline.width_invalid: the polylineWidth parameter must be finite and >= 0, got \
             {width}"
        )));
    }
    Ok(width)
}
/// The minimum width/height (world units) for a rectangle to have any area.
///
/// A capture whose two corners share an `x` (zero width) or a `y` (zero height)
/// collapses to a segment or a point and has no rectangle; like
/// [`MIN_POLYLINE_VERTEX_SEPARATION`] the threshold is a tiny relative-free world
/// epsilon so an exactly-degenerate click pair is refused while any real span is
/// accepted.
pub(crate) const MIN_RECTANGLE_EXTENT: f64 = 1e-12;
/// Build the closed four-vertex rectangle through two opposite corners.
///
/// The two clicks are two opposite corners and do **not** define a winding, so the
/// four stored vertices are canonicalised to a counter-clockwise outline starting
/// at the lower-left corner:
/// `(min_x, min_y) → (max_x, min_y) → (max_x, max_y) → (min_x, max_y)`, closed.
/// This makes the stored geometry identical whichever diagonal the user clicked
/// (the click order only reaches the DXF round trip through this canonical order),
/// and gives a stable vertex order for an area/measurement consumer. The `z` plane
/// is the `+Z` work plane of the first corner.
///
/// Explicit refusals that create nothing (never a silent fix-up, projection or
/// degenerate entity): a non-finite corner; two corners that are not coplanar on
/// one `+Z` plane; and a zero-width or zero-height capture (a click-click on the
/// same axis line).
pub(crate) fn rectangle_geometry(corner1: Point3, corner2: Point3) -> CadResult<SemanticGeometry> {
    if !is_finite_point(corner1) || !is_finite_point(corner2) {
        return Err(CadError::InvalidInput(
            "CreateRectangle corners must be finite".into(),
        ));
    }
    // Flat `+Z` subset: a rectangle is a planar construction, so a corner pair
    // that is not coplanar on one plane is refused rather than projected onto the
    // first corner's plane (ADR 0015, non-planar input is NOT IMPLEMENTED).
    let z_tol = 1e-9 * (1.0 + corner1.z.abs() + corner2.z.abs());
    if (corner2.z - corner1.z).abs() > z_tol {
        return Err(CadError::InvalidInput(
            "CreateRectangle corners must lie in one +Z plane".into(),
        ));
    }
    let min_x = corner1.x.min(corner2.x);
    let max_x = corner1.x.max(corner2.x);
    let min_y = corner1.y.min(corner2.y);
    let max_y = corner1.y.max(corner2.y);
    if max_x - min_x <= MIN_RECTANGLE_EXTENT {
        return Err(CadError::InvalidInput(
            "CreateRectangle needs two corners with distinct X (zero width)".into(),
        ));
    }
    if max_y - min_y <= MIN_RECTANGLE_EXTENT {
        return Err(CadError::InvalidInput(
            "CreateRectangle needs two corners with distinct Y (zero height)".into(),
        ));
    }
    let z = corner1.z;
    let points = vec![
        Point3 {
            x: min_x,
            y: min_y,
            z,
        },
        Point3 {
            x: max_x,
            y: min_y,
            z,
        },
        Point3 {
            x: max_x,
            y: max_y,
            z,
        },
        Point3 {
            x: min_x,
            y: max_y,
            z,
        },
    ];
    Ok(SemanticGeometry::Polyline {
        bulges: vec![0.0; points.len()],
        points,
        closed: true,
        width: 0.0,
    })
}
