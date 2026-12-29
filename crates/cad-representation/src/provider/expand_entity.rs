
impl ProviderRegistry {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn expand_entity(
        &self,
        database: &DrawingDatabase,
        entity: &DbEntity,
        context: &RepresentationContext,
        transform: &Transform3,
        path: &InstancePath,
        depth: usize,
        parent_alpha: f32,
        // Display order this entity inherits: its own at the root, and the
        // containing INSERT's when expanding a block's children (see the
        // `Instance` arm). It is carried onto every emitted fragment.
        draw_order: i64,
        // Where this entity sits in AutoCAD's layer-`0` chain: the drawing's
        // layer-`0` id (resolved once per expansion) plus the containing
        // INSERT's *effective* layer. A member that is itself on layer `0`
        // resolves its `ByLayer` styles against the INSERT's layer; the chain
        // continues through nested blocks because the recursion descends with
        // `child_scope`.
        layers: LayerScope,
        parent_color: Option<[f32; 3]>,
        parent_lineweight: Option<f32>,
        // The containing INSERT's resolved pattern **and** its resolved linetype
        // scale: a `ByBlock` child inherits both.
        parent_linetype: Option<(&LinetypePattern, f32)>,
        global_lt_scale: f64,
        // The world-space clip region inherited from a containing INSERT's
        // `XCLIP` boundary (`None` when nothing clips this branch). A block
        // member is clipped by its own INSERT's region, intersected with every
        // ancestor's, exactly like nested viewport cuts. The region is a
        // rectangle or a (possibly concave) simple polygon — several disjoint
        // polygons when two boundaries intersect — so every primitive is cut
        // piece by piece and the union of the pieces is exactly
        // `primitive ∩ clip`.
        inherited_clip: Option<&WorldRectBoundary>,
        // The world z band inherited from a containing INSERT's `XCLIP` **clip
        // depth** (front/back distances). `None` means the branch is not depth
        // clipped, which is what every clip without those distances keeps.
        inherited_depth: Option<ClipDepth>,
        stack: &mut Vec<BlockId>,
        out: &mut DisplayRepresentation,
    ) -> CadResult<()> {
        // Opacity, colour, lineweight and linetype **provenance** is resolved
        // **here**, because `ByLayer` means "the owning layer's value" and only
        // this layer has the layer table: a layer edit therefore changes its
        // `ByLayer` entities on the next expansion with no entity write and no
        // revision bump. `ByBlock` inherits the containing INSERT's resolved
        // value, threaded down through the `parent_*` arguments; at the model
        // root those fall back to the documented defaults.
        let attributes = database.entity_render_attributes(entity.id);
        // The provider sees the attributes too, so annotative text can be
        // scaled while it is shaped (the geometry is not post-processed).
        // Resolution rule for `ByLayer`: the row of the layer the entity is
        // **effectively** on. That is its own layer (`DbEntity::layer`), except
        // for a block member that is itself on layer `0`: AutoCAD draws such a
        // member on the containing INSERT's layer, and the rule chains through
        // nested blocks (`LayerScope` carries the INSERT's *effective* layer, so
        // one recursion level resolves one level of the chain). All four
        // `ByLayer` styles follow this one resolution, so colour, opacity,
        // lineweight and linetype can never disagree.
        //
        // `ByBlock` is a **different** rule and still walks up the parent chain
        // to the INSERT's already-resolved value; the layer swap does not touch
        // it, so a layer-`0` member cannot inherit twice.
        //
        // A layer with no stored attribute row uses
        // `DrawingDatabase::layer_attributes`'s documented
        // `LayerAttributes::default()` fallback (ACI 7 white, `Continuous`,
        // ByLayer weight, opaque) rather than a second, locally invented
        // default.
        let effective_layer = layers.effective_layer(entity.layer);
        let layer = database.layer_attributes(effective_layer);
        let mut own_alpha = resolve_alpha(attributes.transparency, parent_alpha, layer.opacity);
        let (mut own_color, mut color_unresolved) =
            resolve_color(attributes.color, parent_color, layer.color.rgb);
        // A painted entity is drawn in its material's flat colour and alpha: the
        // paint is a document assignment, so it overrides the entity's own
        // ByLayer/explicit look without writing the element. A material row may
        // also name a document texture; the key is carried onto the display mesh
        // below, where it overrides the mesh's imported base-colour texture but
        // keeps an importer's UVs.
        if let Some(material) = database.materials().assignment(entity.id) {
            let look = material.look();
            own_color = [
                look.color[0] as f32 / 255.0,
                look.color[1] as f32 / 255.0,
                look.color[2] as f32 / 255.0,
            ];
            own_alpha *= look.alpha as f32;
            color_unresolved = false;
        }
        // The whole-entity material texture, if it declares one. `None` leaves
        // the importer's `Mesh.texture`/UVs alone.
        let material_texture = database
            .materials()
            .assignment(entity.id)
            .and_then(|material| material.texture.as_deref());
        let (own_lineweight, lineweight_unresolved) =
            resolve_lineweight(attributes.lineweight, parent_lineweight, layer.lineweight);
        // A layer stores a linetype **name**; its pattern comes from the
        // drawing's linetype table (`None` when the name is not defined there,
        // which stays unresolved rather than becoming invented dashes).
        let layer_linetype = layer_linetype_pattern(database, &layer);
        // The entity's own scale (group `48`) is stored for symbolic linetypes
        // too, so `ByLayer`/`ByBlock` keep the source's factor instead of
        // rendering at the identity.
        let (mut own_linetype, mut linetype_unresolved, linetype_scale) = resolve_linetype(
            attributes.linetype.clone(),
            attributes.linetype_scale,
            parent_linetype,
            layer_linetype.as_ref(),
        );
        // Construction geometry is drawn dashed by the display layer, without
        // changing the stored linetype: the resolved pattern is replaced by a
        // fixed construction dash and the entity's resolved scale is kept. This
        // runs for block members too (expand_instance recurses into
        // expand_entity), so an INSERT's construction entity is dashed as well.
        if attributes.construction {
            own_linetype = LinetypePattern::from_elements([4.0, -2.0]);
            linetype_unresolved = false;
        }
        let representation = self.build_with_attributes(entity, &attributes, context)?;
        out.completeness = weaker_completeness(&out.completeness, &representation.completeness);
        out.diagnostics.extend(representation.diagnostics);
        for fragment in representation.fragments {
            // The database orders a space by the INSERT entity, so a block's
            // children take the INSERT's order rather than their own (which is
            // only meaningful inside the block definition) or a synthetic 0.
            let child_draw_order = fragment.draw_order;
            // A provider may resolve a **primitive's own** colour/lineweight (a
            // table cell's appearance is the case this build has): it then emits
            // a concrete value with the matching `*_unresolved` flag clear
            // instead of the `DEFAULT_*` placeholder. That value wins over the
            // entity-level `ByLayer`/`ByBlock` provenance resolved above, and an
            // unresolved (placeholder) one is replaced exactly as before, so
            // every entity that carries no per-primitive appearance is
            // unchanged.
            let (fragment_color, fragment_color_unresolved) = if fragment.color_unresolved {
                (own_color, color_unresolved)
            } else {
                (fragment.color, false)
            };
            let (fragment_lineweight, fragment_lineweight_unresolved) =
                if fragment.lineweight_unresolved {
                    (own_lineweight, lineweight_unresolved)
                } else {
                    (fragment.lineweight, false)
                };
            match fragment.primitive {
                DisplayPrimitive::Instance {
                    block,
                    transform: insert,
                } => {
                    let proceed = self.expand_instance(
                        database,
                        entity,
                        context,
                        transform,
                        path,
                        depth,
                        draw_order,
                        child_draw_order,
                        layers,
                        effective_layer,
                        own_alpha,
                        own_color,
                        own_lineweight,
                        &own_linetype,
                        linetype_scale,
                        global_lt_scale,
                        inherited_clip,
                        inherited_depth,
                        stack,
                        out,
                        block,
                        &insert,
                        &attributes,
                    )?;
                    if !proceed {
                        continue;
                    }
                }
                DisplayPrimitive::Lines(points) => {
                    emit_polyline(
                        entity,
                        &points,
                        transform,
                        path,
                        &fragment.source,
                        &attributes,
                        own_alpha,
                        fragment_color,
                        fragment_color_unresolved,
                        fragment_lineweight,
                        fragment_lineweight_unresolved,
                        &own_linetype,
                        linetype_unresolved,
                        linetype_scale,
                        draw_order,
                        inherited_clip,
                        inherited_depth,
                        context.packed_line_segments,
                        global_lt_scale,
                        out,
                    );
                }
                DisplayPrimitive::Conic(conic) => {
                    // Slice B flips the emission gate (see
                    // `docs/adr/0008-sdf-conic-rendering.md`): an **eligible**
                    // circle/arc travels as the analytic SDF instance the
                    // renderer draws, instead of being chord-expanded. Every
                    // other conic keeps the chord draw and is counted by
                    // `ConicStats`, so nothing is dropped silently.
                    //
                    // Eligibility is decided on the **transformed** conic: a
                    // non-uniform INSERT turns a circle into an ellipse, which is
                    // slice 2 and must stay chords. The transformed frame keeps
                    // `start`/`sweep` unchanged (an affine map preserves the
                    // parameter), so only `center`/`major`/`minor` move.
                    let transformed =
                        match DisplayPrimitive::Conic(conic.clone()).transformed(transform) {
                            DisplayPrimitive::Conic(transformed) => transformed,
                            _ => unreachable!("transforming a conic yields a conic"),
                        };
                    // The depth band is a z filter on the transformed geometry, so
                    // it is decided once here and both draw paths below obey it.
                    if let Some(band) = inherited_depth {
                        match conic_depth_span(&transformed) {
                            Some((min, max)) if band.excludes(min, max) => continue,
                            Some((min, max)) if !band.contains(min, max) => report_xclip(
                                out,
                                entity,
                                "representation.xclip_depth_straddle",
                                &depth_straddle_message(band),
                            ),
                            Some(_) => {}
                            None => report_xclip(
                                out,
                                entity,
                                "representation.xclip_depth_unsupported",
                                "the conic's z extent is not finite, so the clip depth band is not \
                                 applied to it and it is kept",
                            ),
                        }
                    }
                    let geometric = transformed.is_sdf_circle_arc();
                    let eligible = own_alpha == 1.0
                        && own_linetype.is_continuous()
                        && !context.force_chord_conics
                        && geometric;
                    if let Some(stats) = context.conic_stats.as_deref() {
                        stats.record(geometric, eligible);
                    }
                    if eligible {
                        let mut source = fragment.source;
                        source.instance = path.clone();
                        match inherited_clip {
                            None => out.fragments.push(DisplayFragment {
                                source,
                                geometry_source: attributes.geometry_source.clone(),
                                precision: Precision::Analytic,
                                alpha: own_alpha,
                                color: fragment_color,
                                color_unresolved: fragment_color_unresolved,
                                lineweight: fragment_lineweight,
                                lineweight_unresolved: fragment_lineweight_unresolved,
                                linetype: own_linetype.clone(),
                                linetype_unresolved,
                                linetype_scale,
                                draw_order,
                                primitive: DisplayPrimitive::Conic(transformed),
                            }),
                            Some(region) => {
                                // Analytic slicing: the visible parameter
                                // intervals stay circles/arcs, never chords. A
                                // multi-piece region (a nested intersection)
                                // yields several slices, one per piece.
                                match clip_conic_region(&transformed, region) {
                                    Ok(pieces) => {
                                        for piece in pieces {
                                            out.fragments.push(DisplayFragment {
                                                source: source.clone(),
                                                geometry_source: attributes.geometry_source.clone(),
                                                precision: Precision::Analytic,
                                                alpha: own_alpha,
                                                color: fragment_color,
                                                color_unresolved: fragment_color_unresolved,
                                                lineweight: fragment_lineweight,
                                                lineweight_unresolved:
                                                    fragment_lineweight_unresolved,
                                                linetype: own_linetype.clone(),
                                                linetype_unresolved,
                                                linetype_scale,
                                                draw_order,
                                                primitive: DisplayPrimitive::Conic(Arc::new(piece)),
                                            });
                                        }
                                    }
                                    Err(_) => {
                                        report_xclip(
                                            out,
                                            entity,
                                            "representation.xclip_conic_unclippable",
                                            "the conic parameters are not finite, so the analytic \
                                             conic is kept unclipped",
                                        );
                                        out.fragments.push(DisplayFragment {
                                            source,
                                            geometry_source: attributes.geometry_source.clone(),
                                            precision: Precision::Analytic,
                                            alpha: own_alpha,
                                            color: fragment_color,
                                            color_unresolved: fragment_color_unresolved,
                                            lineweight: fragment_lineweight,
                                            lineweight_unresolved: fragment_lineweight_unresolved,
                                            linetype: own_linetype.clone(),
                                            linetype_unresolved,
                                            linetype_scale,
                                            draw_order,
                                            primitive: DisplayPrimitive::Conic(transformed),
                                        });
                                    }
                                }
                            }
                        }
                    } else {
                        let points = conic.tessellate(chord_tessellation_params(context));
                        emit_polyline(
                            entity,
                            &points,
                            transform,
                            path,
                            &fragment.source,
                            &attributes,
                            own_alpha,
                            fragment_color,
                            fragment_color_unresolved,
                            fragment_lineweight,
                            fragment_lineweight_unresolved,
                            &own_linetype,
                            linetype_unresolved,
                            linetype_scale,
                            draw_order,
                            inherited_clip,
                            inherited_depth,
                            context.packed_line_segments,
                            global_lt_scale,
                            out,
                        );
                    }
                }
                primitive => {
                    // A wide polyline stroke is a filled triangle band, so the
                    // arc-length dash subdivision the `Lines` path performs does
                    // not apply. It is drawn solid and reported here instead of
                    // silently dropping the pattern.
                    if matches!(
                        &primitive,
                        DisplayPrimitive::Mesh(_) | DisplayPrimitive::MeshWithStoredEdges { .. }
                    ) && matches!(
                        &entity.geometry,
                        SemanticGeometry::Polyline { width, .. }
                            if width.is_finite() && *width > 0.0
                    ) && !own_linetype.is_continuous()
                    {
                        out.completeness = weaker_completeness(
                            &out.completeness,
                            &Completeness::Partial(vec![
                                "a wide polyline stroke is drawn solid: dash subdivision of a \
                                 filled band is not implemented"
                                    .into(),
                            ]),
                        );
                        out.diagnostics.push(Diagnostic {
                            object: Some(ObjectId(entity.id.0)),
                            code: "representation.polyline_width_dashes".into(),
                            message: "the wide polyline stroke ignores its dash pattern; it is \
                                      drawn solid"
                                .into(),
                        });
                    }
                    // The material texture is applied before the transform so its
                    // planar UVs are generated in the mesh's own space and every
                    // block instance derived from this primitive shares them.
                    let primitive = apply_material_texture(primitive, material_texture);
                    // Every primitive is transformed first, so the clip
                    // rectangle (already in world space) and the geometry share
                    // one coordinate system.
                    let primitive = primitive.transformed(transform);
                    // The depth band is a z filter, applied before the XY region
                    // clip: a primitive wholly outside the band is omitted exactly
                    // (the same answer a fully-outside line already gets), and one
                    // that straddles it is kept whole and reported — this build
                    // filters by z extent, it does not cut a primitive at a depth
                    // plane.
                    if let Some(band) = inherited_depth {
                        match primitive_depth_span(&primitive) {
                            Some((min, max)) if band.excludes(min, max) => continue,
                            Some((min, max)) if !band.contains(min, max) => report_xclip(
                                out,
                                entity,
                                "representation.xclip_depth_straddle",
                                &depth_straddle_message(band),
                            ),
                            Some(_) => {}
                            None => report_xclip(
                                out,
                                entity,
                                "representation.xclip_depth_unsupported",
                                &format!(
                                    "the {} geometry has no finite z extent, so the clip depth \
                                     band is not applied to it and it is kept",
                                    primitive_depth_kind(&primitive)
                                ),
                            ),
                        }
                    }
                    let emit_piece =
                        |primitive: DisplayPrimitive,
                         color: [f32; 3],
                         alpha: f32,
                         color_unresolved: bool,
                         out: &mut DisplayRepresentation| {
                            let mut source = fragment.source.clone();
                            source.instance = path.clone();
                            // A `Body3d` carries its own derived display cache, and
                            // its precision and producer live on that cache
                            // (`BodyDisplay`), not on the entity-level
                            // `geometry_source` attribute (whose default is
                            // `Analytic`). For this one class the provider-resolved
                            // values therefore win: an analytic body display still
                            // reports `Analytic`, and an approximate one is never
                            // upgraded to it.
                            let body_owns_precision =
                                matches!(&entity.geometry, SemanticGeometry::Body3d(_));
                            let (geometry_source, precision) = if body_owns_precision {
                                (fragment.geometry_source.clone(), fragment.precision.clone())
                            } else {
                                (
                                    attributes.geometry_source.clone(),
                                    precision_for_source(&attributes.geometry_source),
                                )
                            };
                            out.fragments.push(DisplayFragment {
                                source,
                                geometry_source,
                                precision,
                                alpha,
                                color,
                                color_unresolved,
                                lineweight: fragment_lineweight,
                                lineweight_unresolved: fragment_lineweight_unresolved,
                                linetype: own_linetype.clone(),
                                linetype_unresolved,
                                linetype_scale,
                                draw_order,
                                primitive,
                            });
                        };
                    // A body fragment may carry a display alpha of its own
                    // (X-Ray fill mesh: `XRAY_BODY_ALPHA`; its separate edge
                    // overlay stays `1.0`). Fold it into the resolved entity
                    // alpha so X-Ray survives provenance resolution without
                    // changing any other entity's fragment alpha contract.
                    let body_alpha = if matches!(&entity.geometry, SemanticGeometry::Body3d(_)) {
                        own_alpha * fragment.alpha
                    } else {
                        own_alpha
                    };
                    let pieces = super::face_paint::pieces_for(
                        entity,
                        primitive,
                        database.materials(),
                        fragment_color,
                        body_alpha,
                        fragment_color_unresolved,
                        out,
                    );
                    for piece in pieces {
                        let emit =
                            |primitive: DisplayPrimitive, out: &mut DisplayRepresentation| {
                                emit_piece(
                                    primitive,
                                    piece.color,
                                    piece.alpha,
                                    piece.color_unresolved,
                                    out,
                                );
                            };
                        match inherited_clip {
                            None => emit(piece.primitive, out),
                            Some(region) => {
                                emit_clipped(entity, piece.primitive, region, &emit, out);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
