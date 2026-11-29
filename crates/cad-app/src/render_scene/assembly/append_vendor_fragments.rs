#![allow(unused_imports, unused_macros)]
use super::*;

/// Append the derived fragments for one entity's source handle.
///
/// The fragments use the entity's own id and draw order, so selection, layer
/// visibility and paint order keep pointing at the authoritative `DbEntity`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn append_vendor_fragments(
    representation: &mut cad_representation::DisplayRepresentation,
    database: &DrawingDatabase,
    registry: &ProviderRegistry,
    context: &RepresentationContext,
    entity: &cad_db::DbEntity,
    document: cad_domain::DocumentId,
    vendor: Option<&VendorRepresentationStore>,
    fonts: Option<&cad_representation::FontEngine>,
) {
    let Some(store) = vendor else {
        return;
    };
    let Some(handle) = entity.object.source_handle.as_deref() else {
        return;
    };
    let Some(primitives) = store.for_source_handle(handle) else {
        return;
    };
    let source = SelectionRef {
        document,
        entity: entity.id,
        instance: InstancePath::default(),
        sub_element: None,
    };
    // Derived fragments inherit the source entity's layer appearance. The
    // entity's own explicit style is not copied here; a TCH entity is opaque and
    // the reference representation (Tianzheng's own display) uses the layer
    // appearance for these bodies.
    let layer = database.layer_attributes(entity.layer);
    let color = [
        layer.color.rgb[0] as f32 / 255.0,
        layer.color.rgb[1] as f32 / 255.0,
        layer.color.rgb[2] as f32 / 255.0,
    ];
    let (lineweight, lineweight_unresolved) = match layer.lineweight {
        cad_db::LayerLineWeight::Hundredths(value) => (value as f32 / 100.0, false),
        cad_db::LayerLineWeight::Default | cad_db::LayerLineWeight::ByLayer => {
            (DEFAULT_LINEWEIGHT_MM, true)
        }
    };
    let mut vendor_issue: Option<String> = None;
    for primitive in primitives {
        if let VendorPrimitive::Text(text) = primitive {
            let Some(engine) = fonts else {
                vendor_issue = Some("vendor text has no font engine".to_string());
                continue;
            };
            let (h_align, v_align) = text_align(text.attachment);
            // `VendorText::wrap_width` is the TCH `wrapWidth` field, decoded by
            // the plugin but of **unverified** semantics. On the real fixture it
            // is far narrower than the content (height 455 / wrap 766 comes out
            // at ~5.9 ideographs and splits the single-line `(结构)` label; a
            // height 525 / wrap 1503 record is ~2.86 characters wide; a 350-high
            // paragraph with explicit `\n` would be re-broken). Tianzheng lays
            // text out with explicit newlines, so applying this hint fabricates
            // wraps. Only explicit `\n` (handled by `parse_mtext`) wraps.
            let shaped = engine.shape_unstyled(
                &text.text,
                text.origin,
                text.height,
                text.rotation,
                h_align,
                v_align,
                None,
                1.0,
                cad_domain::TextLineSpacing::default(),
            );
            match shaped {
                Ok(shaped) => {
                    for mesh in shaped.meshes {
                        representation.fragments.push(DisplayFragment {
                            source: source.clone(),
                            geometry_source: GeometrySource::ProxyCache,
                            precision: Precision::Approximate { error_bound: None },
                            alpha: layer.opacity,
                            color,
                            color_unresolved: false,
                            lineweight,
                            lineweight_unresolved,
                            linetype: LinetypePattern::continuous(),
                            linetype_unresolved: true,
                            linetype_scale: 1.0,
                            draw_order: entity.draw_order,
                            primitive: DisplayPrimitive::MeshWithoutEdgeOverlay(Arc::new(mesh)),
                        });
                    }
                    for polyline in shaped.polylines {
                        if polyline.len() >= 2 {
                            representation.fragments.push(DisplayFragment {
                                source: source.clone(),
                                geometry_source: GeometrySource::ProxyCache,
                                precision: Precision::Approximate { error_bound: None },
                                alpha: layer.opacity,
                                color,
                                color_unresolved: false,
                                lineweight,
                                lineweight_unresolved,
                                linetype: LinetypePattern::continuous(),
                                linetype_unresolved: true,
                                linetype_scale: 1.0,
                                draw_order: entity.draw_order,
                                primitive: DisplayPrimitive::Lines(Arc::from(
                                    polyline.into_boxed_slice(),
                                )),
                            });
                        }
                    }
                    if !shaped.has_renderable_content {
                        vendor_issue = Some("vendor text has no renderable glyphs".to_string());
                    }
                }
                Err(error) => {
                    vendor_issue = Some(format!("vendor text shape: {error}"));
                }
            }
            continue;
        }
        if let VendorPrimitive::Block {
            block,
            origin,
            scale,
            rotation,
        } = primitive
        {
            let Some(block_id) = database.block_by_source_handle(*block) else {
                vendor_issue = Some(format!(
                    "vendor block handle {:X} is not an imported block",
                    block
                ));
                continue;
            };
            let base = database.block_base_point(block_id).unwrap_or_default();
            let (sin, cos) = rotation.sin_cos();
            // Rotation and per-axis scale in one linear map, then the block's
            // insertion base point is removed before the insertion point is
            // applied — the same convention an imported INSERT uses.
            let transform = cad_domain::Transform3 {
                matrix: [
                    [cos * scale.x, -sin * scale.y, 0.0, origin.x],
                    [sin * scale.x, cos * scale.y, 0.0, origin.y],
                    [0.0, 0.0, scale.z, origin.z],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
            .matrix_mul(&cad_domain::Transform3::translation(Point3 {
                x: -base.x,
                y: -base.y,
                z: -base.z,
            }));
            // A throwaway INSERT row: it is never written to `cad-db`, it only
            // lets the existing block expansion produce the child geometry.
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
                        vendor_issue =
                            Some("vendor block reference resolves to no geometry".to_string());
                    }
                    for mut fragment in expanded.fragments {
                        // The derived display belongs to the TCH source entity,
                        // not to a real INSERT row, so the instance path stays
                        // empty and picking never resolves a non-existent chain.
                        fragment.source = source.clone();
                        fragment.geometry_source = GeometrySource::ProxyCache;
                        fragment.precision = Precision::Approximate { error_bound: None };
                        representation.fragments.push(fragment);
                    }
                }
                Err(error) => {
                    vendor_issue = Some(format!("vendor block expansion: {error}"));
                }
            }
            continue;
        }
        let primitive = match primitive {
            VendorPrimitive::Lines(points) => {
                DisplayPrimitive::Lines(Arc::from(points.clone().into_boxed_slice()))
            }
            VendorPrimitive::Segments(points) => {
                DisplayPrimitive::LineSegments(Arc::from(points.clone().into_boxed_slice()))
            }
            VendorPrimitive::Arc {
                center,
                radius,
                start,
                sweep,
            } => DisplayPrimitive::Conic(Arc::new(ConicSegment {
                center: *center,
                major: Point3 {
                    x: *radius,
                    y: 0.0,
                    z: 0.0,
                },
                minor: Point3 {
                    x: 0.0,
                    y: *radius,
                    z: 0.0,
                },
                start: *start,
                sweep: *sweep,
                full: false,
            })),
            VendorPrimitive::Circle { center, radius } => {
                DisplayPrimitive::Conic(Arc::new(ConicSegment {
                    center: *center,
                    major: Point3 {
                        x: *radius,
                        y: 0.0,
                        z: 0.0,
                    },
                    minor: Point3 {
                        x: 0.0,
                        y: *radius,
                        z: 0.0,
                    },
                    start: 0.0,
                    sweep: std::f64::consts::TAU,
                    full: true,
                }))
            }
            VendorPrimitive::Text(_) => unreachable!("text handled above"),
            VendorPrimitive::Block { .. } => unreachable!("block handled above"),
        };
        representation.fragments.push(DisplayFragment {
            source: source.clone(),
            geometry_source: GeometrySource::ProxyCache,
            precision: Precision::Approximate { error_bound: None },
            alpha: layer.opacity,
            color,
            color_unresolved: false,
            lineweight,
            lineweight_unresolved,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: true,
            linetype_scale: 1.0,
            draw_order: entity.draw_order,
            primitive,
        });
    }
    if !primitives.is_empty() {
        // The semantic entity is still opaque; only its display is derived. Keep
        // the honest `Partial` note rather than claiming a complete semantic
        // representation.
        let note = vendor_issue.unwrap_or_else(|| "vendor derived display (display-only)".into());
        representation.completeness = Completeness::Partial(vec![note]);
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
