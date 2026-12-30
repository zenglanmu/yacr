//! `ASSEMBLY <name...>`: one static assembly grouping marker.
//!
//! The command groups the current selection of whole top-level BIM elements
//! under a user-supplied name. It writes one selectable model-space `TEXT`
//! entity (`AcDbText`) whose content is the assembly name, left/bottom aligned
//! at the centre of the selection's combined bounding box, with text height
//! `2.5` drawing units and zero rotation. No leader, bubble, circle or
//! geometry of its own beyond that TEXT row is written, and the marker is
//! **static**: it records the member entity ids as text in its own property
//! set and does not move with, update from, or delete its members, nor do the
//! members hold a back-reference to it.
//!
//! # Syntax and name
//!
//! `ASSEMBLY <name...>` takes the remaining tokens joined by single spaces and
//! trimmed (`assembly.name`). The trimmed name must be `1..=64` characters
//! long with no control characters (`U+0000..=U+001F` and
//! `U+007F..=U+009F`). Internal spaces are allowed (`Curtain Wall Assembly`);
//! letters, digits and punctuation are kept verbatim and case is preserved. A
//! blank name, a 65-character name, or one containing a control character is
//! refused rather than silently rewritten. A payload that is not this
//! command's input is refused as `assembly.payload`.
//!
//! # Selection
//!
//! The current selection must be `1..=64` whole top-level entities of the
//! command document, each carrying a BIM element. A foreign document, a
//! block-member instance, a sub-element, a missing entity and a non-BIM row
//! are all refused as `assembly.selection`; an empty selection is
//! `assembly.selection` and more than 64 selected rows are `assembly.count`.
//! The member order is the selection order, so the stored `Members` text
//! follows the order the refs were selected. Every refusal happens before any
//! write: zero revision, zero undo step, zero new entities and zero BIM rows.
//!
//! # Duplicate names
//!
//! Names are unique per category `assembly` across the whole document and are
//! case-sensitive. If any stored element of category `assembly` already has
//! `Identity Data/Name` equal to the requested name, or its BIM `name` equal
//! to the requested name, the command is refused as `assembly.duplicate` with
//! zero writes. Elements of other categories with the same name do not block
//! an assembly.
//!
//! # Bounds and placement
//!
//! The marker anchor is the centre of the combined 3D bounding box of the
//! selected elements. A 3D body contributes its display-mesh bounds; LINE,
//! POINT, POLYLINE, CIRCLE, ARC, MESH, TEXT and SHAPE rows contribute their
//! analytic/vertex bounds. An entity with no finite bounds (for example an
//! opaque proxy row) is refused as `assembly.bounds` instead of being pinned to
//! the origin. The `z` of the anchor is the centre of the combined Z extent
//! (`min + (max - min) / 2`); it is not forced to `0`. The same anchor is
//! stored in `Assembly Data` as `OriginX` / `OriginY` / `OriginZ`.
//!
//! # BIM identity, transaction and history
//!
//! The TEXT row carries a native BIM element of category `assembly` whose BIM
//! name is the user-supplied name (no auto-name is generated; the name is
//! already unique). It carries two property sets:
//!
//! * `Identity Data`: `Category = "assembly"`, `Name = <name>`,
//!   `Title = <name>`;
//! * `Assembly Data`: `Name = <name>`, `MemberCount = Integer <N>`,
//!   `Members = <decimal entity ids joined by ", ">` in selection order, and
//!   `OriginX` / `OriginY` / `OriginZ = Real` (the marker anchor).
//!
//! The `Members` string is bounded by construction: 64 members of at most 39
//! decimal digits plus 63 separators is at most 2559 bytes, under the
//! 4096-byte BIM string budget, so no chunking or refusal path is needed.
//!
//! Geometry and BIM identity commit together in one revision and one undo step
//! through `insert_with_bim`. The TEXT row is placed on the session active
//! layer in Model space with `draw_order` equal to the current maximum
//! model-space `draw_order + 1`. One undo removes the TEXT and its BIM block;
//! redo restores both.
//!
//! The outcome reports the new entity id in `objects` and one
//! `assembly.created` diagnostic naming the assembly, the member count, the
//! member ids in selection order, the anchor and the new entity id.
//!
//! Wiring note: the registration change declares `mod assembly;` in
//! `app_arch.rs`, adds `CommandId::Assembly`,
//! `ArchCommand::Assembly(AssemblyInput { name })`, the crate-root re-export of
//! `AssemblyInput`, the command table/dispatch entries calling
//! `self.assembly(session, command)`, the `ASSEMBLY <name...>` text parser,
//! and this command's test module from `tests/drawing/mod.rs`.

use super::tag::ANNOTATION_TEXT_HEIGHT;
use super::*;

