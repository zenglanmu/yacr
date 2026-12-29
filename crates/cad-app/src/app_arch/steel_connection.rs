//! Steel and structural connection commands: `CONNECTION`,
//! `MODIFYCONNECTION` and `STRUCTURALCONNECTION`.
//!
//! * `CONNECTION <type> <width> <height> <thickness> [name]` creates one
//!   axis-aligned rectangular connection plate between two selected
//!   `beam`/`brace` members.
//! * `STRUCTURALCONNECTION <type> [name]` creates the same plate with the
//!   default dimensions derived from the two members:
//!   `width = 2 · max(WidthA, WidthB)`, `height = 2 · max(HeightA, HeightB)`
//!   and the fixed `thickness = 0.05` (drawing units).
//! * `MODIFYCONNECTION <width> <height> <thickness>` replaces the geometry of
//!   one selected `structural_connection` in place at its stored centre.
//!
//! # Members and the connection centre
//!
//! `CONNECTION` and `STRUCTURALCONNECTION` select exactly **two whole**
//! top-level model entities of the same document. Each must be a `Body3d`
//! with an exact B-rep, BIM category `beam` or `brace`, finite real
//! `Identity Data` `StartX/Y/Z`/`EndX/Y/Z` and positive `Dimensions`
//! `Width`/`Height` (the same declared baseline `BEAM`/`BRACE` write; see
//! `framing.rs` and `steel_modifiers.rs`). The exact B-rep of a member is only
//! checked for presence, not used as the plate operand.
//!
//! The connection centre is the midpoint of the closest point pair on the two
//! axis segments `Start -> End`. Both segment parameters are clamped to
//! `[0, 1]`, so the closest pair is well defined for intersecting, skew,
//! non-overlapping and parallel/overlapping segments; a zero-length baseline
//! is refused as `*.identity`. Parallel segments share the closest pair
//! non-uniquely: the implementation projects both segments onto the first
//! segment's direction and takes the midpoint of the overlapping parameter
//! interval (or the nearest endpoints when the intervals do not overlap), so
//! the chosen pair is deterministic and the centre lies between the closest
//! points. No minimum gap is required between the two axes.
//!
//! # Plate geometry
//!
//! The plate is a **world axis-aligned** rectangular prism (it is not rotated
//! onto either member axis): its footprint is the world XY rectangle
//! `center ± (width/2, height/2)` on `z = center.z - thickness/2`, extruded
//! along `+Z` by `thickness` through the injected exact-solid modeler (one
//! `ExtrudeProfile` call, one entity). `width`, `height` and `thickness` must
//! be finite and in `(0, 1e6]` (`*.geometry`). A carrier without a solid
//! modeler refuses with the stable `unsupported-runtime: solid-modeler`
//! marker before any write.
//!
//! # BIM identity and diagnostics
//!
//! Every connection has BIM category `structural_connection`, source
//! connector `native`, evidence `declared`, and the psets:
//!
//! * `Dimensions`: `Width`, `Height`, `Thickness`, `Volume`
//!   (`width · height · thickness`);
//! * `Identity Data`: `Category` (`structural_connection`), `Name`,
//!   `ConnectionType`, `MemberAId`, `MemberAName`, `MemberBId`, `MemberBName`,
//!   `CenterX`, `CenterY`, `CenterZ`;
//! * optional `Level`, when a native level sits at `center.z`
//!   (`level_pset_for_z`).
//!
//! `MemberAId`/`MemberBId` are the selected entity ids as text and
//! `MemberAName`/`MemberBName` the stored element names (or `unnamed` when a
//! member has none). The connection type is trimmed and must be 1..=32
//! characters without control characters (`*.type`); an explicit name is
//! trimmed and must be 1..=64 characters without control characters
//! (`*.name`), otherwise the next free `Connection N` name for category
//! `structural_connection` is used.
//!
//! `CONNECTION`/`STRUCTURALCONNECTION` insert the body and BIM element in one
//! `insert_with_bim` transaction: one revision and one undo step, with
//! diagnostics `connection.created` / `structuralconnection.created` naming
//! the element, type, dimensions, centre and both members.
//!
//! `MODIFYCONNECTION` selects exactly one whole `structural_connection`
//! entity, reads its finite `Identity Data` `CenterX/Y/Z` (missing or
//! non-finite is `modifyconnection.identity`) and builds the new plate at that
//! centre. One transaction / one undo step replaces the entity geometry and
//! updates only `Dimensions` `Width`/`Height`/`Thickness`/`Volume`; the name,
//! category, type, member/centre identification, `Level`, every other
//! pset and every other property are preserved. The success diagnostic is
//! `modifyconnection.applied`. A non-`structural_connection` category or
//! non-body selection is `modifyconnection.not_connection`; a missing exact
//! B-rep is `modifyconnection.geometry`.
//!
//! Every refusal is a named `*.payload`/`*.selection`/`*.foreign`/
//! `*.not_member`/`*.not_connection`/`*.identity`/`*.type`/`*.name`/
//! `*.geometry` error raised before the modeler runs and before any write:
//! zero revision, zero undo step, zero entity/BIM change, zero modeler call.
//!
//! # Honest limits
//!
//! * The plate is a plain rectangular box; bolts, holes, welds, stiffeners and
//!   cutting the members are not modelled, and the plate is never rotated to
//!   the member axes.
//! * Only straight rectangular `beam`/`brace` members with stored Start/End
//!   and Width/Height are accepted; other categories, non-bodies, missing
//!   identity/exact geometry, block instances and sub-elements are refused.
//! * Lengths and volumes are drawing units, never silently relabelled as
//!   metres.

