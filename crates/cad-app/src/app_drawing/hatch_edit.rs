//! `HATCHEDIT` / `-HATCHEDIT` (AutoCAD 2026): the declared typed-option subset.
//!
//! AutoCAD's HATCHEDIT opens a dialog (or `-HATCHEDIT` prompts) and edits one or
//! more hatch/fill objects. This build has no Hatch Edit dialog, so the option is
//! typed as part of the command line (`HATCHEDIT STYLE OUTER`,
//! `HATCHEDIT COLOR 30`, `HATCHEDIT RECREATEBOUNDARY`, …) and carried in
//! [`CommandPayload::HatchEdit`](crate::CommandPayload::HatchEdit). The current
//! selection is the rest of the input: **one or more** directly addressable
//! `AcDbHatch` entities, all in the same space (model space or one paper
//! layout).
//!
//! Implemented options:
//!
//! * `STYLE IGNORE|OUTER|NORMAL` — the DXF group 75 island-detection style;
//! * `ANGLE` / `SCALE` / `PATTERNTYPE` — the pattern properties (pattern fill
//!   only for angle/scale);
//! * `PATTERN <name>` — replace the fill with the named built-in `.pat` library
//!   pattern, keeping the hatch's stored pattern angle/scale/`double` and
//!   recording DXF group 76 as `Predefined` (`1`, what the HATCH creation path
//!   writes for the same library name). Pattern fill only: a solid/gradient fill
//!   is `hatchedit.pattern_requires_pattern`. The name set is the one
//!   [`super::hatch_pattern::PatternLibrary`] table (the `.pat` loader pinned to
//!   `cad_domain::hatch::predefined_patterns`), matched ASCII
//!   case-insensitively; an unknown name is `hatchedit.unknown_pattern` and a
//!   missing name is `hatchedit.needs_pattern_name`;
//! * `PATTERNFILE <path.pat> [<name>]` — the same edit from a **user** `.pat`
//!   file, parsed by that same [`super::hatch_pattern::PatternLibrary`] reader and
//!   recording group 76 as `Custom` (`2`, the DXF classification of a user-file
//!   pattern). The host read the text (the payload carries it, see
//!   [`crate::PatternFileText`]), so this command never touches the filesystem; a
//!   payload without the text is `hatchedit.pattern_file_not_read`. With no name
//!   the file must hold exactly one pattern (`hatchedit.pattern_file_ambiguous`
//!   otherwise); with a name the file is searched first and the built-in table
//!   second, and a name in neither is `hatchedit.unknown_pattern` naming both
//!   sources;
//! * `SOLID` / `GRADIENT` — the fill variant;
//! * `COLOR <aci>` / `COLOR BYLAYER` — the entity display colour;
//! * `TRANSPARENCY <percent>` / `TRANSPARENCY BYLAYER` — the entity opacity
//!   (`0..=90` percent transparent, DXF/AutoCAD's entity bound);
//! * `LAYER <name>` — the owning drawing layer;
//! * `ORIGIN <x> <y>` — move the pattern origin (pattern fill only). The value is
//!   a hatch-plane displacement of the pattern's definition rows, because
//!   neither the DXF nor the DWG HATCH record has a dedicated origin group: both
//!   store the phase in each row's base point (groups 43/44), which export
//!   rewrites. `ORIGIN 0 0` is therefore the file's own origin, and the display
//!   (pattern lines and dash phase) is rebuilt from the domain constructor;
//! * `DRAWORDER BEHIND|FRONT|BOUNDARY` — draw order within the hatch's space
//!   (model space or its paper layout; `BOUNDARY` is a named refusal: there is
//!   no boundary record);
//! * `RECREATEBOUNDARY` — one closed polyline per stored loop;
//! * `SEPARATE` — split a multi-loop hatch into one hatch per loop;
//! * `ADDBOUNDARIES` / `REMOVEBOUNDARIES` — edit the stored loop set from the
//!   selected closed entities (see below).
//! * `ASSOCIATE` / `DISASSOCIATE` — edit the recorded boundary association.
//!   `DISASSOCIATE` clears the record on every selected hatch (one transaction);
//!   `ASSOCIATE` rebuilds the record for exactly one selected hatch from the
//!   other selected closed boundary entities, matching each converted boundary
//!   loop against the hatch's stored loops by points + bulges (`1e-9`). A
//!   source that matches no stored loop is `hatchedit.associate_no_match`: the
//!   command records provenance and never rewrites the boundary geometry (use
//!   `ADDBOUNDARIES` first). The internal-point form is not modelled; the
//!   pre-selection hatch + boundary entities is the declared project form.
//!
//! Named refusals (global scope, before the selection is read): `ANNOTATIVE`
//! (`hatchedit.annotative_unsupported`). `PATTERN <name>` resolves its name
//! against the built-in `.pat` library there too: an empty name is
//! `hatchedit.needs_pattern_name`, an unknown name is
//! `hatchedit.unknown_pattern` (with the accepted names), and both write
//! nothing. A `.pat` file that does not parse is `hatchedit.pattern_file_invalid`
//! (the parser's own refusal and the path in the detail). A Solid/Gradient fill
//! is the per-target `hatchedit.pattern_requires_pattern` refusal for
//! `PATTERN`/`PATTERNFILE`, and `hatchedit.not_pattern` for
//! `ANGLE`/`SCALE`/`ORIGIN`.
//!
//! `ADDBOUNDARIES` / `REMOVEBOUNDARIES` use the pre-selection model: the
//! selection must hold exactly **one** hatch (the target) plus one or more
//! closed boundary entities (`Polyline`/`Circle`/full `Ellipse`) on that
//! hatch's plane. Every non-hatch selection is converted with the same
//! `HATCHSETBOUNDARY` projection (`annot_batch::hatch::boundary_loop`), so a
//! non-coplanar or unsupported shape is refused by that code. `ADDBOUNDARIES`
//! appends the converted loops; `REMOVEBOUNDARIES` removes the stored loops that
//! match a converted loop by **points + bulges** (`1e-9` tolerance, flags and
//! source edges ignored) and refuses when nothing matches or when the last loop
//! would go. The rebuilt set goes through `HatchGeometry::new` (constructor
//! validation: duplicate/crossing rings are `hatchedit.*_boundaries_invalid`),
//! keeping the hatch plane, style, fill, seeds, pixel size and pattern type.
//!
//! The edit rebuilds hatch geometry through the domain constructor
//! (`HatchGeometry::from_import` / `with_style_and_fill`) from the stored loops,
//! plane, style, seeds and pixel size — the display is never hand-edited — and
//! writes every target in **one transaction / one undo step**. A run that
//! changes nothing is the named `hatchedit.unchanged` outcome with no
//! transaction.
//!
//! Full contract: [`crate::command_id::hatchedit`].

