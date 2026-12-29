//! Steel member end modifiers: `SHORTEN`, `MITER`, `CORNERCUT` and `COPE`.
//!
//! All four commands edit **one selected rectangular structural member**: a
//! top-level `Body3d` exact solid whose BIM category is `beam` or `brace` and
//! whose stored `Identity Data` carries finite real `StartX/Y/Z` and
//! `EndX/Y/Z` coordinates. That stored baseline and the `Dimensions`
//! `Width`/`Height` are the authoritative geometry of the member (the same
//! declared values `BEAM`/`BRACE` wrote; see `framing.rs`); the exact B-rep is
//! only the operand that gets cut.
//!
//! # Frame
//!
//! For the baseline `Start -> End` with unit axis `d`, length `L`:
//!
//! * `side = perpendicular(d)` — the section's width axis (the same helper
//!   `member_section` uses);
//! * `vertical = side × d` — the section's height axis;
//! * the section is the rectangle `±Width/2` along `side` and `±Height/2`
//!   along `vertical`, centred on the baseline.
//!
//! `START`/`END` in the payload are case-insensitive. The chosen end's
//! **outward** direction is `o = +d` for `END` and `o = -d` for `START`; every
//! cutter is an oriented closed prism, and the kept body is the exact Boolean
//! **subtract** `left = original B-rep`, `right = cutter B-rep` through the
//! injected solid modeler.
//!
//! The cutter margin is `margin = max(0.05, 5% of the larger half-section)`:
//! `SHORTEN`, `MITER` and `COPE` extend their cutters past the member faces
//! they clear, and `CORNERCUT` extends its prism past the end face only (its
//! triangle vertices lie on the declared section boundary).
//!
//! # `SHORTEN <START|END> <distance>`
//!
//! `distance` must be finite and strictly between `0` and `L`
//! (`shorten.distance`). The moved end plane is perpendicular to the axis:
//!
//! * `END`: new end `= End - d·distance`, cut everything with
//!   `d·(x - new_end) >= 0`; cutter spans `d·(x - new_end) ∈ [0, distance + margin]`;
//! * `START`: new start `= Start + d·distance`, cut everything with
//!   `d·(x - new_start) <= 0`; cutter spans `-d·(x - new_start) ∈ [0, distance + margin]`.
//!
//! The cutter's cross-section is `±(Width/2 + margin)` along `side` and
//! `±(Height/2 + margin)` along `vertical`, centred on the baseline.
//!
//! # `MITER <START|END> <angle_deg>`
//!
//! `angle_deg` must be finite and strictly in `(0, 90)` (`miter.angle`);
//! `0°` would be the plain perpendicular end face and `90°` would be parallel
//! to the axis. The cutting plane passes through the chosen end's baseline
//! point `P` (`End` for `END`, `Start` for `START`) with unit normal
//!
//! ```text
//! n = cos(angle) · o + sin(angle) · (side × o)
//! ```
//!
//! i.e. the outward axis is rotated about the section `side` axis by `angle`
//! (Rodrigues; `side ⟂ o`). For `END` this is
//! `n = cos(angle)·d + sin(angle)·vertical`, so the `+vertical` half of the
//! end is trimmed while the `-vertical` half keeps its full length; for
//! `START` the sign of `o = -d` flips the trimmed half to `-vertical`. The
//! removed half-space is `n·(x - P) >= 0`.
//!
//! The cutter is the box in the right-handed frame `(n, side, t)` with
//! `t = n × side`: it spans `n·(x - P) ∈ [0, hh·sin(angle) + margin]`,
//! `side·(x - P) ∈ ±(hw + margin)` and `t·(x - P) ∈ ±(hh / cos(angle) + margin)`
//! (`hw = Width/2`, `hh = Height/2`). Those extents bound every point of the
//! declared rectangular member that lies in the removed half-space, so the
//! cutter fully covers the wedge. The member's remaining volume is the exact
//! rectangular-prism result: the removed wedge has cross-length
//! `min(L, max(0, c·tan(angle)))` over the trimmed half-section, i.e.
//!
//! ```text
//! removed = Width · ∫₀^hh min(L, max(0, c·tan(angle))) dc
//! ```
//!
//! which the command evaluates in closed form. A non-positive or non-finite
//! remaining volume refuses as `miter.geometry` before the kernel runs.
//!
//! # `CORNERCUT <START|END> <leg>`
//!
//! `leg` must be finite and satisfy `0 < leg <= min(Width, Height)`
//! (`cornercut.leg`). It must also fit the declared baseline length
//! (`leg <= L`) and leave a finite positive volume (`cornercut.geometry`).
//! The command removes the triangular prism at the `(+side, +vertical)`
//! section corner of the chosen end: in the section frame the right-triangle
//! cross-section has the corners
//!
//! ```text
//! (Width/2, Height/2), (Width/2 - leg, Height/2), (Width/2, Height/2 - leg)
//! ```
//!
//! and is swept along the outward axis `o` from `-leg` (`end - leg·o`, inside
//! the member) to `+margin` (`end + margin·o`, past the end face, so no cutter
//! face is coplanar with the end face). Because `leg <= min(Width, Height)`
//! the triangle lies wholly inside the declared section, so the removed
//! material is the exact right triangular prism `0.5 · leg³` and the remaining
//! volume is `Width · Height · L - 0.5 · leg³`. The declared `Identity Data`
//! `StartX/Y/Z`/`EndX/Y/Z` and `Dimensions.Length` stay unchanged; the command
//! writes `Dimensions.Volume` and `Dimensions.CornerCutLeg = leg`.
//!
//! # `COPE <START|END> <depth> <length>`
//!
//! `depth` must be finite and satisfy `0 < depth < Height` (`cope.depth`);
//! `length` must be finite and satisfy `0 < length < L` (`cope.length`). The
//! command removes a rectangular top notch at the chosen end: across `side` it
//! spans the whole width plus `margin` on both sides, across `vertical` it
//! runs from `Height/2 - depth` (the exact notch floor) to
//! `Height/2 + margin` (past the top face), and along `o` from `-length`
//! (inside the member) to `+margin` (past the end face). The removed material
//! is `Width · depth · length`, so the remaining volume is
//! `Width · Height · L - Width · depth · length`. `Identity Data`
//! `StartX/Y/Z`/`EndX/Y/Z` and `Dimensions.Length` stay unchanged; the command
//! writes `Dimensions.Volume`, `Dimensions.CopeDepth = depth` and
//! `Dimensions.CopeLength = length`.
//!
//! # What is written back
//!
//! One transaction / one revision / one undo step replaces the member's
//! `Body3d` with the Boolean result and updates its BIM psets in place; the
//! entity row, layer, space, draw order, category, name, source/evidence and
//! every other pset (including `Level`) are kept.
//!
//! * `SHORTEN` writes `Dimensions.Length = L - distance`,
//!   `Dimensions.Volume = Width · Height · (L - distance)`,
//!   `Dimensions.ShortenDistance = distance`, and moves the chosen end's
//!   `Identity Data` `StartX/Y/Z` (for `START`) or `EndX/Y/Z` (for `END`).
//! * `MITER` **keeps** `Identity Data` `StartX/Y/Z`/`EndX/Y/Z` and
//!   `Dimensions.Length = L` (the cutting plane goes through the declared end
//!   baseline point, so the declared baseline and its centreline length do not
//!   move). It writes the exact reduced `Dimensions.Volume` and
//!   `Dimensions.MiterAngle = angle_deg`.
//! * `CORNERCUT` **keeps** `Identity Data` `StartX/Y/Z`/`EndX/Y/Z` and
//!   `Dimensions.Length = L` and writes the exact reduced
//!   `Dimensions.Volume` and `Dimensions.CornerCutLeg = leg`.
//! * `COPE` **keeps** `Identity Data` `StartX/Y/Z`/`EndX/Y/Z` and
//!   `Dimensions.Length = L` and writes the exact reduced
//!   `Dimensions.Volume`, `Dimensions.CopeDepth = depth` and
//!   `Dimensions.CopeLength = length`.
//!
//! The success diagnostic is `shorten.applied` / `miter.applied` /
//! `cornercut.applied` / `cope.applied` and names the member, the end and the
//! distance/angle/leg/depth/length together with the old/new length or
//! volume.
//!
//! # Honest limits
//!
//! * Only straight rectangular `beam`/`brace` members with stored Start/End
//!   and Width/Height are accepted; any other category, a non-`Body3d`, a
//!   member without `Identity Data` `StartX/Y/Z`/`EndX/Y/Z` or `Dimensions`
//!   `Width`/`Height`, a block instance/sub-element or a multi-selection is a
//!   named refusal before any write.
//! * A carrier without an injected solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker; a running solid boolean
//!   refuses with `<marker>.kernel_busy`. Kernel `Unsupported`/`Failed`
//!   answers surface as stable `CadError::Unsupported` with zero writes.
//! * The cutter is a hand-built planar B-rep box (six outward-wound faces with
//!   straight loops), not an extrusion request, so the modeler sees exactly one
//!   `Boolean { op: Subtract, left, right }` operation per command.

