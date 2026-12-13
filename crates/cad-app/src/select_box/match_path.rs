#![allow(unused_imports, unused_macros)]
use super::*;

/// Which predicate produced a match. Reported in the `select.box.count`
/// diagnostic so an approximate/AABB result is never mistaken for an exact one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MatchPath {
    /// WINDOW: conservative AABB fully inside.
    Window,
    /// CROSSING: exact segment/polyline rectangle clip.
    Exact,
    /// CROSSING: chord-tessellated curve rectangle clip.
    Approximate,
    /// CROSSING: conservative AABB only.
    Aabb,
}
impl MatchPath {
    fn rank(self) -> u8 {
        match self {
            MatchPath::Exact => 0,
            MatchPath::Approximate => 1,
            MatchPath::Aabb | MatchPath::Window => 2,
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rect {
    min: (f64, f64),
    max: (f64, f64),
}
impl Rect {
    pub(crate) fn from_corners(a: Point3, b: Point3) -> Self {
        Rect {
            min: (a.x.min(b.x), a.y.min(b.y)),
            max: (a.x.max(b.x), a.y.max(b.y)),
        }
    }

    pub(crate) fn width(self) -> f64 {
        self.max.0 - self.min.0
    }

    pub(crate) fn height(self) -> f64 {
        self.max.1 - self.min.1
    }

    fn center_half(self) -> ([f64; 2], [f64; 2]) {
        (
            [
                (self.min.0 + self.max.0) * 0.5,
                (self.min.1 + self.max.1) * 0.5,
            ],
            [self.width() * 0.5, self.height() * 0.5],
        )
    }

    pub(crate) fn contains_point(self, point: Point3) -> bool {
        point.x >= self.min.0
            && point.x <= self.max.0
            && point.y >= self.min.1
            && point.y <= self.max.1
    }

    /// Whether a conservative world AABB is fully inside (WINDOW).
    pub(crate) fn contains_aabb(self, min: Point3, max: Point3) -> bool {
        min.x >= self.min.0 && max.x <= self.max.0 && min.y >= self.min.1 && max.y <= self.max.1
    }

    /// Whether a conservative world AABB intersects or touches (CROSSING
    /// broad phase).
    fn intersects_aabb(self, min: Point3, max: Point3) -> bool {
        max.x >= self.min.0 && min.x <= self.max.0 && max.y >= self.min.1 && min.y <= self.max.1
    }
}
impl Application {
    pub(crate) fn select_in_box(
        &self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::BoxSelect {
            rect_logical,
            crossing,
            mode,
        } = &command.payload
        else {
            return Err(CadError::InvalidInput(
                "SelectInBox needs a BoxSelect payload".into(),
            ));
        };
        let (crossing, mode) = (*crossing, *mode);

        if !rect_logical.iter().flatten().all(|value| value.is_finite()) {
            return Err(CadError::InvalidInput(
                "box selection corners must be finite".into(),
            ));
        }

        let document = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        if document.id != command.document {
            return Err(CadError::StaleResult);
        }
        if session.active_space != SpaceId::Model {
            return Err(CadError::Unsupported(
                "SelectInBox currently supports model space only".into(),
            ));
        }
        // Mirror `select_at_mode`: a live point/face capture owns the pointer, so
        // a box gesture must not rewrite the selection underneath it. The one
        // exception is a capture **waiting for its pre-selection** (HATCH,
        // DIVIDE, SCALETEXT): there the box is exactly how the user picks the
        // boundary/object set the command will consume. The outcome stays
        // side-effect free in the refused case.
        if !matches!(session.tool, ToolState::Idle | ToolState::Selecting)
            && !session.selection_waiting()
        {
            return Ok(box_selection_outcome(0, "none"));
        }

        let viewport = self
            .workspace
            .viewports
            .get(&command.viewport)
            .ok_or_else(|| CadError::InvalidInput("unknown viewport".into()))?;
        let size = viewport.logical_size;
        if !size.iter().all(|value| value.is_finite() && *value > 0.0) {
            return Err(CadError::InvalidInput(
                "box selection viewport size must be finite and positive".into(),
            ));
        }
        // The plan mapping is the same one picking uses for a canvas point. A
        // perspective/3D view has no plan mapping: 3D box selection is an
        // explicit NOT IMPLEMENTED refusal.
        let first = viewport
            .screen_to_world(rect_logical[0], size)
            .ok_or_else(|| {
                CadError::Unsupported("SelectInBox requires the orthographic plan view".into())
            })?;
        let second = viewport
            .screen_to_world(rect_logical[1], size)
            .ok_or_else(|| {
                CadError::Unsupported("SelectInBox requires the orthographic plan view".into())
            })?;
        let rect = Rect::from_corners(first, second);
        if !rect.width().is_finite()
            || !rect.height().is_finite()
            || rect.width() <= 0.0
            || rect.height() <= 0.0
        {
            return Err(CadError::InvalidInput(
                "box selection rectangle must be non-degenerate".into(),
            ));
        }

        let database = document.drawing.as_ref();
        // Box selection reads the same catalogue click/hover/SELECTALL use,
        // including the vendor stand-in for an opaque entity (ADR-0028 D2).
        let vendor = self.vendor_representations.as_deref();
        // One layer-table scan per command, shared by the preflight walk and the
        // selection walk (block members are judged on their effective layer).
        let scope = database.root_layer_scope();
        // The pick builder silently skips cycles/depth limits; preflight the same
        // visible tree `select_all` refuses on before trusting its catalogue.
        for entity in database.model_space() {
            validate_branch_with_vendor(database, session, entity, scope, &mut Vec::new(), vendor)?;
        }

        let mut matched: Vec<_> = Vec::new();
        let mut path_counts = [0usize; 3]; // exact, approximate, aabb
        for item in drawing_pick_items_with_vendor(database, command.document, vendor) {
            let visible = ref_visibility(
                database,
                &session.layer_overrides,
                &session.hidden_entities,
                scope,
                &item.source,
            )
            .ok_or(CadError::StaleResult)?;
            if !visible {
                continue;
            }
            let Some((bounds_min, bounds_max)) = pick_world_bounds(&item.geometry, &item.transform)
            else {
                // No conservative box: never fabricate an inclusion.
                continue;
            };
            let path = if crossing {
                crossing_path(&item.geometry, &item.transform, rect)
            } else if rect.contains_aabb(bounds_min, bounds_max) {
                // Sound but conservative: see the module comment on under-selection.
                Some(MatchPath::Window)
            } else {
                None
            };
            match path {
                Some(MatchPath::Window) => {
                    matched.push(item.source);
                }
                Some(MatchPath::Exact) => {
                    path_counts[0] += 1;
                    matched.push(item.source);
                }
                Some(MatchPath::Approximate) => {
                    path_counts[1] += 1;
                    matched.push(item.source);
                }
                Some(MatchPath::Aabb) => {
                    path_counts[2] += 1;
                    matched.push(item.source);
                }
                None => {}
            }
        }

        let count = matched.len();
        apply_selection(session, matched, mode);

        // Machine keys only: the shell/localization layer owns the prose. `count`
        // is the number of box matches, not the post-merge selection size.
        let precision = if !crossing {
            "window"
        } else {
            match (path_counts[0] > 0, path_counts[1] > 0, path_counts[2] > 0) {
                (false, false, false) => "none",
                (true, false, false) => "exact",
                (false, true, false) => "approximate",
                (false, false, true) => "aabb",
                _ => "mixed",
            }
        };
        Ok(box_selection_outcome(count, precision))
    }
}
/// The single stable box-selection diagnostic (`select.box.count`), shaped so a
/// refusal and a real result are reported the same way. `count=0` is a result,
/// never a silent empty success (ADR 0014 B.8).
pub(crate) fn box_selection_outcome(count: usize, precision: &str) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "select.box.count".into(),
            message: format!("count={count};precision={precision}"),
        }],
        measurement: None,
        point_report: None,
    }
}
/// Exact/approximate CROSSING test for one pick item, in world space.
pub(crate) fn crossing_path(
    geometry: &SemanticGeometry,
    transform: &Transform3,
    rect: Rect,
) -> Option<MatchPath> {
    // Conservative broad phase first: a missed AABB cannot be a hit.
    let (bounds_min, bounds_max) = pick_world_bounds(geometry, transform)?;
    if !rect.intersects_aabb(bounds_min, bounds_max) {
        return None;
    }
    let world = if *transform == Transform3::identity() {
        Cow::Borrowed(geometry)
    } else {
        match transform_geometry(geometry, transform) {
            Ok(world) => Cow::Owned(world),
            // The AABB already includes the transform and intersects; without a
            // transformable geometry we cannot do better, and say so.
            Err(_) => return Some(MatchPath::Aabb),
        }
    };
    classify_world(&world, rect)
}
/// Whether a geometry (with its transform) intersects or touches the rectangle,
/// reusing the exact CROSSING hit test.
///
/// This is the shared "partial" predicate for the STRETCH enclosure classifier
/// (ADR 0016 decision E): STRETCH must not keep a second, drifting copy of the
/// crossing test, so the two commands consume one implementation.
pub(crate) fn geometry_hits_rect(
    geometry: &SemanticGeometry,
    transform: &Transform3,
    rect: Rect,
) -> bool {
    crossing_path(geometry, transform, rect).is_some()
}
/// Classify a geometry already in world coordinates against the rectangle.
pub(crate) fn classify_world(geometry: &SemanticGeometry, rect: Rect) -> Option<MatchPath> {
    let (bounds_min, bounds_max) = pick_world_bounds(geometry, &Transform3::identity())?;
    if !rect.intersects_aabb(bounds_min, bounds_max) {
        return None;
    }
    match geometry {
        SemanticGeometry::Line { start, end } => {
            segment_hits(*start, *end, rect).then_some(MatchPath::Exact)
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if points.len() < 2 {
                return None;
            }
            if bulges.iter().any(|bulge| bulge.abs() > 1e-12) {
                // A bulge segment is a circular arc, not the chord; the exact
                // chord test would be a different shape. No public segment-wise
                // bulge tessellator is reachable from this crate without a Cargo
                // dependency, so the conservative AABB bound (reported as `aabb`)
                // is used rather than a silently wrong chord.
                return Some(MatchPath::Aabb);
            }
            let mut polyline = points.clone();
            if *closed {
                polyline.push(points[0]);
            }
            let (center, half) = rect.center_half();
            (!clip_polyline_to_rect(&polyline, center, half).is_empty()).then_some(MatchPath::Exact)
        }
        SemanticGeometry::Arc { .. }
        | SemanticGeometry::Circle { .. }
        | SemanticGeometry::Ellipse { .. } => approximate_curve_path(geometry, rect),
        SemanticGeometry::Point(point) => rect.contains_point(*point).then_some(MatchPath::Exact),
        SemanticGeometry::Compound(children) => children
            .iter()
            .filter_map(|child| classify_world(child, rect))
            .min_by_key(|path| path.rank()),
        // A dimension classifies exactly like the equivalent compound, so a
        // box selection keeps precise per-child matching instead of degrading
        // to AABB (ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => dimension
            .display()
            .iter()
            .filter_map(|child| classify_world(child, rect))
            .min_by_key(|path| path.rank()),
        // A hatch classifies exactly like the equivalent compound, so a box
        // selection keeps precise per-child matching instead of degrading to the
        // item AABB (ADR 0018 E).
        SemanticGeometry::Hatch(hatch) => hatch
            .display()
            .iter()
            .filter_map(|child| classify_world(child, rect))
            .min_by_key(|path| path.rank()),
        // A multileader classifies exactly like the compound it used to be, so
        // a box selection keeps precise per-child matching (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => multileader
            .display()
            .iter()
            .filter_map(|child| classify_world(child, rect))
            .min_by_key(|path| path.rank()),
        // A table classifies exactly like the compound it used to be, so a box
        // selection keeps precise per-child matching.
        SemanticGeometry::Table(table) => table
            .display()
            .iter()
            .filter_map(|child| classify_world(child, rect))
            .min_by_key(|path| path.rank()),
        // Splines have no rectangle tessellator reachable from this crate
        // without a Cargo dependency (frozen for this change); the honest path
        // is the conservative AABB with an `aabb` report.
        // Mesh/Text/Shape/Image/Mask/Insert/Opaque likewise fall back to the
        // AABB bound already carried by the pick item.
        _ => Some(MatchPath::Aabb),
    }
}
/// Exact rectangle clip of one straight segment.
pub(crate) fn segment_hits(start: Point3, end: Point3, rect: Rect) -> bool {
    if start == end {
        return rect.contains_point(start);
    }
    let (center, half) = rect.center_half();
    !clip_polyline_to_rect(&[start, end], center, half).is_empty()
}
/// Chord-tessellate a conic and clip the resulting polyline.
///
/// Uses the representation layer's `ConicSegment`, which delegates to the same
/// `cad_geometry::tessellate_geometry` the snap/preview code uses. The result is
/// therefore the same chord approximation, and is reported as approximate.
pub(crate) fn approximate_curve_path(geometry: &SemanticGeometry, rect: Rect) -> Option<MatchPath> {
    let Some(points) = conic_points(geometry) else {
        return Some(MatchPath::Aabb);
    };
    if points.len() < 2 {
        return Some(MatchPath::Aabb);
    }
    let (center, half) = rect.center_half();
    if clip_polyline_to_rect(&points, center, half).is_empty() {
        None
    } else {
        Some(MatchPath::Approximate)
    }
}
