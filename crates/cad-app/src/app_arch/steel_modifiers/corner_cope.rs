//! Round-8 steel member modifiers: `CORNERCUT` and `COPE`.
//!
//! The geometry, cutters and BIM updates are documented in the parent module
//! (`super`); this child keeps the two commands beside the shared
//! `SHORTEN`/`MITER` machinery without growing one file past the size gate.

use super::*;

/// The stored baseline point at the chosen end (`Start` for `START`, `End` for
/// `END`).
fn end_point(member: &SteelMember, end: SteelEnd) -> Point3 {
    match end {
        SteelEnd::Start => member.start,
        SteelEnd::End => member.end,
    }
}

/// One planar face of a closed convex prism, re-wound so its normal points
/// away from the prism centre `center`.
fn outward_plane_face(id: u32, points: &[Point3], center: Point3) -> BrepFace {
    let normal = cross(sub(points[1], points[0]), sub(points[2], points[0]));
    let sum = points.iter().fold(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        |acc, point| add(acc, *point),
    );
    let face_center = scale(sum, 1.0 / points.len() as f64);
    let mut oriented = points.to_vec();
    if dot(normal, sub(face_center, center)) < 0.0 {
        oriented.reverse();
    }
    box_plane_face(id, &oriented)
}

/// A closed planar prism: the polygon `profile` in the `(u1, u2)` plane, given
/// as `(u1, u2)` coordinate pairs, swept along `u3` from `a0` to `a1`.
///
/// The corner for profile vertex `(s, v)` on a cap is
/// `origin + s·u1 + v·u2 + a·u3`; the axes are orthonormal and every face is
/// re-wound so its normal points outward (the prism is convex).
#[allow(clippy::too_many_arguments)]
fn profile_prism(
    origin: Point3,
    u1: Point3,
    u2: Point3,
    u3: Point3,
    profile: &[(f64, f64)],
    a0: f64,
    a1: f64,
) -> BrepData {
    let point = |a: f64, (s, v): (f64, f64)| {
        add(origin, add(scale(u3, a), add(scale(u1, s), scale(u2, v))))
    };
    let bottom: Vec<Point3> = profile.iter().map(|&sv| point(a0, sv)).collect();
    let top: Vec<Point3> = profile.iter().map(|&sv| point(a1, sv)).collect();
    let mut sum = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for vertex in bottom.iter().chain(top.iter()) {
        sum = add(sum, *vertex);
    }
    let count = (bottom.len() + top.len()) as f64;
    let center = scale(sum, 1.0 / count);
    let mut faces = Vec::with_capacity(profile.len() + 2);
    faces.push(outward_plane_face(0, &bottom, center));
    faces.push(outward_plane_face(1, &top, center));
    for index in 0..profile.len() {
        let next = (index + 1) % profile.len();
        let quad = [bottom[index], bottom[next], top[next], top[index]];
        faces.push(outward_plane_face((index + 2) as u32, &quad, center));
    }
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

/// The `CORNERCUT` triangular-prism cutter at the chosen end.
///
/// The cross-section is the right triangle with corners `(Width/2, Height/2)`,
/// `(Width/2 - leg, Height/2)` and `(Width/2, Height/2 - leg)` in the section
/// `(side, vertical)` frame, swept along the outward direction `o` from `-leg`
/// (inside the member) to `+margin` (past the end face).
fn corner_cut(member: &SteelMember, end: SteelEnd, leg: f64) -> BrepData {
    let hw = member.width * 0.5;
    let hh = member.height * 0.5;
    let margin = cut_margin(hw.max(hh));
    let profile = [(hw, hh), (hw - leg, hh), (hw, hh - leg)];
    profile_prism(
        end_point(member, end),
        member.side,
        member.vertical,
        end.outward(member.axis),
        &profile,
        -leg,
        margin,
    )
}

/// The `COPE` rectangular top-notch cutter at the chosen end.
///
/// The notch spans the whole width plus `margin` on both `±side` faces, runs
/// from `Height/2 - depth` (the exact floor) to `Height/2 + margin` (past the
/// top face) along `vertical`, and spans `-length` (inside the member) to
/// `+margin` (past the end face) along the outward direction `o`.
fn cope_cut(member: &SteelMember, end: SteelEnd, depth: f64, length: f64) -> BrepData {
    let hw = member.width * 0.5;
    let hh = member.height * 0.5;
    let margin = cut_margin(hw.max(hh));
    frame_box(
        end_point(member, end),
        end.outward(member.axis),
        member.side,
        member.vertical,
        -length,
        margin,
        -(hw + margin),
        hw + margin,
        hh - depth,
        hh + margin,
    )
}

/// The member element with the corner cut's reduced volume and leg.
fn corner_cut_element(member: &SteelMember, leg: f64, remaining_volume: f64) -> BimElement {
    let mut element = member.element.clone();
    let dimensions = ensure_pset(&mut element, "Dimensions");
    set_real_property(&mut dimensions.properties, "Volume", remaining_volume);
    set_real_property(&mut dimensions.properties, "CornerCutLeg", leg);
    element
}

/// The member element with the cope's reduced volume, depth and length.
fn coped_element(
    member: &SteelMember,
    depth: f64,
    length: f64,
    remaining_volume: f64,
) -> BimElement {
    let mut element = member.element.clone();
    let dimensions = ensure_pset(&mut element, "Dimensions");
    set_real_property(&mut dimensions.properties, "Volume", remaining_volume);
    set_real_property(&mut dimensions.properties, "CopeDepth", depth);
    set_real_property(&mut dimensions.properties, "CopeLength", length);
    element
}

/// The stripped member name used in success diagnostics.
fn member_display_name(member: &SteelMember) -> &str {
    member
        .element
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("unnamed")
}

impl Application {
    /// `CORNERCUT <START|END> <leg>`: remove the `(+side, +vertical)` corner
    /// triangular prism at one selected beam/brace end.
    pub(crate) fn build_corner_cut(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "cornercut";
        let (end_token, leg) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::CornerCut(input)) => {
                (input.end.clone(), input.leg)
            }
            _ => {
                return Err(invalid(
                    "cornercut.payload",
                    "CORNERCUT takes <START|END> <leg>",
                ))
            }
        };
        let end = SteelEnd::parse(&end_token, marker)?;
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "cornercut.selection",
                format!(
                    "select exactly one whole beam or brace body first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let member = read_steel_member(&drawing, &refs[0], command.document, marker)?;
        let available = member.width.min(member.height);
        if !(leg.is_finite() && leg > 0.0 && leg <= available) {
            return Err(invalid(
                "cornercut.leg",
                format!(
                    "the corner cut leg {leg} must be finite and strictly between 0 and the \
                     smallest section dimension {available}"
                ),
            ));
        }
        let old_volume = member.width * member.height * member.length;
        let remaining = old_volume - 0.5 * leg * leg * leg;
        if leg > member.length || !(remaining.is_finite() && remaining > 0.0) {
            return Err(invalid(
                "cornercut.geometry",
                format!(
                    "a {leg}-leg corner cut on a {} x {} x {} member leaves volume \
                     {remaining}; choose a leg that fits the member length and keeps material",
                    member.length, member.width, member.height
                ),
            ));
        }
        let cutter = corner_cut(&member, end, leg);
        let element = corner_cut_element(&member, leg, remaining);
        let after_body = self.subtract_cutter(session, command, &member, &cutter, marker)?;
        let original_name = member_display_name(&member);
        let diagnostic = Diagnostic {
            object: Some(ObjectId(member.entity.id.0)),
            code: "cornercut.applied".into(),
            message: format!(
                "cornercut: `{original_name}` {} corner cut leg {leg} (volume {old_volume} -> \
                 {remaining})",
                end.label()
            ),
        };
        self.commit_steel_change(
            command, drawing, &member, after_body, element, marker, diagnostic,
        )
    }

    /// `COPE <START|END> <depth> <length>`: remove a rectangular top notch at
    /// one selected beam/brace end.
    pub(crate) fn build_cope(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "cope";
        let (end_token, depth, length) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Cope(input)) => {
                (input.end.clone(), input.depth, input.length)
            }
            _ => {
                return Err(invalid(
                    "cope.payload",
                    "COPE takes <START|END> <depth> <length>",
                ))
            }
        };
        let end = SteelEnd::parse(&end_token, marker)?;
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "cope.selection",
                format!(
                    "select exactly one whole beam or brace body first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let member = read_steel_member(&drawing, &refs[0], command.document, marker)?;
        if !(depth.is_finite() && depth > 0.0 && depth < member.height) {
            return Err(invalid(
                "cope.depth",
                format!(
                    "the cope depth {depth} must be finite and strictly between 0 and the \
                     member height {}",
                    member.height
                ),
            ));
        }
        if !(length.is_finite() && length > 0.0 && length < member.length) {
            return Err(invalid(
                "cope.length",
                format!(
                    "the cope length {length} must be finite and strictly between 0 and the \
                     member length {}",
                    member.length
                ),
            ));
        }
        let old_volume = member.width * member.height * member.length;
        let remaining = old_volume - member.width * depth * length;
        if !(remaining.is_finite() && remaining > 0.0) {
            return Err(invalid(
                "cope.geometry",
                format!(
                    "a {depth}-deep {length}-long cope on a {} x {} x {} member leaves volume \
                     {remaining}; choose a geometry that keeps material",
                    member.length, member.width, member.height
                ),
            ));
        }
        let cutter = cope_cut(&member, end, depth, length);
        let element = coped_element(&member, depth, length, remaining);
        let after_body = self.subtract_cutter(session, command, &member, &cutter, marker)?;
        let original_name = member_display_name(&member);
        let diagnostic = Diagnostic {
            object: Some(ObjectId(member.entity.id.0)),
            code: "cope.applied".into(),
            message: format!(
                "cope: `{original_name}` {} cope depth {depth} length {length} (volume \
                 {old_volume} -> {remaining})",
                end.label()
            ),
        };
        self.commit_steel_change(
            command, drawing, &member, after_body, element, marker, diagnostic,
        )
    }
}