use super::*;

use cad_db::{BimElement, BimPatch, BimProperty, BimPropertySet, BimValue, DbEntity};
use cad_domain::{
    Body3d, BrepCurve, BrepData, BrepFace, BrepLoop, BrepShell, BrepSurface, DocumentId, ObjectId,
    Point3, SelectionRef, SemanticGeometry,
};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

mod corner_cope;

/// Smallest cutter margin around the section and past the cut axis.
const CUT_MARGIN: f64 = 0.05;
/// Preferred cutter margin as a fraction of the larger half-section.
const CUT_MARGIN_FRACTION: f64 = 0.05;
/// A finite positive baseline shorter than this is degenerate.
const BASELINE_TOLERANCE: f64 = 1e-9;

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn norm(v: Point3) -> f64 {
    dot(v, v).sqrt()
}

/// Unit vector of a guaranteed non-degenerate direction (the caller checked).
fn unit_vec(v: Point3) -> Point3 {
    let length = norm(v);
    scale(v, 1.0 / length)
}

/// The chosen end of the member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SteelEnd {
    Start,
    End,
}

impl SteelEnd {
    /// Parse the case-insensitive `START`/`END` payload token.
    fn parse(token: &str, marker: &str) -> CadResult<Self> {
        let trimmed = token.trim();
        if trimmed.eq_ignore_ascii_case("START") {
            Ok(SteelEnd::Start)
        } else if trimmed.eq_ignore_ascii_case("END") {
            Ok(SteelEnd::End)
        } else {
            Err(invalid(
                &format!("{marker}.end"),
                format!("the end must be START or END, got {token:?}"),
            ))
        }
    }