use super::*;

use super::hatch_edit_draw_order::{behind_all_orders, front_all_orders, next_space_order};
use super::hatch_edit_labels::option_label;
use super::hatch_edit_pattern_file::{resolve_file_pattern, PatternChoice};
use super::hatch_edit_pattern_name::resolve_builtin_pattern;
use super::hatch_parameters::default_gradient;
use super::hatch_utilities::loop_world_ring;
use crate::{HatchDrawOrder, HatchEditOption};
use cad_db::{DbEntity, DrawingDatabase, EntityColor, EntityRenderAttributes, EntityTransparency};

#[path = "hatch_edit_commit.rs"]
mod commit;
#[path = "hatch_edit_plan.rs"]
mod plan;

/// A `hatchedit.<code>: <detail>` refusal string (ASCII only).
fn refusal(code: &str, detail: impl std::fmt::Display) -> String {
    format!("hatchedit.{code}: {detail}")
}

/// A named, non-capability refusal (bad input for a supported shape).
pub(super) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(refusal(code, detail))
}

/// A named capability-gap refusal (nothing is written).
pub(super) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(refusal(code, detail))
}

/// The space a HATCHEDIT target or boundary source may live in: model space or
/// a paper layout. A block-definition row is refused by name — editing it would
/// change every instance that references the block.
pub(super) fn edit_space(entity: &DbEntity) -> CadResult<SpaceId> {
    match &entity.space {
        SpaceId::Model | SpaceId::Paper(_) => Ok(entity.space.clone()),
        SpaceId::Block(block) => Err(unsupported(
            "block_space",
            format!(
                "HATCHEDIT edits model-space or paper-layout hatches; entity {} is inside block \
                 definition {} and is shared by every instance",
                entity.id.0, block.0
            ),
        )),
    }
}

