//! The mechanical domain's FeatureManager tree read (ADR-0053 mechanical stage).
//!
//! The mechanical profile's left tray is a SolidWorks-style FeatureManager
//! design tree. The tree is a **projection of the document**, never a second
//! model: the authority stays in `cad-db`
//!
//! * the session's **applied feature history** — one row per successful
//!   `EXTRUDE`/`EXTRUDECUT`/`SHELL`, in command order, with its target body and
//!   inputs. These project as `applied`; a row whose target body is gone (an
//!   undone feature) is filtered, so the tree never shows a dead operation. The
//!   rows persist as `tables/feature-history.json` (minor 38);
//! * `tables/features.json` — the ordered **parametric definitions** attached to
//!   element rows (ADR-0043 P2). This build has the schema half only:
//!   [`cad_db::DrawingDatabase::evaluate_feature`] refuses every operation with
//!   `rel.not_implemented`, so these rows project as `schema_only` rather than
//!   pretending they produced geometry;
//! * the model-space LINE set — one aggregate `sketch` node whose `members` are
//!   exactly those lines (the mechanical part's first sketch; named sketch
//!   features are not modelled yet);
//! * the element rows whose geometry is a [`cad_domain::Body3d`] — the part's
//!   bodies. A row reports its topology token and whether the exact B-rep is
//!   present, which is exactly what the display cache does or does not show.
//!
//! # Read-only and bounded
//!
//! Nothing here writes, evaluates a feature, tessellates a body or copies a
//! B-rep. Rows are ordered the way the reference tree orders them — features in
//! evaluation order first, then bodies by entity id — and the answer is capped at
//! [`MECHANICAL_TREE_MAX_ROWS`]. `total` always counts the whole tree and
//! `truncated` states that the page is short, so a bounded read can never read as
//! "this document has fewer rows".
//!
//! No document is an explicit empty answer (`revision: 0`, `rows: []`,
//! `total: 0`), never an error: the caller asked a real question and "nothing is
//! open" is its real answer.

use cad_db::FeatureOperation;
use cad_domain::{BodyKind, SemanticGeometry, SpaceId};

use crate::HostCore;

/// Most rows one [`MechanicalTree`] answer carries.
///
/// A tree is a navigation surface, not a data export; a document with more rows
/// gets the first page plus `truncated: true` and its real `total`.
pub const MECHANICAL_TREE_MAX_ROWS: usize = 1024;

/// One row of the FeatureManager tree.
#[derive(Debug, Clone, PartialEq)]
pub struct MechanicalTreeRow {
    /// `"sketch"`, `"feature"` or `"body"`.
    pub kind: &'static str,
    /// The element row the node projects (a persistent entity id).
    pub id: u64,
    /// The operation token for a feature, the topology token for a body.
    pub token: String,
    /// `schema_only` (feature), `ready` or `unavailable` (body).
    pub status: &'static str,
    /// Evaluation order; `None` for a body.
    pub order: Option<u32>,
    /// Input count (features), `0` for a body.
    pub inputs: usize,
    /// Bound parameter-slot count on the projecting element.
    pub parameters: usize,
    /// The applied operation's scalar (extrude distance / cut reach / wall),
    /// when the row carries one.
    pub value: Option<f64>,
    /// Model-space LINE ids owned by a `sketch` row; empty for feature/body rows.
    pub members: Vec<u64>,
    /// Whether a `component` row places a mirrored (orientation-reversing)
    /// INSERT instance. Derived from the placement's 3x3 linear determinant
    /// (`det < 0`); always `false` for non-component rows.
    pub mirrored: bool,
}

/// The document's mechanical tree, bounded to the first
/// [`MECHANICAL_TREE_MAX_ROWS`] rows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MechanicalTree {
    /// The revision the rows were read from (`0` with no document).
    pub revision: u64,
    /// The first page of rows, in tree order.
    pub rows: Vec<MechanicalTreeRow>,
    /// The whole tree's row count (not the page length).
    pub total: usize,
    /// Whether `rows` is shorter than `total`.
    pub truncated: bool,
}

/// The persisted topology token of one body.
fn body_token(kind: &BodyKind) -> &'static str {
    match kind {
        BodyKind::Wire => "wire",
        BodyKind::Sheet => "sheet",
        BodyKind::Solid => "solid",
        BodyKind::Unknown => "unknown",
    }
}

/// The feature table's token is already persisted; re-use it so the wire cannot
/// drift from `tables/features.json`.
fn feature_token(operation: FeatureOperation) -> String {
    operation.as_token().to_string()
}

