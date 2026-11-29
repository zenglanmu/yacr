#![allow(unused_imports, unused_macros)]
use super::*;

/// The candidate entities of a query. Only **top-level** refs are ever
/// candidates: a block-instance member (non-empty instance path) or a
/// sub-element is not selected or counted by QSELECT/FILTER.
pub(crate) fn query_candidates<'a>(
    database: &'a DrawingDatabase,
    session: &SessionState,
    document: DocumentId,
    scope: SelectionScope,
) -> CadResult<Vec<&'a DbEntity>> {
    match scope {
        SelectionScope::EntireDrawing => match &session.active_space {
            SpaceId::Model => Ok(database.model_space()),
            SpaceId::Paper(layout) => Ok(database.layout_entities(*layout)),
            SpaceId::Block(_) => Err(CadError::Unsupported(
                "select_filter.block_space: QSELECT/FILTER run in model space or a paper \
                 layout, not inside a block definition"
                    .into(),
            )),
        },
        SelectionScope::CurrentSelection => {
            let mut candidates = Vec::new();
            for reference in session.selection.refs() {
                if reference.document != document
                    || !reference.instance.0.is_empty()
                    || reference.sub_element.is_some()
                {
                    continue;
                }
                let Some(entity) = database.entity(reference.entity) else {
                    continue;
                };
                if entity.space == session.active_space {
                    candidates.push(entity);
                }
            }
            Ok(candidates)
        }
    }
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
