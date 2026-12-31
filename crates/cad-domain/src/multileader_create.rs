//! The MULTILEADER **creation** path: the two-vertex definition ADR 0019
//! decision F.2 derives from a captured arrow position, a landing point and the
//! annotation text, plus the modelled creation options. The multi-vertex form
//! ([`MultiLeaderGeometry::created_with_vertices`]) feeds the same single
//! derivation with extra typed bends between the arrow and the landing point.
//!
//! Split out of `multileader.rs` for the code-size gate. The rule itself is
//! unchanged: one root, one line and the display derived by the single
//! [`MultiLeaderGeometry::new`] builder — this module adds **no** second
//! derivation.

use crate::dimension_synthesis::{is_finite_point, sub};
use crate::multileader::{
    length3, MLeaderBlockContent, MLeaderContent, MLeaderCreateContent, MLeaderCreateOptions,
    MLeaderLine, MLeaderPathType, MLeaderReserved, MLeaderRoot, MLeaderStyleValues, MLeaderText,
    MLeaderToleranceContent, MultiLeaderGeometry, MultiLeaderParts, PlaneFrame,
    CREATED_TEXT_ATTACHMENT_POINT,
};
use crate::{CadError, CadResult, Point3};

/// The largest number of leader vertices a **typed creation** may supply.
///
/// This is an input budget, not a model limit: DXF `LEADER_LINE` and the stored
/// [`MLeaderLine`] both carry an arbitrary vertex list (import/export round-trip
/// it, and `MLEADEREDIT PATHTYPE SPLINE` accepts up to
/// [`MAX_SPLINE_LEADER_POINTS`](crate::MAX_SPLINE_LEADER_POINTS) vertices). The
/// typed `MLEADER ... PATH <count> ...` creation line is bounded so a single
/// command cannot build an unbounded display path; a count outside
/// `2..=MAX_CREATED_LEADER_VERTICES` is the named `mleader.point_budget`
/// refusal and writes nothing.
pub const MAX_CREATED_LEADER_VERTICES: usize = 64;

impl MultiLeaderGeometry {
    /// Build a multileader from a **creation** capture: the arrow position, the
    /// landing point (the content connection point) and the annotation text
    /// (ADR 0019 decision F.2, P7c).
    ///
    /// The definition is one root, one line and **two vertices**, joined straight:
    ///
    /// * vertex 1 is the captured arrow position;
    /// * vertex 2 is the **dogleg start**, derived from the captured landing point
    ///   and the style's dogleg length: the dogleg runs horizontally toward the
    ///   text (the side the landing point lies on) for `dogleg_length`, so the
    ///   second vertex is `landing - (dogleg_length · side)` and the display's
    ///   dogleg (which starts at the last vertex and stops `landing_gap` short of
    ///   the connection point) is exactly that segment minus the gap;
    /// * the text sits at the landing point with the style's height and the
    ///   style's vertical attachment, centred horizontally (see
    ///   [`CREATED_TEXT_ATTACHMENT_POINT`]).
    ///
    /// Nothing is invented beyond those derivations: the typeface, sizes, gap,
    /// dogleg length and path type all come from the caller's resolved style
    /// snapshot (the `MLeaderStyle` table), and `override_mask` stays `0` because
    /// a created leader overrides none of its style's values.
    ///
    /// This is [`Self::created_with_options`] with every option left at its
    /// resolved-style default; the derivation itself lives there (one rule, not
    /// two).
    ///
    /// An empty (or whitespace-only) `text` creates a **content-less** leader —
    /// arrow, leader line, dogleg and no annotation, a real AutoCAD case — and
    /// stores [`MLeaderContent::None`] with an empty string.
    ///
    /// Refusals (each changes nothing; the caller opens no transaction):
    /// non-finite points, a pair that is not coplanar on one `+Z` plane, an
    /// invisible path type, a non-positive or non-finite style size, a landing
    /// point no farther than the style's dogleg length, and a degenerate leader
    /// segment.
    pub fn created(
        style: MLeaderStyleValues,
        style_name: String,
        left_attachment: i16,
        arrow: Point3,
        landing: Point3,
        text: String,
    ) -> CadResult<Self> {
        Self::created_with_options(
            style,
            style_name,
            left_attachment,
            arrow,
            landing,
            text,
            MLeaderCreateOptions::default(),
        )
    }

