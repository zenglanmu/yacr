//! The purge-candidate host read's wire row: `cad_purge_candidates` /
//! `kind: "purgeCandidates"`.
//!
//! The Purge dialog needs the open drawing's **named objects** in the eight
//! categories this build can really purge: block definitions, dimension styles,
//! empty groups, layers, linetypes, document materials, multileader styles and
//! text styles. Each row carries the exact stored name, whether the host can
//! remove it now (the same layer-delete rules and eligibility predicates `PURGE`
//! itself uses) and the stable refusal code when it cannot (`layer.in_use`,
//! `style.standard_undeletable`, `style.current_undeletable`, `material.in_use`,
//! `group.in_use`, …).
//!
//! The seven other dialog categories are **not** modelled by this read and are
//! never fabricated: a candidate row exists only for a real row of the eight
//! tables. Unnamed block rows are excluded because they are not addressable by
//! name. Removing an object is not this read: the dialog dispatches the existing
//! `PURGE <KIND> [<name>...]` command path, and the host remains the authority
//! for every refusal.
//!
//! A carrier with no seam answers [`PURGE_CANDIDATES_UNSUPPORTED`] instead of an
//! empty list that would read as "this drawing has nothing to purge".

use serde::{Deserialize, Serialize};

/// The wire spelling of the purge-candidate request kind.
pub const PURGE_CANDIDATES_KIND: &str = "purgeCandidates";

/// Stable refusal for a carrier with no purge-candidate lane.
pub const PURGE_CANDIDATES_UNSUPPORTED: &str = "unsupported-runtime: purgeCandidates";

/// The eight named-object categories the host can inspect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PurgeCandidateKind {
    Layer,
    Block,
    Style,
    Linetype,
    Group,
    #[serde(rename = "dimstyle")]
    DimStyle,
    #[serde(rename = "mleaderstyle")]
    MLeaderStyle,
    Material,
}

impl PurgeCandidateKind {
    fn from_host(kind: &str) -> Option<Self> {
        match kind {
            "layer" => Some(Self::Layer),
            "block" => Some(Self::Block),
            "style" => Some(Self::Style),
            "linetype" => Some(Self::Linetype),
            "group" => Some(Self::Group),
            "dimstyle" => Some(Self::DimStyle),
            "mleaderstyle" => Some(Self::MLeaderStyle),
            "material" => Some(Self::Material),
            _ => None,
        }
    }
}

/// One named object the Purge dialog can inspect.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeCandidateRow {
    /// The category of the row.
    pub kind: PurgeCandidateKind,
    /// The stored (exact) name of the row.
    pub name: String,
    /// Whether `PURGE <KIND> <name>` can remove this row right now.
    pub purgeable: bool,
    /// Stable refusal code when the row cannot be purged, omitted when it can.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// Every candidate row plus the drawing revision it was read at.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeCandidatesResponse {
    /// The drawing revision the rows were read from (`0` with no document).
    pub revision: u64,
    /// Candidate rows in the host's stable order (category, then name).
    pub candidates: Vec<PurgeCandidateRow>,
}

impl PurgeCandidatesResponse {
    /// Project the host's read onto the wire rows.
    pub fn from_host(list: cad_host::PurgeCandidateList) -> Self {
        PurgeCandidatesResponse {
            revision: list.revision,
            candidates: list
                .candidates
                .into_iter()
                .filter_map(|row| {
                    let kind = PurgeCandidateKind::from_host(row.kind)?;
                    Some(PurgeCandidateRow {
                        kind,
                        name: row.name,
                        purgeable: row.purgeable,
                        reason: row.reason,
                    })
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_host::{PurgeCandidateList, PurgeCandidateSummary};

    #[test]
    fn the_wire_row_keeps_kind_name_purgeable_and_reason() {
        let wire = PurgeCandidatesResponse::from_host(PurgeCandidateList {
            revision: 7,
            candidates: vec![
                PurgeCandidateSummary {
                    kind: "block",
                    name: "UNUSED".into(),
                    purgeable: true,
                    reason: None,
                },
                PurgeCandidateSummary {
                    kind: "layer",
                    name: "WALLS".into(),
                    purgeable: false,
                    reason: Some("layer.in_use".into()),
                },
                PurgeCandidateSummary {
                    kind: "dimstyle",
                    name: "ISO".into(),
                    purgeable: true,
                    reason: None,
                },
                PurgeCandidateSummary {
                    kind: "mleaderstyle",
                    name: "Standard".into(),
                    purgeable: false,
                    reason: Some("mleaderstyle.standard_undeletable".into()),
                },
                PurgeCandidateSummary {
                    kind: "material",
                    name: "Blue".into(),
                    purgeable: true,
                    reason: None,
                },
                PurgeCandidateSummary {
                    kind: "group",
                    name: "EMPTY_GROUP".into(),
                    purgeable: true,
                    reason: None,
                },
                PurgeCandidateSummary {
                    kind: "style",
                    name: "NOTES".into(),
                    purgeable: false,
                    reason: Some("style.current_undeletable".into()),
                },
            ],
        });
        assert_eq!(
            serde_json::to_value(&wire).unwrap(),
            serde_json::json!({
                "revision": 7,
                "candidates": [
                    { "kind": "block", "name": "UNUSED", "purgeable": true },
                    { "kind": "layer", "name": "WALLS", "purgeable": false, "reason": "layer.in_use" },
                    { "kind": "dimstyle", "name": "ISO", "purgeable": true },
                    {
                        "kind": "mleaderstyle",
                        "name": "Standard",
                        "purgeable": false,
                        "reason": "mleaderstyle.standard_undeletable"
                    },
                    { "kind": "material", "name": "Blue", "purgeable": true },
                    { "kind": "group", "name": "EMPTY_GROUP", "purgeable": true },
                    {
                        "kind": "style",
                        "name": "NOTES",
                        "purgeable": false,
                        "reason": "style.current_undeletable"
                    }
                ]
            })
        );
        let decoded: PurgeCandidatesResponse =
            serde_json::from_value(serde_json::to_value(&wire).unwrap()).unwrap();
        assert_eq!(decoded, wire);
    }

    #[test]
    fn an_unknown_host_kind_is_dropped_not_invented() {
        let wire = PurgeCandidatesResponse::from_host(PurgeCandidateList {
            revision: 1,
            candidates: vec![PurgeCandidateSummary {
                kind: "table",
                name: "EMPTY".into(),
                purgeable: true,
                reason: None,
            }],
        });
        assert!(wire.candidates.is_empty());
    }
}
