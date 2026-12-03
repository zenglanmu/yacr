//! `MAKE2D`: a static 2D projection of the model with hidden-line removal.
//!
//! The command is domain-neutral on purpose: it reads only `cad-db` model-space
//! geometry, so the concept, mechanical and BIM profiles all reach the same
//! implementation through one [`CommandId`]. It writes ordinary flat `Polyline`
//! rows to model space, which means the result is saved in the `.ymodel`,
//! undoable as one step and usable by every carrier without a second format.
//!
//! # What it does
//!
//! * orthographic projection along `TOP`, `BOTTOM`, `FRONT`, `BACK`, `RIGHT` or
//!   `LEFT`;
//! * optional cut at a world coordinate on the view axis, which removes the
//!   material between the viewer and the cut and writes the section boundary on
//!   its own layer; if no coordinate is given, an active document section plane
//!   aligned with the view is used automatically;
//! * visible and (optionally) hidden lines on separate layers, resolved by a
//!   tessellation-based hidden-line pass over the stored display triangles.
//!
//! # Explicit boundaries
//!
//! This is not an exact B-rep hidden-line algorithm: the occlusion surface is
//! the stored display tessellation, and visibility boundaries are sampled at a
//! bounded paper step. Smooth-surface silhouettes are therefore as accurate as
//! the tessellator that produced the body. `INSERT` block references are not
//! traversed (their model-space triangles are not expanded here); the result is
//! a static copy with no associative update.

mod geom;
mod hlr;
#[cfg(test)]
mod tests;

use crate::app_drawing::next_transaction_id;
use crate::*;

use cad_db::{DbEntity, DbObject, Layer, LayerAttributes, LayerRow};
use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, layer_patch, DrawingPatch, DrawingUndoRecord};

/// One `MAKE2D` request.
#[derive(Debug, Clone, PartialEq)]
pub struct Make2DInput {
    /// `TOP`, `BOTTOM`, `FRONT`, `BACK`, `RIGHT` or `LEFT`.
    pub direction: String,
    /// World coordinate on the view axis; `None` uses an active aligned section
    /// plane, else no cut.
    pub cut: Option<f64>,
    /// Whether the hidden-line layer is written.
    pub hidden: bool,
}

impl Default for Make2DInput {
    fn default() -> Self {
        Make2DInput {
            direction: "TOP".into(),
            cut: None,
            hidden: false,
        }
    }
}

fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}

fn scene_bounds(scene: &geom::Scene) -> Option<([f64; 3], [f64; 3])> {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut include = |point: Point3| {
        if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
            min[0] = min[0].min(point.x);
            min[1] = min[1].min(point.y);
            min[2] = min[2].min(point.z);
            max[0] = max[0].max(point.x);
            max[1] = max[1].max(point.y);
            max[2] = max[2].max(point.z);
        }
    };
    for triangle in &scene.triangles {
        include(triangle[0]);
        include(triangle[1]);
        include(triangle[2]);
    }
    for (a, b) in &scene.edges {
        include(*a);
        include(*b);
    }
    let dx = max[0] - min[0];
    let dy = max[1] - min[1];
    let dz = max[2] - min[2];
    let extent = dx.hypot(dy).hypot(dz);
    (extent.is_finite() && extent > 0.0).then_some((min, max))
}

fn layer_name(drawing: &cad_db::DrawingDatabase, base: &str) -> String {
    if !drawing
        .layers()
        .any(|layer| layer.name.eq_ignore_ascii_case(base))
    {
        return base.to_string();
    }
    for index in 2.. {
        let candidate = format!("{base}_{index}");
        if !drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(&candidate))
        {
            return candidate;
        }
    }
    unreachable!("the numeric layer suffix search is unbounded")
}

fn layer_row(id: LayerId, name: String) -> LayerRow {
    LayerRow {
        layer: Layer {
            id,
            name,
            visible: true,
        },
        attributes: LayerAttributes::default(),
    }
}

fn polyline_entity(
    id: EntityId,
    layer: LayerId,
    points: &[[f64; 2]],
    order: i64,
    axes: &geom::ViewAxes,
    plane: f64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: points
                .iter()
                .map(|point| axes.world_point(*point, plane))
                .collect(),
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        draw_order: order,
    }
}

