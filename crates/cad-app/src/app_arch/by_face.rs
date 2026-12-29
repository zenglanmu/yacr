//! `WALLBYFACE` / `ROOFBYFACE`: extrude one selected planar B-rep face into a
//! BIM-tagged exact solid.
//!
//! The current selection must be exactly one **face sub-element** reference
//! (`brep:face:<shell>/<face>`) of one top-level `Body3d` of this document that
//! carries an exact B-Rep. The target face must be a `BrepSurface::Plane` with
//! exactly one boundary loop, and every boundary edge must be a straight
//! `BrepCurve::Line` (at least three vertices, connected, closed, with no
//! zero-length edge and non-zero area). `WALLBYFACE` creates BIM category
//! `wall`, `ROOFBYFACE` category `roof`; each inserts one exact `AcDb3dSolid`
//! plus its declared BIM identity in one revision / one undo step.
//!
//! # Direction convention
//!
//! The closed face polygon is extruded `thickness` along the face's **outward**
//! normal: the placement-mapped `BrepSurface::Plane.normal`, negated when the
//! face is `reversed` (the same outward convention as `THICKEN` and
//! `resolve_mate_ref`). A box's top face (`+Z`) therefore grows upward and its
//! `+X` side face grows in `+X`; the base polygon stays on the selected face.
//! The loop is wound counter-clockwise about that outward normal before the
//! extrusion, so the prism is built from the face's own outer boundary.
//!
//! # Deliberate subset (NOT IMPLEMENTED)
//!
//! Curved faces (`<marker>.not_planar`), faces with inner loops / holes
//! (`<marker>.unsupported_face`), curved or degenerate boundary loops
//! (`<marker>.unsupported_face`), non-body rows (`<marker>.not_body`), bodies
//! without an exact B-Rep (`<marker>.no_exact`) and malformed or non-face keys
//! (`<marker>.not_face`) are refused by name and never approximated. A carrier
//! without a solid modeler refuses through `exact_solid` with
//! `unsupported-runtime: solid-modeler`. Every refusal happens before staging,
//! so the drawing, its revision and undo history stay untouched. Areas and
//! volumes are drawing units.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_domain::{Body3d, BrepCurve, BrepPlacement, BrepSurface, Point3, SemanticGeometry};

/// Vertex-coincidence tolerance for the face boundary loop.
const FACE_LOOP_TOLERANCE: f64 = 1e-9;
/// Smallest accepted planar polygon area (drawing units squared).
const FACE_AREA_TOLERANCE: f64 = 1e-12;

/// Which by-face BIM element a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ByFaceKind {
    Wall,
    Roof,
}