    /// [`Self::created`] with the modelled creation options (ADR 0019 F.2).
    ///
    /// `style_left_attachment` is the style's resolved vertical attachment and is
    /// what the leader stores unless [`MLeaderCreateOptions::left_attachment`]
    /// overrides it. Every other derivation is the one `created` rule:
    ///
    /// * the dogleg length is [`MLeaderCreateOptions::dogleg_length`] when set,
    ///   the style's `landing_distance` otherwise, and the second vertex is
    ///   `landing - direction · length`;
    /// * the dogleg direction is [`MLeaderCreateOptions::dogleg_angle`] when set
    ///   (the direction the dogleg travels toward the annotation), the arrow/text
    ///   side otherwise. It is stored verbatim as `LEADER 11`, so a reload reads
    ///   exactly the direction that was asked for;
    /// * the text carries the effective attachment pair (see
    ///   [`MLeaderCreateOptions`]) and the effective text angle type: the
    ///   option's mode when set (with the `0x2000` override bit only when it
    ///   differs from the style's), the style's mode otherwise;
    /// * the leader line's path type is the option's `LINE`/`SPLINE` when set
    ///   (stored with the per-line override bit `1`), the resolved style path
    ///   otherwise; an invisible path is refused by name;
    /// * an empty text creates a content-less leader ([`MLeaderContent::None`],
    ///   empty string) instead of being refused.
    ///
    /// Refusals beyond [`Self::created`]'s (all named, nothing written):
    /// `mleader.option_dogleg` (non-finite or non-positive length),
    /// `mleader.option_angle` (non-finite angle), `mleader.option_attachment`
    /// (a horizontal code outside `1..=3` or a vertical code outside `0..=10`),
    /// `mleader.path_type` (an invisible path type).
    pub fn created_with_options(
        style: MLeaderStyleValues,
        style_name: String,
        style_left_attachment: i16,
        arrow: Point3,
        landing: Point3,
        text: String,
        options: MLeaderCreateOptions,
    ) -> CadResult<Self> {
        Self::created_with_content(
            style,
            style_name,
            style_left_attachment,
            arrow,
            landing,
            MLeaderCreateContent::Text(text),
            options,
        )
    }

    /// [`Self::created_with_options`] with an explicit annotation **content
    /// kind** (block / MText / tolerance).
    ///
    /// [`MLeaderCreateContent::Text`] is the pre-existing rule, byte for byte: an
    /// empty string creates the content-less leader and a non-empty one MText
    /// content. The other two kinds are the typed `MLEADER CONTENT …` options:
    ///
    /// * **block** — the leader's content is the resolved block placed at the
    ///   landing point with unit scale and no rotation
    ///   ([`MLeaderBlockContent::placed`]). The blocker resolution happens in the
    ///   command layer, which owns the drawing's block table; the domain only
    ///   stores the identity it is given.
    /// * **tolerance** — the leader's content is a feature-control frame whose
    ///   string is the typed `|`-separated text and whose cell height is the
    ///   resolved style's text height (the `TOLERANCE` command's own rule is the
    ///   session `textHeight`; a created leader has no session parameter channel,
    ///   so the style is the one authority).
    ///
    /// Refusals beyond [`Self::created`]'s (all named, nothing written):
    /// `mleader.block_content_invalid`, `mleader.tolerance_text_required`,
    /// `mleader.tolerance_height`.
    pub fn created_with_content(
        style: MLeaderStyleValues,
        style_name: String,
        style_left_attachment: i16,
        arrow: Point3,
        landing: Point3,
        content: MLeaderCreateContent,
        options: MLeaderCreateOptions,
    ) -> CadResult<Self> {
        Self::created_with_vertices(
            style,
            style_name,
            style_left_attachment,
            &[arrow, landing],
            content,
            options,
        )
    }