    fn label(self) -> &'static str {
        match self {
            SteelEnd::Start => "START",
            SteelEnd::End => "END",
        }
    }

    /// The outward unit direction at this end of a member with axis `d`.
    fn outward(self, axis: Point3) -> Point3 {
        match self {
            SteelEnd::Start => scale(axis, -1.0),
            SteelEnd::End => axis,
        }
    }
}

/// The declared member read from the document and its BIM psets.
struct SteelMember {
    entity: DbEntity,
    element: BimElement,
    body: Body3d,
    start: Point3,
    end: Point3,
    /// Unit baseline direction `Start -> End`.
    axis: Point3,
    /// Section width axis (perpendicular to the baseline, `framing::perpendicular`).
    side: Point3,
    /// Section height axis (`side × axis`).
    vertical: Point3,
    length: f64,
    width: f64,
    height: f64,
}

/// Read one finite real BIM property, or a named refusal.
fn steel_real(element: &BimElement, set: &str, name: &str, marker: &str) -> CadResult<f64> {
    let value = element.pset_real(set, name).ok_or_else(|| {
        invalid(
            &format!("{marker}.identity"),
            format!("the member's stored BIM data has no real {set}.{name}"),
        )
    })?;
    if !value.is_finite() {
        return Err(invalid(
            &format!("{marker}.identity"),
            format!("the member's stored {set}.{name} {value} is not finite"),
        ));
    }
    Ok(value)
}

