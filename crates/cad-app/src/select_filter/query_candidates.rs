#![allow(unused_imports, unused_macros)]
use super::*;

use crate::picking::ref_effective_layer;
use crate::select_similar::{ref_top_space, reference_block_name};
use cad_db::{LayerScope, MAX_INSTANCE_DEPTH};
use cad_domain::{BlockId, SemanticGeometry};

/// Hard cap on the number of candidates one `QSELECT`/`FILTER` query may
/// enumerate.
///
/// "Entire drawing" expands every `INSERT`'s block members at every nested
/// level, so an imported drawing can turn a single top-level `INSERT` into an
/// unbounded candidate stream (`SelectAll` and exclude modes would then materialise
/// every member). The budget is checked as candidates are pushed, so a drawing
/// over the cap is refused by name (`select_filter.candidate_budget`) rather
/// than silently truncated or allowed to grow without bound. 100,000 candidates
/// is far above an interactive selection but still a finite working-set bound.
pub(crate) const MAX_QUERY_CANDIDATES: usize = 100_000;

/// One candidate entity of a `QSELECT`/`FILTER` query.
///
/// A block-instance member is addressed by a non-empty [`InstancePath`]; its
/// `entity` row still lives in `SpaceId::Block`, so the predicate needs the
/// containing space and the resolved layer/block name carried here instead of
/// reading them off the entity.
pub(crate) struct QueryCandidate<'a> {
    /// The exact ref (instance path included) a match is selected under.
    pub(crate) source: SelectionRef,
    /// The member entity row the predicate reads its own attributes from.
    pub(crate) entity: &'a DbEntity,
    /// The **effective** layer (a layer-0 member follows its containing
    /// `INSERT`, chained through nested blocks).
    pub(crate) effective_layer: LayerId,
    /// The top-level space (`Model` or a paper layout) the candidate was
    /// reached from; never `Block:<id>`.
    pub(crate) top_space: SpaceId,
    /// The root `INSERT`'s block name for a member, or an `INSERT`'s own block
    /// name at the top level (`Name`).
    pub(crate) block_name: Option<String>,
}

/// The candidate entities of a query.
///
/// "Entire drawing" enumerates every entity of the current space and recurses
/// into each `INSERT`'s block members at every nested level. The top-level
/// `INSERT` stays a candidate (so `TYPE = INSERT` still matches it) *in
/// addition* to its members; every member carries the root `INSERT`'s
/// top-level space and block name. The current-selection scope keeps member
/// refs (non-empty instance path) and refuses only sub-elements.
///
/// A cycle or a depth overrun is the named `select_filter.block_expansion`
/// refusal; the candidate cap is `select_filter.candidate_budget`. Neither is
/// a silent cut.
pub(crate) fn query_candidates<'a>(
    database: &'a DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
    scope: SelectionScope,
) -> CadResult<Vec<QueryCandidate<'a>>> {
    let root = database.root_layer_scope();
    match scope {
        SelectionScope::EntireDrawing => {
            let mut candidates = Vec::new();
            match &session.active_space {
                SpaceId::Model => {
                    for entity in database.model_space() {
                        collect_candidate(
                            database,
                            document,
                            root,
                            entity,
                            SpaceId::Model,
                            &[],
                            0,
                            &mut Vec::new(),
                            &mut candidates,
                        )?;
                    }
                }
                SpaceId::Paper(layout) => {
                    let space = SpaceId::Paper(*layout);
                    for entity in database.layout_entities(*layout) {
                        collect_candidate(
                            database,
                            document,
                            root,
                            entity,
                            space.clone(),
                            &[],
                            0,
                            &mut Vec::new(),
                            &mut candidates,
                        )?;
                    }
                }
                SpaceId::Block(_) => {
                    return Err(CadError::Unsupported(
                        "select_filter.block_space: QSELECT/FILTER run in model space or a \
                         paper layout, not inside a block definition"
                            .into(),
                    ));
                }
            }
            Ok(candidates)
        }
        SelectionScope::CurrentSelection => {
            let mut candidates = Vec::new();
            for reference in session.selection.refs() {
                if reference.document != document || reference.sub_element.is_some() {
                    continue;
                }
                let Some(entity) = database.entity(reference.entity) else {
                    continue;
                };
                let Some(top_space) = ref_top_space(database, reference) else {
                    continue;
                };
                // A block-definition row has no containing model/paper space to
                // report; it is not a valid candidate for either scope.
                if !matches!(top_space, SpaceId::Model | SpaceId::Paper(_)) {
                    continue;
                }
                if top_space != session.active_space {
                    continue;
                }
                let Some(effective_layer) = ref_effective_layer(database, root, reference) else {
                    continue;
                };
                let block_name =
                    reference_block_name(database, &reference.instance.0, &entity.geometry);
                candidates.push(QueryCandidate {
                    source: reference.clone(),
                    entity,
                    effective_layer,
                    top_space,
                    block_name,
                });
            }
            Ok(candidates)
        }
    }
}

