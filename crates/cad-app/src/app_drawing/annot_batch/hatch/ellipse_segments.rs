#![allow(unused_imports, unused_macros)]
use super::*;

/// The ellipse sampling count the boundary builder uses (`hatch_boundary`).
pub(crate) const ELLIPSE_SEGMENTS: usize = 64;
/// The absolute/relative coplanarity tolerance.
pub(crate) const PLANE_TOLERANCE: f64 = 1e-7;
impl Application {
    /// `HATCHSETBOUNDARY`: one selected hatch plus closed boundary entities.
    pub(crate) fn hatch_set_boundary(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "hatchsetboundary.payload",
                "HATCHSETBOUNDARY takes no payload; the selection is its input",
            ));
        }
        let references = session.selection.refs().to_vec();
        if references.is_empty() {
            return Err(invalid(
                "hatchsetboundary.selection",
                "HATCHSETBOUNDARY needs one selected hatch plus at least one closed boundary",
            ));
        }
        let document_id = command.document;
        let candidate = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .as_ref()
            .clone();
        let mut target: Option<(DbEntity, HatchGeometry)> = None;
        let mut loops = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for reference in &references {
            if reference.document != document_id {
                return Err(invalid(
                    "hatchsetboundary.not_addressable",
                    format!(
                        "the selected ref for entity {} belongs to another document",
                        reference.entity.0
                    ),
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(invalid(
                    "hatchsetboundary.not_addressable",
                    format!(
                        "entity {} is a block-instance member or sub-element; select the \
                         model-space entities themselves",
                        reference.entity.0
                    ),
                ));
            }
            if !seen.insert(reference.entity) {
                continue;
            }
            let entity = candidate.entity(reference.entity).cloned().ok_or_else(|| {
                invalid(
                    "hatchsetboundary.not_addressable",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            if entity.space != SpaceId::Model {
                return Err(invalid(
                    "hatchsetboundary.not_addressable",
                    format!("entity {} is not in model space", entity.id.0),
                ));
            }
            match &entity.geometry {
                SemanticGeometry::Hatch(hatch) => {
                    if target.is_some() {
                        return Err(invalid(
                            "hatchsetboundary.multiple_hatches",
                            "HATCHSETBOUNDARY rebuilds exactly one hatch, but more than one \
                             hatch is selected",
                        ));
                    }
                    target = Some((entity.clone(), hatch.as_ref().clone()));
                }
                SemanticGeometry::Polyline { .. }
                | SemanticGeometry::Circle { .. }
                | SemanticGeometry::Ellipse { .. } => {
                    loops.push(boundary_loop(&entity, target.as_ref().map(|(_, h)| h))?);
                }
                other => {
                    return Err(CadError::Unsupported(format!(
                        "hatchsetboundary.unsupported_boundary: {} is not a closed \
                         Polyline/Circle/full Ellipse boundary",
                        class_name(other)
                    )));
                }
            }
        }
        let Some((before, hatch)) = target else {
            return Err(invalid(
                "hatchsetboundary.selection",
                "HATCHSETBOUNDARY needs exactly one selected hatch in the selection",
            ));
        };
        if loops.is_empty() {
            return Err(invalid(
                "hatchsetboundary.selection",
                "HATCHSETBOUNDARY needs at least one selected closed boundary entity",
            ));
        }
        // The earlier boundary calls needed the hatch plane; the hatch is now
        // guaranteed present, so rebuild every loop once more with its plane and
        // validate coplanarity against that exact plane.
        let mut checked = Vec::with_capacity(loops.len());
        let mut checked_sources = Vec::with_capacity(loops.len());
        for reference in &references {
            if reference.entity == before.id {
                continue;
            }
            let entity = candidate.entity(reference.entity).cloned().ok_or_else(|| {
                invalid(
                    "hatchsetboundary.not_addressable",
                    format!("entity {} no longer exists", reference.entity.0),
                )
            })?;
            checked.push(boundary_loop(&entity, Some(&hatch))?);
            checked_sources.push(entity.id);
        }
        let loops = checked;
        // The rebuilt boundary comes from these selected entities. An associative
        // hatch records the new source→loop mapping; a non-associative hatch
        // stays non-associative.
        let assoc = hatch.assoc().map(|_| {
            HatchAssociativity::new(
                checked_sources
                    .iter()
                    .enumerate()
                    .map(|(index, source)| HatchAssocPath::new(index, vec![*source]))
                    .collect(),
            )
        });
        let rebuilt = HatchGeometry::new(
            loops.clone(),
            hatch.plane(),
            hatch.style(),
            hatch.fill().clone(),
            // The stored internal seeds described the *old* boundary, so they
            // are dropped rather than left pointing at the replaced loops.
            Vec::new(),
            hatch.pixel_size(),
            hatch.pattern_type(),
        )
        .map_err(|error| {
            invalid(
                "hatchsetboundary.rebuild_failed",
                format!("the domain constructor rejected the new boundary set: {error}"),
            )
        })?
        // The creation path starts at the zero pattern origin; a boundary edit
        // must not move the pattern phase, so the stored displacement is applied
        // back (`HatchGeometry::pattern_origin`, the HATCHEDIT ORIGIN value).
        .with_pattern_origin(hatch.pattern_origin())
        .with_associativity(assoc)?;
        if rebuilt.loops() == hatch.loops() {
            return Ok(unchanged(
                "hatchsetboundary.unchanged",
                format!(
                    "HATCHSETBOUNDARY: the selected boundaries already are the hatch's loops \
                     (entity {}; nothing was written)",
                    before.id.0
                ),
            ));
        }
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Hatch(Box::new(rebuilt));
        commit_one_entity(
            self,
            document_id,
            candidate,
            before,
            after,
            "hatchsetboundary",
            "HATCHSETBOUNDARY: rebuilt the hatch boundary loops from the selected closed \
             entities (source entities retained; one transaction)"
                .to_string(),
        )
    }

    /// `HATCHSETORIGIN <x> <y>`: place the selected hatch's pattern origin on the
    /// given hatch-plane point, in one transaction / one undo step.
    ///
    /// The stored field is the same phase displacement `HATCHEDIT ORIGIN` writes
    /// ([`HatchGeometry::pattern_origin`]), but the argument here is the pattern's
    /// **absolute** origin: the point where the composed base of the first
    /// definition row sits ([`HatchGeometry::absolute_pattern_origin`]). The
    /// displacement that puts it on `(x, y)` is therefore
    /// `d + (P - anchor)`, i.e. `P - composed_base` — derived from the stored
    /// rows (with the hatch-level angle and scale composed in), never a straight
    /// copy of `P`. For a hatch whose first row has base `[0, 0]` and no
    /// displacement the two commands agree; for an imported hatch whose file
    /// phase lives in the rows (`base != [0, 0]`) they deliberately differ.
    ///
    /// Exactly one selected, directly addressable model-space pattern hatch.
    /// Refusals (nothing written, no transaction): `hatchsetorigin.payload`,
    /// `hatchsetorigin.needs_argument`, `hatchsetorigin.bad_point` (a non-finite
    /// `x`/`y`), `hatchsetorigin.selection` (not exactly one ref),
    /// `hatchsetorigin.not_addressable`, `hatchsetorigin.not_hatch`,
    /// `hatchsetorigin.not_pattern` (a solid/gradient fill draws no rows) and
    /// `hatchsetorigin.missing_field` (the pattern stores no definition rows, so
    /// it has no origin this model can name — a user-defined pattern carrying
    /// only a spacing). The arithmetic is checked: a target displacement that is
    /// not representable is `hatchsetorigin.unrepresentable`. Repeating the
    /// current origin is `hatchsetorigin.unchanged` with no transaction.
    pub(crate) fn hatch_set_origin(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let (x, y) = match &command.payload {
            CommandPayload::Annotation(payload) => match payload.as_ref() {
                AnnotationBatchPayload::HatchSetOrigin(request) => (request.x, request.y),
                _ => {
                    return Err(invalid(
                        "hatchsetorigin.payload",
                        "HATCHSETORIGIN takes `<x> <y>`",
                    ))
                }
            },
            CommandPayload::None => {
                return Err(invalid(
                    "hatchsetorigin.needs_argument",
                    "HATCHSETORIGIN needs `<x> <y>`",
                ))
            }
            _ => {
                return Err(invalid(
                    "hatchsetorigin.payload",
                    "HATCHSETORIGIN takes `<x> <y>`",
                ))
            }
        };
        if !x.is_finite() || !y.is_finite() {
            return Err(invalid(
                "hatchsetorigin.bad_point",
                "HATCHSETORIGIN needs finite X/Y values",
            ));
        }
        let references = session.selection.refs();
        if references.len() != 1 {
            return Err(invalid(
                "hatchsetorigin.selection",
                format!(
                    "HATCHSETORIGIN reads exactly one selected hatch, got {}",
                    references.len()
                ),
            ));
        }
        let reference = &references[0];
        let document_id = command.document;
        let drawing = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        if reference.document != document_id
            || !reference.instance.0.is_empty()
            || reference.sub_element.is_some()
        {
            return Err(invalid(
                "hatchsetorigin.not_addressable",
                "HATCHSETORIGIN needs a directly addressable model-space hatch",
            ));
        }
        let candidate = drawing.as_ref().clone();
        let before = candidate.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "hatchsetorigin.not_addressable",
                format!("entity {} no longer exists", reference.entity.0),
            )
        })?;
        if before.space != SpaceId::Model {
            return Err(invalid(
                "hatchsetorigin.not_addressable",
                format!(
                    "entity {} is not in model space; HATCHSETORIGIN edits model-space hatches",
                    before.id.0
                ),
            ));
        }
        let SemanticGeometry::Hatch(hatch) = before.geometry.clone() else {
            return Err(CadError::Unsupported(format!(
                "hatchsetorigin.not_hatch: entity {} is {}",
                before.id.0,
                class_name(&before.geometry)
            )));
        };
        // Only a pattern fill draws definition rows; a solid/gradient fill has no
        // row to place, so it is the per-target named refusal (the same answer
        // HATCHEDIT ORIGIN gives for that pair).
        if !matches!(hatch.fill(), HatchFill::Pattern(_)) {
            return Err(CadError::Unsupported(format!(
                "hatchsetorigin.not_pattern: HATCHSETORIGIN applies to a pattern fill only; \
                 hatch {} stores {}",
                before.id.0,
                fill_kind(hatch.fill())
            )));
        }
        let Some(anchor) = hatch
            .absolute_pattern_origin()
            .filter(|origin| origin[0].is_finite() && origin[1].is_finite())
        else {
            return Err(CadError::Unsupported(format!(
                "hatchsetorigin.missing_field: hatch {} stores a pattern with no definition-row \
                 base point, so this model cannot name its pattern origin; use HATCHEDIT ORIGIN \
                 <x> <y> to set the phase displacement directly",
                before.id.0
            )));
        };
        // The absolute target minus the composed base of the first row is the
        // displacement; expressed through the stored value so the current phase is
        // carried, not discarded: d_new = d_old + (P - anchor).
        let displacement = hatch.pattern_origin();
        let target = [
            displacement[0] + (x - anchor[0]),
            displacement[1] + (y - anchor[1]),
        ];
        if !target[0].is_finite() || !target[1].is_finite() {
            return Err(CadError::Unsupported(format!(
                "hatchsetorigin.unrepresentable: the displacement that would put hatch {}'s \
                 pattern origin on ({x}, {y}) is not a finite point",
                before.id.0
            )));
        }
        if target == displacement {
            return Ok(unchanged(
                "hatchsetorigin.unchanged",
                format!(
                    "HATCHSETORIGIN: hatch {}'s pattern origin already is ({x}, {y}) (nothing \
                     was written)",
                    before.id.0
                ),
            ));
        }
        let mut after = before.clone();
        after.geometry = SemanticGeometry::Hatch(Box::new(hatch.with_pattern_origin(target)));
        let entity = before.id.0;
        commit_one_entity(
            self,
            document_id,
            candidate,
            before,
            after,
            "hatchsetorigin",
            format!(
                "HATCHSETORIGIN: hatch {entity}'s pattern origin set to ({x}, {y}) (stored phase \
                 displacement ({}, {}); one transaction)",
                target[0], target[1]
            ),
        )
    }
}