    /// [`Self::created_with_content`] with an explicit **vertex list** (the
    /// multi-vertex creation path).
    ///
    /// `vertices` is the captured leader run: the first point is the arrow, the
    /// last is the landing/content connection point and the points between them
    /// are extra bends. The resulting line is
    /// `[arrow, bends…, dogleg_start]` where `dogleg_start` is derived from the
    /// landing point and the dogleg length exactly as the two-point rule does,
    /// so the last supplied point is still the landing point (never a leader
    /// vertex) and the derived dogleg is unchanged. Supplying exactly two points
    /// is byte-for-byte the pre-existing [`Self::created_with_content`] rule
    /// (`created_with_content` delegates here with `&[arrow, landing]`).
    ///
    /// Extra refusals beyond the two-point rule, all named and writing nothing:
    ///
    /// * `mleader.point_budget` — the vertex list is shorter than 2 or longer
    ///   than [`MAX_CREATED_LEADER_VERTICES`];
    /// * `mleader.points_not_finite` — any supplied vertex is non-finite;
    /// * `mleader.plane` — the vertices are not all on one `+Z` plane;
    /// * `mleader.leader_degenerate` — two **consecutive** path vertices
    ///   (including the derived dogleg start) coincide. Collinear vertices are
    ///   deliberately allowed for both path types: a straight leader may run
    ///   through collinear points and a spline through collinear control points
    ///   is still the exact straight curve, so collinearity is not a defect.
    pub fn created_with_vertices(
        style: MLeaderStyleValues,
        style_name: String,
        style_left_attachment: i16,
        vertices: &[Point3],
        content: MLeaderCreateContent,
        options: MLeaderCreateOptions,
    ) -> CadResult<Self> {
        if vertices.len() < 2 || vertices.len() > MAX_CREATED_LEADER_VERTICES {
            return Err(CadError::InvalidInput(format!(
                "mleader.point_budget: a created leader takes between 2 and \
                 {MAX_CREATED_LEADER_VERTICES} leader points (the arrow, the optional typed bends \
                 and the landing point), got {}",
                vertices.len()
            )));
        }
        let arrow = vertices[0];
        let landing = *vertices
            .last()
            .expect("a vertex list of at least two points");
        let bends = &vertices[1..vertices.len() - 1];
        if !vertices.iter().all(|point| is_finite_point(*point)) {
            return Err(CadError::InvalidInput(
                "mleader.points_not_finite: every leader vertex (arrow, bends and landing) must \
                 be finite"
                    .into(),
            ));
        }
        if vertices
            .iter()
            .any(|point| (point.z - arrow.z).abs() > 1e-9 * (1.0 + arrow.z.abs() + point.z.abs()))
        {
            return Err(CadError::InvalidInput(
                "mleader.plane: every leader vertex must lie in one +Z plane".into(),
            ));
        }
        // An empty text is a real AutoCAD case: the leader keeps its arrow, line
        // and dogleg and stores no annotation. The content kind is derived from
        // the typed text for `MLeaderCreateContent::Text`, and the normalised
        // empty string is stored so a reload reads the same content kind back.
        // The other two kinds carry their own payload and never store an
        // annotation string.
        let (content, text) = match content {
            MLeaderCreateContent::Text(text) => {
                if text.trim().is_empty() {
                    (MLeaderContent::None, String::new())
                } else {
                    (MLeaderContent::Text, text)
                }
            }
            MLeaderCreateContent::Block {
                block,
                name,
                base_point,
            } => {
                // The content point receives the block's **base point**, exactly
                // like an `INSERT`; without a stored base point there is nothing
                // to place it by, and a zero would be a guess.
                let Some(base_point) = base_point else {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.block_metadata_missing: block {block:?} has no stored base \
                         point, so its content cannot be placed at the landing point; nothing \
                         was written"
                    )));
                };
                (
                    MLeaderContent::Block(MLeaderBlockContent::placed(
                        block, name, base_point, landing,
                    )),
                    String::new(),
                )
            }
            MLeaderCreateContent::Tolerance { text } => {
                // The frame's height is the resolved style's text height (a
                // created leader has no session height channel). A height that
                // cannot size a frame is the tolerance's own named refusal rather
                // than the generic style one, so the caller learns which value
                // was unusable.
                if !style.text_height.is_finite() || style.text_height <= 0.0 {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.tolerance_height: the tolerance frame height (the resolved \
                         style text height) must be finite and positive, got {}",
                        style.text_height
                    )));
                }
                (
                    MLeaderContent::Tolerance(MLeaderToleranceContent {
                        text,
                        height: style.text_height,
                    }),
                    String::new(),
                )
            }
        };
        let path_type = options.path_type.unwrap_or(style.path_type);
        if path_type == MLeaderPathType::Invisible {
            return Err(CadError::Unsupported(
                "mleader.path_type: an invisible leader path draws no leader line and cannot be \
                 created; creation supports the straight-line (LINE) and spline (SPLINE) path \
                 types"
                    .into(),
            ));
        }
        let path_override = options.path_type.is_some();
        let dogleg_length = match options.dogleg_length {
            Some(value) => {
                if !value.is_finite() || value <= 0.0 {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.option_dogleg: the requested dogleg length must be finite and \
                         positive, got {value}"
                    )));
                }
                value
            }
            None => style.landing_distance,
        };
        if !dogleg_length.is_finite() || dogleg_length <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "mleader.style_invalid: the dogleg length must be finite and positive, got \
                 {dogleg_length}"
            )));
        }
        if !style.text_height.is_finite() || style.text_height <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "mleader.style_invalid: the text height must be finite and positive, got {}",
                style.text_height
            )));
        }
        // `QLEADER ARROW OFF` stores the arrowhead on the **line** (size `0` +
        // the per-line override bit), so a style that draws no arrowhead is only
        // unusable when the created line is expected to draw one.
        let draw_arrowhead = options.arrowhead.unwrap_or(true);
        if draw_arrowhead && (!style.arrowhead_size.is_finite() || style.arrowhead_size <= 0.0) {
            return Err(CadError::InvalidInput(format!(
                "mleader.style_invalid: the arrowhead size must be finite and positive, got {}",
                style.arrowhead_size
            )));
        }
        if !style.arrowhead_size.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "mleader.style_invalid: the arrowhead size must be finite, got {}",
                style.arrowhead_size
            )));
        }
        if !style.landing_gap.is_finite() || style.landing_gap < 0.0 {
            return Err(CadError::InvalidInput(format!(
                "mleader.style_invalid: the landing gap must be finite and non-negative, got {}",
                style.landing_gap
            )));
        }
        // The text side: the dogleg points from the leader toward the landing
        // point along +X when the text is to the right, -X when it is to the
        // left. An exactly vertical leader (equal X) takes +X, the reading
        // direction, rather than inventing a side from the Y delta. An explicit
        // `dogleg_angle` replaces that derivation with the requested direction
        // (still the direction the dogleg travels toward the annotation).
        let (direction_x, direction_y) = match options.dogleg_angle {
            Some(angle) => {
                if !angle.is_finite() {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.option_angle: the requested dogleg angle must be finite, got \
                         {angle}"
                    )));
                }
                // `sin_cos` is (sin, cos); the direction is (cos, sin).
                let (sin, cos) = angle.sin_cos();
                (cos, sin)
            }
            None => {
                let side = if landing.x < arrow.x { -1.0 } else { 1.0 };
                (side, 0.0)
            }
        };
        // The two attachment codes were preserved verbatim by the import path, so
        // the ranges below are the DXF codes the writer maps one-to-one (entity
        // `179`/`173`, `CONTEXT_DATA 171`/`174`).
        let attachment_point = match options.attachment_point {
            Some(value) => {
                if !(1..=3).contains(&value) {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.option_attachment: the horizontal text attachment must be one of \
                         1 (left), 2 (centre) or 3 (right), got {value}"
                    )));
                }
                value
            }
            None => CREATED_TEXT_ATTACHMENT_POINT,
        };
        let left_attachment = match options.left_attachment {
            Some(value) => {
                if !(0..=10).contains(&value) {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.option_attachment: the vertical text attachment must be one of \
                         the DXF codes 0..=10, got {value}"
                    )));
                }
                value
            }
            None => style_left_attachment,
        };
        let dogleg_start = Point3 {
            x: landing.x - direction_x * dogleg_length,
            y: landing.y - direction_y * dogleg_length,
            z: landing.z,
        };
        let span = length3(sub(arrow, landing));
        if span <= dogleg_length {
            return Err(CadError::InvalidInput(format!(
                "mleader.landing_too_close: the landing point must be farther from the arrow \
                 position than the style dogleg length {dogleg_length}, got {span}"
            )));
        }
        // The path vertices: the arrow, the typed bends and the derived dogleg
        // start. For the legacy two-point rule this is `[arrow, dogleg_start]`
        // and the refusal is the pre-existing one; with bends, every consecutive
        // pair (including the first arrow→bend and the last bend→dogleg-start
        // pair) must have positive length so no zero-length segment is stored.
        let mut line_points: Vec<Point3> = Vec::with_capacity(vertices.len());
        line_points.push(arrow);
        line_points.extend_from_slice(bends);
        line_points.push(dogleg_start);
        if bends.is_empty() {
            if length3(sub(arrow, dogleg_start)) <= 1e-12 {
                return Err(CadError::InvalidInput(
                    "mleader.leader_degenerate: the arrow position and the derived dogleg start \
                     coincide"
                        .into(),
                ));
            }
        } else {
            for (index, pair) in line_points.windows(2).enumerate() {
                if length3(sub(pair[0], pair[1])) <= 1e-12 {
                    return Err(CadError::InvalidInput(format!(
                        "mleader.leader_degenerate: leader vertices {index} and {} coincide \
                         (consecutive path vertices must differ); nothing was written",
                        index + 1
                    )));
                }
            }
        }
        // The text angle type: the option's mode when set, the style's otherwise.
        // The entity value only needs the `0x2000` override bit when it actually
        // differs from the style, so a request equal to the style stays an
        // inherited value (and a plain creation keeps `override_mask == 0`).
        let text_angle_type = options.text_angle.unwrap_or(style.text_angle_type);
        let mut override_mask = 0u32;
        if text_angle_type != style.text_angle_type {
            override_mask |= crate::MASK_TEXT_ANGLE;
        }
        let style = MLeaderStyleValues {
            text_angle_type,
            path_type,
            ..style
        };
        let height = style.text_height;
        let parts = MultiLeaderParts {
            style: style.clone(),
            style_name,
            override_mask,
            content,
            text: MLeaderText {
                string: text,
                location: landing,
                rotation: 0.0,
                height,
                width: 0.0,
                attachment_point,
                left_attachment,
            },
            roots: vec![MLeaderRoot {
                leader_index: 0,
                landing_point: landing,
                // The dogleg's own direction (start -> connection point); the
                // exporter writes it verbatim as LEADER group 11 and the import
                // reads it verbatim, so it is not re-derived on reload.
                dogleg_vector: Point3 {
                    x: direction_x,
                    y: direction_y,
                    z: 0.0,
                },
                dogleg_length,
            }],
            lines: vec![MLeaderLine {
                root_index: 0,
                index: 0,
                points: line_points,
                path_type,
                // The arrowhead override is the one per-line flag creation sets:
                // `ARROW OFF` pins size `0` on the line so a reload reads it from
                // the entity instead of the style.
                override_flags: (if draw_arrowhead {
                    0
                } else {
                    MLeaderLine::ARROWHEAD_SIZE
                }) | (if path_override {
                    MLeaderLine::PATH_TYPE
                } else {
                    0
                }),
                arrowhead_size: if draw_arrowhead {
                    style.arrowhead_size
                } else {
                    0.0
                },
                arrowhead_handle: None,
            }],
            reserved: MLeaderReserved::default(),
            plane: PlaneFrame::default(),
        };
        Self::new(parts)
    }
}