/// The named refusal for a selection whose entities span more than one space
/// (model space, or two paper layouts). Checked before any write.
pub(super) fn space_mismatch(entity: EntityId, next: &SpaceId, existing: &SpaceId) -> CadError {
    invalid(
        "space_mismatch",
        format!(
            "HATCHEDIT needs every selected entity in one space; entity {} is in {:?} while an \
             earlier selection is in {existing:?}",
            entity.0, next
        ),
    )
}

/// The named no-op outcome (`hatchedit.unchanged`): no transaction, no revision
/// bump and no undo entry.
pub(super) fn unchanged(option: &HatchEditOption) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "hatchedit.unchanged".into(),
            message: format!(
                "HATCHEDIT {}: every selected hatch already stores that value; nothing was \
                 written",
                option_label(option)
            ),
        }],
        measurement: None,
        point_report: None,
    }
}

/// One stored hatch resolved from the selection.
pub(super) struct Target {
    pub(super) entity: DbEntity,
    pub(super) hatch: HatchGeometry,
}

/// One updated entity plus an optional display-attribute write.
pub(super) struct Change {
    pub(super) before: DbEntity,
    pub(super) after: DbEntity,
    pub(super) display: Option<EntityRenderAttributes>,
}

/// One inserted entity plus an optional display-attribute write.
pub(super) struct NewEntity {
    entity: DbEntity,
    display: Option<EntityRenderAttributes>,
}

/// Rebuild one hatch with a new fill and pattern type, keeping every other
/// stored field (the pattern origin included). `from_import` is the domain
/// constructor that derives a fresh display without rejecting an already-stored
/// boundary; it starts at the zero origin, so the stored displacement is applied
/// back explicitly.
fn rebuild(
    hatch: &HatchGeometry,
    fill: HatchFill,
    pattern_type: HatchPatternType,
) -> CadResult<SemanticGeometry> {
    let (rebuilt, _reasons) = HatchGeometry::from_import(
        hatch.loops().to_vec(),
        hatch.plane(),
        hatch.style(),
        fill,
        hatch.seeds().to_vec(),
        hatch.pixel_size(),
        pattern_type,
    );
    let rebuilt = rebuilt.with_pattern_origin(hatch.pattern_origin());
    let rebuilt = rebuilt.with_associativity(hatch.assoc().cloned())?;
    Ok(SemanticGeometry::Hatch(Box::new(rebuilt)))
}

/// Remap an association record when the loop set is split or filtered.
///
/// `new_to_old[i]` is the old loop index that becomes loop `i`; a new loop with
/// no old path simply stays unassociated. Returns `None` when nothing remains
/// (no association on the source, or no surviving associated loop).
pub(super) fn remap_association(
    assoc: Option<&HatchAssociativity>,
    new_to_old: &[usize],
) -> Option<HatchAssociativity> {
    let assoc = assoc?;
    let mut paths = Vec::new();
    for (new_index, old_index) in new_to_old.iter().enumerate() {
        if let Some(path) = assoc
            .paths()
            .iter()
            .find(|path| path.loop_index == *old_index)
        {
            paths.push(HatchAssocPath::new(new_index, path.boundaries.clone()));
        }
    }
    (!paths.is_empty()).then(|| HatchAssociativity::new(paths))
}