impl HostCore {
    /// The open document's FeatureManager tree, in reference order.
    ///
    /// Runtime content only: the projection reads the current database and
    /// never mutates it, so calling it between edits is always safe.
    pub fn mechanical_tree(&self) -> MechanicalTree {
        let controller = self.controller.borrow();
        let Some(database) = controller.drawing() else {
            return MechanicalTree::default();
        };
        let features = database.features();
        let history = cad_app::live_feature_history(&controller.session, database.as_ref());
        let rollback = &controller.session.feature_rollback;
        let suppressed_targets: std::collections::BTreeSet<u64> = history
            .iter()
            .filter(|row| row.suppressed)
            .map(|row| row.target.0 as u64)
            .collect();
        let body_count = database
            .entities()
            .filter(|entity| {
                matches!(entity.geometry, SemanticGeometry::Body3d(_))
                    && !suppressed_targets.contains(&(entity.id.0 as u64))
            })
            .count();
        let components: Vec<&cad_db::DbEntity> = database
            .entities()
            .filter(|entity| {
                entity.space == SpaceId::Model
                    && matches!(entity.geometry, SemanticGeometry::Insert { .. })
            })
            .take(MECHANICAL_TREE_MAX_ROWS)
            .collect();
        let mates = &controller.session.assembly_mates;
        // The mechanical part's 2D sketch is the model-space LINE/CIRCLE/ARC set.
        // It is one aggregate node (this slice does not model named sketch
        // features): the node's `members` are exactly the entities it projects,
        // so selecting it selects that geometry and never a guessed subset.
        let is_sketch_entity = |entity: &cad_db::DbEntity| {
            matches!(entity.space, SpaceId::Model)
                && matches!(
                    entity.geometry,
                    SemanticGeometry::Line { .. }
                        | SemanticGeometry::Circle { .. }
                        | SemanticGeometry::Arc { .. }
                        | SemanticGeometry::Point(_)
                )
        };
        let sketch_entity_count = database
            .entities()
            .filter(|entity| is_sketch_entity(entity))
            .count();
        // `members` is a selection payload, so it is bounded like the page; the
        // node's `inputs` still reports the true entity count.
        let sketch_entities: Vec<u64> = database
            .entities()
            .filter(|entity| is_sketch_entity(entity))
            .take(MECHANICAL_TREE_MAX_ROWS)
            .map(|entity| entity.id.0 as u64)
            .collect();
        let sketch_count = usize::from(!sketch_entities.is_empty());
        let weldments = &controller.session.weldment_members;
        let caps = &controller.session.weldment_caps;
        let gussets = &controller.session.weldment_gussets;
        let welds = &controller.session.weldment_welds;
        let symbols = &controller.session.weld_symbols;
        let trims = weldments
            .iter()
            .filter(|member| member.end_trim.is_some())
            .count();
        let cut_rows = cad_app::weldment_cut_rows(weldments, database.as_ref());
        let total = components.len()
            + mates.len()
            + sketch_count
            + features.len()
            + history.len()
            + weldments.len()
            + trims
            + caps.len()
            + gussets.len()
            + welds.len()
            + symbols.len()
            + cut_rows.len()
            + body_count;
        let mut rows = Vec::with_capacity(total.min(MECHANICAL_TREE_MAX_ROWS));
        for entity in &components {
            // A mirrored instance is an orientation-reversing placement: the
            // 3x3 linear part of its INSERT transform has a negative
            // determinant (reflections, including `MIRRORCOMPONENT` copies).
            // Proper rotations and translations keep det = +1; uniform scaling
            // keeps the sign, so `det < 0` still reports the reflection. A
            // non-finite determinant is not reported as mirrored.
            let (name, mirrored) = match &entity.geometry {
                SemanticGeometry::Insert {
                    block, transform, ..
                } => (
                    database
                        .block_name(*block)
                        .filter(|name| !name.trim().is_empty())
                        .unwrap_or("component")
                        .to_string(),
                    transform.determinant() < 0.0,
                ),
                _ => ("component".to_string(), false),
            };
            rows.push(MechanicalTreeRow {
                kind: "component",
                id: entity.id.0 as u64,
                token: name,
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 0,
                value: None,
                members: Vec::new(),
                mirrored,
            });
        }
        for (index, mate) in mates.iter().enumerate() {
            rows.push(MechanicalTreeRow {
                kind: "mate",
                id: index as u64,
                token: mate.kind.token().to_string(),
                status: "ready",
                order: None,
                inputs: mate.components.len(),
                parameters: 0,
                value: None,
                members: mate.components.iter().map(|id| id.0 as u64).collect(),
                mirrored: false,
            });
        }
        if let Some(first) = sketch_entities.first() {
            rows.push(MechanicalTreeRow {
                kind: "sketch",
                id: *first,
                token: "sketch".to_string(),
                status: "ready",
                order: None,
                inputs: sketch_entity_count,
                parameters: controller.session.constraint_relations.len(),
                value: None,
                members: sketch_entities.clone(),
                mirrored: false,
            });
        }
        // Applied part-feature history first: this is the part's real operation
        // stack (EXTRUDE/EXTRUDECUT/SHELL), in the order the commands ran. Rows
        // whose target body is gone (an undone feature) are already filtered.
        for feature in &history {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "feature",
                id: feature.target.0 as u64,
                token: feature.operation.as_token().to_string(),
                status: if rollback
                    .iter()
                    .find(|mark| mark.target == feature.target)
                    .is_some_and(|mark| feature.order > mark.order)
                {
                    "rolled_back"
                } else if feature.suppressed {
                    "suppressed"
                } else {
                    "applied"
                },
                order: Some(feature.order),
                inputs: feature.inputs.len(),
                parameters: usize::from(feature.value.is_some()),
                value: feature.value,
                members: Vec::new(),
                mirrored: false,
            });
        }
        // Parametric definitions in evaluation order: the reference design tree is
        // chronological, and `ordered()` is the table's own total order.
        for feature in features.ordered() {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "feature",
                // The same `u64` id spelling the selection wire already uses;
                // the database mints ids far inside that range.
                id: feature.id.0 as u64,
                token: feature_token(feature.operation),
                status: "schema_only",
                order: Some(feature.order),
                inputs: feature.inputs.len(),
                parameters: feature.parameters.len(),
                value: None,
                members: Vec::new(),
                mirrored: false,
            });
        }
        // Weldment structural members sit between the features and the bodies.
        for member in weldments {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: member.entity.0 as u64,
                token: "structural_member".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 1,
                value: Some(member.size),
                members: vec![member.line.0 as u64],
                mirrored: false,
            });
        }
        for member in weldments {
            let Some(angle) = member.end_trim else {
                continue;
            };
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: member.entity.0 as u64,
                token: "end_trim".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 1,
                value: Some(angle),
                members: vec![member.entity.0 as u64],
                mirrored: false,
            });
        }
        for cap in caps {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: cap.entity.0 as u64,
                token: "end_cap".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 1,
                value: Some(cap.thickness),
                members: vec![cap.member.0 as u64],
                mirrored: false,
            });
        }
        for gusset in gussets {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: gusset.entity.0 as u64,
                token: "gusset".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 2,
                value: Some(gusset.height),
                members: vec![gusset.member_a.0 as u64, gusset.member_b.0 as u64],
                mirrored: false,
            });
        }
        for weld in welds {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: weld.entity.0 as u64,
                token: "weld_bead".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 2,
                value: Some(weld.leg),
                members: vec![weld.member_a.0 as u64, weld.member_b.0 as u64],
                mirrored: false,
            });
        }
        for symbol in symbols {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "weldment",
                id: symbol.member.0 as u64,
                token: "weld_symbol".to_string(),
                status: "ready",
                order: None,
                inputs: 0,
                parameters: 2,
                value: Some(symbol.length),
                members: vec![symbol.member.0 as u64],
                mirrored: false,
            });
        }
        for (index, row) in cut_rows.iter().enumerate() {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            rows.push(MechanicalTreeRow {
                kind: "cutlist",
                id: index as u64,
                token: row.section.clone(),
                status: "ready",
                order: None,
                inputs: row.quantity as usize,
                parameters: 0,
                value: Some(row.length),
                members: Vec::new(),
                mirrored: false,
            });
        }
        // Then the bodies, by entity id. Feature rows above already own their
        // element ids; a body row is a *separate* node (the same element can be
        // both the feature's target and a body), which matches the reference's
        // "feature + body folder" shape without inventing a parent link.
        for entity in database.entities() {
            if rows.len() >= MECHANICAL_TREE_MAX_ROWS {
                break;
            }
            let SemanticGeometry::Body3d(body) = &entity.geometry else {
                continue;
            };
            if suppressed_targets.contains(&(entity.id.0 as u64)) {
                continue;
            }
            let exact = body.is_exact();
            rows.push(MechanicalTreeRow {
                kind: "body",
                id: entity.id.0 as u64,
                token: body_token(&body.kind).to_string(),
                status: if exact { "ready" } else { "unavailable" },
                order: None,
                inputs: 0,
                parameters: database
                    .param_bindings(entity.id)
                    .map(|bindings| bindings.len())
                    .unwrap_or(0),
                value: None,
                members: Vec::new(),
                mirrored: false,
            });
        }
        MechanicalTree {
            revision: database.revision().0,
            total,
            truncated: total > rows.len(),
            rows,
        }
    }
}