/// Push one entity and, when it is an `INSERT`, recurse into its members.
#[allow(clippy::too_many_arguments)]
fn collect_candidate<'a>(
    database: &'a DrawingDatabase,
    document: DocumentId,
    scope: LayerScope,
    entity: &'a DbEntity,
    top_space: SpaceId,
    path: &[EntityId],
    depth: usize,
    stack: &mut Vec<BlockId>,
    out: &mut Vec<QueryCandidate<'a>>,
) -> CadResult<()> {
    if out.len() >= MAX_QUERY_CANDIDATES {
        return Err(CadError::Unsupported(format!(
            "select_filter.candidate_budget: the query expands to more than \
             {MAX_QUERY_CANDIDATES} candidates; narrow the drawing or the filter"
        )));
    }
    let effective_layer = scope.effective_layer(entity.layer);
    let source = SelectionRef {
        document,
        entity: entity.id,
        instance: InstancePath(path.to_vec()),
        sub_element: None,
    };
    let block_name = reference_block_name(database, path, &entity.geometry);
    out.push(QueryCandidate {
        source,
        entity,
        effective_layer,
        top_space: top_space.clone(),
        block_name,
    });

    let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
        return Ok(());
    };
    if depth >= MAX_INSTANCE_DEPTH || stack.contains(block) {
        let reason = if stack.contains(block) {
            "cyclic"
        } else {
            "nested too deeply"
        };
        return Err(CadError::Unsupported(format!(
            "select_filter.block_expansion: block {} is {reason} at depth {depth}; \
             QSELECT/FILTER refuse a truncated candidate set",
            block.0
        )));
    }
    stack.push(*block);
    let child_scope = scope.child_scope(effective_layer);
    let mut child_path = path.to_vec();
    child_path.push(entity.id);
    for member in database.block_entities(*block) {
        collect_candidate(
            database,
            document,
            child_scope,
            member,
            top_space.clone(),
            &child_path,
            depth + 1,
            stack,
            out,
        )?;
    }
    stack.pop();
    Ok(())
}
pub(crate) fn no_match_message(id: CommandId, space: &SpaceId) -> String {
    let scope = match space {
        SpaceId::Model => "model-space",
        SpaceId::Paper(_) => "paper-space",
        SpaceId::Block(_) => "block-space",
    };
    format!("{}: no {scope} entity matches the filter", command_name(id))
}
/// The five-property signature `SSX`/`SELECTCOUNT` compare.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntitySignature {
    type_key: String,
    kind: &'static str,
    layer: LayerId,
    color: Option<String>,
    linetype: Option<String>,
    space: SpaceId,
}
impl EntitySignature {
    pub(crate) fn of(database: &DrawingDatabase, entity: &DbEntity) -> Self {
        Self {
            type_key: entity.object.type_key.clone(),
            kind: geometry_key(&entity.geometry),
            layer: entity.layer,
            color: property_value(database, entity, "color"),
            linetype: property_value(database, entity, "linetype"),
            space: entity.space.clone(),
        }
    }

    pub(crate) fn matches(&self, database: &DrawingDatabase, entity: &DbEntity) -> bool {
        Self::of(database, entity) == *self
    }
}
/// Resolve the first selection into the template signature, with the named
/// refusals every caller shares.
pub(crate) fn template_signature(
    database: &DrawingDatabase,
    session: &SessionState,
    prefix: &str,
) -> CadResult<EntitySignature> {
    let Some(reference) = session.selection.refs().first() else {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.selection_required: select at least one object first"
        )));
    };
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(CadError::Unsupported(format!(
            "{prefix}.template_not_addressable: the first selected object is a block-instance \
             member or sub-element and has no single entity row to read"
        )));
    }
    let entity = database.entity(reference.entity).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "{prefix}.template_missing: entity {} no longer exists",
            reference.entity.0
        ))
    })?;
    Ok(EntitySignature::of(database, entity))
}
pub(crate) fn model_ref(document: DocumentId, entity: EntityId) -> SelectionRef {
    SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn require_none_payload(command: &Command) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(CadError::InvalidInput(format!(
            "{} takes no payload",
            command_name(command.id)
        )))
    }
}
pub(crate) fn prefix(id: CommandId) -> &'static str {
    match id {
        CommandId::QSelect => "qselect",
        CommandId::FilterSelect => "filter",
        CommandId::GetSelection => "getsel",
        CommandId::SelectMatchingProperties => "ssx",
        CommandId::SelectCount => "selectcount",
        CommandId::HideObjects => "hideobjects",
        CommandId::IsolateObjects => "isolateobjects",
        _ => "selectfilter",
    }
}
pub(crate) fn command_name(id: CommandId) -> &'static str {
    match id {
        CommandId::QSelect => "QSELECT",
        CommandId::FilterSelect => "FILTER",
        CommandId::GetSelection => "GETSEL",
        CommandId::SelectMatchingProperties => "SSX",
        CommandId::SelectCount => "SELECTCOUNT",
        CommandId::HideObjects => "HIDEOBJECTS",
        CommandId::IsolateObjects => "ISOLATEOBJECTS",
        CommandId::UnisolateObjects => "UNISOLATEOBJECTS",
        CommandId::ShowObjects => "SHOWOBJECTS",
        _ => "select filter",
    }
}
pub(crate) fn selection_outcome(code: String, message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code,
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
/// Whether a ref is in the session hidden set (exact entity + instance identity;
/// the sub-element is ignored, matching the renderer's entity-level flag).
pub fn ref_hidden(hidden: &SelectionSet, reference: &SelectionRef) -> bool {
    hidden.refs().iter().any(|candidate| {
        candidate.entity == reference.entity && candidate.instance == reference.instance
    })
}
