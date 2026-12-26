//! `SKETCHFILLET <radius>`: round one corner of two model-space LINEs.
//!
//! The command reads the current selection (exactly two top-level model-space
//! LINE entities, no block-instance path and no sub-element), resolves their
//! corner `P`, trims (or extends) both lines to the tangent points `T_A`/`T_B`
//! and inserts one `AcDbArc` on the first line's layer in model space. Two
//! lines that share an endpoint use that endpoint as the corner; two lines
//! without a shared endpoint use the intersection of their infinite 2D lines,
//! in which case the endpoint of each line nearer to `P` is replaced (so the
//! line may be extended or trimmed). All geometry is resolved before the first
//! write; a refusal changes nothing and records no undo entry. The accepted
//! edit is one transaction and one undo step.
//!
//! Stable refusal codes:
//!
//! * `sketchfillet.selection` — the selection is not exactly two distinct,
//!   top-level model-space LINEs of this document (missing/stale entities,
//!   sub-elements, block-instance members, other geometry kinds and a repeated
//!   entity all share this code);
//! * `sketchfillet.radius` — the payload radius is not finite and `> 0`;
//! * `sketchfillet.layer` — the two lines are on different layers;
//! * `sketchfillet.plane` — the four endpoints are not on one XY-parallel plane
//!   (all z equal within 1e-9);
//! * `sketchfillet.parallel` — the two lines' infinite supporting lines are
//!   parallel and distinct (or their intersection is not finite); they never
//!   meet at a corner;
//! * `sketchfillet.crossing` — the intersection lies strictly inside at least
//!   one segment (a crossing or a T-junction); the corner to fillet is
//!   ambiguous;
//! * `sketchfillet.collinear` — the supporting lines coincide, or the two arms
//!   have no corner angle (parallel/collinear around a shared endpoint, or a
//!   degenerate arm);
//! * `sketchfillet.too_large` — the requested radius needs a tangent length
//!   `t >= |far-P|` on either line (the tangent point would pass the kept
//!   endpoint; for a shared endpoint `far` is the other endpoint, exactly the
//!   previous `min(|A-P|, |B-P|)` bound).
//!
//! The new ARC uses `normal = +Z`, `start = atan2(T_A - O)` and the signed
//! shortest angular difference from `T_A` to `T_B` as `sweep` (equal to
//! `±(π - θ)`), so it always connects the two tangent points inside the corner.
//! A mixed-layer pair is refused rather than guessing which layer owns the arc.

#![allow(unused_imports, unused_macros)]
use super::*;

#[path = "sketch_corner.rs"]
pub(super) mod sketch_corner;

use sketch_corner::{resolve_corner, CornerRefusal};

const SKETCH_FILLET_TOL: f64 = 1e-9;

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn selection_error(detail: impl std::fmt::Display) -> CadError {
    invalid(
        "sketchfillet.selection",
        format!("select exactly two connected model-space lines ({detail})"),
    )
}

/// Wrap an angle to `(-π, π]`.
fn wrap_pi(mut angle: f64) -> f64 {
    let two_pi = std::f64::consts::TAU;
    angle %= two_pi;
    if angle > std::f64::consts::PI {
        angle -= two_pi;
    } else if angle <= -std::f64::consts::PI {
        angle += two_pi;
    }
    angle
}

impl Application {
    /// `SKETCHFILLET <radius>`: round the corner of two selected LINEs.
    pub(crate) fn sketch_fillet(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::SketchFillet(radius) = &command.payload else {
            return Err(invalid(
                "sketchfillet.payload",
                "SKETCHFILLET needs a SketchFillet(radius) payload",
            ));
        };
        let radius = *radius;
        if !radius.is_finite() || radius <= 0.0 {
            return Err(invalid(
                "sketchfillet.radius",
                format!("radius must be finite and > 0, got {radius}"),
            ));
        }

        let document_id = command.document;
        let references = session.selection.refs().to_vec();
        if references.len() != 2 {
            return Err(selection_error(format!(
                "expected 2 selected lines, got {}",
                references.len()
            )));
        }
        for reference in &references {
            if reference.document != document_id {
                return Err(selection_error(
                    "a selection reference belongs to another document",
                ));
            }
            if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
                return Err(selection_error(format!(
                    "entity {} is a block-instance member or a sub-element",
                    reference.entity.0
                )));
            }
        }
        if references[0].entity == references[1].entity {
            return Err(selection_error("the same entity was selected twice"));
        }

