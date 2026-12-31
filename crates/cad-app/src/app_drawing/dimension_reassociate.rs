//! `DIMREASSOCIATE`: attach a bounded association record to one selected
//! dimension and re-anchor it to one selected source CIRCLE/ARC (R58).
//!
//! The selection is the whole input (the pre-selection, no interactive prompt):
//! exactly **one** dimension and **one** model-space CIRCLE/ARC. The association
//! record is derived from the dimension subtype — `center_radius` for a radius
//! or diameter dimension (CIRCLE or ARC source), `center_radius_angles` for an
//! arc-length dimension (ARC source only) and `center_radius_chord` for a jogged
//! large-radius dimension (CIRCLE or ARC source) — attached through the domain
//! validator and then rebuilt from the source through the shared synthesizer
//! ([`super::dimension_edit::rebuild_dimension`] is not used here: the domain
//! `rebound_to_source` keeps style, text override, alignment and layer while
//! recomputing the definition/display/measurement).
//!
//! The rebuild is the only write: one transaction / one undo step
//! ([`Application::commit_dimension_changes`]); when the dimension already
//! carries the same association and the same source-derived geometry nothing is
//! written (`dimreassociate.unchanged`, no transaction). Every refusal happens
//! before any write: a payload (`dimreassociate.payload`), a selection that is
//! not exactly one dimension plus one CIRCLE/ARC (`dimreassociate.selection`),
//! a block-member / sub-element / paper-space / foreign-document reference, a
//! non-associable dimension subtype (`dimreassociate.not_associable`) or a
//! source that cannot yield a circle/arc frame for the subtype
//! (`dimreassociate.rebuild`).
//!
//! `DIMREASSOC` (restore the measured value) is a different command and keeps
//! its own behaviour; since R59 `DIMREGEN` (rebuild from current sources) and
//! `DIMDISASSOCIATE` (clear selected records) are real writes of the
//! dimension-edit batch. An explicit `DIMREASSOCIATE` attaches a record at any
//! `DIMASSOC` value (`0`/`1`/`2`).

use super::dimension_edit::invalid;
use super::*;
use crate::app_reports_ext::report_outcome;

