#![allow(unused_imports, unused_macros)]
use super::*;

/// The collapsed, validated target of one `CHAMFEREDGE` run.
///
/// `entity` is a snapshot of the stored row (cloned so the caller can start a
/// transaction afterwards) and `brep` is its exact geometry, the only input the
/// kernel lifts. `body` is the normalised ref (document + entity, no instance
/// path and no sub-element), which is what the capture stores and the payload
/// carries.
#[derive(Debug, Clone)]
pub struct SolidEditTarget {
    pub body: SelectionRef,
    pub entity: DbEntity,
    pub brep: BrepData,
}
/// The original name of [`SolidEditTarget`], kept for `CHAMFEREDGE`'s callers.
pub type ChamferEdgeTarget = SolidEditTarget;
/// The command-specific words a solid face edit's refusals are written with.
///
/// The target rules are identical for `CHAMFEREDGE` and `PRESSPULL` (one
/// addressable exact solid body, model space, a face click collapses to its
/// body); only the stable code prefix and the command named in the sentence
/// differ.
#[derive(Clone, Copy)]
pub(crate) struct FaceEditWords {
    code: &'static str,
    command: &'static str,
    /// Whether a sub-element ref on a body collapses to that body. The face
    /// edits accept a face click; `HOLE` needs one whole selected body, so it
    /// refuses a face ref by name.
    accepts_sub_elements: bool,
}
pub(crate) const CHAMFER_WORDS: FaceEditWords = FaceEditWords {
    code: "chamferedge",
    command: "CHAMFEREDGE",
    accepts_sub_elements: true,
};
/// The words the one-edge **round** (`FILLETEDGE`) refusals use. Same body
/// rules as [`CHAMFER_WORDS`]; only the code prefix and command name differ.
pub(crate) const FILLET_WORDS: FaceEditWords = FaceEditWords {
    code: "filletedge",
    command: "FILLETEDGE",
    accepts_sub_elements: true,
};
pub(crate) const PRESS_PULL_WORDS: FaceEditWords = FaceEditWords {
    code: "presspull",
    command: "PRESSPULL",
    accepts_sub_elements: true,
};
pub(crate) const SHELL_WORDS: FaceEditWords = FaceEditWords {
    code: "shell",
    command: "SHELL",
    accepts_sub_elements: true,
};
pub(crate) const EXTRUDECUT_WORDS: FaceEditWords = FaceEditWords {
    code: "extrudecut",
    command: "EXTRUDECUT",
    accepts_sub_elements: true,
};
/// The words the simple vertical `HOLE` refusals use. Unlike the face edits,
/// `HOLE` never collapses a face/edge sub-element: the selection must be one
/// whole exact solid body.
pub(crate) const HOLE_WORDS: FaceEditWords = FaceEditWords {
    code: "hole",
    command: "HOLE",
    accepts_sub_elements: false,
};
/// Resolve the one body `CHAMFEREDGE` operates on.
///
/// Every refusal is stable and command-prefixed, and none of them writes
/// anything:
///
/// * `chamferedge.selection_required` — no entity selected;
/// * `chamferedge.selection_multiple` — more than one distinct body selected
///   (several refs to the same body, e.g. its faces, collapse to one);
/// * `chamferedge.not_addressable` — a block-instance member, or a sub-element
///   of non-body geometry;
/// * `chamferedge.not_a_solid` — a non-body entity, or a body row that is not a
///   solid (sheet/wire/unknown);
/// * `chamferedge.not_exact` — a solid body with no exact B-rep
///   (`BodyExact::Unavailable`);
/// * `chamferedge.not_model_space` — the row lives in paper space;
/// * `chamferedge.selection_changed` — the ref names another document or an
///   entity that no longer exists.
///
/// The collapse rule mirrors `app_massprop_body::route`: a sub-element ref is
/// resolved to its owning body when that body is a `Body3d`, so a face click is
/// a legal way to name a body.
pub fn chamfer_edge_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<ChamferEdgeTarget> {
    solid_face_edit_target(app, document, references, CHAMFER_WORDS)
}
/// Resolve the one body `FILLETEDGE` rounds an edge of (same rules and collapse
/// as [`chamfer_edge_target`], with `filletedge.*` refusals).
pub fn fillet_edge_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<SolidEditTarget> {
    solid_face_edit_target(app, document, references, FILLET_WORDS)
}
/// Resolve the one body `PRESSPULL` moves a face of (same rules and collapse as
/// [`chamfer_edge_target`], with `presspull.*` refusals).
pub fn press_pull_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<SolidEditTarget> {
    solid_face_edit_target(app, document, references, PRESS_PULL_WORDS)
}
/// Resolve the one body `SHELL` hollows (same body rules as CHAMFEREDGE, with
/// `shell.*` refusals). The shape check (axis-aligned box) happens in
/// [`crate::app_shell`] because it is a geometric capability of this slice, not a
/// selection rule.
pub fn shell_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<SolidEditTarget> {
    solid_face_edit_target(app, document, references, SHELL_WORDS)
}
/// Resolve the one body `EXTRUDECUT` subtracts its exact cutter from.
pub fn extrude_cut_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<SolidEditTarget> {
    solid_face_edit_target(app, document, references, EXTRUDECUT_WORDS)
}
/// Resolve the one body `HOLE` cuts its simple vertical cylinder into. Same
/// exact-body rules as `EXTRUDECUT`, except a face/edge sub-element ref is
/// refused (`hole.not_addressable`) rather than collapsed to its body.
pub fn hole_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
) -> CadResult<SolidEditTarget> {
    solid_face_edit_target(app, document, references, HOLE_WORDS)
}
pub(crate) fn solid_face_edit_target(
    app: &Application,
    document: DocumentId,
    references: &[SelectionRef],
    words: FaceEditWords,
) -> CadResult<SolidEditTarget> {
    let drawing = app
        .workspace
        .documents
        .get(&document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
        .drawing
        .as_ref();

    let mut bodies: Vec<&DbEntity> = Vec::with_capacity(references.len());
    for reference in references {
        if reference.document != document {
            return Err(invalid(
                &format!("{}.selection_changed", words.code),
                format!(
                    "the selected ref for entity {} belongs to another document",
                    reference.entity.0
                ),
            ));
        }
        if !reference.instance.0.is_empty() {
            return Err(invalid(
                &format!("{}.not_addressable", words.code),
                format!(
                    "entity {} is referenced through a block instance, which has no addressable \
                     body identity",
                    reference.entity.0
                ),
            ));
        }
        if !words.accepts_sub_elements && reference.sub_element.is_some() {
            return Err(invalid(
                &format!("{}.not_addressable", words.code),
                format!(
                    "entity {} is selected through a face/edge sub-element; {} needs one whole \
                     solid body",
                    reference.entity.0, words.command
                ),
            ));
        }
        let entity = drawing.entity(reference.entity).ok_or_else(|| {
            invalid(
                &format!("{}.selection_changed", words.code),
                format!(
                    "entity {} does not exist in this drawing any more",
                    reference.entity.0
                ),
            )
        })?;
        if matches!(entity.geometry, SemanticGeometry::Body3d(_)) {
            if !bodies.iter().any(|body| body.id == entity.id) {
                bodies.push(entity);
            }
        } else if reference.sub_element.is_some() {
            // A sub-element of a LINE/CIRCLE/… has no body behind it.
            return Err(invalid(
                &format!("{}.not_addressable", words.code),
                format!(
                    "entity {} is not a 3D body, so its sub-element names nothing this command can edit",
                    reference.entity.0
                ),
            ));
        } else {
            return Err(invalid(
                &format!("{}.not_a_solid", words.code),
                format!(
                    "entity {} is {}, not an exact 3D solid body",
                    reference.entity.0,
                    describe_entity(entity)
                ),
            ));
        }
    }

    let Some(entity) = bodies.first().copied() else {
        return Err(invalid(
            &format!("{}.selection_required", words.code),
            format!(
                "{} edits the selected exact solid body; select one first",
                words.command
            ),
        ));
    };
    if bodies.len() > 1 {
        return Err(invalid(
            &format!("{}.selection_multiple", words.code),
            format!(
                "{} edits one body at a time, but {} distinct bodies are selected",
                words.command,
                bodies.len()
            ),
        ));
    }

    if entity.object.type_key != crate::app_drawing::solids::SOLID_TYPE_KEY {
        return Err(invalid(
            &format!("{}.not_a_solid", words.code),
            format!(
                "entity {} is a {} row; {} needs an {} row",
                entity.id.0,
                entity.object.type_key,
                words.command,
                crate::app_drawing::solids::SOLID_TYPE_KEY
            ),
        ));
    }
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        // Unreachable: the loop above only collects `Body3d` rows.
        return Err(CadError::Invariant(format!(
            "{}.body_missing_route: entity {} is not a 3D body",
            words.code, entity.id.0
        )));
    };
    if body.kind != BodyKind::Solid {
        return Err(invalid(
            &format!("{}.not_a_solid", words.code),
            format!(
                "entity {} is a {:?} body, not a closed solid",
                entity.id.0, body.kind
            ),
        ));
    }
    let BodyExact::Exact(brep) = &body.exact else {
        return Err(invalid(
            &format!("{}.not_exact", words.code),
            format!(
                "entity {} carries no exact B-rep, so the kernel has nothing to lift",
                entity.id.0
            ),
        ));
    };
    if entity.space != SpaceId::Model {
        return Err(invalid(
            &format!("{}.not_model_space", words.code),
            format!(
                "entity {} is not in model space; {} never crosses model/paper space",
                entity.id.0, words.command
            ),
        ));
    }

    Ok(SolidEditTarget {
        body: SelectionRef {
            document,
            entity: entity.id,
            instance: InstancePath::default(),
            sub_element: None,
        },
        entity: entity.clone(),
        brep: brep.as_ref().clone(),
    })
}