use super::*;

use cad_db::{BimElement, BimPatch, BimProperty, BimPropertySet, BimValue, DbEntity};
use cad_domain::{
    Body3d, BrepCurve, DocumentId, ObjectId, Point3, SelectionRef, SemanticGeometry,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

/// BIM category of every connection element.
const CONNECTION_CATEGORY: &str = "structural_connection";
/// Fixed thickness of the `STRUCTURALCONNECTION` default plate.
const DEFAULT_STRUCTURAL_THICKNESS: f64 = 0.05;
/// Longest accepted connection type token, in characters.
const MAX_CONNECTION_TYPE: usize = 32;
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

fn clamp01(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// The closest point pair on the finite segments `a0 -> a1` and `b0 -> b1`.
///
/// Non-parallel segments use the standard clamped two-parameter solution.
/// Parallel (including anti-parallel and collinear) segments use the midpoint
/// of their overlapping projection interval, or the nearest endpoints when
/// the intervals do not overlap, so the answer is deterministic and symmetric.
fn closest_segment_points(
    a0: Point3,
    a1: Point3,
    b0: Point3,
    b1: Point3,
) -> (Point3, Point3) {
    let d1 = sub(a1, a0);
    let d2 = sub(b1, b0);
    let r = sub(a0, b0);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let b = dot(d1, d2);
    let c = dot(d1, r);
    let f = dot(d2, r);
    let denom = a * e - b * b;
    if a <= BASELINE_TOLERANCE || e <= BASELINE_TOLERANCE {
        return (a0, b0);
    }
    if denom <= 1e-12 * a * e {
        let len = a.sqrt();
        let u = scale(d1, 1.0 / len);
        let b0_proj = dot(sub(b0, a0), u);
        let b1_proj = dot(sub(b1, a0), u);
        let b_min = b0_proj.min(b1_proj);
        let b_max = b0_proj.max(b1_proj);
        let lo = b_min.max(0.0);
        let hi = b_max.min(len);
        let coordinate = if lo <= hi {
            (lo + hi) * 0.5
        } else if b_max < 0.0 {
            0.0
        } else {
            len
        };
        let point_a = add(a0, scale(u, coordinate));
        let d2u = dot(d2, u);
        let s_b = if d2u.abs() > 1e-18 {
            clamp01((coordinate - b0_proj) / d2u)
        } else {
            0.0
        };
        let point_b = add(b0, scale(d2, s_b));
        return (point_a, point_b);
    }
    let mut s = clamp01((b * f - c * e) / denom);
    let mut t = (b * s + f) / e;
    if t < 0.0 {
        t = 0.0;
        s = clamp01(-c / a);
    } else if t > 1.0 {
        t = 1.0;
        s = clamp01((b - c) / a);
    }
    (add(a0, scale(d1, s)), add(b0, scale(d2, t)))
}

/// The declared member read from the document and its BIM psets.
struct ConnectionMember {
    entity: DbEntity,
    start: Point3,
    end: Point3,
    width: f64,
    height: f64,
    name: String,
}

/// The selected connection edited in place by `MODIFYCONNECTION`.
struct ConnectionTarget {
    entity: DbEntity,
    element: BimElement,
    center: Point3,
}

/// The plate dimensions and centre shared by all three commands.
struct ConnectionPlate {
    center: Point3,
    width: f64,
    height: f64,
    thickness: f64,
}

/// The create-command metadata shared by `CONNECTION`/`STRUCTURALCONNECTION`.
struct ConnectionCreation<'a> {
    marker: &'a str,
    connection_type: &'a str,
    requested_name: Option<&'a str>,
    plate: ConnectionPlate,
    diagnostic_code: &'a str,
}

/// A trimmed `1..=32` character connection type without control characters.
fn validate_connection_type(token: &str, marker: &str) -> CadResult<String> {
    let trimmed = token.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > MAX_CONNECTION_TYPE
        || trimmed.chars().any(char::is_control)
    {
        return Err(invalid(
            &format!("{marker}.type"),
            format!(
                "the connection type {token:?} must be 1..={MAX_CONNECTION_TYPE} characters \
                 without control characters"
            ),
        ));
    }
    Ok(trimmed.to_string())
}

/// Read one finite real BIM property of a member, or a named refusal.
fn member_real(element: &BimElement, set: &str, name: &str, marker: &str) -> CadResult<f64> {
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

/// Validate one selected member against the shared beam/brace contract.
fn read_connection_member(
    drawing: &cad_db::DrawingDatabase,
    reference: &SelectionRef,
    document: DocumentId,
    marker: &str,
    role: &str,
) -> CadResult<ConnectionMember> {
    if reference.document != document {
        return Err(invalid(
            &format!("{marker}.foreign"),
            format!("the {role} selected member belongs to another document"),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(invalid(
            &format!("{marker}.selection"),
            "reads two whole top-level member entities, never a block member or sub-element",
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            &format!("{marker}.selection"),
            format!(
                "the {role} selected entity {} does not exist any more",
                reference.entity.0
            ),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "the {role} entity {} ({}) is not a 3D solid body; select one beam or brace \
                 exact body",
                entity.id.0, entity.object.type_key
            ),
        ));
    };
    let Some(element) = drawing.bim_element(entity.id).cloned() else {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "the {role} entity {} carries no BIM identity; select one `beam` or `brace` \
                 member",
                entity.id.0
            ),
        ));
    };
    let category = element.category.as_deref();
    if !matches!(category, Some("beam") | Some("brace")) {
        return Err(invalid(
            &format!("{marker}.not_member"),
            format!(
                "the {role} entity {} is BIM category {:?}, not `beam` or `brace`",
                entity.id.0,
                category.unwrap_or("non-BIM element")
            ),
        ));
    }
    let start = Point3 {
        x: member_real(&element, "Identity Data", "StartX", marker)?,
        y: member_real(&element, "Identity Data", "StartY", marker)?,
        z: member_real(&element, "Identity Data", "StartZ", marker)?,
    };
    let end = Point3 {
        x: member_real(&element, "Identity Data", "EndX", marker)?,
        y: member_real(&element, "Identity Data", "EndY", marker)?,
        z: member_real(&element, "Identity Data", "EndZ", marker)?,
    };
    let delta = sub(end, start);
    let length = delta.x.hypot(delta.y).hypot(delta.z);
    if !(length.is_finite() && length > BASELINE_TOLERANCE) {
        return Err(invalid(
            &format!("{marker}.identity"),
            format!(
                "the {role} member's stored Start/End baseline ({}, {}, {}) -> ({}, {}, {}) has \
                 length {length}",
                start.x, start.y, start.z, end.x, end.y, end.z
            ),
        ));
    }
    let width = member_real(&element, "Dimensions", "Width", marker)?;
    let height = member_real(&element, "Dimensions", "Height", marker)?;
    for (what, value) in [("Width", width), ("Height", height)] {
        if !value.is_finite() || value <= 0.0 {
            return Err(invalid(
                &format!("{marker}.identity"),
                format!(
                    "the {role} member's stored Dimensions.{what} {value} is not positive"
                ),
            ));
        }
    }
    if body.exact_brep().is_none() {
        return Err(invalid(
            &format!("{marker}.geometry"),
            format!("the {role} entity {} has no exact B-rep", entity.id.0),
        ));
    }
    let name = element
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("unnamed")
        .to_string();
    Ok(ConnectionMember {
        entity,
        start,
        end,
        width,
        height,
        name,
    })
}

