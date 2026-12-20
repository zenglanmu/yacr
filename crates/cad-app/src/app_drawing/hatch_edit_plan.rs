//! The per-option change planner for `HATCHEDIT`.
//!
//! Split out of `hatch_edit.rs` so the command entry point and the planner stay
//! below the line limit. The planner reads the resolved targets and the typed
//! option and returns the staged geometry/display changes and new entities; it
//! opens no transaction and publishes nothing.

use super::*;

impl Application {
    /// Turn one typed HATCHEDIT option into staged changes and inserts.
    pub(super) fn plan_hatch_changes(
        &self,
        candidate: &mut DrawingDatabase,
        targets: &[Target],
        option: &HatchEditOption,
        pattern_choice: Option<PatternChoice>,
    ) -> CadResult<(Vec<Change>, Vec<NewEntity>)> {
        let mut changes: Vec<Change> = Vec::new();
        let mut inserts: Vec<NewEntity> = Vec::new();
        match option {
            HatchEditOption::Angle(degrees) => {
                if !degrees.is_finite() {
                    return Err(invalid(
                        "angle",
                        format!("HATCHEDIT ANGLE needs a finite angle, got {degrees}"),
                    ));
                }
                for target in targets {
                    let HatchFill::Pattern(pattern) = target.hatch.fill() else {
                        return Err(unsupported(
                            "not_pattern",
                            format!(
                                "HATCHEDIT ANGLE applies to a pattern fill only; entity {} \
                                 stores {}",
                                target.entity.id.0,
                                fill_kind(target.hatch.fill())
                            ),
                        ));
                    };
                    if pattern.angle == degrees.to_radians() {
                        continue;
                    }
                    let mut changed = pattern.clone();
                    changed.angle = degrees.to_radians();
                    push_geometry_change(
                        &mut changes,
                        target,
                        rebuild(
                            &target.hatch,
                            HatchFill::Pattern(changed),
                            target.hatch.pattern_type(),
                        )?,
                    );
                }
            }
            HatchEditOption::Scale(factor) => {
                if !factor.is_finite() || *factor <= 0.0 {
                    return Err(invalid(
                        "scale",
                        format!("HATCHEDIT SCALE needs a finite factor > 0, got {factor}"),
                    ));
                }
                for target in targets {
                    let HatchFill::Pattern(pattern) = target.hatch.fill() else {
                        return Err(unsupported(
                            "not_pattern",
                            format!(
                                "HATCHEDIT SCALE applies to a pattern fill only; entity {} \
                                 stores {}",
                                target.entity.id.0,
                                fill_kind(target.hatch.fill())
                            ),
                        ));
                    };
                    if pattern.scale == *factor {
                        continue;
                    }
                    let mut changed = pattern.clone();
                    changed.scale = *factor;
                    push_geometry_change(
                        &mut changes,
                        target,
                        rebuild(
                            &target.hatch,
                            HatchFill::Pattern(changed),
                            target.hatch.pattern_type(),
                        )?,
                    );
                }
            }
            HatchEditOption::Origin { x, y } => {
                if !x.is_finite() || !y.is_finite() {
                    return Err(invalid(
                        "origin",
                        format!(
                            "HATCHEDIT ORIGIN needs finite hatch-plane coordinates, got ({x}, {y})"
                        ),
                    ));
                }
                let origin = [*x, *y];
                for target in targets {
                    if !matches!(target.hatch.fill(), HatchFill::Pattern(_)) {
                        return Err(unsupported(
                            "not_pattern",
                            format!(
                                "HATCHEDIT ORIGIN applies to a pattern fill only; entity {} \
                                 stores {}",
                                target.entity.id.0,
                                fill_kind(target.hatch.fill())
                            ),
                        ));
                    }
                    if target.hatch.pattern_origin() == origin {
                        continue;
                    }
                    push_geometry_change(
                        &mut changes,
                        target,
                        SemanticGeometry::Hatch(Box::new(target.hatch.with_pattern_origin(origin))),
                    );
                }
            }
            HatchEditOption::Pattern(_) | HatchEditOption::PatternFile { .. } => {
                let choice = pattern_choice.expect("the pattern was resolved before the selection");
                let definition = choice.definition();
                for target in targets {
                    let HatchFill::Pattern(pattern) = target.hatch.fill() else {
                        return Err(unsupported(
                            "pattern_requires_pattern",
                            format!(
                                "HATCHEDIT {} applies to a pattern fill only; entity {} stores {}",
                                option_label(option),
                                target.entity.id.0,
                                fill_kind(target.hatch.fill())
                            ),
                        ));
                    };
                    // The library entry supplies the name and the definition rows
                    // only: the hatch keeps its stored angle (already radians),
                    // scale and `HPDOUBLE` flag exactly.
                    let replaced = definition.to_hatch_pattern_radians(
                        pattern.scale,
                        pattern.angle,
                        pattern.double,
                    );
                    if pattern == &replaced {
                        continue;
                    }
                    push_geometry_change(
                        &mut changes,
                        target,
                        rebuild(
                            &target.hatch,
                            HatchFill::Pattern(replaced),
                            choice.pattern_type(),
                        )?,
                    );
                }
            }
            HatchEditOption::PatternType(pattern_type) => {
                for target in targets {
                    if target.hatch.pattern_type() == *pattern_type {
                        continue;
                    }
                    let rebuilt = target.hatch.with_style_and_fill(
                        target.hatch.style(),
                        target.hatch.fill().clone(),
                        *pattern_type,
                    );
                    push_geometry_change(
                        &mut changes,
                        target,
                        SemanticGeometry::Hatch(Box::new(rebuilt)),
                    );
                }
            }
            HatchEditOption::Style(style) => {
                for target in targets {
                    if target.hatch.style() == *style {
                        continue;
                    }
                    let rebuilt = target.hatch.with_style_and_fill(
                        *style,
                        target.hatch.fill().clone(),
                        target.hatch.pattern_type(),
                    );
                    push_geometry_change(
                        &mut changes,
                        target,
                        SemanticGeometry::Hatch(Box::new(rebuilt)),
                    );
                }
            }
            HatchEditOption::Solid => {
                for target in targets {
                    if matches!(target.hatch.fill(), HatchFill::Solid) {
                        continue;
                    }
                    push_geometry_change(
                        &mut changes,
                        target,
                        rebuild(
                            &target.hatch,
                            HatchFill::Solid,
                            HatchPatternType::Predefined,
                        )?,
                    );
                }
            }
            HatchEditOption::Gradient => {
                for target in targets {
                    if matches!(target.hatch.fill(), HatchFill::Gradient(_)) {
                        continue;
                    }
                    push_geometry_change(
                        &mut changes,
                        target,
                        rebuild(
                            &target.hatch,
                            HatchFill::Gradient(default_gradient()),
                            HatchPatternType::Predefined,
                        )?,
                    );
                }
            }
            HatchEditOption::Color(aci) => {
                let rgb = crate::property_value::rgb_for_aci(*aci as u16).ok_or_else(|| {
                    invalid(
                        "color",
                        format!(
                            "HATCHEDIT COLOR needs an ACI index 1..=255, got {aci} (0 and 256 \
                             are symbolic; use COLOR BYLAYER)"
                        ),
                    )
                })?;
                for target in targets {
                    let mut attributes = candidate.entity_render_attributes(target.entity.id);
                    if attributes.color == EntityColor::Explicit(rgb) {
                        continue;
                    }
                    attributes.color = EntityColor::Explicit(rgb);
                    push_display_change(&mut changes, target, attributes);
                }
            }
            HatchEditOption::ColorByLayer => {
                for target in targets {
                    let mut attributes = candidate.entity_render_attributes(target.entity.id);
                    if attributes.color == EntityColor::ByLayer {
                        continue;
                    }
                    attributes.color = EntityColor::ByLayer;
                    push_display_change(&mut changes, target, attributes);
                }
            }
            HatchEditOption::Transparency(percent) => {
                if *percent > 90 {
                    return Err(invalid(
                        "transparency",
                        format!(
                            "HATCHEDIT TRANSPARENCY needs 0..=90 percent transparent, got \
                             {percent}"
                        ),
                    ));
                }
                let opacity = 1.0 - f32::from(*percent) / 100.0;
                for target in targets {
                    let mut attributes = candidate.entity_render_attributes(target.entity.id);
                    if attributes.transparency == EntityTransparency::Explicit(opacity) {
                        continue;
                    }
                    attributes.transparency = EntityTransparency::Explicit(opacity);
                    push_display_change(&mut changes, target, attributes);
                }
            }
            HatchEditOption::TransparencyByLayer => {
                for target in targets {
                    let mut attributes = candidate.entity_render_attributes(target.entity.id);
                    if attributes.transparency == EntityTransparency::ByLayer {
                        continue;
                    }
                    attributes.transparency = EntityTransparency::ByLayer;
                    push_display_change(&mut changes, target, attributes);
                }
            }
            HatchEditOption::Layer(name) => {
                let layer = resolve_layer(candidate, name)?;
                for target in targets {
                    if target.entity.layer == layer {
                        continue;
                    }
                    let mut after = target.entity.clone();
                    after.layer = layer;
                    changes.push(Change {
                        before: target.entity.clone(),
                        after,
                        display: None,
                    });
                }
            }
            HatchEditOption::DrawOrder(order) => {
                let selected: std::collections::BTreeSet<EntityId> =
                    targets.iter().map(|target| target.entity.id).collect();
                // `resolve_targets` already required one common space.
                let space = targets
                    .first()
                    .map(|target| target.entity.space.clone())
                    .unwrap_or(SpaceId::Model);
                let moves = match order {
                    HatchDrawOrder::BehindAll => behind_all_orders(candidate, &selected, &space)?,
                    HatchDrawOrder::InFrontOfAll => front_all_orders(candidate, &selected, &space)?,
                    HatchDrawOrder::BehindBoundary => unreachable!("refused above"),
                };
                for (id, target_order) in moves {
                    let Some(target) = targets.iter().find(|target| target.entity.id == id) else {
                        continue;
                    };
                    if target.entity.draw_order == target_order {
                        continue;
                    }
                    let mut after = target.entity.clone();
                    after.draw_order = target_order;
                    changes.push(Change {
                        before: target.entity.clone(),
                        after,
                        display: None,
                    });
                }
            }
            HatchEditOption::RecreateBoundary => {
                let base_space = targets
                    .first()
                    .map(|target| target.entity.space.clone())
                    .unwrap_or(SpaceId::Model);
                let mut base_order = next_space_order(candidate, &base_space);
                for target in targets {
                    if target.hatch.loops().is_empty() {
                        return Err(invalid(
                            "empty",
                            format!(
                                "hatch {} stores no boundary loops to recreate",
                                target.entity.id.0
                            ),
                        ));
                    }
                    for loop_ in target.hatch.loops() {
                        let (points, bulges) = loop_world_ring(loop_, target.hatch.plane())
                            .map_err(|detail| {
                                invalid(
                                    "invalid_loop",
                                    format!("hatch {} {detail}", target.entity.id.0),
                                )
                            })?;
                        let entity_id = candidate.allocate_entity_id();
                        inserts.push(NewEntity {
                            entity: DbEntity {
                                object: cad_db::DbObject {
                                    id: ObjectId(entity_id.0),
                                    type_key: "AcDbPolyline".into(),
                                    revision: Revision(0),
                                    source_handle: None,
                                },
                                id: entity_id,
                                layer: target.entity.layer,
                                space: target.entity.space.clone(),
                                geometry: SemanticGeometry::Polyline {
                                    points,
                                    bulges,
                                    closed: true,
                                    width: 0.0,
                                },
                                draw_order: base_order,
                            },
                            display: None,
                        });
                        base_order += 1;
                    }
                }
            }
            HatchEditOption::SeparateHatches => {
                let base_space = targets
                    .first()
                    .map(|target| target.entity.space.clone())
                    .unwrap_or(SpaceId::Model);
                let mut base_order = next_space_order(candidate, &base_space);
                for target in targets {
                    let loops = target.hatch.loops();
                    if loops.len() <= 1 {
                        continue;
                    }
                    // The original keeps the first loop; the others become their own
                    // hatches (nested-island semantics are not preserved — declared).
                    let (first, rest) = loops.split_first().expect("len > 1");
                    let (rebuilt, _reasons) = HatchGeometry::from_import(
                        vec![first.clone()],
                        target.hatch.plane(),
                        target.hatch.style(),
                        target.hatch.fill().clone(),
                        target.hatch.seeds().to_vec(),
                        target.hatch.pixel_size(),
                        target.hatch.pattern_type(),
                    );
                    let rebuilt = rebuilt.with_pattern_origin(target.hatch.pattern_origin());
                    let rebuilt = rebuilt
                        .with_associativity(remap_association(target.hatch.assoc(), &[0]))?;
                    push_geometry_change(
                        &mut changes,
                        target,
                        SemanticGeometry::Hatch(Box::new(rebuilt)),
                    );
                    let display = candidate.entity_render_attributes(target.entity.id);
                    for (rest_index, loop_) in rest.iter().enumerate() {
                        let (rebuilt, _reasons) = HatchGeometry::from_import(
                            vec![loop_.clone()],
                            target.hatch.plane(),
                            target.hatch.style(),
                            target.hatch.fill().clone(),
                            target.hatch.seeds().to_vec(),
                            target.hatch.pixel_size(),
                            target.hatch.pattern_type(),
                        );
                        // Every split part keeps the pattern phase of the original.
                        let rebuilt = rebuilt.with_pattern_origin(target.hatch.pattern_origin());
                        let rebuilt = rebuilt.with_associativity(remap_association(
                            target.hatch.assoc(),
                            &[rest_index + 1],
                        ))?;
                        let entity_id = candidate.allocate_entity_id();
                        inserts.push(NewEntity {
                            entity: DbEntity {
                                object: cad_db::DbObject {
                                    id: ObjectId(entity_id.0),
                                    type_key: "AcDbHatch".into(),
                                    revision: Revision(0),
                                    source_handle: None,
                                },
                                id: entity_id,
                                layer: target.entity.layer,
                                space: target.entity.space.clone(),
                                geometry: SemanticGeometry::Hatch(Box::new(rebuilt)),
                                draw_order: base_order,
                            },
                            display: Some(display.clone()),
                        });
                        base_order += 1;
                    }
                }
            }
            // DISASSOCIATE clears the stored provenance record on every selected
            // hatch (the record does not affect the derived display). A run that
            // cleared nothing is the `hatchedit.unchanged` outcome.
            HatchEditOption::Disassociate => {
                for target in targets {
                    if target.hatch.assoc().is_none() {
                        continue;
                    }
                    let rebuilt = target.hatch.with_associativity(None)?;
                    push_geometry_change(
                        &mut changes,
                        target,
                        SemanticGeometry::Hatch(Box::new(rebuilt)),
                    );
                }
            }
            HatchEditOption::Associate
            | HatchEditOption::Annotative
            | HatchEditOption::AddBoundaries
            | HatchEditOption::RemoveBoundaries => unreachable!("handled above"),
        }
        Ok((changes, inserts))
    }
}
