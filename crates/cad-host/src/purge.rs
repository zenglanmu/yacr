//! The Purge dialog's candidate read: the eight real named-object categories
//! the host can inspect — block definitions, dimension styles, groups, layers,
//! linetypes, materials, multileader styles and text styles.
//!
//! Every row is a real table entry from the open drawing. `purgeable` is the
//! database's own answer: layers follow the layer delete rules (the default layer
//! and any layer referenced by an entity are refused), blocks/styles/linetypes/
//! dimension styles/multileader styles ask the same eligibility predicates
//! `PURGE` itself uses (the session's current text/dimension/multileader style is
//! refused by name), materials ask whether any entity or face assignment names
//! the row, and groups are unused exactly while they hold no members, so the
//! dialog and the command can never disagree about what is "in use". A refused
//! row carries the stable reason code prefix (`layer.in_use`,
//! `style.standard_undeletable`, `style.current_undeletable`,
//! `dimstyle.current_undeletable`, `material.in_use`, `group.in_use`, …) so the
//! dialog can show why.
//!
//! Unnamed block rows (import-only, not addressable by name) are not candidates.
//! The seven other object types the dialog lists are not modelled here and are
//! never invented: this read answers exactly the eight categories above, in a
//! stable order (category rank, then name). No document answers an empty list
//! with `revision: 0`; a carrier with no seam still answers the kind's own
//! refusal at the wire layer.

use cad_domain::{CadError, CadResult, DimStyleId, LayerId, MLeaderStyleId};

use super::HostCore;

/// One named object the Purge dialog can inspect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateSummary {
    /// The wire category spelling: `"block"`, `"dimstyle"`, `"group"`,
    /// `"layer"`, `"linetype"`, `"material"`, `"mleaderstyle"` or `"style"`.
    pub kind: &'static str,
    /// The stored (exact) name of the row.
    pub name: String,
    /// Whether `PURGE <KIND> <name>` can remove this row right now.
    pub purgeable: bool,
    /// Stable refusal code (the `code:` prefix of the database refusal) when the
    /// row cannot be purged; `None` for a purgeable row.
    pub reason: Option<String>,
}

/// All eight categories' candidates plus the drawing revision they were read at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeCandidateList {
    /// The drawing revision the rows were read from (`0` with no document).
    pub revision: u64,
    /// Every named row of the eight categories, in stable order.
    pub candidates: Vec<PurgeCandidateSummary>,
}

impl HostCore {
    /// The open drawing's purge candidates across the eight real categories.
    ///
    /// Read-only: nothing here writes, bumps a revision or records history.
    pub fn purge_candidates(&self) -> PurgeCandidateList {
        let controller = self.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return PurgeCandidateList::default();
        };
        let current_dim_style = controller.session.current_dim_style_name().to_string();
        let current_mleader_style = controller.session.current_mleader_style_name().to_string();
        let current_text_style = controller.session.current_text_style_name().to_string();
        let mut candidates = Vec::new();

