#![allow(unused_imports, unused_macros)]
use super::*;

/// The similarity tolerance for the uniform-scale INSERT check: the same
/// judgement the transform surface uses (`cad_db::transform::SIMILARITY_TOLERANCE`).
pub(crate) const INSERT_SIMILARITY_TOLERANCE: f64 = 1e-9;
/// Below this a polyline bulge is a straight segment (the tessellator's rule).
pub(crate) const STRAIGHT_BULGE: f64 = 1e-12;
/// One child entity produced by a decomposition, before it is given a fresh id.
pub(crate) struct Produced {
    pub(crate) layer: LayerId,
    pub(crate) space: SpaceId,
    pub(crate) type_key: String,
    pub(crate) geometry: SemanticGeometry,
    /// The draw order the child must inherit, when the source kind prescribes
    /// one (`DIMENSION`/`MULTILEADER` display children keep their source's
    /// order); otherwise the command allocates a fresh ascending order.
    pub(crate) draw_order: Option<i64>,
    /// The block member's own display attributes, captured for XPLODE's
    /// `Inherit from parent block` option. `None` for children of a polyline,
    /// compound or display decomposition (they have no block-member display).
    pub(crate) display: Option<EntityRenderAttributes>,
    /// The containing block reference's layer and display attributes, captured
    /// for XPLODE's `Inherit` rule (layer `0` + `ByBlock` resolve against the
    /// reference being exploded).
    pub(crate) parent_layer: Option<LayerId>,
    pub(crate) parent_display: Option<EntityRenderAttributes>,
}
impl Application {
    /// EXPLODE the current selection into its decomposed children (ADR 0016
    /// decision G).
    ///
    /// The selection is decomposed **before any write**; a refusal (an empty
    /// selection, a non-decomposable kind, an untransformable child, an
    /// image/mask policy refusal or a non-uniform INSERT) changes nothing. On
    /// success the sources are deleted and every child is inserted in **one
    /// transaction with one undo step**.
    pub(crate) fn explode_entities(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(CadError::InvalidInput(
                "ExplodeEntities takes no payload".into(),
            ));
        }
        let refs = session.selection.refs().to_vec();
        if refs.is_empty() {
            return Err(CadError::InvalidInput(
                "EXPLODE needs a non-empty selection".into(),
            ));
        }
        let document_id = command.document;
        let document = self
            .workspace
            .documents
            .get_mut(&document_id)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        let mut candidate = document.drawing.as_ref().clone();
        let drawing = &mut candidate;

        let (sources, mut diagnostics) = Self::resolve_selection(
            drawing,
            document_id,
            &refs,
            "explode",
            "ExplodeEntities",
            // The action slot only reaches the pre-existing sub-element/instance
            // diagnostic templates, so it stays ASCII (the ADR fence forbids new
            // CJK literals on the Rust side).
            "explode",
            false,
        )?;

        // Capture the display state the delete will prune, so undo restores it.
        let display_states: Vec<_> = sources
            .iter()
            .map(|source| drawing.entity_display_state(source.id))
            .collect();

        // Decompose the whole selection before any write: EXPLODE is
        // all-or-nothing, so a single non-decomposable source fails the command
        // rather than being silently dropped.
        // `EXPLMODE` (AutoCAD's non-uniformly scaled block switch) is session
        // state read here, not a silent constant: `false` refuses every
        // non-uniform INSERT before any write.
        let explode_mode = session.explode_mode();
        let mut produced: Vec<Produced> = Vec::new();
        for source in &sources {
            explode_source(drawing, source, explode_mode, &mut produced)?;
        }
        if produced.is_empty() {
            return Err(CadError::InvalidInput(
                "EXPLODE produced no geometry from the selection".into(),
            ));
        }

        // Fresh ids and draw orders for every child.
        let base_order = next_explode_draw_order(drawing);
        let mut children: Vec<(EntityId, DbEntity)> = Vec::with_capacity(produced.len());
        for (index, child) in produced.into_iter().enumerate() {
            let new_id = drawing.allocate_entity_id();
            let entity = DbEntity {
                object: cad_db::DbObject {
                    id: ObjectId(new_id.0),
                    type_key: child.type_key,
                    revision: Revision(0),
                    source_handle: None,
                },
                id: new_id,
                layer: child.layer,
                space: child.space,
                geometry: child.geometry,
                draw_order: child.draw_order.unwrap_or(base_order + index as i64),
            };
            children.push((new_id, entity));
        }

        // One transaction: delete every source, insert every child.
        let transaction = next_transaction_id();
        let change_set = {
            let mut staged = drawing.begin_drawing_transaction("explode entities", transaction)?;
            for source in &sources {
                staged.delete_entity(source.id)?;
            }
            for (_, child) in &children {
                staged.insert_entity(child.clone())?;
            }
            staged.commit()?
        };

        // Delete patches (with the pruned display state) for the sources plus
        // insert patches for the children, so undo/redo restore both sides.
        let mut patches: Vec<DrawingPatch> = sources
            .iter()
            .zip(display_states)
            .map(|(source, state)| drawing_patch_deleted(source.id, source.clone(), state))
            .collect();
        patches.extend(
            children
                .iter()
                .map(|(id, child)| drawing_patch(*id, None, Some(child.clone()))),
        );

        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "explode entities".into(),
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

