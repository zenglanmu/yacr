//! `MATERIALTAG`: static material annotation on the model-space `z = 0` plane.
//!
//! `MATERIALTAG [<x> <y>]` adds one static annotation to **one selected
//! top-level model-space entity that carries a BIM identity**: a TEXT row
//! holding the component's material name and, unless the placement coincides
//! with the component anchor, a LINE leader from the text anchor to that
//! anchor. The TEXT carries a `material_tag` BIM element whose `Identity Data`
//! pset records the tagged entity id (`TaggedEntity`) and the resolved
//! material name (`Name`, `Text`, `Material`).
//!
//! * The component anchor, the explicit/auto placement and the degenerate
//!   leader rule reuse the `TAG` helpers: the anchor is the centre of the XY
//!   bounds at `z = 0`, an explicit position puts the TEXT anchor at
//!   `(x, y, 0)`, and a bare command places it at the bounds' right-top corner
//!   plus `(+1, +1)`. A zero-length leader (distance at most 1e-9) is omitted
//!   with a `materialtag.leader_omitted` diagnostic.
//! * The material name comes from the element's declared `material` reference
//!   when non-blank: the referenced `Material` definition row's name in
//!   `tables/bim-definitions.json` (the raw reference string is kept as a
//!   robust fallback when that definition is missing). Otherwise the first
//!   non-blank `Material` text property in its psets is used. There is no
//!   type/family material inheritance, no material table creation and no
//!   guessed name: an element with neither is refused with
//!   `materialtag.no_material`.
//! * The association is **static**: the tag stores the tagged entity id as
//!   text in its own pset; moving or deleting the component does not move or
//!   delete the tag, and the component holds no back-reference. One command
//!   tags one component.
//!
//! Refusals (all before any write: zero revision, zero undo, zero new rows):
//! `materialtag.payload` (the command did not carry a `TagInput`),
//! `materialtag.selection` (not exactly one top-level whole-entity selection
//! of this document in model space), `materialtag.not_bim` (the selected
//! entity has no BIM element), `materialtag.no_material` (no declared
//! material name and no `Material` text property), `materialtag.position` (a
//! non-finite or out-of-range explicit position), `materialtag.bounds` (no
//! finite geometry bounds to anchor the tag).

use super::*;
use super::tag::{tag_bounds, ANNOTATION_TEXT_HEIGHT, TAG_AUTO_OFFSET, TAG_MIN_LEADER};

/// The material name of an element: the name of the `Material` definition its
/// declared `material` reference points at (the raw reference string when the
/// definition is missing), otherwise the first non-blank `Material` text
/// property in the element's psets.
fn material_name(drawing: &cad_db::DrawingDatabase, element: &BimElement) -> Option<String> {
    if let Some(reference) = element
        .material
        .as_deref()
        .filter(|reference| !reference.trim().is_empty())
    {
        let resolved = match drawing.bim_definition(reference) {
            Some(cad_db::BimDefinition::Material { name, .. }) if !name.trim().is_empty() => {
                name.clone()
            }
            _ => reference.to_string(),
        };
        return Some(resolved);
    }
    element
        .psets
        .iter()
        .flat_map(|set| set.properties.iter())
        .filter(|property| property.name == "Material")
        .find_map(|property| match &property.value {
            BimValue::Text(text) if !text.trim().is_empty() => Some(text.clone()),
            _ => None,
        })
}

