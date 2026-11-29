#![allow(unused_imports, unused_macros)]
use super::*;

impl Mapper<'_> {
    /// Convert one source entity into neutral geometry.
    ///
    /// `Ok(None)` means the entity was skipped and a diagnostic was recorded;
    /// it is never silently ignored.
    pub(crate) fn geometry(
        &mut self,
        entity: &Entity,
        resolved: &Resolved,
        object: ObjectId,
    ) -> CadResult<Option<Mapped>> {
        let mapped = match &entity.kind {
            EntityKind::Point { position } => Mapped {
                geometry: SemanticGeometry::Point(domain_point(*position)),
                partial: false,
                type_key: "DgnPoint",
            },
            EntityKind::Line { start, end } => Mapped {
                geometry: SemanticGeometry::Line {
                    start: domain_point(*start),
                    end: domain_point(*end),
                },
                partial: false,
                type_key: "DgnLine",
            },
            EntityKind::Polyline {
                vertices,
                closed,
                normal,
            } => {
                let points: Vec<Point3> = vertices
                    .iter()
                    .map(|vertex| domain_point(vertex.position))
                    .collect();
                let bulges: Vec<f64> = vertices.iter().map(|vertex| vertex.bulge).collect();
                let has_bulge = bulges.iter().any(|bulge| *bulge != 0.0);
                let plane_loss = has_bulge && !is_world_z(domain_vec(*normal));
                Mapped {
                    geometry: SemanticGeometry::Polyline {
                        points,
                        bulges: if has_bulge { bulges } else { Vec::new() },
                        closed: *closed,
                        width: 0.0,
                    },
                    partial: plane_loss,
                    type_key: "DgnPolyline",
                }
            }
            EntityKind::Circle {
                center,
                radius,
                normal,
            } => Mapped {
                geometry: SemanticGeometry::Circle {
                    center: domain_point(*center),
                    normal: normal_or_z(domain_vec(*normal)),
                    radius: *radius,
                },
                partial: false,
                type_key: "DgnCircle",
            },
            EntityKind::Arc {
                center,
                radius,
                start_angle,
                end_angle,
                normal,
            } => {
                let sweep = conic_sweep(*start_angle, *end_angle);
                if !sweep.is_finite() || sweep.abs() < 1e-12 {
                    self.reject(object, "arc has a zero sweep after normalisation");
                    return Ok(None);
                }
                Mapped {
                    geometry: SemanticGeometry::Arc {
                        center: domain_point(*center),
                        normal: normal_or_z(domain_vec(*normal)),
                        radius: *radius,
                        start: *start_angle,
                        sweep,
                    },
                    partial: false,
                    type_key: "DgnArc",
                }
            }
            EntityKind::Ellipse {
                center,
                major_axis,
                ratio,
                start_param,
                end_param,
                normal,
            } => {
                let normal = normal_or_z(domain_vec(*normal));
                let major = domain_vec(*major_axis);
                let major_len = length(major);
                let perpendicular = crate::transform::cross(normal, major);
                if !ratio.is_finite()
                    || *ratio <= 0.0
                    || *ratio > 1.0 + 1e-9
                    || major_len < 1e-12
                    || length(perpendicular) < 1e-12
                {
                    self.reject(
                        object,
                        "ellipse has an unusable axis ratio, collapsed major axis or a normal \
                         parallel to that axis",
                    );
                    return Ok(None);
                }
                Mapped {
                    geometry: SemanticGeometry::Ellipse {
                        center: domain_point(*center),
                        normal,
                        major_axis: major,
                        ratio: ratio.min(1.0),
                        start: *start_param,
                        sweep: conic_sweep(*start_param, *end_param),
                    },
                    partial: false,
                    type_key: "DgnEllipse",
                }
            }
            EntityKind::Spline {
                degree,
                knots,
                control_points,
                weights,
                fit_points,
                closed,
            } => {
                if control_points.len() > *degree as usize {
                    Mapped {
                        geometry: SemanticGeometry::Spline {
                            degree: *degree,
                            knots: knots.clone(),
                            control_points: control_points
                                .iter()
                                .map(|point| domain_point(*point))
                                .collect(),
                            weights: weights.clone(),
                            // The DGN element's own closed flag maps to the domain
                            // flag (the control polygon is stored as read).
                            closed: *closed,
                        },
                        partial: false,
                        type_key: "DgnSpline",
                    }
                } else if fit_points.len() >= 2 {
                    self.note(
                        SPLINE_FIT_POINTS,
                        format!(
                            "spline has {} fit point(s) but no usable control polygon; it was \
                             stored as a polyline through the fit points",
                            fit_points.len()
                        ),
                        Some(object),
                    );
                    Mapped {
                        geometry: SemanticGeometry::Polyline {
                            points: fit_points
                                .iter()
                                .map(|point| domain_point(*point))
                                .collect(),
                            bulges: Vec::new(),
                            closed: *closed,
                            width: 0.0,
                        },
                        partial: true,
                        type_key: "DgnPolyline",
                    }
                } else {
                    self.reject(
                        object,
                        "spline has neither a control polygon nor fit points",
                    );
                    return Ok(None);
                }
            }
            EntityKind::Text {
                position,
                height,
                rotation,
                width_factor,
                value,
                style,
                halign,
                valign,
                normal,
                ..
            } => {
                if !height.is_finite() || *height <= 0.0 {
                    self.reject(object, "text height is not positive and finite");
                    return Ok(None);
                }
                let (h_align, align_loss) = map_halign(*halign);
                if align_loss {
                    self.text_align_losses += 1;
                }
                let plane_loss = !is_world_z(domain_vec(*normal));
                if plane_loss {
                    self.text_plane_losses += 1;
                }
                let (width_factor, width_loss) = if width_factor.is_finite() && *width_factor > 0.0
                {
                    (*width_factor, false)
                } else {
                    self.text_width_losses += 1;
                    (cad_domain::DEFAULT_TEXT_WIDTH_FACTOR, true)
                };
                Mapped {
                    geometry: SemanticGeometry::Text {
                        text: value.clone(),
                        position: domain_point(*position),
                        style: self.style_id(style.as_deref())?,
                        height: *height,
                        rotation: *rotation,
                        font: self.style_font(style.as_deref()),
                        h_align,
                        v_align: map_valign(*valign),
                        wrap_width: None,
                        width_factor,
                        // A DGN text element carries no line-spacing groups.
                        line_spacing: cad_domain::TextLineSpacing::default(),
                        mirrored: false,
                    },
                    partial: align_loss || plane_loss || width_loss,
                    type_key: "DgnText",
                }
            }
            EntityKind::MText {
                position,
                height,
                width,
                rotation,
                plain,
                style,
                attachment,
                normal,
                ..
            } => {
                if !height.is_finite() || *height <= 0.0 {
                    self.reject(object, "multiline text height is not positive and finite");
                    return Ok(None);
                }
                let (h_align, v_align) = map_attachment(*attachment);
                self.mtext_flattened += 1;
                let plane_loss = !is_world_z(domain_vec(*normal));
                if plane_loss {
                    self.text_plane_losses += 1;
                }
                Mapped {
                    geometry: SemanticGeometry::Text {
                        text: plain.clone(),
                        position: domain_point(*position),
                        style: self.style_id(style.as_deref())?,
                        height: *height,
                        rotation: *rotation,
                        font: self.style_font(style.as_deref()),
                        h_align,
                        v_align,
                        wrap_width: cad_domain::wrap_width_from_dxf(*width),
                        width_factor: cad_domain::DEFAULT_TEXT_WIDTH_FACTOR,
                        line_spacing: cad_domain::TextLineSpacing::default(),
                        mirrored: false,
                    },
                    // The stored markup is flattened to its plain text, so the
                    // row is always partial; `plane_loss` has its own diagnostic
                    // and does not need to widen this flag.
                    partial: true,
                    type_key: "DgnText",
                }
            }
            EntityKind::Insert {
                block,
                position,
                scale,
                rotation,
                normal,
                ..
            } => {
                let Some((block, base)) = self.block(block) else {
                    self.missing_blocks += 1;
                    self.note(
                        BLOCK_MISSING,
                        format!(
                            "shared cell instance names block '{block}', which has no definition \
                             in this file; the instance was skipped rather than expanded as an \
                             empty block"
                        ),
                        Some(object),
                    );
                    return Ok(None);
                };
                if self.is_active_block(block) {
                    self.note_depth_limit();
                    return Ok(None);
                }
                let transform = insert_transform(
                    base,
                    domain_point(*position),
                    domain_vec(*scale),
                    *rotation,
                    domain_vec(*normal),
                );
                let determinant = transform.determinant();
                let mirrored = determinant.is_finite() && determinant < 0.0;
                if mirrored {
                    self.mirrored_cells += 1;
                }
                Mapped {
                    geometry: SemanticGeometry::Insert {
                        block,
                        transform,
                        attributes: Vec::new(),
                    },
                    partial: mirrored,
                    type_key: "DgnInsert",
                }
            }
            EntityKind::Image {
                path,
                position,
                u_vector,
                v_vector,
                size_px,
            } => {
                self.rasters += 1;
                let pixels = size_px
                    .filter(|pixels| pixels[0] > 0 && pixels[1] > 0)
                    .map(|pixels| [f64::from(pixels[0]), f64::from(pixels[1])]);
                let origin = domain_point(*position);
                let u = domain_vec(*u_vector);
                let v = domain_vec(*v_vector);
                match pixels {
                    Some(pixels) if length(u) > 0.0 && length(v) > 0.0 => {
                        // cadkit's vectors span the full image; the domain's
                        // `u`/`v` are one pixel's world size.
                        let per_pixel = |vector: Point3, pixels: f64| Point3 {
                            x: vector.x / pixels,
                            y: vector.y / pixels,
                            z: vector.z / pixels,
                        };
                        Mapped {
                            geometry: SemanticGeometry::Image {
                                origin,
                                u: per_pixel(u, pixels[0]),
                                v: per_pixel(v, pixels[1]),
                                pixels,
                                file: path.clone(),
                                clip: None,
                                visible: resolved.visible,
                                adjust: cad_domain::ImageAdjust::default(),
                            },
                            partial: true,
                            type_key: "DgnRaster",
                        }
                    }
                    _ => {
                        let payload = path
                            .as_deref()
                            .map(str::as_bytes)
                            .map(<[u8]>::to_vec)
                            .unwrap_or_default();
                        Mapped {
                            geometry: SemanticGeometry::Opaque {
                                type_key: "DgnRasterReference".into(),
                                version: 1,
                                payload,
                            },
                            partial: true,
                            type_key: "DgnRaster",
                        }
                    }
                }
            }
            EntityKind::Unknown { type_name } => {
                *self.unknown_types.entry(type_name.clone()).or_insert(0) += 1;
                return Ok(None);
            }
            EntityKind::Face { .. } => {
                self.unmodelled("dgn.face", object);
                return Ok(None);
            }
            EntityKind::Polygon { .. } => {
                self.unmodelled("dgn.polygon", object);
                return Ok(None);
            }
            EntityKind::Mesh { .. } => {
                self.unmodelled("dgn.mesh", object);
                return Ok(None);
            }
            EntityKind::Hatch { .. } => {
                self.unmodelled("dgn.hatch", object);
                return Ok(None);
            }
            EntityKind::Leader { .. } => {
                self.unmodelled("dgn.leader", object);
                return Ok(None);
            }
            EntityKind::Viewport { .. } => {
                self.unmodelled("dgn.viewport", object);
                return Ok(None);
            }
            EntityKind::Dimension { .. } => {
                self.unmodelled("dgn.dimension", object);
                return Ok(None);
            }
            // `EntityKind` is `#[non_exhaustive]`: a future variant must be
            // reported, never `unreachable!()`.
            _ => {
                self.unmodelled("dgn.unknown_kind", object);
                return Ok(None);
            }
        };
        Ok(Some(mapped))
    }
}
