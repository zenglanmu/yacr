#![allow(unused_imports, unused_macros)]
use super::*;

/// A named, non-capability refusal (`<command>.<code>: <detail>`).
pub(crate) fn invalid(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{prefix}.{code}: {detail}"))
}
/// A named capability-gap refusal (`<command>.<code>: <detail>`).
pub(crate) fn unsupported(prefix: &str, code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{prefix}.{code}: {detail}"))
}
/// These commands read the selection, so a payload is refused rather than
/// silently ignored.
pub(crate) fn ensure_no_payload(command: &Command, prefix: &str, label: &str) -> CadResult<()> {
    if matches!(command.payload, CommandPayload::None) {
        Ok(())
    } else {
        Err(invalid(
            prefix,
            "payload",
            format!("{label} takes no payload; the current selection is the input"),
        ))
    }
}
/// Refuse a selected ref that is not a directly addressable model-space entity.
pub(crate) fn ensure_model_space_addressable(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
    prefix: &str,
) -> CadResult<()> {
    if reference.document != command.document {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!(
                "the selected ref for entity {} belongs to another document",
                reference.entity.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(unsupported(
            prefix,
            "not_addressable",
            format!(
                "entity {} is referenced through a block instance or a sub-element and has no \
                 directly addressable identity",
                reference.entity.0
            ),
        ));
    }
    let Some(entity) = drawing.entity(reference.entity) else {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!(
                "entity {} does not exist in this drawing",
                reference.entity.0
            ),
        ));
    };
    if entity.space != SpaceId::Model {
        return Err(unsupported(
            prefix,
            "not_addressable",
            format!(
                "entity {} is not in model space; only model-space entities can be edited by this \
                 command",
                reference.entity.0
            ),
        ));
    }
    Ok(())
}
/// Refuse a selected ref that is not a directly addressable **top-level drawing
/// space** entity (model space or a paper-space layout).
///
/// This is the entity-layer-write preflight (`LAYCUR`, `LAYMCH`): unlike
/// [`ensure_model_space_addressable`] it accepts paper-space objects, because a
/// layout entity is an ordinary row whose `layer` field can move in the same
/// `entities` table. A top-level `INSERT` in either space is accepted too — only
/// its own layer moves, never a member.
///
/// Refused by name: another document's ref, a block-instance member or
/// sub-element (`not_addressable`; a nested pick has no writable identity, and
/// changing a block definition is not this command's semantics), an unresolvable
/// entity, and a **block-definition member** (`block_space`: there is no
/// in-place block-editing session here, so rewriting the definition would affect
/// every instance behind the user's back).
pub(crate) fn ensure_drawing_space_addressable(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
    prefix: &str,
) -> CadResult<()> {
    if reference.document != command.document {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!(
                "the selected ref for entity {} belongs to another document",
                reference.entity.0
            ),
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(unsupported(
            prefix,
            "not_addressable",
            format!(
                "entity {} is referenced through a block instance or a sub-element and has no \
                 directly addressable identity",
                reference.entity.0
            ),
        ));
    }
    let Some(entity) = drawing.entity(reference.entity) else {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!(
                "entity {} does not exist in this drawing",
                reference.entity.0
            ),
        ));
    };
    match entity.space {
        SpaceId::Model | SpaceId::Paper(_) => Ok(()),
        SpaceId::Block(_) => Err(unsupported(
            prefix,
            "block_space",
            format!(
                "entity {} belongs to a block definition; this command edits top-level model-space \
                 and paper-space objects and there is no in-place block editing session",
                reference.entity.0
            ),
        )),
    }
}
/// Take the selection snapshot and refuse an empty one.
pub(crate) fn selection_snapshot(
    session: &SessionState,
    prefix: &str,
    label: &str,
) -> CadResult<Vec<SelectionRef>> {
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        return Err(invalid(
            prefix,
            "selection",
            format!("{label} needs at least one selected object"),
        ));
    }
    Ok(references)
}
/// Preflight the selection and collect each distinct entity layer (first-seen
/// order, so the diagnostic and the write order follow the user's pick order).
pub(crate) fn selected_distinct_layers(
    drawing: &DrawingDatabase,
    command: &Command,
    references: &[SelectionRef],
    prefix: &str,
) -> CadResult<Vec<LayerId>> {
    let mut layers = Vec::new();
    for reference in references {
        ensure_model_space_addressable(drawing, command, reference, prefix)?;
        let layer = drawing
            .entity(reference.entity)
            .expect("preflight verified the entity resolves")
            .layer;
        if !layers.contains(&layer) {
            layers.push(layer);
        }
    }
    Ok(layers)
}
/// Take the selection snapshot for a **layer-table** command, which names layers
/// through any drawing space rather than needing a writable entity identity.
pub(crate) fn selection_snapshot_across_spaces(
    session: &SessionState,
    prefix: &str,
    label: &str,
) -> CadResult<Vec<SelectionRef>> {
    let references = session.selection.refs().to_vec();
    if references.is_empty() {
        return Err(invalid(
            prefix,
            "selection",
            format!(
                "{label} needs at least one selected object in model space, a paper-space layout or \
                 a block definition"
            ),
        ));
    }
    Ok(references)
}
/// Resolve the layer one selected ref **names** for a layer-table write.
///
/// A layer-table command does not need a writable entity identity, only the
/// layer row the pick names, so this accepts strictly more than
/// [`ensure_model_space_addressable`]:
///
/// * a top-level object in model space **or** a paper-space layout names its
///   stored layer (the single `entities` table `LAYDEL` filters by layer);
/// * a block-definition member names the layer row it is stored on;
/// * a **nested pick** ([`SelectionRef::instance`]) resolves through the one
///   effective-layer walk the visibility answer uses
///   ([`crate::picking::ref_effective_layer`]): a member drawn on layer `0`
///   inside an `INSERT` names the INSERT's layer, which is the layer its
///   geometry is displayed on.
///
/// Refused by name (`<prefix>.not_addressable`): another document's ref, a
/// sub-element (sub-object selection is not a layer input in this build), a ref
/// that does not exist, and a nested path that does not resolve — never guessed.
pub(crate) fn layer_named_by(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
    prefix: &str,
) -> CadResult<LayerId> {
    let id = reference.entity.0;
    if reference.document != command.document {
        return Err(invalid(
            prefix,
            "not_addressable",
            format!("the selected ref for entity {id} belongs to another document"),
        ));
    }
    if reference.sub_element.is_some() {
        return Err(unsupported(
            prefix,
            "not_addressable",
            format!(
                "entity {id} is selected through a sub-element; the layer commands read whole \
                 objects, not sub-object selections"
            ),
        ));
    }
    if reference.instance.0.is_empty() {
        return match drawing.entity(reference.entity) {
            Some(entity) => Ok(entity.layer),
            None => Err(invalid(
                prefix,
                "not_addressable",
                format!("entity {id} does not exist in this drawing"),
            )),
        };
    }
    crate::picking::ref_effective_layer(drawing, drawing.root_layer_scope(), reference).ok_or_else(
        || {
            invalid(
                prefix,
                "not_addressable",
                format!(
                    "entity {id} does not resolve through its block-instance path in this drawing"
                ),
            )
        },
    )
}
/// [`layer_named_by`] over a whole selection, first-seen order (so the
/// diagnostic and the write order follow the user's pick order).
pub(crate) fn selected_distinct_layers_across_spaces(
    drawing: &DrawingDatabase,
    command: &Command,
    references: &[SelectionRef],
    prefix: &str,
) -> CadResult<Vec<LayerId>> {
    let mut layers = Vec::new();
    for reference in references {
        let layer = layer_named_by(drawing, command, reference, prefix)?;
        if !layers.contains(&layer) {
            layers.push(layer);
        }
    }
    Ok(layers)
}
/// `LAYFRZ`'s scope: `None` is the drawing-level freeze, `Some(indices)` is the
/// Viewports form of the active paper layout (an empty list = every viewport).
///
/// Only its own scope is accepted; any other payload is a named refusal, never a
/// silently ignored argument.
pub(crate) fn layfrz_viewport_scope(command: &Command) -> CadResult<Option<Vec<usize>>> {
    match &command.payload {
        CommandPayload::None => Ok(None),
        CommandPayload::SelectionTool(payload) => match payload.as_ref() {
            SelectionToolPayload::LayFrzViewports(indices) => Ok(Some(indices.clone())),
            _ => Err(invalid(
                "layfrz",
                "payload",
                "LAYFRZ accepts only its own Viewports scope",
            )),
        },
        _ => Err(invalid(
            "layfrz",
            "payload",
            "LAYFRZ takes no payload; the current selection is the input and its Viewports form \
             carries the per-viewport scope",
        )),
    }
}