impl Application {
    /// `MATERIALTAG [<x> <y>]`.
    pub(crate) fn build_material_tag(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::MaterialTag(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "materialtag.payload",
                    "MATERIALTAG takes <x> <y> or no payload",
                ))
            }
        };
        let refs = session.selection.refs().to_vec();
        if refs.len() != 1 {
            return Err(invalid(
                "materialtag.selection",
                format!(
                    "select exactly one BIM component to tag with its material; {} row(s) are \
                     selected",
                    refs.len()
                ),
            ));
        }
        let reference = &refs[0];
        if reference.document != command.document
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(invalid(
                "materialtag.selection",
                "MATERIALTAG reads one top-level whole-entity selection of this document",
            ));
        }
        let explicit_position = match input.position {
            Some([x, y]) => {
                let point = Point3 { x, y, z: 0.0 };
                require_point(point, "materialtag.position", "MATERIALTAG placement")?;
                Some(point)
            }
            None => None,
        };
        let (material, target, auto_position) = {
            let drawing = self.drawing(command.document)?;
            let entity = drawing.entity(reference.entity).ok_or_else(|| {
                invalid(
                    "materialtag.selection",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "materialtag.selection",
                    format!("entity {} is not a model-space row", reference.entity.0),
                ));
            }
            let element = drawing.bim_element(reference.entity).ok_or_else(|| {
                invalid(
                    "materialtag.not_bim",
                    format!(
                        "entity {} carries no BIM identity to tag",
                        reference.entity.0
                    ),
                )
            })?;
            let material = material_name(drawing, element).ok_or_else(|| {
                invalid(
                    "materialtag.no_material",
                    format!(
                        "entity {} has no declared material name or Material property to display",
                        reference.entity.0
                    ),
                )
            })?;
            let (min, max) = tag_bounds(entity).ok_or_else(|| {
                invalid(
                    "materialtag.bounds",
                    format!(
                        "entity {} has no finite geometry bounds to anchor the material tag",
                        reference.entity.0
                    ),
                )
            })?;
            let target = Point3 {
                x: (min.x + max.x) * 0.5,
                y: (min.y + max.y) * 0.5,
                z: 0.0,
            };
            if !(target.x.is_finite() && target.y.is_finite()) {
                return Err(invalid(
                    "materialtag.bounds",
                    format!("entity {} bounds centre is not finite", reference.entity.0),
                ));
            }
            let auto_position = Point3 {
                x: max.x + TAG_AUTO_OFFSET,
                y: max.y + TAG_AUTO_OFFSET,
                z: 0.0,
            };
            if !(auto_position.x.is_finite() && auto_position.y.is_finite()) {
                return Err(invalid(
                    "materialtag.bounds",
                    format!("entity {} bounds corner is not finite", reference.entity.0),
                ));
            }
            (material, target, auto_position)
        };
        let text_position = explicit_position.unwrap_or(auto_position);
        let leader_span =
            ((text_position.x - target.x).powi(2) + (text_position.y - target.y).powi(2)).sqrt();
        let leader = if leader_span > TAG_MIN_LEADER {
            Some(ArchitectureEntry::new(SemanticGeometry::Line {
                start: text_position,
                end: target,
            }))
        } else {
            None
        };
        let tagged = reference.entity.0.to_string();
        let element = native_element(
            "material_tag",
            &material,
            vec![
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", "material_tag"),
                        text_property("Name", &material),
                        text_property("TaggedEntity", &tagged),
                        text_property("Text", &material),
                        text_property("Material", &material),
                    ],
                ),
                pset(
                    "Dimensions",
                    vec![real_property("TextHeight", ANNOTATION_TEXT_HEIGHT)],
                ),
            ],
        );
        let mut entries = vec![text_entry(
            text_position,
            material.clone(),
            ANNOTATION_TEXT_HEIGHT,
        )
        .with_element(element)];
        let leader_omitted = leader.is_none();
        if let Some(leader) = leader {
            entries.push(leader);
        }
        let mut outcome = self.insert_with_bim(session, command, entries, "materialtag")?;
        let text_id = outcome.objects.first().copied();
        outcome.diagnostics = vec![Diagnostic {
            object: text_id,
            code: "materialtag.created".into(),
            message: format!(
                "MATERIALTAG: created material tag `{material}` for entity {}",
                reference.entity.0
            ),
        }];
        if leader_omitted {
            outcome.diagnostics.push(Diagnostic {
                object: text_id,
                code: "materialtag.leader_omitted".into(),
                message: "MATERIALTAG: the tag position coincides with the component anchor; only \
                          the text was created"
                    .into(),
            });
        }
        Ok(outcome)
    }
}
