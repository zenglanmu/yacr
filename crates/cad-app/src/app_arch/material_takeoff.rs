//! Read-only material takeoff report: `MATERIALTAKEOFF`.
//!
//! `MATERIALTAKEOFF` reads every BIM element in the document
//! ([`cad_db::DrawingDatabase::bim_elements`]), resolves one material name for
//! it and sums the `Area` and `Volume` real quantities its property sets
//! declare. The report is a command-line report like `SYSTEMBROWSER` and
//! `CHECKSYSTEMS`: it never creates an entity, never bumps the revision and
//! never pushes an undo step. A document with no BIM elements reports
//! `materialtakeoff.empty`, not an error.
//!
//! # Material resolution
//!
//! For each element the first non-empty name wins:
//!
//! 1. the name of the `Material` definition row its non-blank `material` field
//!    references (`BimDefinition::Material { name, .. }`), or the raw reference
//!    string when that definition row is missing or is not a material;
//! 2. the first non-blank `Material` text property in any of its psets;
//! 3. [`UNASSIGNED_MATERIAL`] (`"(unassigned)"`).
//!
//! # Quantities
//!
//! Every `Area` and `Volume` `BimValue::Real` in every pset of an element is
//! summed; non-finite values are skipped (they never poison the total) and a
//! missing property counts as 0. An element with neither a finite `Area` nor a
//! finite `Volume` is counted as **missing quantity** in the summary; every
//! other element is **measured**.
//!
//! # Honest limits
//!
//! * This is a text report, not a docked schedule table and not a persisted
//!   table row. There is no unit conversion: values are summed as stored in the
//!   document's unit context.
//! * Materials are grouped by their resolved display name; two different
//!   material definition rows with the same name merge into one row.
//! * At most [`MAX_MATERIAL_ROWS`] material rows are listed; the remainder is
//!   summarised by one `materialtakeoff.truncated` diagnostic.

use super::*;

use cad_db::{BimDefinition, BimElement, BimValue};

/// The marker used for an element without any resolved material name.
const UNASSIGNED_MATERIAL: &str = "(unassigned)";

/// The most `materialtakeoff.material` rows one report lists.
const MAX_MATERIAL_ROWS: usize = 8;

/// One material's accumulated quantities.
#[derive(Default)]
struct MaterialTotal {
    count: usize,
    area: f64,
    volume: f64,
}

/// Resolve the material name of one element (see the module docs for the
/// three-step fallback).
fn resolved_material(drawing: &cad_db::DrawingDatabase, element: &BimElement) -> String {
    if let Some(reference) = element
        .material
        .as_deref()
        .filter(|reference| !reference.trim().is_empty())
    {
        let resolved = match drawing.bim_definition(reference) {
            Some(BimDefinition::Material { name, .. }) if !name.trim().is_empty() => name.clone(),
            _ => reference.to_string(),
        };
        return resolved;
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
        .unwrap_or_else(|| UNASSIGNED_MATERIAL.to_string())
}

/// Sum every finite `Real` property named `name` across all of the element's
/// psets. `None` when the element declares no finite value for that name.
fn quantity(element: &BimElement, name: &str) -> Option<f64> {
    let mut found = false;
    let mut total = 0.0;
    for property in element.psets.iter().flat_map(|set| set.properties.iter()) {
        if property.name != name {
            continue;
        }
        if let BimValue::Real { value, .. } = &property.value {
            if value.is_finite() {
                found = true;
                total += *value;
            }
        }
    }
    found.then_some(total)
}

impl Application {
    /// `MATERIALTAKEOFF`: read-only material quantity report.
    pub(crate) fn material_takeoff(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "materialtakeoff.payload",
                "MATERIALTAKEOFF takes no arguments",
            ));
        }
        let drawing = self.drawing(command.document)?;
        let mut materials: std::collections::BTreeMap<String, MaterialTotal> =
            std::collections::BTreeMap::new();
        let mut objects = Vec::new();
        let mut measured = 0usize;
        let mut missing = 0usize;
        let mut total_area = 0.0;
        let mut total_volume = 0.0;
        for (id, element) in drawing.bim_elements() {
            let material = resolved_material(drawing, element);
            let area = quantity(element, "Area");
            let volume = quantity(element, "Volume");
            if area.is_some() || volume.is_some() {
                measured += 1;
            } else {
                missing += 1;
            }
            let entry = materials.entry(material).or_default();
            entry.count += 1;
            entry.area += area.unwrap_or(0.0);
            entry.volume += volume.unwrap_or(0.0);
            total_area += area.unwrap_or(0.0);
            total_volume += volume.unwrap_or(0.0);
            objects.push(ObjectId(id.0));
        }
        if materials.is_empty() {
            return Ok(CommandOutcome {
                objects,
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "materialtakeoff.empty".into(),
                    message: "MATERIALTAKEOFF: no BIM elements in this document".into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "materialtakeoff.report".into(),
            message: format!(
                "MATERIALTAKEOFF: {} material(s), {measured} measured element(s), {missing} \
                 element(s) without Area/Volume, total area {total_area}, total volume \
                 {total_volume}",
                materials.len()
            ),
        }];
        for (material, total) in materials.iter().take(MAX_MATERIAL_ROWS) {
            diagnostics.push(Diagnostic {
                object: None,
                code: "materialtakeoff.material".into(),
                message: format!(
                    "MATERIALTAKEOFF {material}: {} element(s), area {}, volume {}",
                    total.count, total.area, total.volume
                ),
            });
        }
        if materials.len() > MAX_MATERIAL_ROWS {
            diagnostics.push(Diagnostic {
                object: None,
                code: "materialtakeoff.truncated".into(),
                message: format!(
                    "MATERIALTAKEOFF: {} more material(s) not listed; first {MAX_MATERIAL_ROWS} \
                     of {} shown",
                    materials.len() - MAX_MATERIAL_ROWS,
                    materials.len()
                ),
            });
        }
        Ok(CommandOutcome {
            objects,
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
