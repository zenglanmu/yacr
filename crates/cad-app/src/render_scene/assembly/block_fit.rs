/// Whether `angle` lies inside the signed sweep starting at `start`.
fn block_fit_angle_in_sweep(angle: f64, start: f64, sweep: f64) -> bool {
    if !angle.is_finite() || !start.is_finite() || !sweep.is_finite() {
        return false;
    }
    let span = sweep.abs();
    if span >= std::f64::consts::TAU - 1e-12 {
        return true;
    }
    if sweep >= 0.0 {
        (angle - start).rem_euclid(std::f64::consts::TAU) <= span + 1e-12
    } else {
        (start - angle).rem_euclid(std::f64::consts::TAU) <= span + 1e-12
    }
}
/// Per-axis kind-7 scale from a target size and measured block extents.
fn block_fit_scale(target: &Point3, extents: &Point3, flags: u8) -> Point3 {
    let axis = |target: f64, extent: f64| {
        if target > BLOCK_FIT_TARGET_EPSILON {
            if extent.is_finite() && extent > BLOCK_FIT_EXTENT_EPSILON {
                target / extent
            } else {
                1.0
            }
        } else {
            target.abs()
        }
    };
    let x = axis(target.x, extents.x);
    let y = if flags & BLOCK_FIT_FLAG_Y_FOLLOW_X != 0 {
        if extents.x.is_finite() && extents.y.is_finite() && extents.x * 0.5 < extents.y {
            x
        } else {
            1.0
        }
    } else {
        axis(target.y, extents.y)
    };
    Point3 {
        x: if flags & BLOCK_FIT_FLAG_MIRROR_X != 0 {
            -x
        } else {
            x
        },
        y: if flags & BLOCK_FIT_FLAG_MIRROR_Y != 0 {
            -y
        } else {
            y
        },
        z: axis(target.z, extents.z),
    }
}
/// Scaled local anchor offset for kind-7 anchor modes (Z is never anchored).
fn block_fit_anchor(min: Point3, max: Point3, scale: Point3, anchor: u8) -> Point3 {
    match anchor {
        BLOCK_FIT_ANCHOR_CENTER_XY => Point3 {
            x: 0.5 * (min.x + max.x) * scale.x,
            y: 0.5 * (min.y + max.y) * scale.y,
            z: 0.0,
        },
        BLOCK_FIT_ANCHOR_BOTTOM_CENTER => Point3 {
            x: 0.5 * (min.x + max.x) * scale.x,
            y: min.y * scale.y,
            z: 0.0,
        },
        _ => Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    }
}
/// Expand one derived block reference through the existing block expansion and
/// retarget every produced fragment to the TCH source entity.
#[allow(clippy::too_many_arguments)]
fn append_vendor_block_expansion(
    representation: &mut cad_representation::DisplayRepresentation,
    database: &DrawingDatabase,
    registry: &ProviderRegistry,
    context: &RepresentationContext,
    entity: &cad_db::DbEntity,
    source: &SelectionRef,
    block: u64,
    transform: cad_domain::Transform3,
    vendor_issue: &mut Option<String>,
) {
    let Some(block_id) = database.block_by_source_handle(block) else {
        *vendor_issue = Some(format!(
            "vendor block handle {block:X} is not an imported block"
        ));
        return;
    };
    // A throwaway INSERT row: it is never written to `cad-db`, it only lets the
    // existing block expansion produce the child geometry.
    let insert = cad_db::DbEntity {
        object: cad_db::DbObject {
            id: entity.object.id,
            type_key: "INSERT".to_string(),
            revision: entity.object.revision,
            source_handle: entity.object.source_handle.clone(),
        },
        id: entity.id,
        layer: entity.layer,
        space: entity.space.clone(),
        geometry: cad_domain::SemanticGeometry::Insert {
            block: block_id,
            transform,
            attributes: Vec::new(),
        },
        draw_order: entity.draw_order,
    };
    match registry.build_expanded(database, &insert, context) {
        Ok(expanded) => {
            if matches!(expanded.completeness, Completeness::Missing(_)) {
                *vendor_issue = Some("vendor block reference resolves to no geometry".to_string());
            }
            for mut fragment in expanded.fragments {
                // The derived display belongs to the TCH source entity, not to a
                // real INSERT row, so the instance path stays empty and picking
                // never resolves a non-existent chain.
                fragment.source = source.clone();
                fragment.geometry_source = GeometrySource::ProxyCache;
                fragment.precision = Precision::Approximate { error_bound: None };
                representation.fragments.push(fragment);
            }
        }
        Err(error) => {
            *vendor_issue = Some(format!("vendor block expansion: {error}"));
        }
    }
}
/// Shared inputs for the block-member vendor walk.
pub(crate) struct BlockVendorContext<'a> {
    pub(crate) database: &'a DrawingDatabase,
    pub(crate) registry: &'a ProviderRegistry,
    pub(crate) context: &'a RepresentationContext,
    pub(crate) document: cad_domain::DocumentId,
    pub(crate) vendor: Option<&'a VendorRepresentationStore>,
    pub(crate) fonts: Option<&'a cad_representation::FontEngine>,
}
/// One composed placement while walking nested INSERTs.
pub(crate) struct InstancePlacement {
    pub(crate) transform: cad_domain::Transform3,
    pub(crate) path: InstancePath,
}
/// Append derived fragments for vendor entities that live **inside** blocks.
///
/// `build_expanded` already recurses through block geometry, but the vendor
/// merge only runs for the top-level entity. This walk mirrors the INSERT
/// expansion: every member entity with a vendor source handle contributes its
/// derived fragments, transformed by the composed instance transform and
/// sourced to that member with the real instance path. Nested INSERTs recurse
/// with the same depth/cycle bounds as the representation provider. Paper-space
/// expansion (`build_paper_space`) does not call this yet; model space is the
/// path the TCH fixture uses.
#[allow(clippy::too_many_arguments)]
pub(crate) fn append_block_vendor_fragments(
    out: &mut cad_representation::DisplayRepresentation,
    vendor: &BlockVendorContext<'_>,
    geometry: &cad_domain::SemanticGeometry,
    owner: EntityId,
    placement: &InstancePlacement,
    depth: usize,
    stack: &mut Vec<cad_domain::BlockId>,
) {
    match geometry {
        cad_domain::SemanticGeometry::Insert {
            block, transform, ..
        } => {
            if depth >= cad_representation::MAX_INSTANCE_DEPTH || stack.contains(block) {
                return;
            }
            let Some(definition) = vendor.database.block(*block) else {
                return;
            };
            let composed = placement.transform.matrix_mul(transform);
            let mut child = InstancePlacement {
                transform: composed,
                path: placement.path.clone(),
            };
            child.path.0.push(owner);
            stack.push(*block);
            for member_id in definition.entities.clone() {
                let Some(member) = vendor.database.entity(member_id) else {
                    continue;
                };
                if let Some(handle) = member.object.source_handle.as_deref() {
                    if vendor
                        .vendor
                        .is_some_and(|store| store.for_source_handle(handle).is_some())
                    {
                        let mut local = cad_representation::DisplayRepresentation {
                            fragments: Vec::new(),
                            completeness: Completeness::Complete,
                            diagnostics: Vec::new(),
                        };
                        append_vendor_fragments(
                            &mut local,
                            vendor.database,
                            vendor.registry,
                            vendor.context,
                            member,
                            vendor.document,
                            vendor.vendor,
                            vendor.fonts,
                        );
                        for mut fragment in local.fragments {
                            fragment.source = SelectionRef {
                                document: vendor.document,
                                entity: member.id,
                                instance: child.path.clone(),
                                sub_element: None,
                            };
                            fragment.primitive = fragment.primitive.transformed(&child.transform);
                            fragment.geometry_source = GeometrySource::ProxyCache;
                            fragment.precision = Precision::Approximate { error_bound: None };
                            out.fragments.push(fragment);
                        }
                    }
                }
                append_block_vendor_fragments(
                    out,
                    vendor,
                    &member.geometry,
                    member.id,
                    &child,
                    depth + 1,
                    stack,
                );
            }
            stack.pop();
        }
        cad_domain::SemanticGeometry::Compound(children) => {
            for child in children {
                append_block_vendor_fragments(out, vendor, child, owner, placement, depth, stack);
            }
        }
        _ => {}
    }
}
/// Map MTEXT attachment numbering (1..9) to the text engine's alignment pair.
pub(crate) fn text_align(attachment: u8) -> (TextAlignH, TextAlignV) {
    let h = match attachment {
        1 | 4 | 7 => TextAlignH::Left,
        2 | 5 | 8 => TextAlignH::Center,
        _ => TextAlignH::Right,
    };
    let v = match attachment {
        1..=3 => TextAlignV::Top,
        4..=6 => TextAlignV::Middle,
        _ => TextAlignV::Baseline,
    };
    (h, v)
}
/// Whether two render batches share every draw-relevant style attribute, so an
/// order- and topology-agnostic merge predicate could in principle join them.
pub(crate) fn same_render_style(a: &RenderBatch, b: &RenderBatch) -> bool {
    a.alpha == b.alpha
        && a.color == b.color
        && a.color_unresolved == b.color_unresolved
        && a.lineweight == b.lineweight
        && a.lineweight_unresolved == b.lineweight_unresolved
        && a.linetype == b.linetype
        && a.linetype_unresolved == b.linetype_unresolved
}