impl Application {
    /// `MAKE2D [TOP|BOTTOM|FRONT|BACK|RIGHT|LEFT] [CUT <coordinate>]
    /// [VISIBLE|HIDDEN|BOTH]`: write one static 2D projection.
    pub(crate) fn make_2d(
        &mut self,
        _session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Make2D(input) => input.clone(),
            CommandPayload::None => Make2DInput::default(),
            _ => {
                return Err(invalid(
                    "make2d.payload",
                    "MAKE2D takes a Make2D { direction, cut, hidden } payload",
                ))
            }
        };
        let direction = input.direction.trim().to_ascii_uppercase();
        let Some(axes) = geom::ViewAxes::from_direction(&direction) else {
            return Err(invalid(
                "make2d.direction",
                format!(
                    "MAKE2D supports TOP, BOTTOM, FRONT, BACK, RIGHT and LEFT; got {}",
                    input.direction
                ),
            ));
        };
        if input.cut.is_some_and(|cut| !cut.is_finite()) {
            return Err(invalid("make2d.cut", "the cut coordinate must be finite"));
        }
        let document_id = command.document;
        let drawing = self.drawing(document_id)?.clone();
        let mut cut = input.cut;
        let mut notes: Vec<String> = Vec::new();
        if cut.is_none() {
            if let Some(plane) = drawing.section_plane() {
                if plane.active {
                    let view = axes.view_dir();
                    let alignment = plane.normal.x * view[0]
                        + plane.normal.y * view[1]
                        + plane.normal.z * view[2];
                    if alignment > 0.999 {
                        cut = Some(axes.coordinate(plane.origin));
                        notes.push(
                            "the active document section plane supplied the cut coordinate"
                                .to_string(),
                        );
                    } else {
                        notes.push(
                            "the active document section plane is not aligned with this view and was ignored"
                                .to_string(),
                        );
                    }
                }
            }
        }
        let scene = geom::collect(&drawing, &axes);
        if scene.triangles.is_empty() && scene.edges.is_empty() {
            return Err(invalid(
                "make2d.empty",
                "MAKE2D needs model-space display triangles or curves",
            ));
        }
        let Some((min, max)) = scene_bounds(&scene) else {
            return Err(invalid(
                "make2d.empty",
                "MAKE2D found no finite model-space geometry",
            ));
        };
        let extent = (max[0] - min[0])
            .hypot(max[1] - min[1])
            .hypot(max[2] - min[2]);
        let margin = (extent * 0.005).max(1.0e-6);
        // Put the flat result on the section plane when there is a cut, else just
        // outside the model towards the viewer. A drawing on z = 0 would be buried
        // inside a shaded 3D model and look like "nothing happened".
        let output_plane = cut.unwrap_or_else(|| {
            if axes.viewer > 0.0 {
                max[axes.axis] + margin
            } else {
                min[axes.axis] - margin
            }
        });
        let cut_depth = cut.map(|coordinate| axes.cut_depth(coordinate));
        let mut triangles = scene.triangles.clone();
        let mut edge_segments: Vec<(Point3, Point3)> = Vec::new();
        let mut section_segments: Vec<(Point3, Point3)> = Vec::new();
        if let Some(cut_depth) = cut_depth {
            let mut clipped = Vec::with_capacity(triangles.len());
            for triangle in &triangles {
                clipped.extend(geom::clip_triangle(*triangle, &axes, cut_depth));
            }
            section_segments = geom::section_segments(
                &triangles,
                &axes,
                cut_depth,
                (extent * 1.0e-9).max(1.0e-12),
            );
            triangles = clipped;
            for (a, b) in &scene.edges {
                for run in geom::clip_polyline(&[*a, *b], &axes, cut_depth) {
                    for pair in run.windows(2) {
                        edge_segments.push((pair[0], pair[1]));
                    }
                }
            }
        } else {
            edge_segments = scene.edges.clone();
        }
        let lines = hlr::classify(&edge_segments, &axes, &triangles, extent, input.hidden);
        let section: Vec<Vec<[f64; 2]>> = section_segments
            .iter()
            .map(|(a, b)| vec![axes.project(*a), axes.project(*b)])
            .collect();
        if lines.visible.is_empty() && section.is_empty() && lines.hidden.is_empty() {
            return Err(invalid(
                "make2d.empty",
                "the selected view/cut produced no drawable lines",
            ));
        }
        let mut visible = lines.visible;
        visible.extend(section.iter().cloned());
        let hidden = lines.hidden;

