//! The structure module's framing commands: `BEAM`, `BRACE` and `COLUMN`.
//!
//! A **member** (`BEAM`/`BRACE`) is one straight baseline swept by a rectangular
//! cross-section: the profile lies in the plane perpendicular to the baseline and
//! the exact-solid kernel extrudes it along the line, so an angled brace is the
//! same construction as a horizontal beam. A **column** is the selected closed
//! planar profile extruded **up** the world Z axis, exactly like `FLOOR`/`ROOF`
//! but with category `column` and a declared height.
//!
//! Every element carries its BIM identity in the same revision and the same undo
//! step as its geometry (see [`cad_db::DrawingDatabase::apply_entity_changes_with_bim`]).
//!
//! # Honest limits
//!
//! * Members are **straight** rectangular sections. Tapered/rolled sections,
//!   joins, copes and connections are not modelled; the psets record the values
//!   the command actually used.
//! * A carrier without a solid modeler refuses each command with
//!   `unsupported-runtime: solid-modeler` and writes nothing.
//! * A column needs one selected closed straight profile; it does not invent a
//!   rectangle from a click.
//! * The BIM identity is `evidence: declared`, source connector `native`; these
//!   are natively authored values, not imported IFC/Revit claims.

use super::*;

use cad_domain::{BrepCurve, Point3};

/// The declared default member width (drawing units).
const DEFAULT_MEMBER_WIDTH: f64 = 0.2;
/// The declared default beam/brace depth (drawing units).
const DEFAULT_MEMBER_HEIGHT: f64 = 0.4;
/// The declared default column height (drawing units).
const DEFAULT_COLUMN_HEIGHT: f64 = 3.0;

/// Which linear member a command creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MemberKind {
    Beam,
    Brace,
}

impl MemberKind {
    fn category(self) -> &'static str {
        match self {
            MemberKind::Beam => "beam",
            MemberKind::Brace => "brace",
        }
    }

    fn label(self) -> &'static str {
        match self {
            MemberKind::Beam => "beam",
            MemberKind::Brace => "brace",
        }
    }

    fn name_prefix(self) -> &'static str {
        match self {
            MemberKind::Beam => "Beam",
            MemberKind::Brace => "Brace",
        }
    }

    fn default_height(self) -> f64 {
        match self {
            MemberKind::Beam => DEFAULT_MEMBER_HEIGHT,
            MemberKind::Brace => DEFAULT_MEMBER_WIDTH,
        }
    }
}

fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

/// A finite, non-degenerate unit vector, or a named refusal.
pub(crate) fn unit(value: Point3, marker: &str, what: &str) -> CadResult<Point3> {
    if !(value.x.is_finite() && value.y.is_finite() && value.z.is_finite()) {
        return Err(invalid(marker, format!("the {what} is not finite")));
    }
    let length = (value.x * value.x + value.y * value.y + value.z * value.z).sqrt();
    if length <= 1e-9 {
        return Err(invalid(marker, format!("the {what} is degenerate")));
    }
    Ok(Point3 {
        x: value.x / length,
        y: value.y / length,
        z: value.z / length,
    })
}

/// One unit vector perpendicular to the unit direction `dir`.
///
/// Vertical directions fall back to world X as the reference; every other
/// direction uses world Z, matching the member section's in-plane axes.
pub(crate) fn perpendicular(dir: Point3) -> Point3 {
    let reference = if dir.z.abs() > 0.99 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    };
    let side = cross(dir, reference);
    let side_len = (side.x * side.x + side.y * side.y + side.z * side.z).sqrt();
    Point3 {
        x: side.x / side_len,
        y: side.y / side_len,
        z: side.z / side_len,
    }
}

fn add(base: Point3, side: Point3, vertical: Point3, sx: f64, sz: f64) -> Point3 {
    Point3 {
        x: base.x + side.x * sx + vertical.x * sz,
        y: base.y + side.y * sx + vertical.y * sz,
        z: base.z + side.z * sx + vertical.z * sz,
    }
}

