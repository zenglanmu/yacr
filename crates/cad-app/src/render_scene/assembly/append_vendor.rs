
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
            let base = database
                .block_by_source_handle(*block)
                .and_then(|block_id| database.block_base_point(block_id))
                .unwrap_or_default();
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
            append_vendor_block_expansion(
                representation,
                database,
                registry,
                context,
                entity,
                &source,
                *block,
                transform,
                &mut vendor_issue,
            );
            continue;
        }
        if let VendorPrimitive::BlockAffine {
            block,
            origin,
            x_axis,
            y_axis,
            z_axis,
        } = primitive
        {
            let base = database
                .block_by_source_handle(*block)
                .and_then(|block_id| database.block_base_point(block_id))
                .unwrap_or_default();
            // General affine placement: the three axis vectors are the columns
            // of the linear basis, then the block insertion base point is
            // removed before `origin` is applied (the kind-5 convention).
            let transform = cad_domain::Transform3 {
                matrix: [
                    [x_axis.x, y_axis.x, z_axis.x, origin.x],
                    [x_axis.y, y_axis.y, z_axis.y, origin.y],
                    [x_axis.z, y_axis.z, z_axis.z, origin.z],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
            .matrix_mul(&cad_domain::Transform3::translation(Point3 {
                x: -base.x,
                y: -base.y,
                z: -base.z,
            }));
            append_vendor_block_expansion(
                representation,
                database,
                registry,
                context,
                entity,
                &source,
                *block,
                transform,
                &mut vendor_issue,
            );
            continue;
        }
        if let VendorPrimitive::BlockFit {
            block,
            origin,
            target_size,
            rotation,
            anchor,
            flags,
        } = primitive
        {
            let Some(block_id) = database.block_by_source_handle(*block) else {
                vendor_issue = Some(format!(
                    "vendor block handle {block:X} is not an imported block"
                ));
                continue;
            };
            let base = database.block_base_point(block_id).unwrap_or_default();
            let Some((min, max)) =
                vendor_block_expanded_bounds(database, registry, context, entity, block_id, base)
            else {
                vendor_issue = Some("vendor block reference resolves to no geometry".to_string());
                continue;
            };
            let extents = Point3 {
                x: max.x - min.x,
                y: max.y - min.y,
                z: max.z - min.z,
            };
            let scale = block_fit_scale(target_size, &extents, *flags);
            let anchor_offset = block_fit_anchor(min, max, scale, *anchor);
            let (sin, cos) = rotation.sin_cos();
            let rotated_anchor_x = cos * anchor_offset.x - sin * anchor_offset.y;
            let rotated_anchor_y = sin * anchor_offset.x + cos * anchor_offset.y;
            let placed = Point3 {
                x: origin.x - rotated_anchor_x,
                y: origin.y - rotated_anchor_y,
                z: origin.z,
            };
            let transform = cad_domain::Transform3 {
                matrix: [
                    [cos * scale.x, -sin * scale.y, 0.0, placed.x],
                    [sin * scale.x, cos * scale.y, 0.0, placed.y],
                    [0.0, 0.0, scale.z, placed.z],
                    [0.0, 0.0, 0.0, 1.0],
                ],
            }
            .matrix_mul(&cad_domain::Transform3::translation(Point3 {
                x: -base.x,
                y: -base.y,
                z: -base.z,
            }));
            append_vendor_block_expansion(
                representation,
                database,
                registry,
                context,
                entity,
                &source,
                *block,
                transform,
                &mut vendor_issue,
            );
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
            VendorPrimitive::Block { .. }
            | VendorPrimitive::BlockAffine { .. }
            | VendorPrimitive::BlockFit { .. } => {
                unreachable!("block handled above")
            }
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
/// Local geometry bounds of a block in its insertion frame (base point removed),
/// measured over the host's expanded display fragments.
///
/// This is the host definition of the block geometry extents used by kind-7 fit
/// scaling: every vertex/edge of the expanded fragments contributes, conics use
/// their analytic axis-aligned extrema, and text uses the same height/width box
/// estimate as the database bounds accumulator.
fn vendor_block_expanded_bounds(
    database: &DrawingDatabase,
    registry: &ProviderRegistry,
    context: &RepresentationContext,
    entity: &cad_db::DbEntity,
    block_id: cad_domain::BlockId,
    base: Point3,
) -> Option<(Point3, Point3)> {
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
            transform: cad_domain::Transform3::translation(Point3 {
                x: -base.x,
                y: -base.y,
                z: -base.z,
            }),
            attributes: Vec::new(),
        },
        draw_order: entity.draw_order,
    };
    let expanded = registry.build_expanded(database, &insert, context).ok()?;
    let mut accumulator = cad_db::BoundsAccumulator::new();
    for fragment in &expanded.fragments {
        accumulate_block_fit_fragment_bounds(&mut accumulator, &fragment.primitive);
    }
    accumulator.finish()
}
/// Accumulate the bounds of one expanded display primitive for kind-7 fitting.
fn accumulate_block_fit_fragment_bounds(
    accumulator: &mut cad_db::BoundsAccumulator,
    primitive: &DisplayPrimitive,
) {
    match primitive {
        DisplayPrimitive::Lines(points)
        | DisplayPrimitive::LineSegments(points)
        | DisplayPrimitive::Points(points) => {
            for point in points.iter() {
                accumulator.add_point(*point);
            }
        }
        DisplayPrimitive::Conic(conic) => accumulate_block_fit_conic_bounds(accumulator, conic),
        DisplayPrimitive::Mesh(mesh) | DisplayPrimitive::MeshWithoutEdgeOverlay(mesh) => {
            for point in &mesh.vertices {
                accumulator.add_point(*point);
            }
        }
        DisplayPrimitive::MeshWithStoredEdges { mesh, edges, .. } => {
            for point in &mesh.vertices {
                accumulator.add_point(*point);
            }
            for point in edges.iter() {
                accumulator.add_point(*point);
            }
        }
        DisplayPrimitive::Text {
            origin,
            height,
            text,
            ..
        } => {
            let height = height.abs().max(1e-9);
            accumulator.add_point(*origin);
            accumulator.add_point(Point3 {
                x: origin.x + height * text.chars().count() as f64,
                y: origin.y + height,
                z: origin.z,
            });
        }
        DisplayPrimitive::Image {
            transform, clip, ..
        } => {
            if let Some(vertices) = clip {
                for vertex in vertices.iter() {
                    accumulator.add_point(vertex.position);
                }
            } else {
                for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    accumulator.add_point(transform.apply_point(Point3 { x: u, y: v, z: 0.0 }));
                }
            }
        }
        DisplayPrimitive::Mask { boundary, .. } => {
            for point in boundary.iter() {
                accumulator.add_point(*point);
            }
        }
        // Expanded blocks flatten instances; an unexpanded instance contributes
        // no measurable vertices on this path.
        DisplayPrimitive::Instance { .. } => {}
    }
}
/// Accumulate the exact axis-aligned extrema of one analytic conic.
fn accumulate_block_fit_conic_bounds(
    accumulator: &mut cad_db::BoundsAccumulator,
    conic: &ConicSegment,
) {
    let point_at = |angle: f64| {
        let (sin, cos) = angle.sin_cos();
        Point3 {
            x: conic.center.x + conic.major.x * cos + conic.minor.x * sin,
            y: conic.center.y + conic.major.y * cos + conic.minor.y * sin,
            z: conic.center.z + conic.major.z * cos + conic.minor.z * sin,
        }
    };
    if conic.full || conic.sweep.abs() >= std::f64::consts::TAU - 1e-12 {
        let half_x = conic.major.x.hypot(conic.minor.x);
        let half_y = conic.major.y.hypot(conic.minor.y);
        let half_z = conic.major.z.hypot(conic.minor.z);
        accumulator.add_point(Point3 {
            x: conic.center.x - half_x,
            y: conic.center.y - half_y,
            z: conic.center.z - half_z,
        });
        accumulator.add_point(Point3 {
            x: conic.center.x + half_x,
            y: conic.center.y + half_y,
            z: conic.center.z + half_z,
        });
        return;
    }
    accumulator.add_point(point_at(conic.start));
    accumulator.add_point(point_at(conic.start + conic.sweep));
    for (major, minor) in [
        (conic.major.x, conic.minor.x),
        (conic.major.y, conic.minor.y),
        (conic.major.z, conic.minor.z),
    ] {
        if major == 0.0 && minor == 0.0 {
            continue;
        }
        let extreme = minor.atan2(major);
        for candidate in [extreme, extreme + std::f64::consts::PI] {
            if block_fit_angle_in_sweep(candidate, conic.start, conic.sweep) {
                accumulator.add_point(point_at(candidate));
            }
        }
    }
}