use cad_db::{BimProperty, BimValue, DbEntity, DrawingDatabase};
use cad_domain::{EntityId, SemanticGeometry};

/// Largest selection `ASSEMBLY` groups, in whole entities.
const MAX_ASSEMBLY_MEMBERS: usize = 64;

/// Longest accepted assembly name, in characters (after trimming).
const MAX_ASSEMBLY_NAME_CHARS: usize = 64;

/// The stored BIM element category (and pset category value) of an assembly.
const ASSEMBLY_CATEGORY: &str = "assembly";

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Validate the trimmed assembly name: non-empty, at most 64 characters, no
/// control characters. Internal spaces are allowed.
fn assembly_name(raw: &str) -> CadResult<String> {
    let name = raw.trim();
    if name.is_empty()
        || name.chars().count() > MAX_ASSEMBLY_NAME_CHARS
        || has_control_character(name)
    {
        return Err(invalid(
            "assembly.name",
            format!(
                "{raw:?} must be 1..={MAX_ASSEMBLY_NAME_CHARS} characters without control \
                 characters after trimming"
            ),
        ));
    }
    Ok(name.to_string())
}

/// Resolve the current selection to whole top-level BIM element ids, in
/// selection order (the `Members` order).
fn assembly_selection(
    drawing: &DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
) -> CadResult<Vec<EntityId>> {
    let refs = session.selection.refs();
    if refs.is_empty() {
        return Err(invalid(
            "assembly.selection",
            format!(
                "select 1..={MAX_ASSEMBLY_MEMBERS} whole BIM elements to group; no entity is \
                 selected"
            ),
        ));
    }
    if refs.len() > MAX_ASSEMBLY_MEMBERS {
        return Err(invalid(
            "assembly.count",
            format!(
                "ASSEMBLY groups 1..={MAX_ASSEMBLY_MEMBERS} elements; {} row(s) are selected",
                refs.len()
            ),
        ));
    }
    let mut members = Vec::with_capacity(refs.len());
    for reference in refs {
        if reference.document != document {
            return Err(invalid(
                "assembly.selection",
                format!(
                    "selected entity {} belongs to document {} rather than the command document {}",
                    reference.entity.0, reference.document.0, document.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(invalid(
                "assembly.selection",
                format!(
                    "selected entity {} is a block-member instance or a sub-element; ASSEMBLY \
                     takes whole top-level entities",
                    reference.entity.0
                ),
            ));
        }
        if drawing.entity(reference.entity).is_none() {
            return Err(invalid(
                "assembly.selection",
                format!("selected entity {} does not exist", reference.entity.0),
            ));
        }
        if drawing.bim_element(reference.entity).is_none() {
            return Err(invalid(
                "assembly.selection",
                format!(
                    "selected entity {} carries no BIM identity; ASSEMBLY groups BIM elements \
                     only",
                    reference.entity.0
                ),
            ));
        }
        members.push(reference.entity);
    }
    Ok(members)
}

/// Refuse a name already used by a stored `assembly` element of this document.
/// The comparison is exact (case-sensitive) and covers both the BIM `name`
/// and the `Identity Data/Name` property.
fn ensure_unique_assembly(drawing: &DrawingDatabase, name: &str) -> CadResult<()> {
    for (id, element) in drawing.bim_elements() {
        if element.category.as_deref() != Some(ASSEMBLY_CATEGORY) {
            continue;
        }
        let same_identity = element.pset_text("Identity Data", "Name") == Some(name);
        let same_name = element.name.as_deref() == Some(name);
        if same_identity || same_name {
            return Err(invalid(
                "assembly.duplicate",
                format!(
                    "assembly `{name}` already exists as entity {}; assembly names are \
                     case-sensitive and unique per document",
                    id.0
                ),
            ));
        }
    }
    Ok(())
}

/// The 3D bounds of one row, or `None` when it has no finite extent this
/// command can use.
fn entity_bounds(entity: &DbEntity) -> Option<(Point3, Point3)> {
    if let Some((min, max)) = crate::app_extrude::body_display_bounds(entity) {
        if [min.x, min.y, min.z, max.x, max.y, max.z]
            .iter()
            .all(|value| value.is_finite())
        {
            return Some((min, max));
        }
    }
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    let mut include_point = |point: Point3| {
        if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
            min.x = min.x.min(point.x);
            min.y = min.y.min(point.y);
            min.z = min.z.min(point.z);
            max.x = max.x.max(point.x);
            max.y = max.y.max(point.y);
            max.z = max.z.max(point.z);
        }
    };
    match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            include_point(*start);
            include_point(*end);
        }
        SemanticGeometry::Point(point) => include_point(*point),
        SemanticGeometry::Polyline { points, .. } => {
            for point in points {
                include_point(*point);
            }
        }
        SemanticGeometry::Circle { center, radius, .. }
        | SemanticGeometry::Arc { center, radius, .. } => {
            if radius.is_finite() {
                include_point(Point3 {
                    x: center.x - radius,
                    y: center.y - radius,
                    z: center.z,
                });
                include_point(Point3 {
                    x: center.x + radius,
                    y: center.y + radius,
                    z: center.z,
                });
            }
        }
        SemanticGeometry::Mesh(mesh) => {
            for vertex in &mesh.vertices {
                include_point(*vertex);
            }
        }
        SemanticGeometry::Text { position, .. } | SemanticGeometry::Shape { position, .. } => {
            include_point(*position);
        }
        _ => return None,
    }
    (min.x.is_finite()
        && min.y.is_finite()
        && min.z.is_finite()
        && max.x.is_finite()
        && max.y.is_finite()
        && max.z.is_finite())
    .then_some((min, max))
}

