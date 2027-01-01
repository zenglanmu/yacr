#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn emit_leaf(
    doc: &mut CadDocument,
    entity: &DbEntity,
    geometry: &SemanticGeometry,
    transform: &Transform3,
    ctx: &EntityContext,
    acc: &mut ExportAccumulator,
) -> CadResult<()> {
    let object = Some(entity.object.id);
    match geometry {
        SemanticGeometry::Line { start, end } => {
            // A stored construct line writes a real XLINE / RAY from its
            // retained record (`base`, unit direction, ray flag), placed by the
            // accumulated INSERT transform for a block member. The finite
            // display segment is only used when no record exists.
            let type_key = entity.object.type_key.as_str();
            if let Some(construct) = ctx
                .database
                .entity_construct_line(entity.id)
                .filter(|construct| construct.matches_type_key(type_key))
            {
                let placed = construct.transformed(transform)?;
                let (common, reasons) = common_for(doc, entity, ctx);
                if placed.ray {
                    let mut ray =
                        acadrust::entities::Ray::new(v3(placed.base), v3(placed.direction));
                    ray.common = common;
                    acc.push(EntityType::Ray(ray), ctx)?;
                    acc.record(object, "ray", with_reasons(MappingOutcome::Exact, reasons));
                } else {
                    let mut xline =
                        acadrust::entities::XLine::new(v3(placed.base), v3(placed.direction));
                    xline.common = common;
                    acc.push(EntityType::XLine(xline), ctx)?;
                    acc.record(
                        object,
                        "xline",
                        with_reasons(MappingOutcome::Exact, reasons),
                    );
                }
                return Ok(());
            }
            let (common, reasons) = common_for(doc, entity, ctx);
            let mut line = DxfLine::new();
            line.start = v3(*start);
            line.end = v3(*end);
            line.normal = Vector3::UNIT_Z;
            line.common = common;
            acc.push(EntityType::Line(line), ctx)?;
            // An XLINE/RAY without a retained construct record (old archive or
            // a copy path that did not carry it) is a finite display segment:
            // write it as a real LINE, but never claim the infinite entity
            // survived. Report the named `export.xline_not_written` /
            // `export.ray_not_written` conversion instead of a silent LINE.
            if let Some(code) = construct_line_not_written_code(type_key) {
                let reason = format!(
                    "{type_key} has no retained construct record (base point, unit direction, \
                     ray flag), so it is written as the finite LINE segment of its display \
                     geometry; the infinite construct-line type is not restored"
                );
                acc.record_converted_code(object, code, vec![reason]);
                return Ok(());
            }
            acc.record(object, "line", with_reasons(MappingOutcome::Exact, reasons));
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            width,
        } => emit_polyline(doc, entity, points, bulges, *closed, *width, ctx, acc)?,
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let (common, reasons) = common_for(doc, entity, ctx);
            let mut circle = DxfCircle::new();
            circle.center = ocs_from_wcs(*normal, *center);
            circle.normal = v3(*normal);
            circle.radius = *radius;
            circle.common = common;
            acc.push(EntityType::Circle(circle), ctx)?;
            acc.record(
                object,
                "circle",
                with_reasons(MappingOutcome::Exact, reasons),
            );
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (common, reasons) = common_for(doc, entity, ctx);
            let mut arc = DxfArc::new();
            arc.center = ocs_from_wcs(*normal, *center);
            arc.normal = v3(*normal);
            arc.radius = *radius;
            // DXF ARC group 50/51 are radians here; acadrust's writer converts
            // them to degrees (`section_writer.rs` writes `.to_degrees()`).
            //
            // A DXF ARC is an undirected point set swept CCW from 50 to 51. A
            // negative (clockwise) sweep covers the same points as the CCW arc
            // between the two endpoints, so emit the angles in the opposite order
            // rather than mirroring the arc into its complement.
            let tau = std::f64::consts::TAU;
            if *sweep < 0.0 {
                arc.start_angle = (*start + *sweep).rem_euclid(tau);
                arc.end_angle = start.rem_euclid(tau);
            } else {
                arc.start_angle = *start;
                arc.end_angle = (*start + *sweep).rem_euclid(tau);
            }
            arc.common = common;
            acc.push(EntityType::Arc(arc), ctx)?;
            acc.record(object, "arc", with_reasons(MappingOutcome::Exact, reasons));
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let (common, reasons) = common_for(doc, entity, ctx);
            let mut ellipse = DxfEllipse::new();
            ellipse.center = v3(*center);
            ellipse.normal = v3(*normal);
            ellipse.major_axis = v3(*major_axis);
            ellipse.minor_axis_ratio = *ratio;
            ellipse.start_parameter = *start;
            ellipse.end_parameter = *start + *sweep;
            ellipse.common = common;
            acc.push(EntityType::Ellipse(ellipse), ctx)?;
            acc.record(
                object,
                "ellipse",
                with_reasons(MappingOutcome::Exact, reasons),
            );
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => {
            let (common, mut reasons) = common_for(doc, entity, ctx);
            let mut spline = DxfSpline::new();
            spline.degree = *degree as i32;
            spline.knots = knots.clone();
            spline.control_points = control_points.iter().map(|p| v3(*p)).collect();
            spline.weights = weights.clone();
            // Round-trip the one flag the domain model carries (DXF group 70
            // bit 1). The control polygon is written exactly as stored: a closed
            // spline is *not* closed by appending a duplicate first point.
            spline.flags.closed = *closed;
            spline.normal = Vector3::UNIT_Z;
            spline.common = common;
            acc.push(EntityType::Spline(spline), ctx)?;
            // `periodic`/`planar`/`linear`/`rational` stay derived from the data
            // (the writer recomputes them from weights and control points); only
            // `closed` is carried as entity metadata.
            reasons.push(
                "SPLINE periodic/planar/linear flags are not carried in the domain model; written \
                 as false"
                    .into(),
            );
            acc.record(object, "spline", MappingOutcome::Converted(reasons));
        }
        SemanticGeometry::Point(position) => {
            let (common, reasons) = common_for(doc, entity, ctx);
            let mut point = DxfPoint::new();
            point.location = v3(*position);
            point.normal = Vector3::UNIT_Z;
            point.common = common;
            acc.push(EntityType::Point(point), ctx)?;
            acc.record(
                object,
                "point",
                with_reasons(MappingOutcome::Exact, reasons),
            );
        }
        SemanticGeometry::Mesh(mesh) => {
            // A mesh with a SOLID/TRACE source class (created by the domain
            // `SOLID` command, or imported from DXF) whose 3–4 coplanar corners
            // and implied triangle fan are exactly a filled-face record is
            // written as that record — SOLID for SOLID, TRACE for TRACE — instead
            // of a polyface mesh. Anything else about that mesh (more corners,
            // per-vertex colours, a different triangulation, a tilted plane)
            // keeps the polyface path below and is declared there with the class
            // it wanted.
            let mut face_refusal: Option<String> = None;
            if let Some(class) = face_class(&entity.object.type_key) {
                match face_record(mesh, class) {
                    Ok(record) => {
                        let (common, reasons) = common_for(doc, entity, ctx);
                        let mut solid = DxfSolid::new(
                            v3(record.corners[0]),
                            v3(record.corners[1]),
                            v3(record.corners[2]),
                            v3(record.corners[3]),
                        );
                        // A filled-face record is planar in its own OCS; both the
                        // created and the imported face are in the +Z plane, so the
                        // extrusion is identity.
                        solid.normal = Vector3::UNIT_Z;
                        // acadrust keeps the SOLID/TRACE class in this one flag and
                        // the writer picks the record type from it.
                        solid.is_trace = record.class.is_trace();
                        solid.common = common;
                        acc.push(EntityType::Solid(solid), ctx)?;
                        // The filled face is written; a base-colour texture on
                        // the source mesh has no DXF record here.
                        record_texture_not_written(acc, entity, mesh, ctx);
                        acc.record(
                            object,
                            "filled_face",
                            with_reasons(MappingOutcome::Exact, reasons),
                        );
                        return Ok(());
                    }
                    Err(reason) => face_refusal = Some(reason),
                }
            }
            let mut base_reasons = Vec::new();
            if let Some(reason) = face_refusal {
                base_reasons.push(format!(
                    "this source could not be written as a filled-face record ({reason}); its \
                     class is not preserved and it is written as a polyface mesh"
                ));
            }
            if ACIS_TESSELLATED_TYPE_KEYS.contains(&entity.object.type_key.as_str()) {
                base_reasons.push(
                    "this mesh was tessellated from ACIS at import; the original SAT/SAB source \
                     is not retained, so it is exported as a polyface mesh, not as a 3DSOLID"
                        .into(),
                );
            }
            emit_polyface_mesh(doc, entity, mesh, base_reasons, ctx, acc)?;
        }
        // A 3D body keeps its exact B-rep in the database. An exact, single-shell,
        // planar, line-bounded solid is written as a real `3DSOLID` carrying the
        // configured ACIS payload (inline SAT text or a SAB/ASM blob, see
        // `super::super::acis` and `super::super::body`); everything else falls back to the derived
        // display cache (a polyface mesh for facets, LINE/POLYLINE3D for
        // edge-only bodies). Never a fabricated payload: any refusal is recorded
        // by name.
        SemanticGeometry::Body3d(body) => emit_body3d(doc, entity, body, ctx, acc)?,
        SemanticGeometry::Text {
            text,
            position,
            style,
            height,
            rotation,
            font,
            h_align,
            v_align,
            wrap_width,
            width_factor,
            line_spacing,
            mirrored,
        } => {
            let style_name = ctx
                .database
                .style(*style)
                .map(|s| s.name.clone())
                .unwrap_or_default();
            let (style_name, mut reasons) = ensure_text_style(doc, &style_name, font.as_deref());
            let (common, extra) = common_for(doc, entity, ctx);
            reasons.extend(extra);
            // Branch precedence: the stored entity type key wins, so an entity
            // imported as MTEXT (`type_key == "AcDbMText"`) re-exports as MTEXT
            // even when its value has no paragraph break. The content
            // heuristics after it are only the compatibility path for text
            // created in the domain database, which has no MTEXT type key of
            // its own (`class_name()` maps every `Text` to `AcDbText`) and
            // stores multi-line content as a literal newline; the `\P`/`\p`
            // checks also catch raw DXF paragraph marks where the type key is
            // `AcDbText`. Deciding by content alone would silently downgrade an
            // imported MTEXT to TEXT, emitting its `\P` as visible text and
            // dropping the wrap boundary.
            let mtext_by_type = entity.object.type_key == "AcDbMText";
            let is_mtext = mtext_by_type
                || text.contains("\\P")
                || text.contains("\\p")
                || text.contains('\n');
            if is_mtext {
                if *width_factor != 1.0 {
                    reasons.push(
                        "MTEXT has no width-factor group (DXF 41 is its reference-rectangle \
                         width here); the horizontal text stretch is not exported"
                            .into(),
                    );
                }
                let mut mtext = MText::new();
                // Verbatim: DXF MTEXT wants the raw `\P` paragraph mark, so the
                // value is never rewritten to newlines here.
                mtext.value = text.clone();
                mtext.insertion_point = v3(*position);
                mtext.height = *height;
                mtext.rotation = *rotation;
                mtext.style = style_name;
                // MIRRTEXT=1 glyph mirroring is carried by the oriented normal
                // (MTEXT has no generation flags): negating Z makes the glyph
                // frame left-handed, which is the reflection this build draws.
                mtext.normal = if *mirrored {
                    Vector3::new(0.0, 0.0, -1.0)
                } else {
                    Vector3::UNIT_Z
                };
                // The wrap boundary is MTEXT's reference-rectangle width
                // (group 41); a single-line TEXT has no equivalent, which the
                // other branch reports. `MText::new()` seeds a placeholder
                // 10.0, so an absent wrap boundary must be written as the DXF
                // "no width limit" 0.0 rather than that fabricated value
                // (acadrust's DXF writer always emits group 41).
                mtext.rectangle_width = wrap_width.unwrap_or(0.0);
                let (attachment, align_reason) = mtext_attachment(*h_align, *v_align);
                mtext.attachment_point = attachment;
                if let Some(reason) = align_reason {
                    reasons.push(reason);
                }
                // DXF groups 73 (style) and 44 (factor). The writer always emits
                // both, so the neutral stored value writes exactly the bytes the
                // pre-line-spacing exporter wrote (`1` / `1.0`, the DXF defaults).
                mtext.line_spacing_style = match line_spacing.style {
                    TextLineSpacingStyle::AtLeast => acadrust::entities::LineSpacingStyle::AtLeast,
                    TextLineSpacingStyle::Exactly => acadrust::entities::LineSpacingStyle::Exactly,
                };
                mtext.line_spacing_factor = line_spacing.effective_factor();
                mtext.common = common;
                acc.push(EntityType::MText(Box::new(mtext)), ctx)?;
                // An entity that already was MTEXT and whose value needs no
                // rewrite is faithful to the database (the unmodelled MTEXT
                // fields were reported at import, not lost here), so it is
                // `Exact` unless the attachment folding above raised a reason.
                // Every other MTEXT here is a TEXT → MTEXT conversion.
                let base = if mtext_by_type && !text.contains('\n') && !text.contains('\r') {
                    MappingOutcome::Exact
                } else {
                    reasons.push("multi-line text written as MTEXT".into());
                    MappingOutcome::Converted(Vec::new())
                };
                acc.record(object, "text_mtext", with_reasons(base, reasons));
            } else {
                if wrap_width.is_some() {
                    reasons.push(
                        "single-line TEXT has no wrap boundary; the width is not exported".into(),
                    );
                }
                if !line_spacing.is_default() {
                    reasons.push(
                        "single-line TEXT has no line-spacing groups (DXF 44/73); the stored \
                         factor and style are not exported"
                            .into(),
                    );
                }
                let mut dxf_text = DxfText::new();
                dxf_text.value = text.clone();
                dxf_text.insertion_point = v3(*position);
                dxf_text.height = *height;
                dxf_text.rotation = *rotation;
                // DXF TEXT group 41 is the horizontal width scale; the stored
                // factor is written verbatim (the neutral 1.0 round-trips).
                dxf_text.width_factor = *width_factor;
                dxf_text.style = style_name;
                dxf_text.horizontal_alignment = map_h_align(*h_align);
                dxf_text.vertical_alignment = map_v_align(*v_align);
                // Inverse of the import rule: a non-default alignment is anchored
                // at the alignment point (group 11), so the export must write it.
                if (*h_align, *v_align) != (TextAlignH::Left, TextAlignV::Baseline) {
                    dxf_text.alignment_point = Some(v3(*position));
                }
                dxf_text.normal = Vector3::UNIT_Z;
                // DXF TEXT group 71 bit 2 is the "backward" (mirrored) flag.
                // Only the bit this build models is written; the upside-down
                // bit 4 has no representation and is reported at import.
                dxf_text.generation_flags = if *mirrored { 2 } else { 0 };
                dxf_text.common = common;
                acc.push(EntityType::Text(dxf_text), ctx)?;
                acc.record(object, "text", with_reasons(MappingOutcome::Exact, reasons));
            }
        }
        SemanticGeometry::Shape { .. } => acc.record(
            object,
            "shape",
            MappingOutcome::Dropped(vec![
                "SHX shape glyph has no DXF representation without its shape file".into(),
            ]),
        ),
        SemanticGeometry::Image { adjust, .. } => acc.record(
            object,
            "image",
            MappingOutcome::Dropped(vec![
                "raster image is not exported (external resource), so its display transfer \
                 is not written either"
                    .into(),
                format!(
                    "the image display transfer (brightness {}, contrast {}, fade {}, \
                     monochrome {}) is not exported with the dropped raster image",
                    adjust.brightness, adjust.contrast, adjust.fade, adjust.monochrome
                ),
            ]),
        ),
        SemanticGeometry::Mask { .. } => acc.record(
            object,
            "mask",
            MappingOutcome::Dropped(vec![
                "wipeout/mask has no DXF representation in this export".into(),
            ]),
        ),
        // ADR-0055: an `ATTDEF` is written as a real block member through the
        // normal member path, carrying its tag/prompt/default/flags/placement.
        SemanticGeometry::AttributeDefinition(definition) => {
            super::super::attribute::emit_definition(doc, entity, definition, ctx, acc)?;
        }
        SemanticGeometry::Opaque { type_key, .. } => acc.record(
            object,
            "opaque",
            MappingOutcome::Dropped(vec![format!(
                "opaque/proxy geometry '{type_key}' has no DXF representation"
            )]),
        ),
        SemanticGeometry::Dimension(dimension) => {
            super::super::dimension::emit_dimension(doc, entity, dimension, ctx, acc)?;
        }
        SemanticGeometry::Hatch(hatch) => {
            super::super::hatch::emit_hatch(doc, entity, hatch, ctx, acc)?;
        }
        // A MULTILEADER is written by the dedicated entity writer before this
        // point; reaching here is a programming error, not a silent drop.
        SemanticGeometry::MultiLeader(_) => {
            acc.record(
                object,
                "internal",
                MappingOutcome::Dropped(vec![
                    "multileader reached the leaf mapper; it is written by the dedicated \
                     MULTILEADER writer"
                        .into(),
                ]),
            );
        }
        // Insert and Compound are handled before this point; a leaf here would be
        // a programming error, and must not be silently dropped.
        SemanticGeometry::Insert { .. } | SemanticGeometry::Compound(_) => {
            acc.record(
                object,
                "internal",
                MappingOutcome::Dropped(vec![
                    "insert/compound reached the leaf mapper; not emitted".into(),
                ]),
            );
        }
        // A TABLE is written by the dedicated entity writer before this point.
        SemanticGeometry::Table(_) => {
            acc.record(
                object,
                "internal",
                MappingOutcome::Dropped(vec![
                    "table reached the leaf mapper; it is written by the dedicated TABLE writer"
                        .into(),
                ]),
            );
        }
        // Point clouds are a native document resource with no DXF/DWG writer;
        // report the object-level drop instead of silently omitting the entity.
        SemanticGeometry::PointCloud { .. } => {
            acc.record(
                object,
                "pointcloud",
                MappingOutcome::Dropped(vec![
                    "point clouds have no DXF/DWG export model in this build".into(),
                ]),
            );
        }
    }
    Ok(())
}
