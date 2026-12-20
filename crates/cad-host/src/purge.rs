//! The Purge dialog's candidate read: the four real named-object categories the
//! host can inspect — layers, block definitions, text styles and linetypes.
//!
//! Every row is a real table entry from the open drawing. `purgeable` is the
//! database's own answer: layers follow the layer delete rules (the default layer
//! and any layer referenced by an entity are refused), blocks/styles/linetypes
//! ask the same `ensure_*_deletable` predicates `PURGE` itself uses, so the
//! dialog and the command can never disagree about what is "in use". A refused
//! row carries the stable reason code prefix (`layer.in_use`,
//! `style.standard_undeletable`, …) so the dialog can show why.
//!
//! Unnamed block rows (import-only, not addressable by name) are not candidates.
//! The eleven other object types the dialog lists are not modelled here and are
//! never invented: this read answers exactly the four categories above, in a
//! stable order (category rank, then name). No document answers an empty list
//! with `revision: 0`; a carrier with no seam still answers the kind's own
//! refusal at the wire layer.

use cad_domain::{CadError, CadResult, LayerId};

use super::HostCore;

/// One named object the Purge dialog can inspect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurgeCandidateSummary {
    /// The wire category spelling: `"layer"`, `"block"`, `"style"` or `"linetype"`.
    pub kind: &'static str,
    /// The stored (exact) name of the row.
    pub name: String,
    /// Whether `PURGE <KIND> <name>` can remove this row right now.
    pub purgeable: bool,
    /// Stable refusal code (the `code:` prefix of the database refusal) when the
    /// row cannot be purged; `None` for a purgeable row.
    pub reason: Option<String>,
}

/// All four categories' candidates plus the drawing revision they were read at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurgeCandidateList {
    /// The drawing revision the rows were read from (`0` with no document).
    pub revision: u64,
    /// Every named row of the four categories, in stable order.
    pub candidates: Vec<PurgeCandidateSummary>,
}

impl HostCore {
    /// The open drawing's purge candidates across the four real categories.
    ///
    /// Read-only: nothing here writes, bumps a revision or records history.
    pub fn purge_candidates(&self) -> PurgeCandidateList {
        let controller = self.controller.borrow();
        let Some(drawing) = controller.drawing() else {
            return PurgeCandidateList::default();
        };
        let mut candidates = Vec::new();

        for layer in drawing.layers() {
            let reason = layer_refusal(&drawing, layer.id, &layer.name);
            candidates.push(PurgeCandidateSummary {
                kind: "layer",
                name: layer.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for (id, metadata) in drawing.block_metadata_entries() {
            let reason = refusal_code(drawing.ensure_block_deletable(id));
            candidates.push(PurgeCandidateSummary {
                kind: "block",
                name: metadata.name.clone(),
                purgeable: reason.is_none(),
                reason,
            });
        }

        for style in drawing.styles() {
            let reason = refusal_code(drawing.ensure_style_deletable(style.id));
            candidates.push(PurgeCandidateSummary {
                kind: "style",
                name: style.name.clone(),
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

/// Category order matches the dialog tree order: blocks, layers, linetypes, text styles.
fn kind_rank(kind: &str) -> u8 {
    match kind {
        "block" => 0,
        "layer" => 1,
        "linetype" => 2,
        "style" => 3,
        _ => 4,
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
