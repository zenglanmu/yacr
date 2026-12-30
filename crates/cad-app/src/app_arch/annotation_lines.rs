//! `ROOMSEPARATOR`, `AREABOUNDARY` and `PROPERTYLINE`: the official BIM
//! boundary/separator annotation commands.
//!
//! All three commands are static reference geometry built from ordinary
//! model-space rows, so they need no exact-solid modeler:
//!
//! * `ROOMSEPARATOR <x1> <y1> <x2> <y2>` creates one `AcDbLine` from
//!   `(x1, y1, 0)` to `(x2, y2, 0)` with BIM category `room_separator`.
//! * `AREABOUNDARY <x1> <y1> <x2> <y2>` creates one `AcDbLine` from
//!   `(x1, y1, 0)` to `(x2, y2, 0)` with BIM category `area_boundary`.
//! * `PROPERTYLINE <x> <y> <width> <height>` creates one closed, unfilled
//!   `AcDbPolyline` with four vertices ordered
//!   `(x, y) -> (x+width, y) -> (x+width, y+height) -> (x, y+height)` (no
//!   bulges, no width) at `z = 0`, with BIM category `property_line`.
//!
//! The two line commands preserve the endpoint order the caller gave: a
//! reversed input `(x2, y2) -> (x1, y1)` stores the reversed start/end and
//! reports the same (positive) length. Both endpoints must differ; an equal
//! pair is refused as `<marker>.length`.
//!
//! Each row is inserted through the shared `insert_with_bim` funnel: Model
//! space, the session's active layer, the next free model `draw_order`, one
//! revision and one undo step. The BIM identity (category, `auto_name` name
//! and `Identity Data` / `Dimensions` psets) hangs off the created entity, so
//! undo removes geometry and identity together and redo restores both.
//!
//! # Limits and refusals
//!
//! Every coordinate must be finite and at most `±1_000_000`; a property line's
//! `width` and `height` must be finite, positive and at most `1_000_000`
//! (negative or zero sizes are refused rather than normalised). Refusals use
//! `roomseparator.*` / `areaboundary.*` / `propertyline.*` markers and happen
//! before any write: zero revision, zero new entities, zero BIM rows and zero
//! undo steps.
//!
//! # Honest limits
//!
//! * A room separator, area boundary and property line are **static
//!   reference geometry**. They do not split a room, close or compute an area,
//!   drive space boundaries, or participate in any automatic room/area
//!   detection; that integration is NOT IMPLEMENTED.
//! * Lengths and sizes are drawing units, never silently relabelled as metres.

use super::*;

/// Largest absolute coordinate or size this bounded command accepts.
const MAX_ANNOTATION_EXTENT: f64 = 1_000_000.0;

const IDENTITY_DATA: &str = "Identity Data";
const DIMENSIONS: &str = "Dimensions";
const PROPERTY_LINE_CATEGORY: &str = "property_line";
const PROPERTY_LINE_PREFIX: &str = "Property Line";

#[derive(Clone, Copy, PartialEq, Eq)]
enum BoundaryLineKind {
    RoomSeparator,
    AreaBoundary,
}

impl BoundaryLineKind {
    fn command_name(self) -> &'static str {
        match self {
            BoundaryLineKind::RoomSeparator => "ROOMSEPARATOR",
            BoundaryLineKind::AreaBoundary => "AREABOUNDARY",
        }
    }

    fn marker(self) -> &'static str {
        match self {
            BoundaryLineKind::RoomSeparator => "roomseparator",
            BoundaryLineKind::AreaBoundary => "areaboundary",
        }
    }

    fn category(self) -> &'static str {
        match self {
            BoundaryLineKind::RoomSeparator => "room_separator",
            BoundaryLineKind::AreaBoundary => "area_boundary",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            BoundaryLineKind::RoomSeparator => "Room Separator",
            BoundaryLineKind::AreaBoundary => "Area Boundary",
        }
    }
}

