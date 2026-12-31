#![allow(unused_imports, unused_macros)]
use super::*;

impl ImporterBuilder<'_> {
    fn dimension_text(
        &self,
        content: &str,
        position: Point3,
        rotation: f64,
        style: &DimensionStyleValues,
    ) -> SemanticGeometry {
        SemanticGeometry::Text {
            text: content.to_string(),
            position,
            style: style.text_style,
            height: style.text_height,
            rotation,
            font: style.text_font.clone(),
            h_align: TextAlignH::Center,
            v_align: TextAlignV::Middle,
            // Dimension text has no source width boundary.
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        }
    }

    /// Preferred text anchor: the entity's explicit middle point when set, else
    /// the placement the geometry derives from the dimension line.
    fn place_dimension_text(
        &self,
        base: &DimensionBase,
        geometry: &SynthesizedDimension,
        style: &DimensionStyleValues,
        prefix: &str,
        suffix: &str,
    ) -> SemanticGeometry {
        let explicit = p3(base.text_middle_point);
        let position = if cad_geometry::length(explicit) > 1e-9 {
            explicit
        } else {
            geometry.text_position
        };
        let rotation = if base.text_rotation.abs() > 1e-12 {
            base.text_rotation
        } else {
            geometry.text_rotation
        };
        let content = resolve_measurement_text(
            base.text_override(),
            prefix,
            suffix,
            geometry.measurement,
            style,
        );
        self.dimension_text(&content, position, rotation, style)
    }

    fn unsupported_dimension(
        base: &DimensionBase,
        reason: String,
    ) -> (SemanticGeometry, Completeness) {
        let kind = base.dimension_type;
        (
            SemanticGeometry::Opaque {
                type_key: "AcDbDimension".into(),
                version: 1,
                payload: Vec::new(),
            },
            Completeness::Partial(vec![reason, format!("dimension subtype {kind:?}")]),
        )
    }

    /// Convert a dimension into drawable geometry. The 2D synthesis assumes the
    /// world-XY plane; a tilted plane is reported `Partial` instead of being
    /// flattened incorrectly.
    ///
    /// When the source carries a pre-rendered anonymous block (`*D...`), its
    /// expanded members become the dimension's `display` via
    /// [`DimensionGeometry::from_picture`] (ADR 0017 A.6). Otherwise the display
    /// is our shared synthesis.
    ///
    /// The glyph-level horizontal alignment (`TextAlignH`, DXF group 72) is not
    /// parsed by this build: an imported dimension stores the synthesis default
    /// `Center`, which matches our centred placement (declared). `DIMTEDIT`
    /// can change it afterwards; the export does not write group 72 back.
    pub(crate) fn dimension_semantics(
        &mut self,
        d: &Dimension,
    ) -> (SemanticGeometry, Completeness) {
        let base = d.base();
        let normal = p3(base.normal);
        if !cad_geometry::is_finite(normal) || (normal.z.abs() - 1.0).abs() > 1e-6 {
            return Self::unsupported_dimension(
                base,
                "dimension lies off the world-XY plane; synthesis only handles XY".into(),
            );
        }
        let style = self.dim_style_values(&base.style_name, Some(&base.common.extended_data));
        let has_block =
            !base.block_name.is_empty() && self.block_ids.contains_key(&base.block_name);
        if has_block {
            // Recursion guard (review B3): a `*D` block may contain a DIMENSION
            // whose own block reference is already on the expansion stack
            // (directly self-referential, or through a cycle). Without this the
            // member conversion would recurse without bound and overflow the
            // stack. The export side already guards with a block stack
            // (`export/entity.rs`); this is the import-side equivalent. Beyond
            // the guard the whole entity falls back to `Opaque` + `Partial`,
            // never a panic and never a silent success.
            if self
                .dimension_picture_stack
                .iter()
                .any(|name| name == &base.block_name)
            {
                return Self::unsupported_dimension(
                    base,
                    "dimension picture block recursion (cycle) detected; block not expanded".into(),
                );
            }
            if self.dimension_picture_stack.len() >= self.request.limits.max_block_depth {
                return Self::unsupported_dimension(
                    base,
                    "dimension picture block nesting exceeds the import block-depth limit".into(),
                );
            }
            let Some(definition) = dimension_definition(d) else {
                return Self::unsupported_dimension(
                    base,
                    "dimension subtype is not modelled by the domain variant".into(),
                );
            };
            let text_override = base.text_override().map(str::to_string);
            let (members, member_completeness) = match self.dimension_picture_members(base) {
                Ok(result) => result,
                Err(reason) => return Self::unsupported_dimension(base, reason),
            };
            return match DimensionGeometry::from_picture(
                definition,
                base.style_name.clone(),
                style,
                text_override,
                members,
            ) {
                Ok(geometry) => {
                    // N9: fold in the members' own completeness so a picture
                    // built from lossy members is not reported `Complete`. P5b:
                    // also fold in a declared non-decimal DIMLUNIT degradation.
                    let completeness = member_completeness
                        .combine(unit_degradation(geometry.style(), geometry.kind()))
                        .combine(definition_completeness(geometry.kind()));
                    (
                        SemanticGeometry::Dimension(Box::new(geometry)),
                        completeness,
                    )
                }
                Err(_) => {
                    Self::unsupported_dimension(base, "dimension points are degenerate".into())
                }
            };
        }
        if let Some(definition) = dimension_definition(d) {
            let text_override = base.text_override().map(str::to_string);
            return match DimensionGeometry::synthesized(
                definition,
                base.style_name.clone(),
                style,
                text_override,
            ) {
                Ok(geometry) => {
                    let completeness = unit_degradation(geometry.style(), geometry.kind())
                        .combine(definition_completeness(geometry.kind()));
                    (
                        SemanticGeometry::Dimension(Box::new(geometry)),
                        completeness,
                    )
                }
                Err(_) => {
                    Self::unsupported_dimension(base, "dimension points are degenerate".into())
                }
            };
        }
        self.dimension_semantics_unmodelled(d, base, &style)
    }

    /// Expand the anonymous `*D...` picture block into the dimension's display
    /// members, placed by the dimension's block-insertion transform.
    ///
    /// Returns `Err(reason)` when a member cannot be placed under the transform
    /// (for example a `Spline`/`Shape`/`Opaque`); the caller then refuses the
    /// whole entity rather than store a partial picture (ADR 0017 A.5). The
    /// members' combined completeness is returned alongside them so a lossy
    /// picture is not reported `Complete` (review N9).
    ///
    /// The block name is pushed onto [`ImporterBuilder::dimension_picture_stack`]
    /// before the members are converted, so a member dimension that references a
    /// block already being expanded is caught by the guard in
    /// [`ImporterBuilder::dimension_semantics`] instead of recursing (review B3).
    fn dimension_picture_members(
        &mut self,
        base: &DimensionBase,
    ) -> Result<(Vec<SemanticGeometry>, Completeness), String> {
        let name = base.block_name.clone();
        let transform = dimension_transform(base);
        let entities: Vec<EntityType> = self.acad.entities_in_block(&name).cloned().collect();
        self.dimension_picture_stack.push(name);
        let mut members = Vec::with_capacity(entities.len());
        let mut completeness = Completeness::Complete;
        let mut failure: Option<String> = None;
        for entity in entities {
            let common = entity.common().clone();
            let (geometry, member_completeness) = self.convert(&entity, &common);
            match place_dimension_member(geometry, &transform) {
                Some(placed) => {
                    members.push(placed);
                    completeness = completeness.combine(member_completeness);
                }
                None => {
                    failure =
                        Some("dimension picture block has geometry that cannot be placed".into());
                    break;
                }
            }
        }
        self.dimension_picture_stack.pop();
        match failure {
            Some(reason) => Err(reason),
            None => Ok((members, completeness)),
        }
    }

    /// The pre-P5a compound synthesis for the subtypes the domain variant does
    /// not model (arc-length and large-radial).
    fn dimension_semantics_unmodelled(
        &self,
        d: &Dimension,
        base: &DimensionBase,
        style: &DimensionStyleValues,
    ) -> (SemanticGeometry, Completeness) {
        let (geometry, prefix, suffix, completeness) = match d {
            Dimension::Arc(a) => (
                arc_length_geometry(
                    p3(a.center_point),
                    p3(a.first_extension_point),
                    p3(a.second_extension_point),
                    a.arc_start_parameter,
                    a.arc_end_parameter,
                    p3(a.base.normal),
                    style,
                    a.has_leader
                        .then(|| (p3(a.first_leader_point), p3(a.second_leader_point))),
                ),
                "",
                "",
                if a.is_partial {
                    Completeness::Partial(vec![
                        "partial arc dimension; partial-arc marker/leader arrangement not reproduced"
                            .into(),
                    ])
                } else {
                    Completeness::Complete
                },
            ),
            Dimension::LargeRadial(lr) => {
                let override_center = p3(lr.override_center);
                let center = if cad_geometry::length(override_center) > 1e-9 {
                    override_center
                } else {
                    p3(lr.definition_point)
                };
                (
                    large_radial_geometry(center, p3(lr.chord_point), p3(lr.jog_point), lr.jog_angle),
                    "R",
                    "",
                    Completeness::Partial(vec![
                        "large-radial jog is oriented by jog_angle; the reference zigzag jog and text \
                         landing are not reproduced"
                            .into(),
                    ]),
                )
            }
            _ => {
                return Self::unsupported_dimension(base, "dimension points are degenerate".into());
            }
        };
        let Some(geometry) = geometry else {
            return Self::unsupported_dimension(base, "dimension points are degenerate".into());
        };
        let text = self.place_dimension_text(base, &geometry, style, prefix, suffix);
        let mut children = geometry.children;
        children.push(text);
        (SemanticGeometry::Compound(children), completeness)
    }

    /// Convert a LEADER into its polyline path plus the arrowhead at the first
    /// vertex (the arrow point). A spline path is drawn as straight segments and
    /// reported `Partial`; an enabled hookline is reported rather than guessed.
    pub(crate) fn leader_semantics(&self, l: &Leader) -> (SemanticGeometry, Completeness) {
        let points: Vec<Point3> = l.vertices.iter().map(|v| p3(*v)).collect();
        if points.len() < 2 || !points.iter().all(|p| cad_geometry::is_finite(*p)) {
            return (
                SemanticGeometry::Opaque {
                    type_key: "AcDbLeader".into(),
                    version: 1,
                    payload: Vec::new(),
                },
                Completeness::Partial(vec!["leader has fewer than two valid vertices".into()]),
            );
        }
        let normal = p3(l.normal);
        if !cad_geometry::is_finite(normal) || (normal.z.abs() - 1.0).abs() > 1e-6 {
            return (
                SemanticGeometry::Opaque {
                    type_key: "AcDbLeader".into(),
                    version: 1,
                    payload: Vec::new(),
                },
                Completeness::Partial(vec![
                    "leader lies off the world-XY plane; synthesis only handles XY".into(),
                ]),
            );
        }
        let mut completeness = Completeness::Complete;
        if l.path_type == LeaderPathType::Spline {
            completeness =
                Completeness::Partial(vec!["leader spline path drawn as straight segments".into()]);
        }
        let style = self.dim_style_values(&l.dimension_style, Some(&l.common.extended_data));
        // acadrust 0.7.0 gives the hook start the leader's own vertices omit:
        // the last segment ends at it and the hook runs from it to the last
        // vertex. A spline leader has no hook; a non-positive DIMASZ has no
        // size to place one, which stays named Partial.
        let hook_start = l.hookline_start(style.arrow_size);
        if l.hookline_enabled && hook_start.is_none() && l.path_type != LeaderPathType::Spline {
            completeness = completeness.combine(Completeness::Partial(vec![
                "leader hookline is not drawn: the dimension style has no positive arrow size"
                    .into(),
            ]));
        }
        let mut path = points.clone();
        let mut hook = None;
        if let Some(start) = hook_start {
            let hook_point = p3(start);
            if path.len() >= 2 {
                let last_point = points[points.len() - 1];
                let last_index = path.len() - 1;
                path[last_index] = hook_point;
                hook = Some(vec![hook_point, last_point]);
            }
        }
        let mut children = vec![SemanticGeometry::Polyline {
            points: path,
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        }];
        if let Some(hook) = hook {
            children.push(SemanticGeometry::Polyline {
                points: hook,
                bulges: Vec::new(),
                closed: false,
                width: 0.0,
            });
        }
        if l.arrow_enabled {
            let outward = cad_geometry::sub(points[0], points[1]);
            if style.arrow_size > 1e-9 && cad_geometry::length(outward) > 1e-9 {
                children.push(arrowhead(points[0], outward, style.arrow_size));
            }
        }
        (SemanticGeometry::Compound(children), completeness)
    }
}
/// The declared boundaries of the arc-length / large-radial subtypes.
///
/// Both fields are stored and exported faithfully, but the display synthesis
/// approximates the reference arrangement: a partial arc dimension's marker is
/// not drawn differently, and the large-radial jog is oriented by `jog_angle`
/// without the reference zigzag/text-landing rule. Those stay `Partial` so the
/// importer never reports a synthesized picture as reproducible source geometry.
fn definition_completeness(kind: DimensionKind) -> Completeness {
    match kind {
        DimensionKind::ArcLength {
            is_partial: true, ..
        } => Completeness::Partial(vec![
            "partial arc dimension; partial-arc marker/leader arrangement not reproduced".into(),
        ]),
        DimensionKind::LargeRadial { .. } => Completeness::Partial(vec![
            "large-radial jog is oriented by jog_angle; the reference zigzag jog and text landing \
             are not reproduced"
                .into(),
        ]),
        _ => Completeness::Complete,
    }
}
/// The declared degradations of the unit/text format, folded into the
/// dimension's completeness so a desktop/unknown `DIMLUNIT`/`DIMALTU`, an
/// out-of-range `DIMFRAC` or a gradian/radian `DIMAUNIT` is reported `Partial`
/// rather than silently rendered in the fallback format (ADR 0017 F.4).
///
/// The official unit formats (`DIMLUNIT` 1..=5, `DIMALTU` 1..=7), the
/// `DIMTOLJ` tolerance alignment, the `DIMFRAC` fraction style and the angular
/// tolerance/limit composition are implemented, so they no longer add a
/// degradation; `DIMALT` stays not applicable to angular dimensions (official).
pub(crate) fn unit_degradation(style: &DimensionStyleValues, kind: DimensionKind) -> Completeness {
    let mut reasons = Vec::new();
    if let Some(reason) = style.measurement_unit_degradation() {
        reasons.push(reason);
    }
    if let Some(reason) = style.fraction_format_degradation() {
        reasons.push(reason);
    }
    let angular = matches!(kind, DimensionKind::Angular2Ln | DimensionKind::Angular3Pt);
    if angular {
        if let Some(reason) = style.angular_unit_degradation() {
            reasons.push(reason);
        }
    } else if let Some(reason) = style.alternate_unit_degradation() {
        reasons.push(reason);
    }
    if reasons.is_empty() {
        Completeness::Complete
    } else {
        Completeness::Partial(reasons)
    }
}