/// The four rectangular section corners at `start`, perpendicular to `dir`.
///
/// `dir` is the unit baseline direction. The section's width runs along the
/// horizontal normal and its height along the in-plane vertical, so a horizontal
/// beam gets a horizontal top/bottom face and an angled brace keeps the section
/// square to its own axis. A vertical baseline (a column-like member) falls back
/// to the world X axis as its reference so the profile stays well-defined.
pub(crate) fn member_section(
    start: Point3,
    dir: Point3,
    width: f64,
    height: f64,
) -> Vec<BrepCurve> {
    // `side` and `vertical` are the section's two in-plane axes. `dir` is unit,
    // `reference` is unit and not parallel, so both cross products are non-zero.
    let side = perpendicular(dir);
    let vertical = cross(side, dir);
    let hw = width * 0.5;
    let hh = height * 0.5;
    let a = add(start, side, vertical, -hw, -hh);
    let b = add(start, side, vertical, hw, -hh);
    let c = add(start, side, vertical, hw, hh);
    let d = add(start, side, vertical, -hw, hh);
    vec![
        BrepCurve::Line { start: a, end: b },
        BrepCurve::Line { start: b, end: c },
        BrepCurve::Line { start: c, end: d },
        BrepCurve::Line { start: d, end: a },
    ]
}

impl Application {
    /// `BEAM` / `BRACE`: one straight rectangular member between two points.
    pub(crate) fn build_member(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: MemberKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.label();
        let input = match (&command.payload, kind) {
            (CommandPayload::Architecture(ArchCommand::Beam(input)), MemberKind::Beam)
            | (CommandPayload::Architecture(ArchCommand::Brace(input)), MemberKind::Brace) => {
                input.clone()
            }
            (CommandPayload::None, _) => {
                let (start, end) = self.selected_baseline(session, marker)?;
                MemberInput {
                    start,
                    end,
                    width: DEFAULT_MEMBER_WIDTH,
                    height: kind.default_height(),
                    name: None,
                }
            }
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name] or a \
                         selected LINE",
                        marker.to_ascii_uppercase()
                    ),
                ))
            }
        };
        for (label, point) in [("start", input.start), ("end", input.end)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    &format!("{marker}.point"),
                    format!("the {label} point is not finite"),
                ));
            }
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let dz = input.end.z - input.start.z;
        let length = (dx * dx + dy * dy + dz * dz).sqrt();
        validate_length(&format!("{marker}.length"), "the member length", length)?;
        let width = validate_length(&format!("{marker}.width"), "the member width", input.width)?;
        let height = validate_length(
            &format!("{marker}.height"),
            "the member height",
            input.height,
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name(&format!("{marker}.name"), name)?,
            None => auto_name(drawing, kind.category(), kind.name_prefix()),
        };
        let direction = unit(
            Point3 {
                x: dx,
                y: dy,
                z: dz,
            },
            &format!("{marker}.direction"),
            "baseline direction",
        )?;
        let curves = member_section(input.start, direction, width, height);
        let body = self.exact_solid(session, command, &curves, direction, length, marker)?;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Volume", length * width * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("StartZ", input.start.z),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                    real_property("EndZ", input.end.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, input.start.z) {
            psets.push(level);
        }
        let element = native_element(kind.category(), &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            marker,
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: format!("{marker}.created"),
            message: format!(
                "{marker}: created `{name}` ({length} long, {width} wide, {height} deep)"
            ),
        }];
        Ok(outcome)
    }

    /// `COLUMN <height> [name]`: the selected closed profile extruded up.
    pub(crate) fn build_column(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Column(input)) => input.clone(),
            CommandPayload::None => ColumnInput {
                height: DEFAULT_COLUMN_HEIGHT,
                name: None,
            },
            _ => {
                return Err(invalid(
                    "column.payload",
                    "COLUMN takes <height> [name] on a selected closed profile",
                ))
            }
        };
        let height = validate_length("column.height", "the column height", input.height)?;
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "column.selection",
                "select one closed planar profile first",
            ));
        }
        let profile = self.profile_from_refs(command.document, &refs)?;
        let mut points: Vec<Point3> = Vec::with_capacity(profile.curves.len());
        for curve in &profile.curves {
            match curve {
                BrepCurve::Line { start, .. } => points.push(*start),
                other => {
                    return Err(invalid(
                        "column.profile",
                        format!(
                            "the column profile must be straight; found {}",
                            super::curve_name(other)
                        ),
                    ))
                }
            }
        }
        let area = cad_geometry::measure_polygon_area(&points, 1e-6)
            .map_err(|error| invalid("column.profile", format!("{error:?}")))?;
        let body = self.exact_solid(
            session,
            command,
            &profile.curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            height,
            "column",
        )?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("column.name", name)?,
            None => auto_name(drawing, "column", "Column"),
        };
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "column"),
                    text_property("Name", &name),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, points.first().map_or(0.0, |point| point.z))
        {
            psets.push(level);
        }
        let element = native_element("column", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "column",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "column.created".into(),
            message: format!("column: created `{name}` ({area} area, {height} high)"),
        }];
        Ok(outcome)
    }
}
