#![allow(unused_imports, unused_macros)]
use super::*;

impl HatchGeometry {
    /// Build a hatch on the creation path (ADR A.3).
    ///
    /// Rejects a boundary this build cannot represent exactly: a degenerate
    /// plane, fewer than three finite vertices, a self-intersecting loop, rings
    /// that cross or touch, duplicate rings, and a fill that cannot be
    /// generated. The import path uses [`Self::from_import`] instead, which
    /// keeps today's honest degradation (ADR B6: import does not adopt the
    /// creation-path rejections).
    pub fn new(
        loops: Vec<HatchLoop>,
        plane: HatchPlane,
        style: HatchStyle,
        fill: HatchFill,
        seeds: Vec<[f64; 2]>,
        pixel_size: Option<f64>,
        pattern_type: HatchPatternType,
    ) -> CadResult<Self> {
        validate_creation(&loops, &plane)?;
        let mut hatch = HatchGeometry {
            loops,
            plane,
            style,
            fill,
            seeds,
            pixel_size,
            pattern_type,
            // A freshly created hatch has no phase displacement: the rows the
            // caller supplies are the definition, so the pattern starts at their
            // own origin.
            pattern_origin: [0.0, 0.0],
            // Creation never reads a source handle: the caller attaches the
            // recorded association with `with_associativity` once it knows the
            // entity ids it built the loops from.
            assoc: None,
            display: Vec::new(),
        };
        let (display, reasons) = hatch.build_display();
        if let Some(reason) = reasons.into_iter().next() {
            return Err(CadError::InvalidInput(format!(
                "cannot build the hatch display: {reason}"
            )));
        }
        hatch.display = display;
        Ok(hatch)
    }

    /// Build a hatch from imported data, degrading honestly (ADR B6).
    ///
    /// The returned reasons are the display degradations (boundary-only fills,
    /// unsupported gradients); the importer folds them into its `Completeness`.
    /// Nothing is ever rejected: a loop set that cannot be filled still shows
    /// its boundaries.
    #[allow(clippy::too_many_arguments)]
    pub fn from_import(
        loops: Vec<HatchLoop>,
        plane: HatchPlane,
        style: HatchStyle,
        fill: HatchFill,
        seeds: Vec<[f64; 2]>,
        pixel_size: Option<f64>,
        pattern_type: HatchPatternType,
    ) -> (Self, Vec<String>) {
        let mut hatch = HatchGeometry {
            loops,
            plane,
            style,
            fill,
            seeds,
            pixel_size,
            pattern_type,
            // The source rows already carry the file's pattern phase (there is no
            // separate origin group), so an imported hatch needs no displacement.
            pattern_origin: [0.0, 0.0],
            // Import attaches the resolved association in a post-pass once every
            // source handle has an imported entity id.
            assoc: None,
            display: Vec::new(),
        };
        let (display, reasons) = if plane_is_usable(&hatch.plane) {
            hatch.build_display()
        } else {
            (
                hatch.boundary_display(),
                vec!["hatch plane normal is degenerate; boundary only".to_string()],
            )
        };
        hatch.display = display;
        (hatch, reasons)
    }