/// Validate the selection and read the declared member.
fn read_steel_member(
    drawing: &cad_db::DrawingDatabase,
    reference: &SelectionRef,
    document: DocumentId,
    marker: &str,
) -> CadResult<SteelMember> {
    if reference.document != document {
        return Err(invalid(
            &format!("{marker}.selection"),
            "the selected member belongs to another document",
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(invalid(
            &format!("{marker}.selection"),
            "reads one whole top-level member entity, never a block member or sub-element",
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            &format!("{marker}.selection"),
            format!("entity {} does not exist any more", reference.entity.0),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "entity {} ({}) is not a 3D solid body; select one beam or brace exact body",
                entity.id.0, entity.object.type_key
            ),
        ));
    };
    let Some(element) = drawing.bim_element(entity.id).cloned() else {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "entity {} carries no BIM identity; select one `beam` or `brace` member",
                entity.id.0
            ),
        ));
    };
    let category = element.category.as_deref();
    if !matches!(category, Some("beam") | Some("brace")) {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "entity {} is BIM category {:?}, not `beam` or `brace`",
                entity.id.0,
                category.unwrap_or("non-BIM element")
            ),
        ));
    }
    let start = Point3 {
        x: steel_real(&element, "Identity Data", "StartX", marker)?,
        y: steel_real(&element, "Identity Data", "StartY", marker)?,
        z: steel_real(&element, "Identity Data", "StartZ", marker)?,
    };
    let end = Point3 {
        x: steel_real(&element, "Identity Data", "EndX", marker)?,
        y: steel_real(&element, "Identity Data", "EndY", marker)?,
        z: steel_real(&element, "Identity Data", "EndZ", marker)?,
    };
    let delta = sub(end, start);
    let length = norm(delta);
    if !(length.is_finite() && length > BASELINE_TOLERANCE) {
        return Err(invalid(
            &format!("{marker}.identity"),
            format!(
                "the stored Start/End baseline ({}, {}, {}) -> ({}, {}, {}) has length {length}",
                start.x, start.y, start.z, end.x, end.y, end.z
            ),
        ));
    }
    let width = steel_real(&element, "Dimensions", "Width", marker)?;
    let height = steel_real(&element, "Dimensions", "Height", marker)?;
    for (what, value) in [("Width", width), ("Height", height)] {
        if !value.is_finite() || value <= 0.0 {
            return Err(invalid(
                &format!("{marker}.identity"),
                format!("the member's stored Dimensions.{what} {value} is not positive"),
            ));
        }
    }
    if body.exact_brep().is_none() {
        return Err(invalid(
            &format!("{marker}.geometry"),
            format!("entity {} has no exact B-rep to cut", entity.id.0),
        ));
    }
    let body = (**body).clone();
    let axis = unit_vec(delta);
    let side = super::framing::perpendicular(axis);
    let vertical = cross(side, axis);
    Ok(SteelMember {
        entity,
        element,
        body,
        start,
        end,
        axis,
        side,
        vertical,
        length,
        width,
        height,
    })
}

/// Cutter margin around the larger half-section.
fn cut_margin(half_section: f64) -> f64 {
    CUT_MARGIN.max(CUT_MARGIN_FRACTION * half_section)
}

/// One outward-wound planar face of a straight-edged box.
fn box_plane_face(id: u32, corners: &[Point3]) -> BrepFace {
    let origin = corners[0];
    let u_dir = unit_vec(sub(corners[1], origin));
    let normal = unit_vec(cross(sub(corners[1], origin), sub(corners[2], origin)));
    let edges = (0..corners.len())
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % corners.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        domain: None,
        tolerance: None,
    }
}