/// Validate one signed coordinate against the inclusive `±1_000_000` bound.
fn validate_coordinate(marker: &str, axis: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_ANNOTATION_EXTENT {
        return Err(invalid(
            &format!("{marker}.{axis}"),
            format!(
                "the {axis} coordinate must be finite and at most \
                 {MAX_ANNOTATION_EXTENT} in magnitude, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// Validate a property line's origin coordinate (`propertyline.origin`).
fn validate_origin(value: f64) -> CadResult<f64> {
    if !value.is_finite() || value.abs() > MAX_ANNOTATION_EXTENT {
        return Err(invalid(
            "propertyline.origin",
            format!(
                "the origin coordinate must be finite and at most \
                 {MAX_ANNOTATION_EXTENT} in magnitude, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// Validate a property line's width or height (`propertyline.size`): finite,
/// strictly positive and at most `1_000_000`.
fn validate_positive_size(what: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value <= 0.0 || value > MAX_ANNOTATION_EXTENT {
        return Err(invalid(
            "propertyline.size",
            format!(
                "the {what} must be finite, strictly positive and at most \
                 {MAX_ANNOTATION_EXTENT}, got {value}"
            ),
        ));
    }
    Ok(value)
}

/// One closed, unfilled rectangular polyline at `z = 0`, ordered
/// `min/min -> max/min -> max/max -> min/max`.
fn closed_rectangle(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> SemanticGeometry {
    SemanticGeometry::Polyline {
        points: vec![
            Point3 {
                x: min_x,
                y: min_y,
                z: 0.0,
            },
            Point3 {
                x: max_x,
                y: min_y,
                z: 0.0,
            },
            Point3 {
                x: max_x,
                y: max_y,
                z: 0.0,
            },
            Point3 {
                x: min_x,
                y: max_y,
                z: 0.0,
            },
        ],
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

impl Application {
    /// `ROOMSEPARATOR <x1> <y1> <x2> <y2>`: create one room-separator line.
    pub(crate) fn room_separator(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.boundary_line(session, command, BoundaryLineKind::RoomSeparator)
    }

    /// `AREABOUNDARY <x1> <y1> <x2> <y2>`: create one area-boundary line.
    pub(crate) fn area_boundary(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.boundary_line(session, command, BoundaryLineKind::AreaBoundary)
    }

    fn boundary_line(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: BoundaryLineKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.marker();
        let (raw_x1, raw_y1, raw_x2, raw_y2) = match (&command.payload, kind) {
            (
                CommandPayload::Architecture(ArchCommand::RoomSeparator(input)),
                BoundaryLineKind::RoomSeparator,
            )
            | (
                CommandPayload::Architecture(ArchCommand::AreaBoundary(input)),
                BoundaryLineKind::AreaBoundary,
            ) => (input.x1, input.y1, input.x2, input.y2),
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes exactly four signed numbers <x1> <y1> <x2> <y2>",
                        kind.command_name()
                    ),
                ));
            }
        };
        let x1 = validate_coordinate(marker, "x1", raw_x1)?;
        let y1 = validate_coordinate(marker, "y1", raw_y1)?;
        let x2 = validate_coordinate(marker, "x2", raw_x2)?;
        let y2 = validate_coordinate(marker, "y2", raw_y2)?;
        let length = (x2 - x1).hypot(y2 - y1);
        if length == 0.0 {
            return Err(invalid(
                &format!("{marker}.length"),
                format!("the start and end points must differ; got ({x1}, {y1}) and ({x2}, {y2})"),
            ));
        }

        let name = auto_name(
            self.drawing(command.document)?,
            kind.category(),
            kind.prefix(),
        );
        let psets = vec![
            pset(
                IDENTITY_DATA,
                vec![
                    text_property("Category", kind.category()),
                    text_property("Name", &name),
                ],
            ),
            pset(
                DIMENSIONS,
                vec![
                    real_property("StartX", x1),
                    real_property("StartY", y1),
                    real_property("EndX", x2),
                    real_property("EndY", y2),
                    real_property("Length", length),
                ],
            ),
        ];
        let element = native_element(kind.category(), &name, psets);
        let geometry = SemanticGeometry::Line {
            start: Point3 {
                x: x1,
                y: y1,
                z: 0.0,
            },
            end: Point3 {
                x: x2,
                y: y2,
                z: 0.0,
            },
        };
        let entries = vec![ArchitectureEntry::new(geometry).with_element(element)];
        let mut outcome = self.insert_with_bim(session, command, entries, marker)?;
        let id = outcome.objects.first().copied();
        outcome.diagnostics = vec![Diagnostic {
            object: id,
            code: format!("{marker}.applied"),
            message: format!(
                "{}: created `{name}` from ({x1}, {y1}) to ({x2}, {y2}) length={length}; \
                 entity {}",
                kind.command_name(),
                id.map(|id| id.0.to_string()).unwrap_or_default()
            ),
        }];
        Ok(outcome)
    }

    /// `PROPERTYLINE <x> <y> <width> <height>`: create one closed rectangular
    /// property-line boundary on the active layer.
    pub(crate) fn property_line(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (raw_x, raw_y, raw_width, raw_height) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PropertyLine(input)) => {
                (input.x, input.y, input.width, input.height)
            }
            _ => {
                return Err(invalid(
                    "propertyline.payload",
                    "PROPERTYLINE takes exactly four signed numbers <x> <y> <width> <height>",
                ));
            }
        };
        let x = validate_origin(raw_x)?;
        let y = validate_origin(raw_y)?;
        let width = validate_positive_size("width", raw_width)?;
        let height = validate_positive_size("height", raw_height)?;
        let min_x = x;
        let max_x = x + width;
        let min_y = y;
        let max_y = y + height;

        let name = auto_name(
            self.drawing(command.document)?,
            PROPERTY_LINE_CATEGORY,
            PROPERTY_LINE_PREFIX,
        );
        let psets = vec![
            pset(
                IDENTITY_DATA,
                vec![
                    text_property("Category", PROPERTY_LINE_CATEGORY),
                    text_property("Name", &name),
                ],
            ),
            pset(
                DIMENSIONS,
                vec![
                    real_property("MinX", min_x),
                    real_property("MaxX", max_x),
                    real_property("MinY", min_y),
                    real_property("MaxY", max_y),
                    real_property("Width", width),
                    real_property("Height", height),
                ],
            ),
        ];
        let element = native_element(PROPERTY_LINE_CATEGORY, &name, psets);
        let geometry = closed_rectangle(min_x, min_y, max_x, max_y);
        let entries = vec![ArchitectureEntry::new(geometry).with_element(element)];
        let mut outcome = self.insert_with_bim(session, command, entries, "propertyline")?;
        let id = outcome.objects.first().copied();
        outcome.diagnostics = vec![Diagnostic {
            object: id,
            code: "propertyline.applied".into(),
            message: format!(
                "PROPERTYLINE: created `{name}` min=({min_x}, {min_y}) max=({max_x}, {max_y}) \
                 width={width} height={height}; 1 entity (id: {})",
                id.map(|id| id.0.to_string()).unwrap_or_default()
            ),
        }];
        Ok(outcome)
    }
}