        let mut candidate = drawing;
        let visible_name = layer_name(&candidate, "MAKE2D_VISIBLE");
        let visible_layer = candidate.next_layer_id();
        let mut layer_rows: Vec<(LayerId, Option<LayerRow>)> = vec![(
            visible_layer,
            Some(layer_row(visible_layer, visible_name.clone())),
        )];
        let mut layer_patches = Vec::new();
        let mut next_layer = LayerId(visible_layer.0 + 1);
        let hidden_layer = if !hidden.is_empty() {
            let name = layer_name(&candidate, "MAKE2D_HIDDEN");
            let row = layer_row(next_layer, name.clone());
            layer_patches.push(layer_patch(next_layer, None, Some(row.clone())));
            layer_rows.push((next_layer, Some(row)));
            let layer = next_layer;
            next_layer = LayerId(next_layer.0 + 1);
            Some((layer, name))
        } else {
            None
        };
        let section_layer = if !section.is_empty() {
            let name = layer_name(&candidate, "MAKE2D_SECTION");
            let row = layer_row(next_layer, name.clone());
            layer_patches.push(layer_patch(next_layer, None, Some(row.clone())));
            layer_rows.push((next_layer, Some(row)));
            Some((next_layer, name))
        } else {
            None
        };
        // The visible layer was pushed first; its patch is added after the ids
        // are fixed so the patch list stays in table order.
        let mut patches: Vec<DrawingPatch> = Vec::new();
        let mut entities: Vec<DbEntity> = Vec::new();
        for (index, points) in visible.iter().enumerate() {
            let id = candidate.allocate_entity_id();
            let entity = polyline_entity(
                id,
                visible_layer,
                points,
                1000 + index as i64,
                &axes,
                output_plane,
            );
            patches.push(drawing_patch(id, None, Some(entity.clone())));
            entities.push(entity);
        }
        if let Some((layer, _)) = hidden_layer {
            for (index, points) in hidden.iter().enumerate() {
                let id = candidate.allocate_entity_id();
                let entity =
                    polyline_entity(id, layer, points, 900 + index as i64, &axes, output_plane);
                patches.push(drawing_patch(id, None, Some(entity.clone())));
                entities.push(entity);
            }
        }
        if let Some((layer, _)) = section_layer {
            for (index, points) in section.iter().enumerate() {
                let id = candidate.allocate_entity_id();
                let entity =
                    polyline_entity(id, layer, points, 1100 + index as i64, &axes, output_plane);
                patches.push(drawing_patch(id, None, Some(entity.clone())));
                entities.push(entity);
            }
        }
        let visible_row = layer_rows.first().and_then(|(_, row)| row.clone());
        if let Some(row) = visible_row {
            layer_patches.insert(0, layer_patch(visible_layer, None, Some(row)));
        }
        let entity_changes: Vec<(EntityId, Option<DbEntity>)> = entities
            .iter()
            .map(|entity| (entity.id, Some(entity.clone())))
            .collect();
        let transaction = next_transaction_id();
        let mut change_set = candidate
            .apply_drawing_changes_with_blocks_display_layers_and_layouts(
                "make2d",
                transaction,
                &[],
                entity_changes,
                &[],
                &layer_rows,
                &[],
            )?;
        change_set.scope.header();
        let visible_count = visible.len();
        let hidden_count = hidden.len();
        let section_count = section.len();
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "make2d.created".into(),
            message: format!(
                "MAKE2D {direction}: wrote {visible_count} visible, {hidden_count} hidden and \
                 {section_count} section polyline(s) from {} display triangle(s) and {} edge \
                 segment(s) into layers {}{}{} on the view-axis plane {output_plane:.3}; \
                 hidden-line removal is tessellation-based and the result is a static copy \
                 (no associative update)",
                scene.triangles.len(),
                scene.edges.len(),
                visible_name,
                hidden_layer
                    .as_ref()
                    .map(|(_, name)| format!("/{name}"))
                    .unwrap_or_default(),
                section_layer
                    .as_ref()
                    .map(|(_, name)| format!("/{name}"))
                    .unwrap_or_default()
            ),
        }];
        for note in notes {
            diagnostics.push(Diagnostic {
                object: None,
                code: "make2d.note".into(),
                message: format!("MAKE2D: {note}"),
            });
        }
        if scene.insert_references > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "make2d.insert_skipped".into(),
                message: format!(
                    "MAKE2D skipped {} INSERT block reference(s): block definitions are not \
                     traversed by this command",
                    scene.insert_references
                ),
            });
        }
        self.publish_candidate(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction,
                label: "make2d".into(),
                patches,
                block_patches: Vec::new(),
                layer_patches,
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
        )?;
        Ok(CommandOutcome {
            objects: entities
                .iter()
                .map(|entity| ObjectId(entity.id.0))
                .collect(),
            changes: Some(Arc::new(change_set)),
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
