#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn convert(
        &mut self,
        entity: &EntityType,
        common: &EntityCommon,
    ) -> (SemanticGeometry, Completeness) {
        match entity {
            EntityType::Line(l) => (
                SemanticGeometry::Line {
                    start: p3(l.start),
                    end: p3(l.end),
                },
                Completeness::Complete,
            ),
            EntityType::Circle(c) => (
                SemanticGeometry::Circle {
                    // A CIRCLE stores its centre in OCS; the extrusion normal
                    // defines the plane. `center_wcs` runs the AutoCAD
                    // arbitrary-axis frame so a tilted circle is placed in its
                    // own plane, not flattened onto world XY (audit B23/B31).
                    center: p3(c.center_wcs()),
                    normal: p3(c.normal),
                    radius: c.radius,
                },
                Completeness::Complete,
            ),
            EntityType::Arc(a) => (
                SemanticGeometry::Arc {
                    center: p3(a.center_wcs()),
                    normal: p3(a.normal),
                    radius: a.radius,
                    start: a.start_angle,
                    // Angles are measured in the OCS frame `arbitrary_axis`
                    // rebuilds from the same normal, so the arc keeps its
                    // sweep and side.
                    sweep: normalize_sweep(a.end_angle - a.start_angle),
                },
                Completeness::Complete,
            ),
            EntityType::Ellipse(e) => ellipse_semantics(e),
            EntityType::Point(p) => {
                let geometry = SemanticGeometry::Point(p3(p.location));
                // DXF group 50 turns the point's display figure; acadrust
                // reads/writes it in degrees (stored in radians on `Point`).
                // The domain's `Point` geometry has no rotation field, so a
                // turned point is a named partial rather than a silent loss.
                if p.x_axis_angle != 0.0 {
                    let reason =
                        "POINT display rotation (DXF group 50) is not modelled".to_string();
                    if self.reported_reasons.insert(reason.clone()) {
                        self.diagnostics.push(Diagnostic {
                            object: None,
                            code: "import.point_partial".into(),
                            message: format!(
                                "POINT x_axis_angle {} rad is not modelled; only the location is \
                                 kept",
                                p.x_axis_angle
                            ),
                        });
                    }
                    (geometry, Completeness::Partial(vec![reason]))
                } else {
                    (geometry, Completeness::Complete)
                }
            }
            EntityType::LwPolyline(pl) => {
                let normal = p3(pl.normal);
                let points = polyline_ocs_points(
                    normal,
                    pl.elevation,
                    pl.vertices.iter().map(|v| (v.location.x, v.location.y)),
                );
                let raw_bulges: Vec<f64> = pl.vertices.iter().map(|v| v.bulge).collect();
                let bulges = polyline_ocs_bulges(normal, &raw_bulges);
                let has_taper = pl
                    .vertices
                    .iter()
                    .any(|v| v.start_width.abs() > 1e-12 || v.end_width.abs() > 1e-12);
                let (width, width_reason) = polyline_uniform_width(pl.constant_width, has_taper);
                let mut completeness = polyline_completeness(normal, pl.vertices.len(), &bulges);
                if let Some(reason) = width_reason {
                    completeness = completeness.combine(Completeness::Partial(vec![reason.into()]));
                }
                (
                    SemanticGeometry::Polyline {
                        points,
                        bulges,
                        closed: pl.is_closed,
                        width,
                    },
                    completeness,
                )
            }
            EntityType::Polyline2D(pl) => {
                let normal = p3(pl.normal);
                let points = polyline_ocs_points(
                    normal,
                    pl.elevation,
                    pl.vertices.iter().map(|v| (v.location.x, v.location.y)),
                );
                let raw_bulges: Vec<f64> = pl.vertices.iter().map(|v| v.bulge).collect();
                let bulges = polyline_ocs_bulges(normal, &raw_bulges);
                let closed = pl.flags.bits() & 1 != 0;
                // The 2D POLYLINE header carries a default start/end width pair;
                // it is a uniform width only when the two are equal and no vertex
                // overrides it. A vertex width that differs from the header —
                // including an explicit zero in a wide polyline, which acadrust
                // 0.7.0 preserves through DXF 40/41 — is an override, so it is
                // a taper and keeps 0 + a partial diagnostic rather than an
                // invented uniform value.
                let header_uniform = (pl.start_width - pl.end_width).abs() <= 1e-12;
                let vertex_taper = pl.vertices.iter().any(|v| {
                    (v.start_width - pl.start_width).abs() > 1e-12
                        || (v.end_width - pl.end_width).abs() > 1e-12
                });
                let constant = if header_uniform { pl.start_width } else { 0.0 };
                let (width, width_reason) =
                    polyline_uniform_width(constant, !header_uniform || vertex_taper);
                let mut completeness = polyline_completeness(normal, pl.vertices.len(), &bulges);
                if let Some(reason) = width_reason {
                    completeness = completeness.combine(Completeness::Partial(vec![reason.into()]));
                }
                // The exposed per-vertex / SEQEND lineweight overrides have no
                // field in the domain polyline; name the loss instead of
                // drawing every segment with the polyline's own lineweight.
                let display_overrides = pl
                    .vertices
                    .iter()
                    .any(|v| v.line_weight != acadrust::types::LineWeight::ByLayer)
                    || pl.seqend_line_weight != acadrust::types::LineWeight::ByLayer;
                if display_overrides {
                    let reason = "per-vertex or SEQEND lineweight overrides are not modelled";
                    if self.reported_reasons.insert(reason.to_string()) {
                        self.diagnostics.push(Diagnostic {
                            object: None,
                            code: "import.polyline_display_partial".into(),
                            message: reason.to_string(),
                        });
                    }
                    completeness = completeness.combine(Completeness::Partial(vec![reason.into()]));
                }
                (
                    SemanticGeometry::Polyline {
                        points,
                        bulges,
                        closed,
                        width,
                    },
                    completeness,
                )
            }
            EntityType::Polyline3D(pl) => {
                let points: Vec<Point3> = pl.vertices.iter().map(|v| p3(v.position)).collect();
                (
                    SemanticGeometry::Polyline {
                        points,
                        bulges: Vec::new(),
                        closed: pl.flags.closed,
                        width: 0.0,
                    },
                    Completeness::Complete,
                )
            }
            EntityType::Text(t) => {
                let (h_align, v_align) = (
                    map_h_align(t.horizontal_alignment),
                    map_v_align(t.vertical_alignment),
                );
                // DXF places aligned text at the alignment point when one is set.
                let position = if t.alignment_point.is_some()
                    && (h_align != TextAlignH::Left || v_align != TextAlignV::Baseline)
                {
                    t.alignment_point.unwrap_or(t.insertion_point)
                } else {
                    t.insertion_point
                };
                // TEXT stores its alignment point and rotation in OCS; a `-Z`
                // extrusion mirrors both (see `text_ocs_placement`).
                let (position, rotation) =
                    text_ocs_placement(p3(t.normal), p3(position), t.rotation);
                // DXF group 41 is the horizontal width scale. A zero, negative
                // or non-finite value cannot be stored (the write validator
                // rejects it), so it is reported and falls back to the neutral
                // factor instead of being silently kept or dropped.
                let (mirrored, flag_reason) = text_generation_flags(t.generation_flags);
                let flag_completeness = match flag_reason {
                    Some(reason) => {
                        if self.reported_reasons.insert(reason.to_string()) {
                            self.diagnostics.push(Diagnostic {
                                object: None,
                                code: "import.text_partial".into(),
                                message: format!(
                                    "the TEXT generation flags (group 71) are {}, which this \
                                     build cannot draw; only the backward/mirror bit 0x2 is kept",
                                    t.generation_flags
                                ),
                            });
                        }
                        Completeness::Partial(vec![reason.into()])
                    }
                    None => Completeness::Complete,
                };
                let (width_factor, width_completeness) =
                    match text_width_factor_from_dxf(t.width_factor) {
                        Some(factor) => (factor, Completeness::Complete),
                        None => {
                            let reason = "text.width_factor_degenerate";
                            if self.reported_reasons.insert(reason.to_string()) {
                                self.diagnostics.push(Diagnostic {
                                    object: None,
                                    code: "import.text_partial".into(),
                                    message: format!(
                                        "the TEXT width factor (group 41) is {0}, which cannot \
                                         be stored; the neutral factor {1} is used instead",
                                        t.width_factor, DEFAULT_TEXT_WIDTH_FACTOR
                                    ),
                                });
                            }
                            (
                                DEFAULT_TEXT_WIDTH_FACTOR,
                                Completeness::Partial(vec![reason.into()]),
                            )
                        }
                    };
                let mut completeness = width_completeness.combine(flag_completeness);
                // Reading a TEXT never evaluates its field objects: the cached
                // display text is kept verbatim as static text and the field
                // content is declared Partial when field objects are attached.
                if let Some(field_completeness) =
                    self.field_text_host("TEXT", t.common.handle, &t.value)
                {
                    completeness = completeness.combine(field_completeness);
                }
                (
                    SemanticGeometry::Text {
                        text: t.value.clone(),
                        position,
                        style: self.style_id(&t.style),
                        height: t.height,
                        rotation,
                        font: self.style_font(&t.style),
                        h_align,
                        v_align,
                        // DXF TEXT has no width boundary.
                        wrap_width: None,
                        width_factor,
                        // A single-line TEXT has no line-spacing groups.
                        line_spacing: TextLineSpacing::default(),
                        mirrored,
                    },
                    completeness,
                )
            }
            EntityType::MText(t) => {
                let (h_align, v_align) = attach_align(t.attachment_point);
                // ADR 0019 decision H: the domain `Text` variant has no columns,
                // background fill or drawing direction, so folding MTEXT into it
                // is lossy. Report `Partial` with the named reasons instead of
                // the old (false) `Complete`. Line spacing is no longer one of
                // them: it is modelled and carried below. Each reason is
                // reported once per import so a text-heavy drawing does not bury
                // the report in duplicates.
                let mut completeness = Completeness::Partial(
                    MTEXT_UNMODELLED.iter().map(|r| (*r).to_string()).collect(),
                );
                for reason in MTEXT_UNMODELLED {
                    if self.reported_reasons.insert(reason.to_string()) {
                        self.diagnostics.push(Diagnostic {
                            object: None,
                            code: "import.text_partial".into(),
                            message: reason.to_string(),
                        });
                    }
                }
                // DXF groups 44 (factor) and 73 (style).
                let (line_spacing, degenerate_line_spacing) =
                    self.mtext_line_spacing(t.line_spacing_factor, t.line_spacing_style);
                if degenerate_line_spacing {
                    completeness = completeness.combine(Completeness::Partial(vec![
                        DEGENERATE_LINE_SPACING_FACTOR.into(),
                    ]));
                }
                // A negative extrusion normal is this build's MTEXT mirror
                // convention (acadrust's own MIRROR negates `normal` for
                // `MIRRTEXT=1`, because MTEXT has no generation flags). The
                // glyph-frame reflection is stored in `mirrored`.
                let mtext_mirrored = t.normal.z < 0.0;
                if let Some(field_completeness) =
                    self.field_text_host("MTEXT", t.common.handle, &t.value)
                {
                    completeness = completeness.combine(field_completeness);
                }
                (
                    SemanticGeometry::Text {
                        text: t.value.clone(),
                        position: p3(t.insertion_point),
                        style: self.style_id(&t.style),
                        height: t.height,
                        rotation: t.rotation,
                        font: self.style_font(&t.style),
                        h_align,
                        v_align,
                        // MTEXT's reference-rectangle width (group 41) is still
                        // dropped by this importer; only MLEADER populates the
                        // wrap boundary for now.
                        wrap_width: None,
                        // MTEXT has no width-factor group; the factor is neutral.
                        width_factor: DEFAULT_TEXT_WIDTH_FACTOR,
                        line_spacing,
                        mirrored: mtext_mirrored,
                    },
                    completeness,
                )
            }
            EntityType::Spline(s) => spline_semantics(s),
            EntityType::Solid(s) => {
                let (geometry, completeness) = solid_mesh_semantics(s);
                // The shared helper labels a non-finite corner with the combined
                // `AcDbTrace` class. Keep SOLID and TRACE apart even in the
                // unrepresentable placeholder, so nothing downstream (the export
                // drop report included) sees the wrong class.
                let geometry = match geometry {
                    SemanticGeometry::Opaque {
                        version, payload, ..
                    } => SemanticGeometry::Opaque {
                        type_key: entity_class_name(entity),
                        version,
                        payload,
                    },
                    other => other,
                };
                (geometry, completeness)
            }
            EntityType::Face3D(f) => {
                // A 3DFACE stores its corners in WCS and in boundary order
                // (first, second, third, fourth), unlike SOLID/TRACE
                // (docs/layouts.md §4, audit B31).
                let m = quad_mesh([
                    p3(f.first_corner),
                    p3(f.second_corner),
                    p3(f.third_corner),
                    p3(f.fourth_corner),
                ]);
                (SemanticGeometry::Mesh(m), Completeness::Complete)
            }
            EntityType::Insert(i) => self.insert_semantics(i),
            EntityType::Unknown(u) => {
                self.proxy_geometry(&u.dxf_name, entity, common, u.raw_dwg_data.as_deref())
            }
            EntityType::Extended(x) if x.class_name() == "ACAD_PROXY_ENTITY" => {
                self.proxy_geometry(x.class_name(), entity, common, None)
            }
            EntityType::Extended(x) => self.extended_semantics(x),
            EntityType::Hatch(h) => self.hatch_semantics(h),
            // A DIMENSION becomes a `SemanticGeometry::Dimension`: with a
            // pre-rendered `*D...` block its display is the expanded picture,
            // otherwise it is our synthesis (ADR 0017 A.6).
            EntityType::Dimension(d) => self.dimension_semantics(d),
            EntityType::Leader(l) => self.leader_semantics(l),
            EntityType::Polyline(pl) => (
                polyline_semantics(
                    pl.vertices.iter().map(|v| p3(v.location)).collect(),
                    pl.is_closed(),
                ),
                Completeness::Complete,
            ),
            // ADR-0055: an ATTDEF is a block-definition member of its own class,
            // not a flattened TEXT. The definition carries the tag, prompt,
            // default, flags and the placement in the block's local frame.
            EntityType::AttributeDefinition(a) => self.attribute_definition_semantics(a),
            // An ATTRIB that reached the entity walk with no owning INSERT keeps
            // its pre-M2 Text fallback, but the loss is declared: ownership is
            // never guessed. `insert_semantics` consumes the values acadrust
            // attached to a reference, so this arm is the genuinely orphan case.
            EntityType::AttributeEntity(a) => {
                let (position, rotation) =
                    text_ocs_placement(p3(a.normal), p3(a.insertion_point), a.rotation);
                let geometry = self.attribute_fallback_text(
                    &a.text_style,
                    a.value.clone(),
                    position,
                    a.height,
                    rotation,
                );
                let reason =
                    "attribute value has no owning INSERT; drawn as plain TEXT".to_string();
                if self.reported_reasons.insert(reason.clone()) {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.orphan_attrib".into(),
                        message: format!(
                            "attribute {:?} (handle {:X}) has no owning INSERT; it is drawn as a \
                             plain TEXT and its tag/flags are not stored",
                            a.tag,
                            a.common.handle.value()
                        ),
                    });
                }
                let mut completeness = Completeness::Partial(vec![reason]);
                if let Some(field_completeness) =
                    self.field_static_host("ATTRIB", a.common.handle, &a.value)
                {
                    completeness = completeness.combine(field_completeness);
                }
                (geometry, completeness)
            }
            // The three mesh kinds keep only vertices and face topology, so
            // `Complete` was a false claim. Each dropped *class* of data is a
            // named reason, reported once per import like the MTEXT fold.
            //
            // A SUBD MESH draws its base control cage: `subdivision_level` is
            // ignored, so the smoothed surface is not what appears on screen.
            EntityType::Mesh(m) => (
                subd_mesh_semantics(m),
                self.named_partial("import.subd_mesh_partial", &SUBD_MESH_UNMODELLED),
            ),
            // A POLYFACE MESH erases the negative-index invisible-edge flag.
            EntityType::PolyfaceMesh(m) => (
                polyface_mesh_semantics(m),
                self.named_partial("import.polyface_mesh_partial", &POLYFACE_MESH_UNMODELLED),
            ),
            // A POLYGON MESH is the flat M x N grid: closed/smoothed forms are
            // not stitched or smoothed.
            EntityType::PolygonMesh(m) => (
                polygon_mesh_semantics(m),
                self.named_partial("import.polygon_mesh_partial", &POLYGON_MESH_UNMODELLED),
            ),
            EntityType::Wipeout(w) => wipeout_semantics(w),
            EntityType::Helix(h) => spline_semantics(&h.spline),
            // A VIEWPORT's drawn frame is its clip boundary when it has one
            // (VPCLIP), so the frame follows the boundary entity (group 340)
            // instead of always being the viewport rectangle.
            EntityType::Viewport(v) => viewport_frame_semantics(v, self.acad),
            EntityType::MLine(m) => self.mline_semantics(m),
            EntityType::Tolerance(t) => {
                // The frame sizes come from the entity's stored R13/R14
                // values or, when the file stores none (every R2000+ DWG and
                // DXF), its DIMSTYLE with the entity's DSTYLE overrides
                // applied. A style the drawing does not define is reported
                // instead of pinning the metric Standard.
                let style = self
                    .tolerance_dim_style(&t.dimension_style_name, Some(&t.common.extended_data));
                let (frame, _width, _height, text_height, gap) = tolerance_frame(t, style.as_ref());
                let uses_style_height = !(t.text_height.is_finite() && t.text_height > 0.0);
                let uses_style_gap = !(t.dimension_gap.is_finite() && t.dimension_gap > 0.0);
                let style_missing = style.is_none() && (uses_style_height || uses_style_gap);
                let style_name = style
                    .as_ref()
                    .map(|style| style.text_style_name.clone())
                    .unwrap_or_else(|| self.dim_text_style(&t.dimension_style_name));
                // GDT-font notation (`{\Fgdt;j}`, `\Fgdt;`) draws the shared
                // vector glyphs and text runs; text without a GDT switch keeps
                // the pre-existing single-text compound byte-for-byte.
                let gdt = gdt_tolerance_build(
                    &t.text,
                    p3(t.insertion_point),
                    p3(t.direction),
                    text_height,
                    self.style_id(&style_name),
                    self.style_font(&style_name),
                );
                let mut reasons = if gdt.geometry.is_some() {
                    vec![format!(
                        "tolerance frame width is estimated from the compartment character \
                         count; the frame sizes the text at height {text_height} from its stored \
                         R13/R14 sizes or its resolved DIMSTYLE/DSTYLE"
                    )]
                } else {
                    vec![format!(
                        "tolerance frame width is estimated from the text length; the frame sizes \
                         the text at height {text_height} and gap {gap} from its stored R13/R14 \
                         sizes or its resolved DIMSTYLE/DSTYLE"
                    )]
                };
                if style_missing {
                    let reason = format!(
                        "tolerance dimension style {:?} is missing from the drawing; the frame \
                         uses height {text_height} and gap {gap} (acadrust's 0.18 / 0.09 fallback \
                         for the sizes the entity does not store)",
                        t.dimension_style_name
                    );
                    if self.reported_reasons.insert(reason.clone()) {
                        self.diagnostics.push(Diagnostic {
                            object: None,
                            code: "import.tolerance_style_missing".into(),
                            message: reason.clone(),
                        });
                    }
                    reasons.push(reason);
                }
                for issue in &gdt.symbol_issues {
                    if self.reported_reasons.insert(issue.clone()) {
                        self.diagnostics.push(Diagnostic {
                            object: None,
                            code: "import.tolerance_gdt_symbol".into(),
                            message: issue.clone(),
                        });
                    }
                }
                reasons.extend(gdt.reasons);
                let geometry = match gdt.geometry {
                    Some(geometry) => geometry,
                    None => {
                        let text = self.attribute_fallback_text(
                            &style_name,
                            t.text.clone(),
                            p3(t.insertion_point),
                            text_height,
                            0.0,
                        );
                        SemanticGeometry::Compound(vec![frame, text])
                    }
                };
                (geometry, Completeness::Partial(reasons))
            }
            EntityType::MultiLeader(ml) => self.multileader_semantics(ml),
            EntityType::Ray(r) => {
                self.construct_line_semantics(p3(r.base_point), p3(r.direction), true)
            }
            EntityType::XLine(x) => {
                self.construct_line_semantics(p3(x.base_point), p3(x.direction), false)
            }
            EntityType::Table(t) => self.table_semantics(t),
            // A GEOMAPIMAGE is read as a `RasterImage` whose `stored_class`
            // carries the online map (pixels and map metadata). That payload
            // needs a document image resource, which only the builder can
            // record; every other RasterImage keeps the old conversion
            // byte-for-byte.
            EntityType::RasterImage(img) => match img
                .stored_class
                .as_ref()
                .and_then(|class| class.online_map.as_deref())
            {
                Some(map) => self.geomapimage_semantics(img, map),
                None => raster_image_semantics(img),
            },
            EntityType::Shape(s) => {
                let code = if s.shape_number > 0 {
                    s.shape_number as u32
                } else {
                    0
                };
                let completeness = if code == 0 && !s.shape_name.is_empty() {
                    Completeness::Partial(vec![
                        "shape is referenced by name; only shape codes are resolved".into(),
                    ])
                } else {
                    Completeness::Complete
                };
                (
                    SemanticGeometry::Shape {
                        shape_name: s.shape_name.clone(),
                        code,
                        position: p3(s.insertion_point),
                        size: s.size,
                        rotation: s.rotation,
                        font: self.style_font(&s.style_name),
                    },
                    completeness,
                )
            }
            EntityType::Ole2Frame(f) => ole2frame_semantics(f),
            EntityType::ViewBorder(v) => view_border_semantics(v),
            EntityType::SectionSymbol(s) => section_symbol_semantics(s),
            EntityType::Underlay(u) => underlay_semantics(u),
            EntityType::Light(l) => {
                // Lights are not modelled: `light_semantics` draws at most the
                // optional plot glyph. Record that the source light itself was
                // not imported instead of leaving only a per-entity status.
                let (geometry, completeness) = light_semantics(l);
                let reason =
                    "LIGHT is not modelled; only an optional plot glyph is drawn".to_string();
                if self.reported_reasons.insert(reason.clone()) {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.light_unmodelled".into(),
                        message: format!(
                            "LIGHT handle {:X} (type {}): light sources are not modelled; only \
                             an optional plot glyph is drawn",
                            l.common.handle.value(),
                            l.light_type
                        ),
                    });
                }
                (
                    geometry,
                    completeness.combine(Completeness::Partial(vec![reason])),
                )
            }
            EntityType::Solid3D(s) => self.acis_semantics(entity, &s.acis_data),
            EntityType::Region(r) => self.acis_semantics(entity, &r.acis_data),
            EntityType::Body(b) => self.acis_semantics(entity, &b.acis_data),
            EntityType::Surface(s) => self.acis_semantics(entity, &s.acis_data),
            other => (
                SemanticGeometry::Opaque {
                    type_key: entity_class_name(other),
                    version: 1,
                    payload: Vec::new(),
                },
                Completeness::Unverified,
            ),
        }
    }
}