/// A closed planar box: the corners `origin + a·u1 + b·u2 + c·u3` for
/// `a ∈ [a0, a1]`, `b ∈ [b0, b1]`, `c ∈ [c0, c1]`.
///
/// The axes are orthonormal; each face is re-wound from the box centre so its
/// normal always points outward regardless of the frame's handedness.
#[allow(clippy::too_many_arguments)]
fn frame_box(
    origin: Point3,
    u1: Point3,
    u2: Point3,
    u3: Point3,
    a0: f64,
    a1: f64,
    b0: f64,
    b1: f64,
    c0: f64,
    c1: f64,
) -> BrepData {
    let corner =
        |a: f64, b: f64, c: f64| add(origin, add(scale(u1, a), add(scale(u2, b), scale(u3, c))));
    let corners = [
        corner(a0, b0, c0),
        corner(a1, b0, c0),
        corner(a1, b1, c0),
        corner(a0, b1, c0),
        corner(a0, b0, c1),
        corner(a1, b0, c1),
        corner(a1, b1, c1),
        corner(a0, b1, c1),
    ];
    let center = scale(add(corners[0], corners[6]), 0.5);
    let cycles: [[usize; 4]; 6] = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let mut points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            let normal = cross(sub(points[1], points[0]), sub(points[2], points[0]));
            let face_center = scale(
                add(add(points[0], points[1]), add(points[2], points[3])),
                0.25,
            );
            if dot(normal, sub(face_center, center)) < 0.0 {
                points.reverse();
            }
            box_plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

/// The `SHORTEN` cutter box and the moved end coordinates.
struct ShortenCut {
    cutter: BrepData,
    new_start: Point3,
    new_end: Point3,
}

fn shorten_cut(member: &SteelMember, end: SteelEnd, distance: f64) -> ShortenCut {
    let moved = scale(member.axis, distance);
    let (origin, outward) = match end {
        SteelEnd::End => (sub(member.end, moved), member.axis),
        SteelEnd::Start => (add(member.start, moved), scale(member.axis, -1.0)),
    };
    let (new_start, new_end) = match end {
        SteelEnd::End => (member.start, origin),
        SteelEnd::Start => (origin, member.end),
    };
    let hw = member.width * 0.5;
    let hh = member.height * 0.5;
    let margin = cut_margin(hw.max(hh));
    let cutter = frame_box(
        origin,
        outward,
        member.side,
        member.vertical,
        0.0,
        distance + margin,
        -(hw + margin),
        hw + margin,
        -(hh + margin),
        hh + margin,
    );
    ShortenCut {
        cutter,
        new_start,
        new_end,
    }
}

/// The exact remaining volume of a rectangular prism after the `MITER` cut.
///
/// The wedge removes `Width · min(L, max(0, c·tan(angle)))` for every `c` in
/// the trimmed half-section `c ∈ [0, Height/2]` (see the module documentation).
fn miter_remaining_volume(member: &SteelMember, angle_deg: f64) -> f64 {
    let radians = angle_deg.to_radians();
    let tangent = radians.tan();
    let hh = member.height * 0.5;
    let length = member.length;
    let removed = if !(tangent.is_finite() && tangent > 0.0) {
        f64::INFINITY
    } else if hh * tangent <= length {
        member.width * tangent * hh * hh * 0.5
    } else {
        let full = length / tangent;
        member.width * (tangent * full * full * 0.5 + length * (hh - full))
    };
    member.width * member.height * length - removed
}

/// The `MITER` cutter box for the chosen end and angle.
fn miter_cut(member: &SteelMember, end: SteelEnd, angle_deg: f64) -> BrepData {
    let radians = angle_deg.to_radians();
    let (sin, cos) = radians.sin_cos();
    let outward = end.outward(member.axis);
    let normal = unit_vec(add(
        scale(outward, cos),
        scale(cross(member.side, outward), sin),
    ));
    let tangent = cross(normal, member.side);
    let origin = match end {
        SteelEnd::Start => member.start,
        SteelEnd::End => member.end,
    };
    let hw = member.width * 0.5;
    let hh = member.height * 0.5;
    let margin = cut_margin(hw.max(hh));
    let depth = hh * sin + margin;
    let half_tangent = hh / cos + margin;
    frame_box(
        origin,
        normal,
        member.side,
        tangent,
        0.0,
        depth,
        -(hw + margin),
        hw + margin,
        -half_tangent,
        half_tangent,
    )
}

fn ensure_pset<'a>(element: &'a mut BimElement, name: &str) -> &'a mut BimPropertySet {
    let index = match element.psets.iter().position(|set| set.name == name) {
        Some(index) => index,
        None => {
            element.psets.push(pset(name, Vec::new()));
            element.psets.len() - 1
        }
    };
    &mut element.psets[index]
}