    /// Transform the loops, plane, seeds and pattern definition by a similarity,
    /// then rebuild `display` (ADR E).
    ///
    /// A non-uniform scale or a mirror is refused for the whole entity: a hatch
    /// plane cannot be represented under a non-similarity without inventing an
    /// approximation.
    pub fn transformed(&self, transform: &Transform3) -> CadResult<Self> {
        if !transform.is_uniform_scale(1e-9) || transform.determinant() <= 0.0 {
            return Err(CadError::Unsupported(
                "hatch transform requires a rotation and uniform scale; mirror or non-uniform \
                 scale cannot be represented"
                    .to_string(),
            ));
        }
        let scale = column_scale(transform);
        let mapped_normal = normalize3(transform.apply_vector(self.plane.normal));
        if !finite_point(mapped_normal) || length3(mapped_normal) < 1e-12 {
            return Err(CadError::Unsupported(
                "hatch transform collapses the hatch plane normal".to_string(),
            ));
        }
        // The new OCS origin is the transformed old origin projected onto the
        // new normal (the OCS origin is constrained to `normal * elevation`).
        let new_origin = transform.apply_point(self.plane.origin());
        let elevation = dot3(new_origin, mapped_normal);
        let new_plane = HatchPlane {
            normal: mapped_normal,
            elevation,
        };
        let (ux, uy, _) = arbitrary_axis(mapped_normal);
        let origin = new_plane.origin();
        let to_local = |p: Point3| {
            let rel = sub3(p, origin);
            [dot3(rel, ux), dot3(rel, uy)]
        };
        let map_point = |p: [f64; 2]| to_local(transform.apply_point(self.plane.to_world(p)));

        // The in-plane rotation the similarity induces in the new basis. The
        // pattern definition lives in this frame, so its angle must follow it
        // (the ADR leaves this open; without it a rotated hatch keeps its
        // pre-rotation pattern direction and disagrees with its own display).
        let local_origin = map_point([0.0, 0.0]);
        let local_x = map_point([1.0, 0.0]);
        let delta = (local_x[1] - local_origin[1]).atan2(local_x[0] - local_origin[0]);

        let loops = self
            .loops
            .iter()
            .map(|loop_| HatchLoop {
                points: loop_.points.iter().map(|p| map_point(*p)).collect(),
                bulges: loop_.bulges.clone(),
                flags: loop_.flags,
                // Source edges live in the same OCS frame as the points, so
                // they follow the same similarity; keeping them verbatim
                // would export stale analytic edges.
                source_edges: loop_
                    .source_edges
                    .as_ref()
                    .map(|edges| transform_edges(edges, &map_point, delta, scale)),
            })
            .collect();
        let seeds = self.seeds.iter().map(|p| map_point(*p)).collect();
        let fill = match &self.fill {
            HatchFill::Solid => HatchFill::Solid,
            HatchFill::Pattern(pattern) => HatchFill::Pattern(pattern.transformed(delta, scale)),
            // `angle_raw` is a stored radian value (group 460) and a direction in
            // this plane, so it follows the same `delta` as the pattern angle:
            // the hatch turns and the ramp turns with it. It is never converted
            // to/from degrees.
            HatchFill::Gradient(gradient) => HatchFill::Gradient(gradient.rotated(delta)),
        };
        let mut hatch = HatchGeometry {
            loops,
            plane: new_plane,
            style: self.style,
            fill,
            seeds,
            pixel_size: self.pixel_size,
            pattern_type: self.pattern_type,
            // The displacement is a vector in the old plane frame, so it follows
            // the similarity's induced in-plane rotation and scale — the same
            // `delta`/`scale` the pattern angle and scale above use. Otherwise a
            // moved hatch would keep its pattern phase in the old frame.
            pattern_origin: {
                let (sin, cos) = delta.sin_cos();
                let x = self.pattern_origin[0] * scale;
                let y = self.pattern_origin[1] * scale;
                [cos * x - sin * y, sin * x + cos * y]
            },
            // Source entity ids do not change when the hatch itself is moved:
            // the recorded association describes which entities built the loops,
            // so it follows the transformed hatch verbatim.
            assoc: self.assoc.clone(),
            display: Vec::new(),
        };
        // Degradations already present before the transform are not new and must
        // not make a transform fail; the display is rebuilt exactly like the
        // constructor's (the reasons are discarded, the geometry is not).
        hatch.display = hatch.build_display().0;
        Ok(hatch)
    }

    pub fn loops(&self) -> &[HatchLoop] {
        &self.loops
    }

    pub fn plane(&self) -> HatchPlane {
        self.plane
    }

    pub fn style(&self) -> HatchStyle {
        self.style
    }

    pub fn fill(&self) -> &HatchFill {
        &self.fill
    }

    /// Replace the hatch style/fill/pattern type and rebuild the derived display.
    ///
    /// The boundary loops, plane (**including its origin/elevation**), seeds and
    /// pixel size are untouched, so a property painter can copy the pattern
    /// definition without moving the hatch. Degradations that prevent a fill are
    /// handled exactly like [`Self::transformed`]: the boundary display is still
    /// built and the reasons are not promoted to a command failure.
    pub fn with_style_and_fill(
        &self,
        style: HatchStyle,
        fill: HatchFill,
        pattern_type: HatchPatternType,
    ) -> HatchGeometry {
        let mut hatch = HatchGeometry {
            loops: self.loops.clone(),
            plane: self.plane,
            style,
            fill,
            seeds: self.seeds.clone(),
            pixel_size: self.pixel_size,
            pattern_type,
            pattern_origin: self.pattern_origin,
            assoc: self.assoc.clone(),
            display: Vec::new(),
        };
        hatch.display = hatch.build_display().0;
        hatch
    }

    /// Move the pattern origin (a hatch-plane displacement of the pattern's
    /// definition rows) and rebuild the derived display.
    ///
    /// The value is the displacement from the stored rows — see the type docs for
    /// why the model keeps it that way. Only a [`HatchFill::Pattern`] draws rows,
    /// so a solid/gradient hatch stores the value without a visible change; the
    /// export declares it rather than silently dropping it.
    pub fn with_pattern_origin(&self, origin: [f64; 2]) -> HatchGeometry {
        let mut hatch = HatchGeometry {
            loops: self.loops.clone(),
            plane: self.plane,
            style: self.style,
            fill: self.fill.clone(),
            seeds: self.seeds.clone(),
            pixel_size: self.pixel_size,
            pattern_type: self.pattern_type,
            pattern_origin: origin,
            assoc: self.assoc.clone(),
            display: Vec::new(),
        };
        hatch.display = hatch.build_display().0;
        hatch
    }