        let drawing_before = self
            .workspace
            .documents
            .get(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .clone();
        let first_id = references[0].entity;
        let second_id = references[1].entity;
        let first_before = drawing_before
            .entity(first_id)
            .cloned()
            .ok_or_else(|| selection_error(format!("entity {} does not exist", first_id.0)))?;
        let second_before = drawing_before
            .entity(second_id)
            .cloned()
            .ok_or_else(|| selection_error(format!("entity {} does not exist", second_id.0)))?;
        for entity in [&first_before, &second_before] {
            if entity.space != SpaceId::Model {
                return Err(selection_error(format!(
                    "entity {} is not in top-level model space",
                    entity.id.0
                )));
            }
            if !matches!(entity.geometry, SemanticGeometry::Line { .. }) {
                return Err(selection_error(format!(
                    "entity {} is {}, not a LINE",
                    entity.id.0, entity.object.type_key
                )));
            }
        }
        if first_before.layer != second_before.layer {
            return Err(invalid(
                "sketchfillet.layer",
                "both selected lines must be on the same layer",
            ));
        }

        let (a_start, a_end) = match &first_before.geometry {
            SemanticGeometry::Line { start, end } => (*start, *end),
            _ => unreachable!("checked above"),
        };
        let (b_start, b_end) = match &second_before.geometry {
            SemanticGeometry::Line { start, end } => (*start, *end),
            _ => unreachable!("checked above"),
        };
        if !is_finite_point(a_start)
            || !is_finite_point(a_end)
            || !is_finite_point(b_start)
            || !is_finite_point(b_end)
        {
            return Err(selection_error(
                "the selected lines have non-finite endpoints",
            ));
        }
        let z0 = a_start.z;
        if (a_end.z - z0).abs() > SKETCH_FILLET_TOL
            || (b_start.z - z0).abs() > SKETCH_FILLET_TOL
            || (b_end.z - z0).abs() > SKETCH_FILLET_TOL
        {
            return Err(invalid(
                "sketchfillet.plane",
                "both lines must lie in one XY-parallel plane",
            ));
        }
        let geometry = match resolve_corner((a_start, a_end), (b_start, b_end)) {
            Ok(geometry) => geometry,
            Err(CornerRefusal::Degenerate) => {
                return Err(invalid(
                    "sketchfillet.collinear",
                    "a line endpoint coincides with the corner; no angle is defined",
                ));
            }
            Err(CornerRefusal::Collinear) => {
                return Err(invalid(
                    "sketchfillet.collinear",
                    "the two lines are parallel or collinear; there is no corner to round",
                ));
            }
            Err(CornerRefusal::Parallel) => {
                return Err(invalid(
                    "sketchfillet.parallel",
                    "the two lines are parallel and never meet; there is no corner to round",
                ));
            }
            Err(CornerRefusal::Crossing) => {
                return Err(invalid(
                    "sketchfillet.crossing",
                    "the two lines cross; the corner to fillet is ambiguous",
                ));
            }
        };
        let corner = geometry.corner;
        let dir_a = geometry.dir_a;
        let dir_b = geometry.dir_b;
        let theta = geometry.theta;
        let arm_a = geometry.arm_a;
        let arm_b = geometry.arm_b;
        let half = theta * 0.5;
        let tangent_length = radius / half.tan();
        let min_arm = arm_a.min(arm_b);
        if !tangent_length.is_finite() || tangent_length >= min_arm - 1e-12 * (1.0 + min_arm) {
            return Err(invalid(
                "sketchfillet.too_large",
                format!(
                    "radius {radius} needs tangent length {tangent_length} but the shorter \
                     arm is only {min_arm}"
                ),
            ));
        }
        let tangent_a = Point3 {
            x: corner.x + dir_a.0 * tangent_length,
            y: corner.y + dir_a.1 * tangent_length,
            z: corner.z,
        };
        let tangent_b = Point3 {
            x: corner.x + dir_b.0 * tangent_length,
            y: corner.y + dir_b.1 * tangent_length,
            z: corner.z,
        };
        let sum = (dir_a.0 + dir_b.0, dir_a.1 + dir_b.1);
        let sum_len = sum.0.hypot(sum.1);
        if !sum_len.is_finite() || sum_len <= 1e-12 {
            return Err(invalid(
                "sketchfillet.collinear",
                "the internal bisector is undefined",
            ));
        }
        let center_distance = radius / half.sin();
        let center = Point3 {
            x: corner.x + sum.0 / sum_len * center_distance,
            y: corner.y + sum.1 / sum_len * center_distance,
            z: corner.z,
        };
        let start = (tangent_a.y - center.y).atan2(tangent_a.x - center.x);
        let end = (tangent_b.y - center.y).atan2(tangent_b.x - center.x);
        let sweep = wrap_pi(end - start);

        let trim_a_start = geometry.trim_a_start;
        let trim_b_start = geometry.trim_b_start;
        let first_after = DbEntity {
            geometry: SemanticGeometry::Line {
                start: if trim_a_start { tangent_a } else { a_start },
                end: if trim_a_start { a_end } else { tangent_a },
            },
            ..first_before.clone()
        };
        let second_after = DbEntity {
            geometry: SemanticGeometry::Line {
                start: if trim_b_start { tangent_b } else { b_start },
                end: if trim_b_start { b_end } else { tangent_b },
            },
            ..second_before.clone()
        };

        let mut candidate = drawing_before.as_ref().clone();
        let draw_order = candidate
            .model_space()
            .iter()
            .map(|entity| entity.draw_order)
            .max()
            .map(|max| max.saturating_add(1))
            .unwrap_or(0);
        let arc_id = candidate.allocate_entity_id();
        let arc_entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(arc_id.0),
                type_key: "AcDbArc".to_string(),
                revision: Revision(0),
                source_handle: None,
            },
            id: arc_id,
            layer: first_before.layer,
            space: SpaceId::Model,
            geometry: SemanticGeometry::Arc {
                center,
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius,
                start,
                sweep,
            },
            draw_order,
        };
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = candidate.begin_drawing_transaction("sketch fillet", transaction)?;
            staged.update_entity(first_after)?;
            staged.update_entity(second_after)?;
            staged.insert_entity(arc_entity.clone())?;
            staged.commit()?
        };
        let stored_first = candidate.entity(first_id).cloned().ok_or_else(|| {
            CadError::Invariant("sketch fillet first line vanished after commit".into())
        })?;
        let stored_second = candidate.entity(second_id).cloned().ok_or_else(|| {
            CadError::Invariant("sketch fillet second line vanished after commit".into())
        })?;
        let patches = vec![
            drawing_patch(first_id, Some(first_before), Some(stored_first)),
            drawing_patch(second_id, Some(second_before), Some(stored_second)),
            drawing_patch(arc_id, None, Some(arc_entity)),
        ];
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "sketch fillet".to_string(),
                patches,
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: vec![
                ObjectId(first_id.0),
                ObjectId(second_id.0),
                ObjectId(arc_id.0),
            ],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "drawing.sketch_fillet".into(),
                message: "rounded the corner of two connected lines".into(),
            }],
            measurement: None,
            point_report: None,
        })
    }
}