impl Application {
    /// `HATCHEDIT`: apply one typed option to every selected hatch.
    ///
    /// Refusals write nothing and open no transaction: a bare payload
    /// (`hatchedit.needs_option`), any other payload (`hatchedit.payload`), an
    /// empty selection (`hatchedit.selection`), a duplicate ref
    /// (`hatchedit.duplicate`), a ref that is not directly addressable
    /// (`hatchedit.not_addressable`), a block-definition target
    /// (`hatchedit.block_space`), a selection spanning more than one space
    /// (`hatchedit.space_mismatch`), another geometry kind
    /// (`hatchedit.not_hatch`), ANGLE/SCALE/ORIGIN on a Solid/Gradient fill
    /// (`hatchedit.not_pattern`), PATTERN/PATTERNFILE on a Solid/Gradient fill
    /// (`hatchedit.pattern_requires_pattern`), an empty/unknown pattern name
    /// (`hatchedit.needs_pattern_name`/`unknown_pattern`), an unusable pattern
    /// file (`hatchedit.pattern_file_*`), a bad
    /// angle/scale/origin/colour/transparency/layer
    /// (`hatchedit.angle`/`scale`/`origin`/`color`/`transparency`/`unknown_layer`)
    /// and the global capability refusals listed in the module docs.
    pub(crate) fn hatch_edit(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let option = match &command.payload {
            CommandPayload::HatchEdit(option) => option.clone(),
            CommandPayload::None => {
                return Err(invalid(
                    "needs_option",
                    "HATCHEDIT needs an option: STYLE, ANGLE, SCALE, ORIGIN, PATTERN, \
                     PATTERNFILE, PATTERNTYPE, SOLID, GRADIENT, COLOR, TRANSPARENCY, LAYER, \
                     DRAWORDER, RECREATEBOUNDARY, SEPARATE, ADDBOUNDARIES, REMOVEBOUNDARIES, \
                     ASSOCIATE or DISASSOCIATE",
                ));
            }
            _ => {
                return Err(invalid(
                    "payload",
                    "HATCHEDIT takes a HatchEdit payload; the selection is the input",
                ));
            }
        };
        // Global refusals: the same answer for every selection (and before it is
        // read), because the missing model is global.
        match &option {
            HatchEditOption::Annotative => {
                return Err(unsupported(
                    "annotative_unsupported",
                    "this build has no annotative-scale model for hatches",
                ))
            }
            HatchEditOption::AddBoundaries | HatchEditOption::RemoveBoundaries => {
                // Handled after the drawing is loaded, before the generic
                // per-hatch target resolution: the selection mixes the one target
                // hatch with plain boundary entities.
            }
            HatchEditOption::DrawOrder(HatchDrawOrder::BehindBoundary) => {
                return Err(unsupported(
                    "draw_order_boundary",
                    "DRAWORDER BOUNDARY is not derived from the recorded boundary association: \
                     the hatch stores its boundary entity ids (for identification/provenance \
                     only), not the per-loop draw-order block the boundary edit would need. Use \
                     BEHIND or FRONT",
                ))
            }
            _ => {}
        }
        // The pattern-library lookup is global: an unknown (or missing) name, an
        // unreadable/unparsable `.pat` file and an ambiguous file are all refused
        // before the selection is read, and open no transaction.
        let pattern_choice = match &option {
            HatchEditOption::Pattern(name) => {
                Some(PatternChoice::Builtin(resolve_builtin_pattern(name)?))
            }
            HatchEditOption::PatternFile { path, name, text } => Some(resolve_file_pattern(
                path,
                name.as_deref(),
                text.as_ref().map(crate::PatternFileText::as_str),
            )?),
            _ => None,
        };

        let references = session.selection.refs();
        if references.is_empty() {
            return Err(invalid(
                "selection",
                "HATCHEDIT needs at least one selected hatch",
            ));
        }
        let drawing = {
            let document = self
                .workspace
                .documents
                .get(&command.document)
                .ok_or_else(|| invalid("not_addressable", "document not open"))?;
            document.drawing.clone()
        };
        let mut candidate = drawing.as_ref().clone();
        // ADDBOUNDARIES/REMOVEBOUNDARIES take exactly one target hatch plus
        // plain boundary entities, so they cannot go through `resolve_targets`
        // (which requires every selected entity to be a hatch).
        if matches!(
            option,
            HatchEditOption::AddBoundaries | HatchEditOption::RemoveBoundaries
        ) {
            return self.hatch_edit_boundaries(
                command,
                references,
                drawing.as_ref(),
                candidate,
                &option,
            );
        }
        // ASSOCIATE takes exactly one target hatch plus the selected boundary
        // entities (the same pre-selection model as ADDBOUNDARIES), so it also
        // cannot go through `resolve_targets`.
        if matches!(option, HatchEditOption::Associate) {
            return self.hatch_edit_associate(
                command,
                references,
                drawing.as_ref(),
                candidate,
                &option,
            );
        }
        let targets = resolve_targets(&candidate, command, references)?;

        let (changes, inserts) =
            self.plan_hatch_changes(&mut candidate, &targets, &option, pattern_choice)?;

        if changes.is_empty() && inserts.is_empty() {
            return Ok(unchanged(&option));
        }
        self.commit_hatch_edits(
            command,
            drawing.as_ref(),
            candidate,
            changes,
            inserts,
            &option,
        )
    }
}