impl ByFaceKind {
    /// The stored BIM category (`wall` / `roof`).
    fn category(self) -> &'static str {
        match self {
            ByFaceKind::Wall => "wall",
            ByFaceKind::Roof => "roof",
        }
    }

    /// The auto-name prefix (`Wall` / `Roof`).
    fn name_prefix(self) -> &'static str {
        match self {
            ByFaceKind::Wall => "Wall",
            ByFaceKind::Roof => "Roof",
        }
    }

    /// The stable marker prefix of every error/diagnostic code.
    fn marker(self) -> &'static str {
        match self {
            ByFaceKind::Wall => "wallbyface",
            ByFaceKind::Roof => "roofbyface",
        }
    }

    /// The upper-case command spelling used in messages.
    fn command(self) -> &'static str {
        match self {
            ByFaceKind::Wall => "WALLBYFACE",
            ByFaceKind::Roof => "ROOFBYFACE",
        }
    }

    /// A `<marker>.<suffix>` input refusal.
    fn invalid(self, suffix: &str, detail: impl std::fmt::Display) -> CadError {
        invalid(&format!("{}.{suffix}", self.marker()), detail)
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn normalized(v: Point3) -> Option<Point3> {
    let length = v.x.hypot(v.y).hypot(v.z);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

/// One planar face polygon extracted from a B-Rep face.
struct FacePrism {
    /// World-space vertices, wound counter-clockwise about `normal`.
    points: Vec<Point3>,
    /// Unit outward face normal (placement-mapped, `reversed` applied).
    normal: Point3,
    /// World elevation of the face's plane origin, for the `Level` pset.
    origin_z: f64,
    /// World area of the polygon.
    area: f64,
}

/// Parse `brep:face:<shell>/<face>` into the two numeric ids.
fn parse_face_key(key: &str) -> Option<(u32, u32)> {
    let rest = key.strip_prefix("brep:face:")?;
    let (shell, face) = rest.split_once('/')?;
    Some((shell.parse::<u32>().ok()?, face.parse::<u32>().ok()?))
}

/// Read the single planar straight-line boundary loop of one B-Rep face.
fn face_prism(body: &Body3d, face_key: &str, kind: ByFaceKind) -> CadResult<FacePrism> {
    let brep = body.exact_brep().ok_or_else(|| {
        kind.invalid(
            "no_exact",
            format!(
                "{} needs a body with an exact B-Rep; this body has none",
                kind.command()
            ),
        )
    })?;
    let Some((shell_id, face_id)) = parse_face_key(face_key) else {
        return Err(kind.invalid(
            "not_face",
            format!(
                "the selected sub-element key must spell brep:face:<shell>/<face>, got {face_key:?}"
            ),
        ));
    };
    let shell = brep
        .shells
        .iter()
        .find(|shell| shell.id == shell_id)
        .ok_or_else(|| {
            kind.invalid(
                "not_face",
                format!("the selected shell {shell_id} does not exist in the B-Rep"),
            )
        })?;
    let face = shell
        .faces
        .iter()
        .find(|face| face.id == face_id)
        .ok_or_else(|| {
            kind.invalid(
                "not_face",
                format!("the selected face {face_id} does not exist in shell {shell_id}"),
            )
        })?;
    let BrepSurface::Plane { origin, normal, .. } = &face.surface else {
        return Err(kind.invalid(
            "not_planar",
            format!("{} needs a planar face", kind.command()),
        ));
    };
    let placement = brep.placement.unwrap_or_else(BrepPlacement::identity);
    let outward_local = if face.reversed {
        Point3 {
            x: -normal.x,
            y: -normal.y,
            z: -normal.z,
        }
    } else {
        *normal
    };
    let normal = normalized(placement.apply_direction(outward_local)).ok_or_else(|| {
        kind.invalid(
            "unsupported_face",
            "the selected face normal is not a usable direction",
        )
    })?;
    if face.loops.len() != 1 {
        return Err(kind.invalid(
            "unsupported_face",
            format!(
                "the selected face has {} boundary loops; {} supports one outer loop (no holes)",
                face.loops.len(),
                kind.command()
            ),
        ));
    }
    let mut points: Vec<Point3> = Vec::with_capacity(face.loops[0].edges.len());
    let mut previous_end: Option<Point3> = None;
    for (index, edge) in face.loops[0].edges.iter().enumerate() {
        let BrepCurve::Line { start, end } = edge else {
            return Err(kind.invalid(
                "unsupported_face",
                format!("boundary edge {index} is not a straight line"),
            ));
        };
        let start = placement.apply(*start);
        let end = placement.apply(*end);
        if let Some(previous) = previous_end {
            let gap = sub(previous, start);
            if !gap.x.is_finite()
                || !gap.y.is_finite()
                || !gap.z.is_finite()
                || gap.x.hypot(gap.y).hypot(gap.z) > FACE_LOOP_TOLERANCE
            {
                return Err(kind.invalid(
                    "unsupported_face",
                    format!("boundary edge {index} is not connected to the previous edge"),
                ));
            }
        }
        let span = sub(end, start);
        let squared = dot(span, span);
        if squared.is_nan()
            || squared <= 1e-18
            || !span.x.is_finite()
            || !span.y.is_finite()
            || !span.z.is_finite()
        {
            return Err(kind.invalid(
                "unsupported_face",
                format!("boundary edge {index} has zero length"),
            ));
        }
        points.push(start);
        previous_end = Some(end);
    }
    if points.len() < 3 {
        return Err(kind.invalid(
            "unsupported_face",
            "the selected face boundary has fewer than three vertices",
        ));
    }
    let first = points[0];
    let last = previous_end.expect("at least three boundary vertices were collected");
    let gap = sub(last, first);
    if !gap.x.is_finite()
        || !gap.y.is_finite()
        || !gap.z.is_finite()
        || gap.x.hypot(gap.y).hypot(gap.z) > FACE_LOOP_TOLERANCE
    {
        return Err(kind.invalid(
            "unsupported_face",
            "the selected face boundary is not closed",
        ));
    }
    for (index, point) in points.iter().enumerate() {
        if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
            return Err(kind.invalid(
                "unsupported_face",
                format!("boundary vertex {index} is not finite"),
            ));
        }
    }
    // Twice the signed area about the outward normal; this is also the
    // degeneracy test (a collinear / zero-area polygon is refused).
    let mut area_vector = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for index in 0..points.len() {
        area_vector = add(
            area_vector,
            cross(points[index], points[(index + 1) % points.len()]),
        );
    }
    let twice_area = dot(area_vector, normal);
    if !twice_area.is_finite() || twice_area.abs() <= 2.0 * FACE_AREA_TOLERANCE {
        return Err(kind.invalid(
            "unsupported_face",
            "the selected face polygon is degenerate",
        ));
    }
    if twice_area < 0.0 {
        points.reverse();
    }
    let area = twice_area.abs() * 0.5;
    let origin_z = placement.apply(*origin).z;
    if !origin_z.is_finite() {
        return Err(kind.invalid("unsupported_face", "the selected face origin is not finite"));
    }
    Ok(FacePrism {
        points,
        normal,
        origin_z,
        area,
    })
}

/// The closed loop of straight edges through `points`.
fn face_curves(points: &[Point3]) -> Vec<BrepCurve> {
    (0..points.len())
        .map(|index| BrepCurve::Line {
            start: points[index],
            end: points[(index + 1) % points.len()],
        })
        .collect()
}

/// The typed `<thickness> [name]` payload of the command.
fn by_face_input(command: &Command, kind: ByFaceKind) -> CadResult<(f64, Option<String>)> {
    match kind {
        ByFaceKind::Wall => match &command.payload {
            CommandPayload::Architecture(ArchCommand::WallByFace(input)) => {
                Ok((input.thickness, input.name.clone()))
            }
            _ => Err(kind.invalid("payload", "WALLBYFACE takes <thickness> [name]")),
        },
        ByFaceKind::Roof => match &command.payload {
            CommandPayload::Architecture(ArchCommand::RoofByFace(input)) => {
                Ok((input.thickness, input.name.clone()))
            }
            _ => Err(kind.invalid("payload", "ROOFBYFACE takes <thickness> [name]")),
        },
    }
}

impl Application {
    /// `WALLBYFACE <thickness> [name]`: extrude one selected planar face into a
    /// wall solid tagged with BIM category `wall`.
    pub(crate) fn build_wall_by_face(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.build_by_face(session, command, ByFaceKind::Wall)
    }

    /// `ROOFBYFACE <thickness> [name]`: extrude one selected planar face into a
    /// roof solid tagged with BIM category `roof`.
    pub(crate) fn build_roof_by_face(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.build_by_face(session, command, ByFaceKind::Roof)
    }

    fn build_by_face(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: ByFaceKind,
    ) -> CadResult<CommandOutcome> {
        let (thickness, requested_name) = by_face_input(command, kind)?;
        let thickness = validate_length(
            &format!("{}.thickness", kind.marker()),
            &format!("the {} thickness", kind.category()),
            thickness,
        )?;
        let references = session.selection.refs().to_vec();
        if references.len() != 1 {
            return Err(kind.invalid(
                "selection",
                format!(
                    "{} needs exactly one selected face sub-element, got {} reference(s)",
                    kind.command(),
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        if reference.document != command.document {
            return Err(kind.invalid("foreign", "the selected face belongs to another document"));
        }
        if !reference.instance.0.is_empty() {
            return Err(kind.invalid(
                "not_face",
                format!(
                    "{} reads a top-level face of a body, never a block-instance member",
                    kind.command()
                ),
            ));
        }
        let Some(sub_element) = &reference.sub_element else {
            return Err(kind.invalid(
                "not_face",
                format!(
                    "{} needs one face sub-element (brep:face:<shell>/<face>); a whole entity is \
                     not a face",
                    kind.command()
                ),
            ));
        };
        let face_key = sub_element.source_key.clone();
        if !face_key.starts_with("brep:face:") {
            return Err(kind.invalid(
                "not_face",
                format!(
                    "the selected sub-element is not a B-rep face (brep:face:<shell>/<face>), got \
                     {face_key:?}"
                ),
            ));
        }
        let (source, name) = {
            let drawing = self.drawing(command.document)?;
            let source = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                kind.invalid(
                    "not_body",
                    format!("entity {} does not exist any more", reference.entity.0),
                )
            })?;
            let name = match requested_name.as_deref() {
                Some(name) => validate_name(&format!("{}.name", kind.marker()), name)?,
                None => auto_name(drawing, kind.category(), kind.name_prefix()),
            };
            (source, name)
        };
        let SemanticGeometry::Body3d(body) = &source.geometry else {
            return Err(kind.invalid(
                "not_body",
                format!("entity {} is not a 3D body", source.id.0),
            ));
        };
        let prism = face_prism(body, &face_key, kind)?;
        let curves = face_curves(&prism.points);
        let solid = self.exact_solid(
            session,
            command,
            &curves,
            prism.normal,
            thickness,
            kind.marker(),
        )?;
        let draw = self.drawing(command.document)?;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Thickness", thickness),
                    real_property("Area", prism.area),
                    real_property("Volume", prism.area * thickness),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    text_property("FaceKey", &face_key),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(draw, prism.origin_z) {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(solid)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            kind.marker(),
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{}.created", kind.marker()),
            message: format!(
                "{}: created `{name}` from face {face_key} ({thickness} thick, {} area, {} volume)",
                kind.command(),
                prism.area,
                prism.area * thickness
            ),
        }];
        Ok(outcome)
    }
}