fn set_real_property(properties: &mut Vec<BimProperty>, name: &str, value: f64) {
    if let Some(property) = properties.iter_mut().find(|property| property.name == name) {
        match &mut property.value {
            BimValue::Real { value: slot, .. } => *slot = value,
            _ => {
                property.value = BimValue::Real {
                    value,
                    ifc_type: None,
                    unit: None,
                };
            }
        }
    } else {
        properties.push(real_property(name, value));
    }
}

/// The member element with the shortened length/volume/end and its modifier.
fn shortened_element(
    member: &SteelMember,
    end: SteelEnd,
    distance: f64,
    cut: &ShortenCut,
    new_length: f64,
) -> BimElement {
    let mut element = member.element.clone();
    {
        let dimensions = ensure_pset(&mut element, "Dimensions");
        set_real_property(&mut dimensions.properties, "Length", new_length);
        set_real_property(
            &mut dimensions.properties,
            "Volume",
            member.width * member.height * new_length,
        );
        set_real_property(&mut dimensions.properties, "ShortenDistance", distance);
    }
    {
        let identity = ensure_pset(&mut element, "Identity Data");
        let point = match end {
            SteelEnd::Start => cut.new_start,
            SteelEnd::End => cut.new_end,
        };
        let names = match end {
            SteelEnd::Start => ["StartX", "StartY", "StartZ"],
            SteelEnd::End => ["EndX", "EndY", "EndZ"],
        };
        set_real_property(&mut identity.properties, names[0], point.x);
        set_real_property(&mut identity.properties, names[1], point.y);
        set_real_property(&mut identity.properties, names[2], point.z);
    }
    element
}

/// The member element with the miter's reduced volume and angle.
fn mitered_element(member: &SteelMember, angle_deg: f64, remaining_volume: f64) -> BimElement {
    let mut element = member.element.clone();
    let dimensions = ensure_pset(&mut element, "Dimensions");
    set_real_property(&mut dimensions.properties, "Volume", remaining_volume);
    set_real_property(&mut dimensions.properties, "MiterAngle", angle_deg);
    element
}