        for (id, metadata) in drawing.block_metadata_entries() {
            let reason = refusal_code(drawing.ensure_block_deletable(id));
            candidates.push(PurgeCandidateSummary {
                kind: "block",
                name: metadata.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for group in drawing.groups() {
            let reason = if group.members.is_empty() {
                None
            } else {
                Some("group.in_use".to_string())
            };
            candidates.push(PurgeCandidateSummary {
                kind: "group",
                name: group.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for style in drawing.dim_styles() {
            let reason = refusal_code(ensure_dim_style_deletable(
                &drawing,
                style.id,
                &current_dim_style,
            ));
            candidates.push(PurgeCandidateSummary {
                kind: "dimstyle",
                name: style.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for layer in drawing.layers() {
            let reason = layer_refusal(&drawing, layer.id, &layer.name);
            candidates.push(PurgeCandidateSummary {
                kind: "layer",
                name: layer.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for linetype in drawing.linetypes() {
            let reason = refusal_code(drawing.ensure_linetype_deletable(linetype.id));
            candidates.push(PurgeCandidateSummary {
                kind: "linetype",
                name: linetype.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for material in drawing.materials().materials() {
            let reason = refusal_code(ensure_material_deletable(&drawing, material.seq));
            candidates.push(PurgeCandidateSummary {
                kind: "material",
                name: material.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for style in drawing.mleader_styles() {
            let reason = refusal_code(ensure_mleader_style_deletable(
                &drawing,
                style.id,
                &current_mleader_style,
            ));
            candidates.push(PurgeCandidateSummary {
                kind: "mleaderstyle",
                name: style.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for style in drawing.styles() {
            let reason = refusal_code(ensure_text_style_deletable(
                &drawing,
                style.id,
                &current_text_style,
            ));
            candidates.push(PurgeCandidateSummary {
                kind: "style",
                name: style.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        candidates.sort_by(|left, right| {
            kind_rank(left.kind)
                .cmp(&kind_rank(right.kind))
                .then_with(|| {
                    left.name
                        .to_ascii_lowercase()
                        .cmp(&right.name.to_ascii_lowercase())
                })
                .then_with(|| left.name.cmp(&right.name))
        });

        PurgeCandidateList {
            revision: drawing.revision().0,
            candidates,
        }
    }
}

/// Category order matches the dialog tree order: blocks, dimension styles,
/// groups, layers, linetypes, materials, multileader styles, text styles.
fn kind_rank(kind: &str) -> u8 {
    match kind {
        "block" => 0,
        "dimstyle" => 1,
        "group" => 2,
        "layer" => 3,
        "linetype" => 4,
        "material" => 5,
        "mleaderstyle" => 6,
        "style" => 7,
        _ => 8,
    }
}

/// The layer delete rules, repeated from `cad-db`'s `delete_layer` predicate so
/// the dialog and `DELETELAYER`/`PURGE` agree on what is in use.
fn layer_refusal(drawing: &cad_db::DrawingDatabase, id: LayerId, name: &str) -> Option<String> {
    if name == cad_db::DEFAULT_LAYER_NAME {
        return Some("layer.default_undeletable".to_string());
    }
    let referencing = drawing
        .entities()
        .filter(|entity| entity.layer == id)
        .count();
    if referencing > 0 {
        Some("layer.in_use".to_string())
    } else {
        None
    }
}

/// Turn a database eligibility refusal into its stable code prefix.
fn refusal_code(result: CadResult<()>) -> Option<String> {
    let error = result.err()?;
    let text = match &error {
        CadError::InvalidInput(message) | CadError::Unsupported(message) => message.as_str(),
        other => return Some(format!("{other:?}")),
    };
    let code = text.split(':').next().unwrap_or(text).trim();
    Some(if code.is_empty() {
        "purge.unknown_refusal".to_string()
    } else {
        code.to_string()
    })
}

/// The text-style delete rules: the database predicate owns `Standard` and the
/// in-use references; the session's current text style stays.
fn ensure_text_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: cad_domain::StyleId,
    current: &str,
) -> CadResult<()> {
    drawing.ensure_style_deletable(id)?;
    let row = drawing.style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "style.unknown_id: this drawing has no text style with id {}",
            id.0
        ))
    })?;
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "style.current_undeletable: text style '{}' ({}) is the session's current text \
             style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// The DIMSTYLE delete rules: `Standard` stays, a referenced style stays, and
/// the session's current style stays.
fn ensure_dim_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: DimStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.dim_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "dimstyle.unknown_id: this drawing has no dimension style with id {}",
            id.0
        ))
    })?;
    if row.name == cad_db::DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.standard_undeletable: dimension style '{}' is the style dimension \
             creation resolves and cannot be deleted",
            cad_db::DEFAULT_DIM_STYLE_NAME
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::Dimension(dimension) => {
                dimension.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        })
        .count();
    if referencing > 0 {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.in_use: dimension style '{}' ({}) is still referenced by {referencing} \
             dimension(s); retarget or delete them first",
            row.name, id.0
        )));
    }
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "dimstyle.current_undeletable: dimension style '{}' ({}) is the session's current \
             dimension style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// The MLEADERSTYLE delete rules: `Standard` stays, a referenced style stays,
/// and the session's current style stays.
fn ensure_mleader_style_deletable(
    drawing: &cad_db::DrawingDatabase,
    id: MLeaderStyleId,
    current: &str,
) -> CadResult<()> {
    let row = drawing.mleader_style(id).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "mleaderstyle.unknown_id: this drawing has no multileader style with id {}",
            id.0
        ))
    })?;
    if row.name == cad_db::DEFAULT_DIM_STYLE_NAME {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.standard_undeletable: multileader style '{}' is the style MLEADER \
             creation resolves and cannot be deleted",
            cad_db::DEFAULT_DIM_STYLE_NAME
        )));
    }
    let referencing = drawing
        .entities()
        .filter(|entity| match &entity.geometry {
            cad_domain::SemanticGeometry::MultiLeader(leader) => {
                leader.style_name().eq_ignore_ascii_case(row.name.trim())
            }
            _ => false,
        })
        .count();
    if referencing > 0 {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.in_use: multileader style '{}' ({}) is still referenced by \
             {referencing} multileader(s); retarget or delete them first",
            row.name, id.0
        )));
    }
    if current.trim().eq_ignore_ascii_case(row.name.trim()) {
        return Err(CadError::InvalidInput(format!(
            "mleaderstyle.current_undeletable: multileader style '{}' ({}) is the session's \
             current multileader style and cannot be deleted",
            row.name, id.0
        )));
    }
    Ok(())
}

/// A material row is purgeable only while no entity or face paint names it.
fn ensure_material_deletable(
    drawing: &cad_db::DrawingDatabase,
    seq: cad_domain::material::MaterialSeq,
) -> CadResult<()> {
    let materials = drawing.materials();
    let Some(row) = materials.get(seq) else {
        return Err(CadError::InvalidInput(format!(
            "material.unknown: this drawing has no material with sequence {}",
            seq.0
        )));
    };
    let entity_refs = materials
        .assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    let face_refs = materials
        .face_assignments()
        .values()
        .filter(|assigned| **assigned == seq)
        .count();
    if entity_refs + face_refs > 0 {
        return Err(CadError::InvalidInput(format!(
            "material.in_use: material '{}' ({}) is still painted on {entity_refs} object(s) \
             and {face_refs} face(s); unpaint them first",
            row.name, seq.0
        )));
    }
    Ok(())
}
