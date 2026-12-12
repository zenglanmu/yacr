//! The architecture module's element commands (BIM application domain).
//!
//! `WALL` is the only command here that needs the exact-solid kernel: it
//! extrudes one straight footprint into a real `AcDb3dSolid` body. `LEVEL`,
//! `GRID` and `ROOM` are datum/annotation elements built from ordinary entities
//! (a datum line, a grid line and its bubble text, a closed room boundary and its
//! area label), so those three work on every carrier that can draw. Every
//! element carries its BIM identity (category + property sets) in the same
//! revision and the same undo step as its geometry; see
//! [`cad_db::DrawingDatabase::apply_entity_changes_with_bim`].
//!
//! # Honest limits
//!
//! * A wall is a **straight** extrusion along `+Z` from `z = 0`. Curved walls,
//!   joins and level attachment are not modelled: the psets record the values
//!   the command actually used.
//! * A carrier without a solid modeler refuses `WALL` with the stable
//!   `unsupported-runtime: solid-modeler` marker and writes nothing.
//! * The BIM identity is `evidence: declared` because the command itself
//!   declares these values; it is not an imported IFC/Revit claim, and the
//!   source connector is `native`.
//! * Areas and lengths are drawing units (the document's unit context owns the
//!   display conversion), never silently relabelled as metres.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{
    BimElement, BimEvidence, BimPatch, BimProperty, BimPropertySet, BimSource, BimValue, DbEntity,
};
use cad_domain::{BrepCurve, EntityId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, SolidOperation, SolidOutcome, SolidProduct, SolidRequest, MAX_EXTRUDE_DISTANCE,
};

mod framing;
mod level_edit;
mod opening;
mod slab;
mod translate;
pub(crate) use framing::MemberKind;
pub(crate) use opening::OpeningKind;
pub(crate) use slab::SlabKind;

/// The unit token native-created BIM properties carry.
///
/// The document owns the display unit (`UNITS`); storing a measure type here
/// would claim an IFC/Revit declaration this command never made.
const NATIVE_CONNECTOR: &str = "native";
/// Longest accepted architecture element name, in characters.
const MAX_ELEMENT_NAME: usize = 64;
/// Largest absolute coordinate/thickness/height an architecture command accepts.
const MAX_ELEMENT_EXTENT: f64 = 1_000_000.0;
/// The declared default wall thickness (drawing units) the bare `WALL` uses.
const DEFAULT_WALL_THICKNESS: f64 = 0.2;
/// The declared default wall height (drawing units) the bare `WALL` uses.
const DEFAULT_WALL_HEIGHT: f64 = 3.0;

/// The `WALL` input for one captured baseline with the declared defaults.
///
/// Shared by the selected-LINE path, the interactive two-point capture and the
/// host's `DrawIntent::Wall` mapping, so the default thickness/height have one
/// authority and the three entry points cannot drift.
pub(crate) fn default_wall_input(start: Point3, end: Point3) -> WallInput {
    WallInput {
        start,
        end,
        thickness: DEFAULT_WALL_THICKNESS,
        height: DEFAULT_WALL_HEIGHT,
        name: None,
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

/// A finite, positive, bounded length.
pub(crate) fn validate_length(code: &str, what: &str, value: f64) -> CadResult<f64> {
    if !value.is_finite() || value <= 0.0 || value > MAX_ELEMENT_EXTENT {
        return Err(invalid(
            code,
            format!("{what} must be finite and in (0, {MAX_ELEMENT_EXTENT}], got {value}"),
        ));
    }
    Ok(value)
}

/// A non-empty, bounded, control-character-free name.
pub(crate) fn validate_name(code: &str, name: &str) -> CadResult<String> {
    let name = name.trim();
    if name.is_empty()
        || name.chars().count() > MAX_ELEMENT_NAME
        || name.chars().any(char::is_control)
    {
        return Err(invalid(
            code,
            format!(
                "{name:?} must be 1..={MAX_ELEMENT_NAME} characters without control characters"
            ),
        ));
    }
    Ok(name.to_string())
}

pub(crate) fn real_property(name: &str, value: f64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Real {
            value,
            ifc_type: None,
            unit: None,
        },
    }
}

pub(crate) fn text_property(name: &str, value: impl Into<String>) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Text(value.into()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.to_string(),
        properties,
    }
}