/// Read one finite real connection centre coordinate, or `*.identity`.
fn target_real(element: &BimElement, name: &str, marker: &str) -> CadResult<f64> {
    let value = element.pset_real("Identity Data", name).ok_or_else(|| {
        invalid(
            &format!("{marker}.identity"),
            format!("the connection's stored BIM data has no real Identity Data.{name}"),
        )
    })?;
    if !value.is_finite() {
        return Err(invalid(
            &format!("{marker}.identity"),
            format!("the connection's stored Identity Data.{name} {value} is not finite"),
        ));
    }
    Ok(value)
}

/// Validate one selected `structural_connection` and read its stored centre.
fn read_connection_target(
    drawing: &cad_db::DrawingDatabase,
    reference: &SelectionRef,
    document: DocumentId,
    marker: &str,
) -> CadResult<ConnectionTarget> {
    if reference.document != document {
        return Err(invalid(
            &format!("{marker}.foreign"),
            "the selected connection belongs to another document",
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(invalid(
            &format!("{marker}.selection"),
            "MODIFYCONNECTION reads one whole top-level entity, never a block member or \
             sub-element",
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
            &format!("{marker}.not_connection"),
            format!(
                "entity {} ({}) is not a 3D solid body; select one structural_connection exact \
                 body",
                entity.id.0, entity.object.type_key
            ),
        ));
    };
    let Some(element) = drawing.bim_element(entity.id).cloned() else {
        return Err(invalid(
            &format!("{marker}.not_connection"),
            format!(
                "entity {} carries no BIM identity; MODIFYCONNECTION needs one \
                 `structural_connection` element",
                entity.id.0
            ),
        ));
    };
    if element.category.as_deref() != Some(CONNECTION_CATEGORY) {
        return Err(invalid(
            &format!("{marker}.not_connection"),
            format!(
                "entity {} is BIM category {:?}, not `structural_connection`",
                entity.id.0,
                element.category.as_deref().unwrap_or("non-BIM element")
            ),
        ));
    }
    if body.exact_brep().is_none() {
        return Err(invalid(
            &format!("{marker}.geometry"),
            format!("entity {} has no exact B-rep to replace", entity.id.0),
        ));
    }
    let center = Point3 {
        x: target_real(&element, "CenterX", marker)?,
        y: target_real(&element, "CenterY", marker)?,
        z: target_real(&element, "CenterZ", marker)?,
    };
    Ok(ConnectionTarget {
        entity,
        element,
        center,
    })
}

/// The four-corner world XY rectangle at `center.z - thickness/2`.
fn plate_profile(
    center: Point3,
    width: f64,
    height: f64,
    thickness: f64,
) -> Vec<BrepCurve> {
    let half_width = width * 0.5;
    let half_height = height * 0.5;
    let z = center.z - thickness * 0.5;
    let corner = |sx: f64, sy: f64| Point3 {
        x: center.x + sx,
        y: center.y + sy,
        z,
    };
    let a = corner(-half_width, -half_height);
    let b = corner(half_width, -half_height);
    let c = corner(half_width, half_height);
    let d = corner(-half_width, half_height);
    vec![
        BrepCurve::Line { start: a, end: b },
        BrepCurve::Line { start: b, end: c },
        BrepCurve::Line { start: c, end: d },
        BrepCurve::Line { start: d, end: a },
    ]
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

/// The two declared psets (plus optional `Level`) of a connection element.
fn connection_psets(
    drawing: &cad_db::DrawingDatabase,
    name: &str,
    connection_type: &str,
    plate: &ConnectionPlate,
    a: &ConnectionMember,
    b: &ConnectionMember,
) -> Vec<BimPropertySet> {
    let mut psets = vec![
        pset(
            "Dimensions",
            vec![
                real_property("Width", plate.width),
                real_property("Height", plate.height),
                real_property("Thickness", plate.thickness),
                real_property("Volume", plate.width * plate.height * plate.thickness),
            ],
        ),
        pset(
            "Identity Data",
            vec![
                text_property("Category", CONNECTION_CATEGORY),
                text_property("Name", name),
                text_property("ConnectionType", connection_type),
                text_property("MemberAId", a.entity.id.0.to_string()),
                text_property("MemberAName", a.name.as_str()),
                text_property("MemberBId", b.entity.id.0.to_string()),
                text_property("MemberBName", b.name.as_str()),
                real_property("CenterX", plate.center.x),
                real_property("CenterY", plate.center.y),
                real_property("CenterZ", plate.center.z),
            ],
        ),
    ];
    if let Some(level) = level_pset_for_z(drawing, plate.center.z) {
        psets.push(level);
    }
    psets
}

impl Application {
    /// `CONNECTION <type> <width> <height> <thickness> [name]`.
    pub(crate) fn build_connection(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "connection";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Connection(input)) => input,
            _ => {
                return Err(invalid(
                    "connection.payload",
                    "CONNECTION takes <type> <width> <height> <thickness> [name]",
                ))
            }
        };
        let connection_type = validate_connection_type(&input.connection_type, marker)?;
        let width =
            validate_length("connection.geometry", "the connection plate width", input.width)?;
        let height =
            validate_length("connection.geometry", "the connection plate height", input.height)?;
        let thickness = validate_length(
            "connection.geometry",
            "the connection plate thickness",
            input.thickness,
        )?;
        let requested_name = input.name.clone();
        let members = self.selected_connection_members(session, command, marker)?;
        let center = connection_center(&members.0, &members.1);
        let plate = ConnectionPlate {
            center,
            width,
            height,
            thickness,
        };
        self.create_connection_command(
            session,
            command,
            ConnectionCreation {
                marker,
                connection_type: &connection_type,
                requested_name: requested_name.as_deref(),
                plate,
                diagnostic_code: "connection.created",
            },
            members,
        )
    }

    /// `STRUCTURALCONNECTION <type> [name]`: default plate from the members.
    pub(crate) fn build_structural_connection(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "structuralconnection";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::StructuralConnection(input)) => input,
            _ => {
                return Err(invalid(
                    "structuralconnection.payload",
                    "STRUCTURALCONNECTION takes <type> [name]",
                ))
            }
        };
        let connection_type = validate_connection_type(&input.connection_type, marker)?;
        let requested_name = input.name.clone();
        let members = self.selected_connection_members(session, command, marker)?;
        let center = connection_center(&members.0, &members.1);
        let width = validate_length(
            "structuralconnection.geometry",
            "the structural connection plate width",
            members.0.width.max(members.1.width) * 2.0,
        )?;
        let height = validate_length(
            "structuralconnection.geometry",
            "the structural connection plate height",
            members.0.height.max(members.1.height) * 2.0,
        )?;
        let plate = ConnectionPlate {
            center,
            width,
            height,
            thickness: DEFAULT_STRUCTURAL_THICKNESS,
        };
        self.create_connection_command(
            session,
            command,
            ConnectionCreation {
                marker,
                connection_type: &connection_type,
                requested_name: requested_name.as_deref(),
                plate,
                diagnostic_code: "structuralconnection.created",
            },
            members,
        )
    }

    /// `MODIFYCONNECTION <width> <height> <thickness>`: resize in place.
    pub(crate) fn build_modify_connection(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let marker = "modifyconnection";
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ModifyConnection(input)) => input,
            _ => {
                return Err(invalid(
                    "modifyconnection.payload",
                    "MODIFYCONNECTION takes <width> <height> <thickness>",
                ))
            }
        };
        let width = validate_length(
            "modifyconnection.geometry",
            "the connection plate width",
            input.width,
        )?;
        let height = validate_length(
            "modifyconnection.geometry",
            "the connection plate height",
            input.height,
        )?;
        let thickness = validate_length(
            "modifyconnection.geometry",
            "the connection plate thickness",
            input.thickness,
        )?;
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "modifyconnection.selection",
                format!(
                    "select exactly one whole structural_connection body first; {} row(s) are \
                     selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let target = read_connection_target(&drawing, &refs[0], command.document, marker)?;
        let plate = ConnectionPlate {
            center: target.center,
            width,
            height,
            thickness,
        };
        let body = self.connection_plate_body(session, command, &plate, marker)?;
        let mut element = target.element.clone();
        {
            let dimensions = ensure_pset(&mut element, "Dimensions");
            set_real_property(&mut dimensions.properties, "Width", width);
            set_real_property(&mut dimensions.properties, "Height", height);
            set_real_property(&mut dimensions.properties, "Thickness", thickness);
            set_real_property(
                &mut dimensions.properties,
                "Volume",
                width * height * thickness,
            );
        }
        let id = target.entity.id;
        let mut candidate = drawing;
        let transaction = crate::app_drawing::next_transaction_id();
        let mut after_entity = target.entity.clone();
        after_entity.geometry = SemanticGeometry::Body3d(Box::new(body));
        let change_set = candidate.apply_entity_changes_with_bim(
            marker,
            transaction,
            vec![(id, Some(after_entity.clone()))],
            &[(id, Some(element.clone()))],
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
                patches: vec![drawing_patch(
                    id,
                    Some(target.entity.clone()),
                    Some(stored),
                )],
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
                before: Some(target.element.clone()),
                after: Some(element.clone()),
            }],
        )?;
        let name = element
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("unnamed");
        let diagnostic = Diagnostic {
            object: Some(ObjectId(id.0)),
            code: "modifyconnection.applied".into(),
            message: format!(
                "modifyconnection: `{name}` resized to {width} x {height} x {thickness} at ({}, \
                 {}, {})",
                target.center.x, target.center.y, target.center.z
            ),
        };
        Ok(CommandOutcome {
            objects: vec![ObjectId(id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![diagnostic],
            measurement: None,
            point_report: None,
        })
    }

    /// Validate and read the two selected beam/brace members.
    fn selected_connection_members(
        &self,
        session: &SessionState,
        command: &Command,
        marker: &str,
    ) -> CadResult<(ConnectionMember, ConnectionMember)> {
        let refs = session.selection.refs();
        if refs.len() != 2 {
            return Err(invalid(
                &format!("{marker}.selection"),
                format!(
                    "select exactly two whole beam or brace bodies first; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let drawing = self.drawing(command.document)?.clone();
        let a = read_connection_member(&drawing, &refs[0], command.document, marker, "first")?;
        let b = read_connection_member(&drawing, &refs[1], command.document, marker, "second")?;
        if a.entity.id == b.entity.id {
            return Err(invalid(
                &format!("{marker}.selection"),
                "select two distinct beam or brace members",
            ));
        }
        Ok((a, b))
    }

    /// Build the world axis-aligned plate through the exact-solid modeler.
    fn connection_plate_body(
        &self,
        session: &SessionState,
        command: &Command,
        plate: &ConnectionPlate,
        marker: &str,
    ) -> CadResult<Body3d> {
        let curves = plate_profile(plate.center, plate.width, plate.height, plate.thickness);
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        self.exact_solid(session, command, &curves, up, plate.thickness, marker)
    }

    /// Shared create path for `CONNECTION` and `STRUCTURALCONNECTION`.
    fn create_connection_command(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        creation: ConnectionCreation<'_>,
        members: (ConnectionMember, ConnectionMember),
    ) -> CadResult<CommandOutcome> {
        let ConnectionCreation {
            marker,
            connection_type,
            requested_name,
            plate,
            diagnostic_code,
        } = creation;
        let (a, b) = members;
        let drawing = self.drawing(command.document)?.clone();
        let name = match requested_name {
            Some(name) => validate_name(&format!("{marker}.name"), name)?,
            None => auto_name(&drawing, CONNECTION_CATEGORY, "Connection"),
        };
        let body = self.connection_plate_body(session, command, &plate, marker)?;
        let psets = connection_psets(&drawing, &name, connection_type, &plate, &a, &b);
        let element = native_element(CONNECTION_CATEGORY, &name, psets);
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
            code: diagnostic_code.to_string(),
            message: format!(
                "{marker}: created `{name}` ({connection_type}, {} x {} x {}) at ({}, {}, {}) \
                 between `{}` and `{}`",
                plate.width,
                plate.height,
                plate.thickness,
                plate.center.x,
                plate.center.y,
                plate.center.z,
                a.name,
                b.name
            ),
        }];
        Ok(outcome)
    }
}

/// Midpoint of the closest point pair on the two member axes.
fn connection_center(a: &ConnectionMember, b: &ConnectionMember) -> Point3 {
    let (first, second) = closest_segment_points(a.start, a.end, b.start, b.end);
    scale(add(first, second), 0.5)
}
