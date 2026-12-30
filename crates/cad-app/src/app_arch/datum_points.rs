//! `PROJECTBASEPOINT <x> <y> <z>` and `SURVEYPOINT <x> <y> <z>`: the official
//! BIM datum points.
//!
//! Each document owns at most one active marker per datum category:
//! `project_base_point` and `survey_point`. A marker is one model-space `POINT`
//! entity (`AcDbPoint`) carrying the BIM identity (category, fixed display
//! name, `Identity Data` and `Dimensions` coordinate psets). It needs no solid
//! modeler.
//!
//! The first accepted command creates the marker on the active layer (falling
//! back to layer `0` when the session's active layer row is absent); later
//! commands update that same marker in place, keeping its entity id, layer,
//! space, draw order and type key. The update replaces the point geometry and
//! the coordinate properties while preserving every unrelated property set and
//! property. Each accepted command is one transaction and one undo step;
//! refusals write nothing and leave the revision and undo history untouched.
//!
//! # Duplicate markers
//!
//! A document may hold several elements of the same datum category (imported
//! or hand-edited data). The command updates the marker with the **smallest
//! entity id** and leaves every other duplicate untouched; the
//! `projectbasepoint.applied` / `surveypoint.applied` diagnostic reports how
//! many duplicates were left alone. The command never deletes or merges
//! markers.
//!
//! # Names, properties and limits
//!
//! New markers use the fixed names `Project Base Point` and `Survey Point`; an
//! existing marker keeps its own stored name. Every coordinate must be finite
//! and within `±1_000_000`. A bad payload uses
//! `projectbasepoint.payload` / `surveypoint.payload`; coordinate refusals name
//! the failing axis (`projectbasepoint.x`, `surveypoint.z`, ...).

use super::*;

use cad_db::{BimElement, BimPatch, BimProperty, BimPropertySet, DbEntity};
use cad_domain::{
    DocumentId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
};
use cad_history::{drawing_patch, DrawingUndoRecord};

const IDENTITY_DATA: &str = "Identity Data";
const DIMENSIONS: &str = "Dimensions";
const POINT_TYPE_KEY: &str = "AcDbPoint";

#[derive(Clone, Copy)]
enum DatumKind {
    ProjectBasePoint,
    SurveyPoint,
}

impl DatumKind {
    fn marker(self) -> &'static str {
        match self {
            DatumKind::ProjectBasePoint => "projectbasepoint",
            DatumKind::SurveyPoint => "surveypoint",
        }
    }

    fn command_name(self) -> &'static str {
        match self {
            DatumKind::ProjectBasePoint => "PROJECTBASEPOINT",
            DatumKind::SurveyPoint => "SURVEYPOINT",
        }
    }

    fn category(self) -> &'static str {
        match self {
            DatumKind::ProjectBasePoint => "project_base_point",
            DatumKind::SurveyPoint => "survey_point",
        }
    }

    fn default_name(self) -> &'static str {
        match self {
            DatumKind::ProjectBasePoint => "Project Base Point",
            DatumKind::SurveyPoint => "Survey Point",
        }
    }
}

impl Application {
    /// `PROJECTBASEPOINT <x> <y> <z>`: create or move the project base point.
    pub(crate) fn project_base_point(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.set_datum_point(session, command, DatumKind::ProjectBasePoint)
    }

    /// `SURVEYPOINT <x> <y> <z>`: create or move the survey point.
    pub(crate) fn survey_point(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.set_datum_point(session, command, DatumKind::SurveyPoint)
    }