/// One natively-created BIM element: its category, name and declared psets.
pub(crate) fn native_element(category: &str, name: &str, psets: Vec<BimPropertySet>) -> BimElement {
    BimElement {
        category: Some(category.to_string()),
        name: Some(name.to_string()),
        source: BimSource {
            connector: NATIVE_CONNECTOR.to_string(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets,
        evidence: BimEvidence::Declared,
    }
}

/// Elevation tolerance used to associate a native element with a level.
///
/// The work plane, a selected LINE and a level's stored elevation are all
/// document-unit values produced by the same commands, so an exact match is
/// enough; the tolerance only absorbs a serialized f64 round trip.
pub(crate) const LEVEL_ASSOCIATION_TOLERANCE: f64 = 1e-6;

/// The native level whose elevation matches `z`, if one exists.
///
/// Imported `BimDefinition::Level` rows are deliberately not returned: they are
/// read-only definitions, not native datum entities, and `LEVELEDIT` cannot move
/// them. The caller stores the returned entity id in the element's `Level` pset.
pub(crate) fn native_level_at(
    drawing: &cad_db::DrawingDatabase,
    z: f64,
) -> Option<(EntityId, String, f64)> {
    let mut best: Option<(EntityId, String, f64, f64)> = None;
    for (id, element) in drawing.bim_elements() {
        if element.category.as_deref() != Some("level") {
            continue;
        }
        let (Some(name), Some(elevation)) = (
            element.pset_text("Level Data", "Name"),
            element.pset_real("Level Data", "Elevation"),
        ) else {
            continue;
        };
        let distance = (elevation - z).abs();
        if !distance.is_finite() || distance > LEVEL_ASSOCIATION_TOLERANCE {
            continue;
        }
        if best
            .as_ref()
            .is_none_or(|(_, _, _, best_distance)| distance < *best_distance)
        {
            best = Some((*id, name.to_string(), elevation, distance));
        }
    }
    best.map(|(id, name, elevation, _)| (id, name, elevation))
}

/// The `Level` pset an element created at elevation `z` should carry.
pub(crate) fn level_pset_for_z(
    drawing: &cad_db::DrawingDatabase,
    z: f64,
) -> Option<BimPropertySet> {
    let (id, name, elevation) = native_level_at(drawing, z)?;
    Some(pset(
        "Level",
        vec![
            text_property("Id", id.0.to_string()),
            text_property("Name", &name),
            real_property("BaseOffset", z - elevation),
        ],
    ))
}

/// Copy a host element's `Level` pset onto a hosted element (a door/window).
pub(crate) fn level_pset_from_element(element: &BimElement) -> Option<BimPropertySet> {
    let id = element.pset_text("Level", "Id")?;
    let name = element.pset_text("Level", "Name")?;
    let offset = element.pset_real("Level", "BaseOffset")?;
    Some(pset(
        "Level",
        vec![
            text_property("Id", id),
            text_property("Name", name),
            real_property("BaseOffset", offset),
        ],
    ))
}

/// The next free `<prefix> <n>` name for a category, counting stored elements.
pub(crate) fn auto_name(drawing: &cad_db::DrawingDatabase, category: &str, prefix: &str) -> String {
    let taken = drawing
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some(category))
        .count();
    format!("{prefix} {}", taken + 1)
}

/// One entity to insert, with its optional BIM identity and explicit type key.
pub(crate) struct ArchitectureEntry {
    pub(crate) geometry: SemanticGeometry,
    pub(crate) element: Option<BimElement>,
    pub(crate) type_key: Option<&'static str>,
}

impl ArchitectureEntry {
    pub(crate) fn new(geometry: SemanticGeometry) -> Self {
        Self {
            geometry,
            element: None,
            type_key: None,
        }
    }

    pub(crate) fn typed(geometry: SemanticGeometry, type_key: &'static str) -> Self {
        Self {
            geometry,
            element: None,
            type_key: Some(type_key),
        }
    }

    pub(crate) fn with_element(mut self, element: BimElement) -> Self {
        self.element = Some(element);
        self
    }
}

/// One plane text label (the room/grid/level annotation).
pub(crate) fn text_entry(position: Point3, text: String, height: f64) -> ArchitectureEntry {
    ArchitectureEntry::typed(
        SemanticGeometry::Text {
            text,
            position,
            style: cad_domain::StyleId(0),
            height,
            rotation: 0.0,
            font: None,
            h_align: cad_domain::TextAlignH::Left,
            v_align: cad_domain::TextAlignV::Bottom,
            wrap_width: None,
            width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        "AcDbText",
    )
}

impl Application {
    /// Insert an architecture element's rows in one revision and one undo step.
    ///
    /// Geometry and BIM identity commit together: the undo record carries both
    /// the entity patches and the paired `bim` patches, so undoing a `WALL`
    /// removes the body and its BIM block, and redo restores both.
    pub(crate) fn insert_with_bim(
        &mut self,
        session: &SessionState,
        command: &Command,
        entries: Vec<ArchitectureEntry>,
        label: &str,
    ) -> CadResult<CommandOutcome> {
        if entries.is_empty() {
            return Err(invalid(
                "arch.empty",
                format!("{label} has nothing to insert"),
            ));
        }
        let document_id = command.document;
        let layer = session.active_layer;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        if candidate.layer(layer).is_none() {
            return Err(invalid(
                "arch.layer_missing",
                format!("the active layer {} does not exist", layer.0),
            ));
        }
        let base_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let mut entities: Vec<DbEntity> = Vec::with_capacity(entries.len());
        let mut elements: Vec<Option<BimElement>> = Vec::with_capacity(entries.len());
        for (index, entry) in entries.into_iter().enumerate() {
            let id = candidate.allocate_entity_id();
            let type_key = entry
                .type_key
                .map(str::to_string)
                .unwrap_or_else(|| crate::app_drawing::class_name(&entry.geometry).to_string());
            entities.push(DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(id.0),
                    type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id,
                layer,
                space: SpaceId::Model,
                geometry: entry.geometry,
                draw_order: base_order + index as i64,
            });
            elements.push(entry.element);
        }
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let bim_changes: Vec<(EntityId, Option<BimElement>)> = entities
            .iter()
            .zip(elements.iter())
            .filter_map(|(entity, element)| {
                element
                    .as_ref()
                    .map(|element| (entity.id, Some(element.clone())))
            })
            .collect();
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            label,
            transaction,
            entity_changes,
            &bim_changes,
        )?;
        // Read the committed rows back for the undo record.
        let patches: Vec<cad_history::DrawingPatch> = entities
            .iter()
            .map(|entity| {
                let stored = candidate
                    .entity(entity.id)
                    .cloned()
                    .unwrap_or_else(|| entity.clone());
                drawing_patch(entity.id, None, Some(stored))
            })
            .collect();
        let bim_patches: Vec<BimPatch> = bim_changes
            .iter()
            .map(|(id, element)| BimPatch {
                id: *id,
                before: None,
                after: element.clone(),
            })
            .collect();
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: label.to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            bim_patches,
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: entities.first().map(|entity| ObjectId(entity.id.0)),
                code: "arch.created".into(),
                message: format!("{label}: inserted {} element(s)", entities.len()),
            }],
            measurement: None,
            point_report: None,
        })
    }

    /// The two endpoints of the one selected model-space LINE.
    ///
    /// The pre-selection commands (`WALL`/`GRIDLINE` with no payload) read the
    /// baseline the user already drew; anything other than exactly one LINE is a
    /// named refusal, never an inferred direction.
    pub(crate) fn selected_baseline(
        &self,
        session: &SessionState,
        marker: &str,
    ) -> CadResult<(Point3, Point3)> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                &format!("{marker}.selection"),
                format!(
                    "select exactly one LINE as the baseline; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        let entity = self
            .drawing(refs[0].document)?
            .entity(refs[0].entity)
            .ok_or_else(|| {
                invalid(
                    &format!("{marker}.selection"),
                    format!("entity {} no longer exists", refs[0].entity.0),
                )
            })?;
        match &entity.geometry {
            SemanticGeometry::Line { start, end } => Ok((*start, *end)),
            other => Err(invalid(
                &format!("{marker}.baseline"),
                format!(
                    "the baseline must be a LINE, got {}",
                    crate::app_drawing::class_name(other)
                ),
            )),
        }
    }

    /// Extrude one closed profile through the injected exact-solid modeler.
    fn exact_solid(
        &self,
        session: &SessionState,
        command: &Command,
        curves: &[BrepCurve],
        direction: Point3,
        distance: f64,
        marker: &str,
    ) -> CadResult<cad_domain::Body3d> {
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
        if !(distance.is_finite() && distance > 0.0 && distance <= MAX_EXTRUDE_DISTANCE) {
            return Err(invalid(
                marker,
                format!("the extrusion distance {distance} is outside (0, {MAX_EXTRUDE_DISTANCE}]"),
            ));
        }
        let request = SolidRequest {
            stamp: TaskStamp::new(command.document, session.generation),
            operation: SolidOperation::ExtrudeProfile {
                profile: curves,
                direction,
                distance,
            },
        };
        let result = execute_solid(modeler.as_ref(), &request, &|| false)?;
        let brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(format!(
                    "{marker}.unexpected_mass: the modeler answered an extrusion with mass \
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
        crate::app_drawing::solids::solid_body(brep, self.solid_tessellator.as_deref())
    }

    /// `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`.
    pub(crate) fn build_wall(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        // The bare form is the ribbon/pre-selection path: one selected LINE is
        // the baseline and the declared default thickness/height are used. The
        // typed form is the exact one, so a caller that needs other dimensions
        // spells them instead of editing an invisible default.
        // The typed form has no z field: its baseline is the work plane. That is
        // what makes `WALL x1 y1 x2 y2 ...` usable inside an opened source plan,
        // where the work plane is the level's own plane. A caller that sets a
        // non-zero z explicitly keeps it.
        let work_plane_z = self
            .workspace
            .viewports
            .get(&command.viewport)
            .map_or(0.0, |viewport| viewport.work_plane.origin.z);
        let input =
            match &command.payload {
                CommandPayload::Architecture(ArchCommand::Wall(input)) => {
                    let mut input = input.clone();
                    if input.start.z == 0.0 && input.end.z == 0.0 {
                        input.start.z = work_plane_z;
                        input.end.z = work_plane_z;
                    }
                    input
                }
                CommandPayload::None => {
                    let refs = session.selection.refs();
                    if refs.is_empty() {
                        // No preselected baseline: start the same two-point capture
                        // LINE uses and let the user place the wall. The capture is
                        // recorded as `WALL`, so its confirmed line is projected to
                        // `DrawIntent::Wall`; a carrier without an exact-solid
                        // modeler is refused before the capture starts instead of
                        // letting the user pick two points into a dead end.
                        if !self.has_solid_modeler() {
                            return Err(CadError::Unsupported(
                                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
                            ));
                        }
                        session.begin_wall_capture()?;
                        return Ok(CommandOutcome {
                            objects: Vec::new(),
                            changes: None,
                            diagnostics: vec![Diagnostic {
                                object: None,
                                code: "wall.tool.started".into(),
                                message: "WALL: pick the wall baseline start and end points".into(),
                            }],
                            measurement: None,
                            point_report: None,
                        });
                    }
                    let (start, end) = self.selected_baseline(session, "wall")?;
                    default_wall_input(start, end)
                }
                _ => return Err(invalid(
                    "wall.payload",
                    "WALL takes <x1> <y1> <x2> <y2> <thickness> <height> [name] or a selected LINE",
                )),
            };
        for (label, point) in [("start", input.start), ("end", input.end)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    "wall.point",
                    format!("the {label} point is not finite"),
                ));
            }
        }
        let dx = input.end.x - input.start.x;
        let dy = input.end.y - input.start.y;
        let length = (dx * dx + dy * dy).sqrt();
        validate_length("wall.length", "the wall length", length)?;
        let thickness = validate_length("wall.thickness", "the wall thickness", input.thickness)?;
        let height = validate_length("wall.height", "the wall height", input.height)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("wall.name", name)?,
            None => auto_name(drawing, "wall", "Wall"),
        };
        let z = input.start.z;
        if !(z.is_finite() && z.abs() <= MAX_ELEMENT_EXTENT) {
            return Err(invalid(
                "wall.point",
                "the wall base elevation is out of range",
            ));
        }
        let curves = wall_footprint(input.start, input.end, thickness);
        let body = self.exact_solid(
            session,
            command,
            &curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            height,
            "wall",
        )?;
        let area = length * height;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Length", length),
                    real_property("Thickness", thickness),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * thickness),
                    real_property("BaseOffset", z),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "wall"),
                    text_property("Name", &name),
                    real_property("StartX", input.start.x),
                    real_property("StartY", input.start.y),
                    real_property("EndX", input.end.x),
                    real_property("EndY", input.end.y),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("wall", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "wall",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "wall.created".into(),
            message: format!(
                "WALL: created `{name}` ({length} long, {thickness} thick, {height} high) with \
                 its BIM identity"
            ),
        }];
        Ok(outcome)
    }

    /// `LEVEL <elevation> [name]`: a named horizontal datum at `z = elevation`.
    pub(crate) fn build_level(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Level(input)) => input.clone(),
            // The bare form uses the session `ELEV` token (the same value new
            // geometry is created at), so the ribbon can place a level without a
            // second elevation input.
            CommandPayload::None => LevelInput {
                elevation: session.drafting_extras.elev(),
                name: None,
            },
            _ => {
                return Err(invalid(
                    "level.payload",
                    "LEVEL takes <elevation> [name] or no payload (session ELEV)",
                ))
            }
        };
        if !(input.elevation.is_finite() && input.elevation.abs() <= MAX_ELEMENT_EXTENT) {
            return Err(invalid(
                "level.elevation",
                "the elevation must be finite and within ±1000000",
            ));
        }
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("level.name", name)?,
            None => auto_name(drawing, "level", "Level"),
        };
        let z = input.elevation;
        // A 100-unit datum line through the origin, with its name at the end.
        let start = Point3 {
            x: -50.0,
            y: 0.0,
            z,
        };
        let end = Point3 { x: 50.0, y: 0.0, z };
        let element = native_element(
            "level",
            &name,
            vec![pset(
                "Level Data",
                vec![
                    real_property("Elevation", z),
                    text_property("Name", &name),
                    text_property("Category", "level"),
                ],
            )],
        );
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(SemanticGeometry::Line { start, end }).with_element(element),
                text_entry(Point3 { x: 52.0, y: 0.0, z }, format!("{name} @ {z}"), 2.5),
            ],
            "level",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "level.created".into(),
            message: format!("LEVEL: created `{name}` at elevation {z}"),
        }];
        Ok(outcome)
    }

    /// `GRID <x1> <y1> <x2> <y2> [name]`: one named grid line with a bubble.
    pub(crate) fn build_grid(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Grid(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "grid.payload",
                    "GRID takes <x1> <y1> <x2> <y2> [name]",
                ))
            }
        };
        for (label, point) in [("start", input.start), ("end", input.end)] {
            if !(point.x.is_finite() && point.y.is_finite() && point.z.is_finite()) {
                return Err(invalid(
                    "grid.point",
                    format!("the {label} point is not finite"),
                ));
            }
        }
        let length = ((input.end.x - input.start.x).powi(2)
            + (input.end.y - input.start.y).powi(2)
            + (input.end.z - input.start.z).powi(2))
        .sqrt();
        validate_length("grid.length", "the grid line length", length)?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("grid.name", name)?,
            None => auto_name(drawing, "grid", "Grid"),
        };
        let element = native_element(
            "grid",
            &name,
            vec![pset(
                "Grid Data",
                vec![
                    text_property("Name", &name),
                    text_property("Category", "grid"),
                    real_property("Length", length),
                ],
            )],
        );
        let mid = Point3 {
            x: (input.start.x + input.end.x) * 0.5 + 2.0,
            y: (input.start.y + input.end.y) * 0.5 + 2.0,
            z: (input.start.z + input.end.z) * 0.5,
        };
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(SemanticGeometry::Line {
                    start: input.start,
                    end: input.end,
                })
                .with_element(element),
                text_entry(mid, name.clone(), 3.0),
            ],
            "grid",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "grid.created".into(),
            message: format!("GRID: created `{name}` ({length} long)"),
        }];
        Ok(outcome)
    }

    /// `ROOM <name>`: bind the selected closed boundary as one room.
    pub(crate) fn build_room(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let name = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Room(input)) => {
                validate_name("room.name", &input.name)?
            }
            CommandPayload::None => auto_name(self.drawing(command.document)?, "room", "Room"),
            _ => return Err(invalid("room.payload", "ROOM takes <name> or no payload")),
        };
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(invalid(
                "room.selection_empty",
                "select the closed boundary rows of one room first",
            ));
        }
        let profile = self.profile_from_refs(command.document, &refs)?;
        let mut points: Vec<Point3> = Vec::with_capacity(profile.curves.len());
        for curve in &profile.curves {
            match curve {
                BrepCurve::Line { start, .. } => points.push(*start),
                other => {
                    return Err(invalid(
                        "room.unsupported_boundary",
                        format!(
                            "a room boundary must be straight; found {}",
                            curve_name(other)
                        ),
                    ))
                }
            }
        }
        let area = cad_geometry::measure_polygon_area(&points, 1e-6)
            .map_err(|error| invalid("room.boundary_invalid", format!("{error:?}")))?;
        let perimeter: f64 = (0..points.len())
            .map(|index| {
                let a = points[index];
                let b = points[(index + 1) % points.len()];
                ((b.x - a.x).powi(2) + (b.y - a.y).powi(2) + (b.z - a.z).powi(2)).sqrt()
            })
            .sum();
        let centroid = Point3 {
            x: points.iter().map(|p| p.x).sum::<f64>() / points.len() as f64,
            y: points.iter().map(|p| p.y).sum::<f64>() / points.len() as f64,
            z: points.iter().map(|p| p.z).sum::<f64>() / points.len() as f64,
        };
        let mut psets = vec![pset(
            "Room Data",
            vec![
                text_property("Name", &name),
                text_property("Category", "room"),
                real_property("Area", area),
                real_property("Perimeter", perimeter),
            ],
        )];
        if let Some(level) = level_pset_for_z(
            self.drawing(command.document)?,
            points.first().map_or(0.0, |point| point.z),
        ) {
            psets.push(level);
        }
        let element = native_element("room", &name, psets);
        let boundary = SemanticGeometry::Polyline {
            points: points.clone(),
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        };
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![
                ArchitectureEntry::new(boundary).with_element(element),
                text_entry(
                    Point3 {
                        x: centroid.x,
                        y: centroid.y,
                        z: centroid.z,
                    },
                    format!("{name}\nArea: {area}"),
                    2.5,
                ),
            ],
            "room",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "room.created".into(),
            message: format!("ROOM: bound `{name}` with area {area} and perimeter {perimeter}"),
        }];
        Ok(outcome)
    }
}

/// The four footprint corners of a straight wall, in traversal order.
pub(crate) fn wall_footprint(start: Point3, end: Point3, thickness: f64) -> Vec<BrepCurve> {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let length = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = if length > 0.0 {
        (
            -dy / length * thickness * 0.5,
            dx / length * thickness * 0.5,
        )
    } else {
        (0.0, 0.0)
    };
    let corner = |base: Point3, sx: f64, sy: f64| Point3 {
        x: base.x + sx,
        y: base.y + sy,
        z: base.z,
    };
    let a = corner(start, nx, ny);
    let b = corner(end, nx, ny);
    let c = corner(end, -nx, -ny);
    let d = corner(start, -nx, -ny);
    vec![
        BrepCurve::Line { start: a, end: b },
        BrepCurve::Line { start: b, end: c },
        BrepCurve::Line { start: c, end: d },
        BrepCurve::Line { start: d, end: a },
    ]
}

fn curve_name(curve: &BrepCurve) -> &'static str {
    match curve {
        BrepCurve::Line { .. } => "a line",
        BrepCurve::Circle { .. } => "a circle",
        BrepCurve::Arc { .. } => "an arc",
        BrepCurve::Unsupported { .. } => "an unsupported curve",
    }
}