/// The centre of the combined bounds of the selected members.
fn selection_origin(drawing: &DrawingDatabase, members: &[EntityId]) -> CadResult<Point3> {
    let mut min = Point3 {
        x: f64::INFINITY,
        y: f64::INFINITY,
        z: f64::INFINITY,
    };
    let mut max = Point3 {
        x: f64::NEG_INFINITY,
        y: f64::NEG_INFINITY,
        z: f64::NEG_INFINITY,
    };
    for id in members {
        let entity = drawing.entity(*id).ok_or_else(|| {
            invalid(
                "assembly.selection",
                format!("selected entity {} no longer exists", id.0),
            )
        })?;
        let Some((low, high)) = entity_bounds(entity) else {
            return Err(invalid(
                "assembly.bounds",
                format!(
                    "entity {} has no finite geometry bounds to place the assembly marker",
                    id.0
                ),
            ));
        };
        min.x = min.x.min(low.x);
        min.y = min.y.min(low.y);
        min.z = min.z.min(low.z);
        max.x = max.x.max(high.x);
        max.y = max.y.max(high.y);
        max.z = max.z.max(high.z);
    }
    let origin = Point3 {
        x: min.x + (max.x - min.x) / 2.0,
        y: min.y + (max.y - min.y) / 2.0,
        z: min.z + (max.z - min.z) / 2.0,
    };
    if !(origin.x.is_finite() && origin.y.is_finite() && origin.z.is_finite()) {
        return Err(invalid(
            "assembly.bounds",
            "the combined selection bounds have no finite centre",
        ));
    }
    Ok(origin)
}

/// One `Integer` BIM property.
fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

impl Application {
    /// `ASSEMBLY <name...>`: one static model-space assembly grouping marker.
    pub(crate) fn assembly(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Assembly(input)) => input,
            _ => {
                return Err(invalid(
                    "assembly.payload",
                    format!(
                        "ASSEMBLY takes <name...>: the name is 1..={MAX_ASSEMBLY_NAME_CHARS} \
                         characters"
                    ),
                ))
            }
        };
        let name = assembly_name(&input.name)?;
        let (members, origin) = {
            let drawing = self.drawing(command.document)?;
            let members = assembly_selection(drawing, session, command.document)?;
            ensure_unique_assembly(drawing, &name)?;
            let origin = selection_origin(drawing, &members)?;
            (members, origin)
        };
        let member_list = members
            .iter()
            .map(|id| id.0.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        let member_count = members.len() as i64;
        let element = native_element(
            ASSEMBLY_CATEGORY,
            &name,
            vec![
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", ASSEMBLY_CATEGORY),
                        text_property("Name", &name),
                        text_property("Title", &name),
                    ],
                ),
                pset(
                    "Assembly Data",
                    vec![
                        text_property("Name", &name),
                        integer_property("MemberCount", member_count),
                        text_property("Members", &member_list),
                        real_property("OriginX", origin.x),
                        real_property("OriginY", origin.y),
                        real_property("OriginZ", origin.z),
                    ],
                ),
            ],
        );
        let entry = text_entry(origin, name.clone(), ANNOTATION_TEXT_HEIGHT).with_element(element);
        let mut outcome = self.insert_with_bim(session, command, vec![entry], "assembly")?;
        let entity_id = outcome.objects.first().copied();
        let id_text = entity_id
            .map(|id| id.0.to_string())
            .unwrap_or_else(|| "?".to_string());
        outcome.diagnostics = vec![Diagnostic {
            object: entity_id,
            code: "assembly.created".into(),
            message: format!(
                "ASSEMBLY: created `{name}` grouping {member_count} member(s) [{member_list}] at \
                 ({}, {}, {}) as entity {id_text}",
                origin.x, origin.y, origin.z
            ),
        }];
        Ok(outcome)
    }
}