/// Resolve every selected ref to a directly addressable hatch in model space or
/// one paper layout. Every target must live in the **same** space: a mixed
/// selection would otherwise have no single write target.
fn resolve_targets(
    drawing: &DrawingDatabase,
    command: &Command,
    references: &[SelectionRef],
) -> CadResult<Vec<Target>> {
    let mut seen = std::collections::BTreeSet::new();
    let mut targets = Vec::with_capacity(references.len());
    let mut space: Option<SpaceId> = None;
    for reference in references {
        if !seen.insert(reference.entity) {
            return Err(invalid(
                "duplicate",
                format!("entity {} is selected twice", reference.entity.0),
            ));
        }
        if reference.document != command.document {
            return Err(invalid(
                "not_addressable",
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
            return Err(unsupported(
                "not_addressable",
                format!(
                    "HATCHEDIT needs directly addressable hatches; entity {} is referenced \
                     through a block instance or a sub-element",
                    reference.entity.0
                ),
            ));
        }
        let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
            invalid(
                "not_addressable",
                format!(
                    "entity {} does not exist in this drawing",
                    reference.entity.0
                ),
            )
        })?;
        let entity_space = edit_space(&entity)?;
        match &space {
            None => space = Some(entity_space),
            Some(existing) if existing == &entity_space => {}
            Some(existing) => {
                return Err(space_mismatch(reference.entity, &entity_space, existing));
            }
        }
        let SemanticGeometry::Hatch(hatch) = entity.geometry.clone() else {
            return Err(unsupported(
                "not_hatch",
                format!(
                    "HATCHEDIT needs HATCH selections; entity {} is {}",
                    reference.entity.0,
                    class_name(&entity.geometry)
                ),
            ));
        };
        targets.push(Target {
            entity,
            hatch: *hatch,
        });
    }
    Ok(targets)
}

fn push_geometry_change(changes: &mut Vec<Change>, target: &Target, geometry: SemanticGeometry) {
    let mut after = target.entity.clone();
    after.geometry = geometry;
    if after.geometry != target.entity.geometry {
        changes.push(Change {
            before: target.entity.clone(),
            after,
            display: None,
        });
    }
}

fn push_display_change(
    changes: &mut Vec<Change>,
    target: &Target,
    attributes: EntityRenderAttributes,
) {
    changes.push(Change {
        before: target.entity.clone(),
        after: target.entity.clone(),
        display: Some(attributes),
    });
}

/// The layer id for a typed layer name (exact first, then a unique
/// case-insensitive match), or the named refusal.
fn resolve_layer(drawing: &DrawingDatabase, name: &str) -> CadResult<LayerId> {
    if let Some(layer) = drawing.layer_id_by_name(name) {
        return Ok(layer);
    }
    let matches: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.eq_ignore_ascii_case(name))
        .map(|layer| layer.id)
        .collect();
    match matches.as_slice() {
        [] => Err(invalid(
            "unknown_layer",
            format!("this drawing has no layer named '{name}'"),
        )),
        [only] => Ok(*only),
        _ => Err(invalid(
            "ambiguous_layer",
            format!(
                "'{name}' matches {} layers case-insensitively; use the exact name",
                matches.len()
            ),
        )),
    }
}

/// The human half of a fill refusal (the stored variant, never a pattern name).
pub(super) fn fill_kind(fill: &HatchFill) -> &'static str {
    match fill {
        HatchFill::Solid => "a solid fill",
        HatchFill::Pattern(_) => "a pattern fill",
        HatchFill::Gradient(_) => "a gradient fill",
    }
}