    fn set_datum_point(
        &mut self,
        session: &mut SessionState,
        command: &Command,
        kind: DatumKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.marker();
        let (x, y, z) = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ProjectBasePoint(input))
                if matches!(kind, DatumKind::ProjectBasePoint) =>
            {
                (input.x, input.y, input.z)
            }
            CommandPayload::Architecture(ArchCommand::SurveyPoint(input))
                if matches!(kind, DatumKind::SurveyPoint) =>
            {
                (input.x, input.y, input.z)
            }
            _ => {
                return Err(invalid(
                    &format!("{marker}.payload"),
                    format!(
                        "{} takes exactly three signed numbers <x> <y> <z>",
                        kind.command_name()
                    ),
                ))
            }
        };
        let x = validate_datum_coordinate(kind, "x", x)?;
        let y = validate_datum_coordinate(kind, "y", y)?;
        let z = validate_datum_coordinate(kind, "z", z)?;
        let point = Point3 { x, y, z };

        let document_id = command.document;
        let mut candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| invalid(&format!("{marker}.document"), "document not open"))?
            .drawing
            .as_ref()
            .clone();

        let mut markers: Vec<(EntityId, BimElement)> = candidate
            .bim_elements()
            .iter()
            .filter(|(_, element)| element.category.as_deref() == Some(kind.category()))
            .map(|(id, element)| (*id, element.clone()))
            .collect();
        markers.sort_by_key(|(id, _)| id.0);

        if let Some((marker_id, old_element)) = markers.first().cloned() {
            self.update_datum_point(
                document_id,
                candidate,
                marker_id,
                old_element,
                point,
                kind,
                markers.len().saturating_sub(1),
            )
        } else {
            self.create_datum_point(document_id, candidate, session, point, kind)
        }
    }

    fn create_datum_point(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        session: &SessionState,
        point: Point3,
        kind: DatumKind,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.marker();
        let layer = if candidate.layer(session.active_layer).is_some() {
            session.active_layer
        } else if candidate.layer(LayerId(0)).is_some() {
            LayerId(0)
        } else {
            return Err(invalid(
                &format!("{marker}.layer_missing"),
                format!(
                    "neither the active layer {} nor layer 0 exists",
                    session.active_layer.0
                ),
            ));
        };
        let draw_order = candidate
            .entities()
            .filter(|entity| entity.space == SpaceId::Model)
            .map(|entity| entity.draw_order)
            .max()
            .map(|order| order.saturating_add(1))
            .unwrap_or(0);
        let marker_id = candidate.allocate_entity_id();
        let entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(marker_id.0),
                type_key: POINT_TYPE_KEY.into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: marker_id,
            layer,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Point(point),
            draw_order,
        };
        let element = datum_element(kind, kind.default_name(), point);
        cad_db::DrawingDatabase::validate_bim_element_row(&element)
            .map_err(|error| invalid(&format!("{marker}.bim_data"), error))?;
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            kind.command_name(),
            transaction,
            vec![(marker_id, Some(entity.clone()))],
            &[(marker_id, Some(element.clone()))],
        )?;
        let stored_entity = candidate.entity(marker_id).cloned().unwrap_or(entity);
        let patches = vec![drawing_patch(marker_id, None, Some(stored_entity))];
        let bim_patches = vec![BimPatch {
            id: marker_id,
            before: None,
            after: Some(element),
        }];
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: kind.command_name().into(),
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
            objects: vec![ObjectId(marker_id.0)],
            changes: Some(std::sync::Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: format!("{marker}.applied"),
                message: format!(
                    "{}: created marker {} at ({}, {}, {})",
                    kind.command_name(),
                    marker_id.0,
                    point.x,
                    point.y,
                    point.z
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }

    fn update_datum_point(
        &mut self,
        document_id: DocumentId,
        mut candidate: cad_db::DrawingDatabase,
        marker_id: EntityId,
        old_element: BimElement,
        point: Point3,
        kind: DatumKind,
        duplicates: usize,
    ) -> CadResult<CommandOutcome> {
        let marker = kind.marker();
        let old_entity = candidate.entity(marker_id).cloned().ok_or_else(|| {
            invalid(
                &format!("{marker}.entity_missing"),
                format!(
                    "the {} marker entity {} is missing; refusing to update a dangling BIM row",
                    kind.category(),
                    marker_id.0
                ),
            )
        })?;
        let old_position = datum_position(&old_entity, &old_element).unwrap_or((0.0, 0.0, 0.0));
        let mut new_entity = old_entity.clone();
        new_entity.geometry = SemanticGeometry::Point(point);
        let new_element = updated_element(&old_element, point, kind);
        cad_db::DrawingDatabase::validate_bim_element_row(&new_element)
            .map_err(|error| invalid(&format!("{marker}.bim_data"), error))?;
        let transaction = crate::app_drawing::next_transaction_id();
        let change_set = candidate.apply_entity_changes_with_bim(
            kind.command_name(),
            transaction,
            vec![(marker_id, Some(new_entity.clone()))],
            &[(marker_id, Some(new_element.clone()))],
        )?;
        let stored_entity = candidate.entity(marker_id).cloned().unwrap_or(new_entity);
        let patches = vec![drawing_patch(
            marker_id,
            Some(old_entity),
            Some(stored_entity),
        )];
        let bim_patches = vec![BimPatch {
            id: marker_id,
            before: Some(old_element),
            after: candidate
                .bim_element(marker_id)
                .cloned()
                .or(Some(new_element)),
        }];
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: kind.command_name().into(),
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
        let duplicate_note = if duplicates > 0 {
            format!(
                "; {duplicates} other `{}` marker(s) left unchanged",
                kind.category()
            )
        } else {
            String::new()
        };
        Ok(CommandOutcome {
            objects: vec![ObjectId(marker_id.0)],
            changes: Some(std::sync::Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: format!("{marker}.applied"),
                message: format!(
                    "{}: updated marker {} from ({}, {}, {}) to ({}, {}, {}){}",
                    kind.command_name(),
                    marker_id.0,
                    old_position.0,
                    old_position.1,
                    old_position.2,
                    point.x,
                    point.y,
                    point.z,
                    duplicate_note
                ),
            }],
            measurement: None,
            point_report: None,
        })
    }
}