    /// The recorded boundary association, or `None` for a non-associative hatch.
    ///
    /// The shared drawing write path rebuilds the hatch (or clears this record
    /// while keeping the stored geometry) when an associated boundary entity
    /// changes.
    pub fn assoc(&self) -> Option<&HatchAssociativity> {
        self.assoc.as_ref()
    }

    /// Attach (or clear) the recorded boundary association.
    ///
    /// The record is validated against the stored loop set before it is
    /// accepted (strict: in-range, unique, ascending loop indices and non-empty
    /// distinct boundary lists). Nothing else on the hatch changes; the derived
    /// display does not depend on association.
    pub fn with_associativity(&self, assoc: Option<HatchAssociativity>) -> CadResult<Self> {
        if let Some(assoc) = &assoc {
            assoc.validate(self.loops.len())?;
        }
        let mut hatch = self.clone();
        hatch.assoc = assoc;
        Ok(hatch)
    }

    pub fn seeds(&self) -> &[[f64; 2]] {
        &self.seeds
    }

    pub fn pixel_size(&self) -> Option<f64> {
        self.pixel_size
    }

    pub fn pattern_type(&self) -> HatchPatternType {
        self.pattern_type
    }

    /// The pattern phase displacement in the hatch-plane frame (see the type
    /// docs: this is the offset from the stored definition rows, so `[0.0, 0.0]`
    /// is the source file's own origin).
    pub fn pattern_origin(&self) -> [f64; 2] {
        self.pattern_origin
    }

    /// The pattern's **absolute origin** in the hatch-plane frame: where the
    /// composed base point of the first definition row currently sits.
    ///
    /// [`HatchPattern::families`] composes the stored rows into the plane frame
    /// (the hatch-level angle and scale applied to each row's base point) and
    /// [`Self::pattern_origin`] then displaces every family, so the place the
    /// pattern's own phase reference occupies is
    /// `families()[0].base + pattern_origin`. That sum — and nothing else — is
    /// the absolute origin this model can name exactly: there is no separate
    /// origin record, because neither the DXF nor the DWG hatch record stores
    /// one (the file's phase lives in the rows).
    ///
    /// The **first** row is the reference; a pattern with several rows keeps each
    /// row's stored offset from it, so moving this point moves the whole pattern
    /// rigidly (the dash phases and the `double` family's copy included). A
    /// pattern that stores no rows (a user-defined pattern carrying only a
    /// spacing has no base point at all) and a non-pattern fill both return
    /// `None` rather than inventing an origin.
    pub fn absolute_pattern_origin(&self) -> Option<[f64; 2]> {
        let HatchFill::Pattern(pattern) = &self.fill else {
            return None;
        };
        let base = pattern.families().first().map(|line| line.base)?;
        Some([
            base[0] + self.pattern_origin[0],
            base[1] + self.pattern_origin[1],
        ])
    }

    /// The derived display: every boundary loop plus the style-filtered fill or
    /// pattern geometry.
    pub fn display(&self) -> &[SemanticGeometry] {
        &self.display
    }

    /// Precise local bounds from the boundary vertices, or `None` when a bulge
    /// makes the chord bound non-conservative.
    pub fn local_bounds(&self) -> Option<(Point3, Point3)> {
        if self
            .loops
            .iter()
            .any(|loop_| loop_.bulges.iter().any(|b| b.abs() > 1e-12))
        {
            return None;
        }
        let mut min = Point3 {
            x: f64::INFINITY,
            y: f64::INFINITY,
            z: f64::INFINITY,
        };
        let mut max = Point3 {
            x: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
            z: f64::NEG_INFINITY,
        };
        let mut any = false;
        for loop_ in &self.loops {
            for p in &loop_.points {
                let world = self.plane.to_world(*p);
                if !finite_point(world) {
                    return None;
                }
                any = true;
                min.x = min.x.min(world.x);
                min.y = min.y.min(world.y);
                min.z = min.z.min(world.z);
                max.x = max.x.max(world.x);
                max.y = max.y.max(world.y);
                max.z = max.z.max(world.z);
            }
        }
        any.then_some((min, max))
    }

    /// Boundary-loop polylines only (the plane is unusable, so no fill).
    ///
    /// Text-box / text-island loops are not drawn: they are fill holes, and the
    /// vendor drawing shows no outline for them (see
    /// [`HatchLoop::is_text_island`]).
    pub(crate) fn boundary_display(&self) -> Vec<SemanticGeometry> {
        self.loops
            .iter()
            .filter(|loop_| !loop_.is_text_island())
            .map(|loop_| SemanticGeometry::Polyline {
                points: loop_
                    .points
                    .iter()
                    .map(|p| self.plane.to_world(*p))
                    .collect(),
                bulges: loop_.bulges.clone(),
                closed: true,
                width: 0.0,
            })
            .collect()
    }
}