impl Application {
    /// `DIMREASSOCIATE`: re-associate one selected dimension with one selected
    /// source CIRCLE/ARC and rebuild it from that source.
    pub(crate) fn dim_reassociate(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "dimreassociate.payload",
                "DIMREASSOCIATE needs no payload; the pre-selection names one dimension and one \
                 CIRCLE/ARC source",
            ));
        }
        let document_id = command.document;
        let references = session.selection.refs().to_vec();
        if references.len() != 2 {
            return Err(invalid(
                "dimreassociate.selection",
                format!(
                    "DIMREASSOCIATE needs exactly one selected dimension and one selected \
                     CIRCLE/ARC source, got {} selected reference(s); nothing was written",
                    references.len()
                ),
            ));
        }
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let mut dimension: Option<DbEntity> = None;
        let mut source: Option<DbEntity> = None;
        for reference in &references {
            if reference.document != document_id {
                return Err(invalid(
                    "dimreassociate.selection",
                    "DIMREASSOCIATE: a selected reference belongs to another document; nothing \
                     was written",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(CadError::Unsupported(
                    "dimreassociate.not_addressable: DIMREASSOCIATE needs top-level model-space \
                     entities; block-instance and sub-element references are not supported; \
                     nothing was written"
                        .into(),
                ));
            }
            let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
                invalid(
                    "dimreassociate.selection",
                    format!(
                        "DIMREASSOCIATE: entity {} is not in the drawing; nothing was written",
                        reference.entity.0
                    ),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(CadError::Unsupported(
                    "dimreassociate.paper_space: DIMREASSOCIATE needs model-space entities; \
                     paper-space references are not supported; nothing was written"
                        .into(),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Dimension(_) => {
                    if dimension.replace(entity).is_some() {
                        return Err(invalid(
                            "dimreassociate.selection",
                            "DIMREASSOCIATE needs exactly one selected dimension; got two; \
                             nothing was written",
                        ));
                    }
                }
                SemanticGeometry::Circle { .. } | SemanticGeometry::Arc { .. } => {
                    if source.replace(entity).is_some() {
                        return Err(invalid(
                            "dimreassociate.selection",
                            "DIMREASSOCIATE needs exactly one selected CIRCLE/ARC source; got \
                             two; nothing was written",
                        ));
                    }
                }
                other => {
                    return Err(invalid(
                        "dimreassociate.selection",
                        format!(
                            "DIMREASSOCIATE needs one dimension and one CIRCLE/ARC source; \
                             entity {} is a {}; nothing was written",
                            entity.id.0,
                            geometry_kind(other)
                        ),
                    ));
                }
            }
        }
        let (Some(dimension_entity), Some(source_entity)) = (dimension, source) else {
            return Err(invalid(
                "dimreassociate.selection",
                "DIMREASSOCIATE needs exactly one selected dimension and one selected CIRCLE/ARC \
                 source; nothing was written",
            ));
        };
        let SemanticGeometry::Dimension(dimension_geometry) = &dimension_entity.geometry else {
            return Err(CadError::Invariant(
                "dimreassociate: the resolved dimension is not a dimension".into(),
            ));
        };
        let anchor =
            DimensionAssocAnchor::for_kind(dimension_geometry.kind()).ok_or_else(|| {
                invalid(
                    "dimreassociate.not_associable",
                    format!(
                        "DIMREASSOCIATE: dimension {} is a {}; only radius, diameter, arc-length \
                         and jogged large-radius dimensions are associative in this build; \
                         nothing was written",
                        dimension_entity.id.0,
                        dimension_kind_name(dimension_geometry.kind())
                    ),
                )
            })?;
        let attached = dimension_geometry
            .with_associativity(Some(DimensionAssociativity::new(source_entity.id, anchor)))
            .map_err(|error| {
                invalid(
                    "dimreassociate.rebuild",
                    format!(
                        "DIMREASSOCIATE: dimension {} cannot be associated: {error}; nothing was \
                         written",
                        dimension_entity.id.0
                    ),
                )
            })?;
        let rebuilt = attached
            .rebound_to_source(&source_entity.geometry)
            .map_err(|error| {
                invalid(
                    "dimreassociate.rebuild",
                    format!(
                        "DIMREASSOCIATE: dimension {} cannot be rebuilt from source entity {}: \
                         {error}; nothing was written",
                        dimension_entity.id.0, source_entity.id.0
                    ),
                )
            })?;
        if rebuilt == **dimension_geometry {
            return Ok(report_outcome(vec![Diagnostic {
                object: Some(ObjectId(dimension_entity.id.0)),
                code: "dimreassociate.unchanged".into(),
                message: format!(
                    "DIMREASSOCIATE: dimension {} is already associated with source entity {} and \
                     already matches it; nothing was written (no transaction)",
                    dimension_entity.id.0, source_entity.id.0
                ),
            }]));
        }
        let mut after = dimension_entity.clone();
        after.geometry = SemanticGeometry::Dimension(Box::new(rebuilt));
        let mut outcome = self.commit_dimension_changes(
            command,
            vec![(dimension_entity.clone(), after)],
            "dimreassociate",
            "dimreassociate.applied",
            &format!(
                "DIMREASSOCIATE: dimension {} re-associated with source entity {} and rebuilt",
                dimension_entity.id.0, source_entity.id.0
            ),
        )?;
        outcome.diagnostics.push(Diagnostic {
            object: Some(ObjectId(dimension_entity.id.0)),
            code: "dimreassociate.associated".into(),
            message: format!(
                "DIMREASSOCIATE: dimension {} now follows source entity {} ({} anchor); \
                 existing style, layer and text override kept",
                dimension_entity.id.0,
                source_entity.id.0,
                anchor.token()
            ),
        });
        Ok(outcome)
    }
}

/// The stable display name of a dimension subtype for the refusal message.
fn dimension_kind_name(kind: DimensionKind) -> &'static str {
    match kind {
        DimensionKind::Linear { .. } => "linear dimension",
        DimensionKind::Aligned => "aligned dimension",
        DimensionKind::Angular2Ln => "angular dimension",
        DimensionKind::Angular3Pt => "3-point angular dimension",
        DimensionKind::Radius => "radius dimension",
        DimensionKind::Diameter => "diameter dimension",
        DimensionKind::Ordinate { .. } => "ordinate dimension",
        DimensionKind::ArcLength { .. } => "arc-length dimension",
        DimensionKind::LargeRadial { .. } => "jogged large-radius dimension",
    }
}