/// A finite coordinate within `±MAX_ELEMENT_EXTENT`, or the axis-named
/// refusal.
fn validate_datum_coordinate(kind: DatumKind, axis: &str, value: f64) -> CadResult<f64> {
    let bound = super::MAX_ELEMENT_EXTENT;
    if !value.is_finite() || value.abs() > bound {
        return Err(invalid(
            &format!("{}.{axis}", kind.marker()),
            format!("the {axis} coordinate must be finite and within ±{bound}, got {value}"),
        ));
    }
    Ok(value)
}

/// The BIM identity of a newly created marker.
fn datum_element(kind: DatumKind, name: &str, point: Point3) -> BimElement {
    let psets = vec![
        pset(
            IDENTITY_DATA,
            vec![
                text_property("Category", kind.category()),
                text_property("Name", name),
                real_property("X", point.x),
                real_property("Y", point.y),
                real_property("Z", point.z),
            ],
        ),
        pset(
            DIMENSIONS,
            vec![
                real_property("X", point.x),
                real_property("Y", point.y),
                real_property("Z", point.z),
            ],
        ),
    ];
    native_element(kind.category(), name, psets)
}

/// The same BIM identity after a move: the stored name and every unrelated
/// property set/property survive; the coordinate properties are replaced in
/// place (and missing ones are appended).
fn updated_element(old: &BimElement, point: Point3, kind: DatumKind) -> BimElement {
    let mut element = old.clone();
    let name = old
        .name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .or_else(|| {
            old.pset_text(IDENTITY_DATA, "Name")
                .map(|name| name.to_string())
        })
        .unwrap_or_else(|| kind.default_name().to_string());
    element.category = Some(kind.category().to_string());
    element.name = Some(name.clone());
    upsert_text(&mut element, IDENTITY_DATA, "Category", kind.category());
    upsert_text(&mut element, IDENTITY_DATA, "Name", &name);
    upsert_real(&mut element, IDENTITY_DATA, "X", point.x);
    upsert_real(&mut element, IDENTITY_DATA, "Y", point.y);
    upsert_real(&mut element, IDENTITY_DATA, "Z", point.z);
    upsert_real(&mut element, DIMENSIONS, "X", point.x);
    upsert_real(&mut element, DIMENSIONS, "Y", point.y);
    upsert_real(&mut element, DIMENSIONS, "Z", point.z);
    element
}

/// The old marker coordinates for the diagnostic: the point geometry when it
/// is still a `POINT`, else the stored coordinate properties.
fn datum_position(entity: &DbEntity, element: &BimElement) -> Option<(f64, f64, f64)> {
    if let SemanticGeometry::Point(point) = &entity.geometry {
        return Some((point.x, point.y, point.z));
    }
    let x = element
        .pset_real(IDENTITY_DATA, "X")
        .or_else(|| element.pset_real(DIMENSIONS, "X"))?;
    let y = element
        .pset_real(IDENTITY_DATA, "Y")
        .or_else(|| element.pset_real(DIMENSIONS, "Y"))?;
    let z = element
        .pset_real(IDENTITY_DATA, "Z")
        .or_else(|| element.pset_real(DIMENSIONS, "Z"))?;
    Some((x, y, z))
}

fn upsert_text(element: &mut BimElement, set: &str, name: &str, value: &str) {
    upsert_property(element, set, text_property(name, value));
}

fn upsert_real(element: &mut BimElement, set: &str, name: &str, value: f64) {
    upsert_property(element, set, real_property(name, value));
}

fn upsert_property(element: &mut BimElement, set: &str, property: BimProperty) {
    if let Some(target) = element
        .psets
        .iter_mut()
        .find(|candidate| candidate.name == set)
    {
        if let Some(existing) = target
            .properties
            .iter_mut()
            .find(|candidate| candidate.name == property.name)
        {
            existing.value = property.value;
        } else {
            target.properties.push(property);
        }
    } else {
        element.psets.push(BimPropertySet {
            name: set.to_string(),
            properties: vec![property],
        });
    }
}