        diagnostics.push(Diagnostic {
            object: None,
            code: "drawing.explode".into(),
            message: format!(
                "EXPLODE: {} entities produced from {} sources (sources deleted)",
                children.len(),
                sources.len()
            ),
        });

        Ok(CommandOutcome {
            objects: children.iter().map(|(id, _)| ObjectId(id.0)).collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
/// The next free draw order above every model-space entity (the multi-entity
/// copy shape).
pub(crate) fn next_explode_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}
/// Decompose one selected entity (one level), appending its children to `out`.
pub(crate) fn explode_source(
    drawing: &DrawingDatabase,
    source: &DbEntity,
    explode_mode: bool,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    match &source.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => explode_polyline(source, points, bulges, *closed, out),
        SemanticGeometry::Insert {
            block, transform, ..
        } => explode_insert(drawing, source, *block, transform, explode_mode, out),
        SemanticGeometry::Compound(children) => explode_compound(source, children, out),
        SemanticGeometry::Image { .. } => Err(policy_refusal("IMAGE")),
        SemanticGeometry::Mask { .. } => Err(policy_refusal("MASK")),
        // A DIMENSION loses its associativity and becomes its derived display
        // children (lines/arcs, arrow meshes and the measurement text), each a
        // real entity on the dimension's layer/space/draw order (ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => explode_dimension(source, dimension, out),
        // A HATCH keeps today's decomposition: its derived display is the
        // boundary loops plus the fill mesh and pattern polylines, exactly the
        // children the old `Compound` produced (ADR 0018 E). The `type_key`
        // guard still refuses it inside a block.
        SemanticGeometry::Hatch(hatch) => {
            refuse_compound_type_key(source)?;
            for child in hatch.display() {
                push_produced(source.layer, source.space.clone(), child.clone(), out)?;
            }
            Ok(())
        }
        // A MULTILEADER becomes its derived display: leader paths (their
        // straight segments as LINEs, a spline path as the SPLINE it already
        // is), arrowhead triangle meshes, doglegs and the annotation text as
        // MTEXT. Parts this build cannot represent are named refusals.
        SemanticGeometry::MultiLeader(leader) => explode_multileader(source, leader, out),
        // A real TABLE has no explosion model in this build: its display is a
        // derived grid, not a set of source entities. Refuse by name instead of
        // silently flattening it.
        SemanticGeometry::Table(_) => Err(CadError::Unsupported(
            "EXPLODE refuses AcDbTable: no table explosion model is implemented".into(),
        )),
        other => Err(CadError::Unsupported(format!(
            "EXPLODE cannot explode {}: only LWPOLYLINE, INSERT and Compound are \
             decomposable",
            geometry_kind(other)
        ))),
    }
}
/// Explode a polyline into one LINE per straight segment and one ARC per bulge
/// segment (ADR 0016 decision G).
///
/// The closing segment of a closed polyline is produced too. A bulge segment
/// whose chord or plane is degenerate (so no in-plane arc exists) is an explicit
/// refusal, never a silently straightened segment. The polyline **width is not
/// modelled**, so nothing is discarded here.
pub(crate) fn explode_polyline(
    source: &DbEntity,
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    for geometry in polyline_segments(points, bulges, closed)? {
        push_produced(source.layer, source.space.clone(), geometry, out)?;
    }
    Ok(())
}
/// One LINE per straight segment and one ARC per bulge segment (in segment
/// order, including the closing segment of a closed polyline).
///
/// A bulge segment whose chord or plane is degenerate (so no in-plane arc
/// exists) is an explicit refusal, never a silently straightened segment. The
/// polyline **width is not modelled**, so nothing is discarded here.
pub(crate) fn polyline_segments(
    points: &[Point3],
    bulges: &[f64],
    closed: bool,
) -> CadResult<Vec<SemanticGeometry>> {
    if points.len() < 2 {
        return Err(CadError::InvalidInput(
            "EXPLODE cannot explode a polyline with fewer than two vertices".into(),
        ));
    }
    // The bulge arcs lie in the polyline's own plane; reuse the tessellator's
    // normal so the recovered arc is exactly the drawn arc.
    let plane_normal = cad_geometry::polyline_plane_normal(points);
    let count = points.len();
    let segments = if closed { count } else { count - 1 };
    let mut out = Vec::with_capacity(segments);
    for index in 0..segments {
        let a = points[index];
        let b = points[(index + 1) % count];
        let bulge = bulges.get(index).copied().unwrap_or(0.0);
        let geometry = if bulge.abs() <= STRAIGHT_BULGE {
            SemanticGeometry::Line { start: a, end: b }
        } else {
            cad_geometry::bulge_arc_geometry(a, b, bulge, plane_normal).ok_or_else(|| {
                CadError::InvalidInput(format!(
                    "EXPLODE cannot recover the arc of polyline bulge segment {index} \
                     (degenerate chord or plane)"
                ))
            })?
        };
        out.push(geometry);
    }
    Ok(out)
}