impl Application {
    /// `SHORTEN <START|END> <distance>`: trim one selected beam/brace end.
    pub(crate) fn build_shorten(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "shorten";
        let (end_token, distance) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Shorten(input)) => {
                (input.end.clone(), input.distance)
            }
            _ => {
                return Err(invalid(
                    "shorten.payload",
                    "SHORTEN takes <START|END> <distance>",
                ))
            }
        };
        let end = SteelEnd::parse(&end_token, marker)?;
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "shorten.selection",
                format!(
                    "select exactly one whole beam or brace body first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let member = read_steel_member(&drawing, &refs[0], command.document, marker)?;
        if !(distance.is_finite() && distance > 0.0 && distance < member.length) {
            return Err(invalid(
                "shorten.distance",
                format!(
                    "the shorten distance {distance} must be finite and strictly between 0 and \
                     the member length {}",
                    member.length
                ),
            ));
        }
        let cut = shorten_cut(&member, end, distance);
        let new_length = member.length - distance;
        let element = shortened_element(&member, end, distance, &cut, new_length);
        let after_body = self.subtract_cutter(session, command, &member, &cut.cutter, marker)?;
        let original_name = member
            .element
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("unnamed");
        let diagnostic = Diagnostic {
            object: Some(ObjectId(member.entity.id.0)),
            code: "shorten.applied".into(),
            message: format!(
                "shorten: `{original_name}` {} shortened by {distance} (length {} -> {new_length})",
                end.label(),
                member.length
            ),
        };
        self.commit_steel_change(
            command, drawing, &member, after_body, element, marker, diagnostic,
        )
    }

    /// `MITER <START|END> <angle_deg>`: bevel one selected beam/brace end.
    pub(crate) fn build_miter(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "miter";
        let (end_token, angle_deg) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Miter(input)) => {
                (input.end.clone(), input.angle_deg)
            }
            _ => {
                return Err(invalid(
                    "miter.payload",
                    "MITER takes <START|END> <angle_deg>",
                ))
            }
        };
        let end = SteelEnd::parse(&end_token, marker)?;
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "miter.selection",
                format!(
                    "select exactly one whole beam or brace body first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let member = read_steel_member(&drawing, &refs[0], command.document, marker)?;
        if !(angle_deg.is_finite() && angle_deg > 0.0 && angle_deg < 90.0) {
            return Err(invalid(
                "miter.angle",
                format!(
                    "the miter angle {angle_deg} must be finite and strictly between 0 and 90 \
                     degrees"
                ),
            ));
        }
        let remaining = miter_remaining_volume(&member, angle_deg);
        if !(remaining.is_finite() && remaining > 0.0) {
            return Err(invalid(
                "miter.geometry",
                format!(
                    "a {angle_deg}-degree miter on a {} x {} x {} member leaves volume \
                     {remaining}; choose a geometry that keeps material",
                    member.length, member.width, member.height
                ),
            ));
        }
        let cutter = miter_cut(&member, end, angle_deg);
        let old_volume = member.width * member.height * member.length;
        let element = mitered_element(&member, angle_deg, remaining);
        let after_body = self.subtract_cutter(session, command, &member, &cutter, marker)?;
        let original_name = member
            .element
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("unnamed");
        let diagnostic = Diagnostic {
            object: Some(ObjectId(member.entity.id.0)),
            code: "miter.applied".into(),
            message: format!(
                "miter: `{original_name}` {} mitered by {angle_deg} deg (volume {old_volume} -> \
                 {remaining})",
                end.label()
            ),
        };
        self.commit_steel_change(
            command, drawing, &member, after_body, element, marker, diagnostic,
        )
    }

    /// Run the single exact Boolean subtract and rebuild the exact body.
    fn subtract_cutter(
        &self,
        session: &SessionState,
        command: &Command,
        member: &SteelMember,
        cutter: &BrepData,
        marker: &str,
    ) -> CadResult<Body3d> {
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(format!(
                "{marker}.kernel_busy: a solid boolean is running; wait for it to settle"
            )));
        }
        let Some(original_brep) = member.body.exact_brep().cloned() else {
            return Err(invalid(
                &format!("{marker}.geometry"),
                "the selected member has no exact B-rep to cut",
            ));
        };
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &original_brep,
                    right: cutter,
                },
            },
            &|| false,
        )?;
        let cut_brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(format!(
                    "{marker}.unexpected_mass: the modeler answered a subtract with mass \
                     properties"
                )))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };
        crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())
    }

    /// Commit the replaced body + updated BIM element in one revision/undo step.
    #[allow(clippy::too_many_arguments)]
    fn commit_steel_change(
        &mut self,
        command: &Command,
        drawing: cad_db::DrawingDatabase,
        member: &SteelMember,
        after_body: Body3d,
        after_element: BimElement,
        marker: &str,
        diagnostic: Diagnostic,
    ) -> CadResult<CommandOutcome> {
        let id = member.entity.id;
        let mut candidate = drawing;
        let transaction = crate::app_drawing::next_transaction_id();
        let mut after_entity = member.entity.clone();
        after_entity.geometry = SemanticGeometry::Body3d(Box::new(after_body));
        let change_set = candidate.apply_entity_changes_with_bim(
            marker,
            transaction,
            vec![(id, Some(after_entity.clone()))],
            &[(id, Some(after_element.clone()))],
        )?;
        let stored = candidate
            .entity(id)
            .cloned()
            .unwrap_or_else(|| after_entity.clone());
        self.publish_candidate_with_bim(
            command.document,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: marker.to_string(),
                patches: vec![drawing_patch(id, Some(member.entity.clone()), Some(stored))],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            vec![BimPatch {
                id,
                before: Some(member.element.clone()),
                after: Some(after_element),
            }],
        )?;
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic],
            measurement: None,
            point_report: None,
        })
    }
}
