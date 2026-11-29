//! INSERT expansion arm of [`ProviderRegistry::expand_entity`].
//!
//! Split out of `expand.rs`; the body is unchanged except that the arm's two
//! `continue` statements become `Ok(false)` (skip this fragment).

use crate::layout::WorldRectBoundary;
use crate::*;

use cad_db::LayerScope;

use super::clip::{
    block_clip_boundary, block_clip_depth, rejection_code, rejection_message, ClipDepth,
};
use super::expand_helpers::{emit_attribute_value, report_xclip};

impl ProviderRegistry {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn expand_instance(
        &self,
        database: &DrawingDatabase,
        entity: &DbEntity,
        context: &RepresentationContext,
        transform: &Transform3,
        path: &InstancePath,
        depth: usize,
        draw_order: i64,
        child_draw_order: i64,
        layers: LayerScope,
        effective_layer: LayerId,
        own_alpha: f32,
        own_color: [f32; 3],
        own_lineweight: f32,
        own_linetype: &LinetypePattern,
        linetype_scale: f32,
        global_lt_scale: f64,
        inherited_clip: Option<&WorldRectBoundary>,
        inherited_depth: Option<ClipDepth>,
        stack: &mut Vec<BlockId>,
        out: &mut DisplayRepresentation,
        block: BlockId,
        insert: &Transform3,
        attributes: &EntityRenderAttributes,
    ) -> CadResult<bool> {
        if depth >= MAX_INSTANCE_DEPTH || stack.contains(&block) {
            out.completeness = weaker_completeness(
                &out.completeness,
                &Completeness::Partial(vec!["block nesting limit or cycle".into()]),
            );
            out.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: "representation.instance_cycle".into(),
                message: format!(
                    "insert of block {:?} hit the nesting limit or a cycle",
                    block
                ),
            });
            return Ok(false);
        }
        if database.block(block).is_none() {
            out.completeness = weaker_completeness(
                &out.completeness,
                &Completeness::Missing(vec!["missing block definition".into()]),
            );
            out.diagnostics.push(Diagnostic {
                object: Some(ObjectId(entity.id.0)),
                code: "representation.missing_block".into(),
                message: format!("insert references unknown block {:?}", block),
            });
            return Ok(false);
        }
        let composed = transform.matrix_mul(insert);
        // The clip is stored on the INSERT in **block-local** space,
        // so it is mapped through the same composed transform as the
        // children. A nested clip intersects with the inherited one;
        // a boundary this build cannot render exactly is reported and
        // leaves the branch clipped by its ancestors only.
        let mut empty_clip = false;
        // The depth band is resolved on its own: it is a z range, not
        // a region, so a boundary whose depth cannot be mapped keeps
        // its 2D cut and names the depth loss, while a boundary that
        // has no renderable region is not depth-clipped either (the
        // whole boundary was refused, reported below).
        let mut child_depth = inherited_depth;
        if let Some(stored) = attributes.clip.as_ref() {
            if stored.visible {
                match block_clip_depth(stored, &composed) {
                    Ok(Some(own)) => {
                        child_depth = match inherited_depth {
                            None => Some(own),
                            Some(outer) => match outer.intersect(own) {
                                Some(band) => Some(band),
                                // Disjoint bands: nothing of this
                                // instance can be inside both, so
                                // the children are omitted exactly.
                                None => {
                                    empty_clip = true;
                                    None
                                }
                            },
                        };
                    }
                    Ok(None) => {}
                    Err(_) => report_xclip(
                        out,
                        entity,
                        "representation.xclip_depth_unsupported",
                        "the clip's front/back depth distances cannot be mapped to a \
                                     world z band (the reference transform is singular or not a \
                                     finite plan map), so the reference is clipped in XY only",
                    ),
                }
            }
        }
        let child_clip = match attributes.clip.as_ref() {
            None => inherited_clip.cloned(),
            Some(stored) => match block_clip_boundary(stored, &composed) {
                Ok(Some(region)) => match inherited_clip {
                    None => Some(region),
                    // An empty intersection means nothing of this
                    // instance can be inside both boundaries: the
                    // children are omitted exactly (like a fully
                    // outside line), never drawn unclipped. A
                    // rectangle ∩ rectangle stays a rectangle; any
                    // other pair becomes the disjoint polygon
                    // pieces of the real intersection.
                    Some(outer) => match outer.intersect(&region) {
                        Some(intersection) => Some(intersection),
                        None => {
                            empty_clip = true;
                            None
                        }
                    },
                },
                Ok(None) => inherited_clip.cloned(),
                Err(rejection) => {
                    report_xclip(
                        out,
                        entity,
                        rejection_code(rejection),
                        rejection_message(rejection),
                    );
                    inherited_clip.cloned()
                }
            },
        };
        if !empty_clip {
            let mut child_path = path.clone();
            child_path.0.push(entity.id);
            // The children inherit this INSERT's **effective** layer,
            // so a layer-`0` INSERT passes the outer block's layer one
            // level further down (the chained rule).
            let child_layers = layers.child_scope(effective_layer);
            // ADR-0055 M2: the reference's own attribute values draw
            // as text in the same block-local frame as the members,
            // under this reference's transform, in definition order.
            // A block-definition `ATTDEF` is skipped by the child loop
            // below; it is a template, not an extra drawable.
            if let SemanticGeometry::Insert { attributes, .. } = &entity.geometry {
                let definitions: Vec<(&str, u32, bool)> = database
                    .block_entities(block)
                    .into_iter()
                    .filter_map(|member| match &member.geometry {
                        SemanticGeometry::AttributeDefinition(definition) => Some((
                            definition.tag.as_str(),
                            definition.order,
                            definition.flags.constant,
                        )),
                        _ => None,
                    })
                    .collect();
                // Stable: values with the same definition keep their
                // stored relative order, so duplicate tags stay legal.
                let definition_of = |value: &AttributeValue| {
                    definitions
                        .iter()
                        .find(|(tag, _, _)| *tag == value.tag.as_str())
                        .copied()
                };
                let mut visible: Vec<&AttributeValue> = attributes
                    .iter()
                    .filter(|value| {
                        // The **definition** decides whether a value is
                        // constant: a source may omit the flag on the
                        // ATTRIB record even though its ATTDEF is
                        // constant, and a constant definition draws in
                        // every ATTDISP mode.
                        let mut flags = value.flags;
                        if let Some((_, _, constant)) = definition_of(value) {
                            flags.constant |= constant;
                        }
                        context.attdisp.shows(flags)
                    })
                    .collect();
                visible.sort_by_key(|value| {
                    definition_of(value)
                        .map(|(_, order, _)| order)
                        .unwrap_or(u32::MAX)
                });
                for value in visible {
                    emit_attribute_value(
                        database,
                        entity,
                        value,
                        context,
                        &composed,
                        path,
                        child_layers,
                        own_alpha,
                        Some(own_color),
                        Some(own_lineweight),
                        own_linetype,
                        linetype_scale,
                        draw_order,
                        child_clip.as_ref(),
                        child_depth,
                        out,
                    );
                }
            }
            stack.push(block);
            // The owning INSERT of the fragment is the entity whose
            // `attributes` were read above; every child of this loop
            // belongs to the same instance path.
            for child in database.block_entities(block) {
                if matches!(child.geometry, SemanticGeometry::AttributeDefinition(_)) {
                    continue;
                }
                self.expand_entity(
                    database,
                    child,
                    context,
                    &composed,
                    &child_path,
                    depth + 1,
                    own_alpha,
                    child_draw_order,
                    child_layers,
                    Some(own_color),
                    Some(own_lineweight),
                    Some((own_linetype, linetype_scale)),
                    global_lt_scale,
                    child_clip.as_ref(),
                    child_depth,
                    stack,
                    out,
                )?;
            }
            stack.pop();
        }
        Ok(true)
    }
}
