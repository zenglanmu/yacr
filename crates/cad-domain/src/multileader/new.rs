#![allow(unused_imports, unused_macros)]
use super::*;

impl MultiLeaderGeometry {
    /// Build a multileader on the creation path (P7c), rejecting a definition
    /// whose display cannot be derived.
    ///
    /// The import path uses [`Self::from_import`] instead, which keeps today's
    /// honest degradation instead of rejecting. `new` refuses only **structural**
    /// defects (no root, a line with fewer than two points, a non-finite point,
    /// an empty text string with `MText` content, an empty derived display). The
    /// representation-level notes `from_import` returns (for example "colour /
    /// lineweight overrides are resolved but not applied") are **informational** —
    /// they describe the representation, not this entity — so they do not fail the
    /// creation path.
    pub fn new(parts: MultiLeaderParts) -> CadResult<Self> {
        if parts.roots.is_empty() {
            return Err(CadError::InvalidInput(
                "mleader.structure: a multileader needs at least one leader root".into(),
            ));
        }
        if parts.lines.is_empty() {
            return Err(CadError::InvalidInput(
                "mleader.structure: a multileader needs at least one leader line".into(),
            ));
        }
        for line in &parts.lines {
            if line.points.len() < 2 {
                return Err(CadError::InvalidInput(format!(
                    "mleader.structure: leader line {} of root {} needs at least two vertices, \
                     got {}",
                    line.index,
                    line.root_index,
                    line.points.len()
                )));
            }
            if !line.points.iter().all(|point| is_finite_point(*point)) {
                return Err(CadError::InvalidInput(
                    "mleader.structure: leader line vertices must be finite".into(),
                ));
            }
        }
        for root in &parts.roots {
            if !is_finite_point(root.landing_point) || !is_finite_point(root.dogleg_vector) {
                return Err(CadError::InvalidInput(
                    "mleader.structure: leader root points must be finite".into(),
                ));
            }
        }
        if parts.content.kind() == MLeaderContentKind::Text && parts.text.string.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "mleader.text_required: a created multileader needs a non-empty text".into(),
            ));
        }
        // The content's own refusals, then the height the annotation stores: for
        // tolerance content the frame height (`CONTEXT_DATA 41`) is the content's
        // and the stored text height mirrors it, so the two can never disagree.
        let height = parts.content.validate(&parts.text)?;
        let mut parts = parts;
        if parts.content.kind() == MLeaderContentKind::Tolerance {
            parts.text.height = height;
        }
        let (geometry, _reasons) = Self::from_import(parts);
        if geometry.display.is_empty() {
            return Err(CadError::InvalidInput(
                "mleader.structure: the definition yields an empty display".into(),
            ));
        }
        Ok(geometry)
    }

    /// Build a multileader from imported data, degrading honestly.
    ///
    /// The returned reasons are the display degradations (unapplied colour /
    /// background / columns / breaks, unexpanded custom arrowheads). The
    /// importer folds them into its `Completeness::Partial`.
    pub fn from_import(parts: MultiLeaderParts) -> (Self, Vec<String>) {
        let mut geometry = MultiLeaderGeometry {
            style: parts.style,
            style_name: parts.style_name,
            override_mask: parts.override_mask,
            content: parts.content,
            text: parts.text,
            roots: parts.roots,
            lines: parts.lines,
            reserved: parts.reserved,
            plane: parts.plane,
            display: Vec::new(),
        };
        let (display, reasons) = geometry.build_display();
        geometry.display = display;
        (geometry, reasons)
    }

    /// Transform by a **rigid** motion (translation + rotation) and rebuild the
    /// display (ADR 0019 C.5).
    ///
    /// Scaling (even uniform), mirroring and non-uniform scaling are refused:
    /// they would change the text height/arrowhead size/dogleg length while the
    /// `90` override mask stays unchanged, so a reload that re-resolves masked
    /// values from the style would disagree with what we display. The caller's
    /// selection transform is all-or-nothing, so the whole command fails.
    pub fn transformed(&self, transform: &Transform3) -> CadResult<Self> {
        if !is_rigid(transform) {
            return Err(CadError::Unsupported(
                "multileader transform requires a translation + rotation; scaling (uniform or \
                 not) and mirroring are refused because they would change text height, arrowhead \
                 size and dogleg length while the override mask keeps its bits"
                    .to_string(),
            ));
        }
        let p = |point: Point3| transform.apply_point(point);
        let v = |vector: Point3| transform.apply_vector(vector);
        let delta = rotation_delta(transform);
        let mut roots = self.roots.clone();
        for root in &mut roots {
            root.landing_point = p(root.landing_point);
            root.dogleg_vector = v(root.dogleg_vector);
        }
        let mut lines = self.lines.clone();
        for line in &mut lines {
            line.points = line.points.iter().map(|point| p(*point)).collect();
        }
        let mut reserved = self.reserved.clone();
        for root in &mut reserved.roots {
            for point in &mut root.breaks {
                point.start = p(point.start);
                point.end = p(point.end);
            }
        }
        for line in &mut reserved.lines {
            for record in &mut line.breaks {
                for point in &mut record.points {
                    point.start = p(point.start);
                    point.end = p(point.end);
                }
            }
            for point in &mut line.legacy_breaks {
                point.start = p(point.start);
                point.end = p(point.end);
            }
        }
        let mut text = self.text.clone();
        text.location = p(text.location);
        // The text rotation is the display's in-plane angle; a rigid motion adds
        // the same XY rotation the other display kinds accumulate.
        text.rotation += delta;
        // Block content carries its own placement (the block instance the display
        // expands), so the rigid motion moves its insertion point and adds the
        // same in-plane rotation; a rigid motion never changes a scale factor.
        let mut content = self.content.clone();
        if let MLeaderContent::Block(block) = &mut content {
            block.location = p(block.location);
            block.rotation += delta;
        }
        let plane = PlaneFrame {
            origin: p(self.plane.origin),
            u: v(self.plane.u),
            v: v(self.plane.v),
            normal_reversed: self.plane.normal_reversed,
        };
        let mut geometry = MultiLeaderGeometry {
            style: self.style.clone(),
            style_name: self.style_name.clone(),
            override_mask: self.override_mask,
            content,
            text,
            roots,
            lines,
            reserved,
            plane,
            display: Vec::new(),
        };
        // Degradations that already existed before the transform are not new and
        // must not make the transform fail; rebuild the geometry exactly like
        // the constructor's and discard the repeated reasons.
        geometry.display = geometry.build_display().0;
        Ok(geometry)
    }

    /// Replace the annotation string and **rebuild the derived display**
    /// (ADR-0021 D4 text editing; ADR-0020 A/B).
    ///
    /// This is the only way to change a stored multileader's text: the fields
    /// are private, and the database's `update_entity` replaces the entity
    /// without re-deriving `display`, so a caller that mutated the string alone
    /// would leave a display that still shows the old text. Everything except
    /// `text.string` — `override_mask`, the style snapshot, `MLeaderText`'s
    /// width/location/rotation/height/attachment, roots, lines, `reserved` and
    /// the plane frame — is carried over unchanged. `MLeaderText.width` is
    /// preserved but does not participate in layout (ADR-0021 D4 declares that
    /// gap), so the text is not re-wrapped.
    ///
    /// Refusals (the receiver is unchanged; the caller opens no transaction):
    ///
    /// * `mleader.content_not_text` — the leader has no text content to replace
    ///   (only [`MLeaderContent::Text`] carries a replaceable string; a
    ///   content-less, block-content or tolerance-content leader has none);
    /// * `mleader.text_required` — the replacement is empty or whitespace-only,
    ///   the same rule [`Self::new`] applies to created leaders.
    pub fn with_text(&self, string: &str) -> CadResult<Self> {
        if self.content.kind() != MLeaderContentKind::Text {
            return Err(CadError::Unsupported(
                "mleader.content_not_text: this multileader carries no text content to replace"
                    .into(),
            ));
        }
        if string.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "mleader.text_required: a multileader needs a non-empty text".into(),
            ));
        }
        let mut geometry = self.clone();
        geometry.text.string = string.to_string();
        geometry.display = geometry.build_display().0;
        Ok(geometry)
    }

    pub fn style(&self) -> &MLeaderStyleValues {
        &self.style
    }

    pub fn style_name(&self) -> &str {
        &self.style_name
    }

    /// The raw DXF `90` override mask, preserved bit for bit.
    pub fn override_mask(&self) -> u32 {
        self.override_mask
    }

    pub fn content(&self) -> &MLeaderContent {
        &self.content
    }

    /// The block payload, when the annotation content is an inserted block.
    pub fn block_content(&self) -> Option<&MLeaderBlockContent> {
        self.content.block()
    }

    /// The tolerance payload, when the annotation content is a feature-control
    /// frame.
    pub fn tolerance_content(&self) -> Option<&MLeaderToleranceContent> {
        self.content.tolerance()
    }

    pub fn text(&self) -> &MLeaderText {
        &self.text
    }

    pub fn roots(&self) -> &[MLeaderRoot] {
        &self.roots
    }

    pub fn lines(&self) -> &[MLeaderLine] {
        &self.lines
    }

    pub fn reserved(&self) -> &MLeaderReserved {
        &self.reserved
    }

    pub fn plane(&self) -> PlaneFrame {
        self.plane
    }

    /// The derived display: leader paths, arrowheads, doglegs and text.
    pub fn display(&self) -> &[SemanticGeometry] {
        &self.display
    }

    /// The lines belonging to one root, in source order.
    pub fn root_lines(&self, root_index: usize) -> impl Iterator<Item = &MLeaderLine> {
        self.lines
            .iter()
            .filter(move |line| line.root_index == root_index)
    }

    /// Derive the display from `style + content + text + roots + lines`.
    ///
    /// The leader paths/arrowheads/doglegs are a verbatim move of the pre-P7b
    /// importer synthesis (root by root), and the annotation is drawn by its
    /// content kind: MText here (it honours the stored text angle type), block and
    /// tolerance content through [`MLeaderContent::display`]. Returns the display
    /// and the honest reasons for preserved-but-unrendered data.
    pub(crate) fn build_display(&self) -> (Vec<SemanticGeometry>, Vec<String>) {
        let mut children: Vec<SemanticGeometry> = Vec::new();
        let mut custom_arrowhead = false;
        for (root_index, root) in self.roots.iter().enumerate() {
            for line in self.root_lines(root_index) {
                if line.points.len() < 2 {
                    continue;
                }
                let path_type = if line.override_flags & MLeaderLine::PATH_TYPE != 0 {
                    line.path_type
                } else {
                    self.style.path_type
                };
                if let Some(path) = path_geometry(&line.points, path_type) {
                    children.push(path);
                }
                if path_type == MLeaderPathType::Invisible {
                    continue;
                }
                if line.arrowhead_handle.is_some_and(|handle| handle != 0) {
                    custom_arrowhead = true;
                }
                let arrow_size = if line.override_flags & MLeaderLine::ARROWHEAD_SIZE != 0
                    && line.arrowhead_size.is_finite()
                    && line.arrowhead_size > 0.0
                {
                    line.arrowhead_size
                } else {
                    self.style.arrowhead_size
                };
                let outward = sub(line.points[0], line.points[1]);
                if arrow_size.is_finite() && arrow_size > 1e-9 && length(outward) > 1e-9 {
                    children.push(arrowhead(line.points[0], outward, arrow_size));
                }
            }
            if self.style.enable_dogleg {
                if let Some(dogleg) = self.dogleg(root_index, root) {
                    children.push(dogleg);
                }
            }
        }
        // The annotation content: MText draws the string at its stored placement
        // (the text-angle-aware child), while block and tolerance content draw
        // their own derivation through the content module — one display owner,
        // no second synthesis.
        let mut content_reasons: Vec<String> = Vec::new();
        match self.content.kind() {
            MLeaderContentKind::Text => {
                if !self.text.string.is_empty() {
                    children.push(self.text_geometry());
                }
            }
            _ => {
                let (mut content, mut reasons) = self.content.display(
                    &self.text,
                    self.style.text_style,
                    self.style.text_font.clone(),
                );
                children.append(&mut content);
                content_reasons.append(&mut reasons);
            }
        }

        let mut reasons: Vec<String> = vec![
            "multileader colour, lineweight, linetype and property overrides are resolved but not \
             applied (the representation carries one colour per entity)"
                .into(),
        ];
        reasons.append(&mut content_reasons);
        if let Some(background) = &self.reserved.background {
            if background.fill_enabled {
                reasons.push("multileader background fill is not applied".into());
            }
        }
        if self.reserved.columns.is_some() {
            reasons.push("multileader column layout is not applied".into());
        }
        if self
            .reserved
            .roots
            .iter()
            .any(|root| !root.breaks.is_empty())
            || self
                .reserved
                .lines
                .iter()
                .any(|line| !line.breaks.is_empty() || !line.legacy_breaks.is_empty())
        {
            reasons.push("multileader leader-line breaks are preserved but not rendered".into());
        }
        if custom_arrowhead {
            reasons.push("custom multileader arrowhead blocks are not expanded".into());
        }
        if !plane_is_identity(&self.plane) {
            reasons.push("multileader plane frame is preserved but not applied".into());
        }
        (children, reasons)
    }

    /// The annotation text as a `Text` display child (the pre-P7b placement).
    ///
    /// The drawn rotation honours the effective text angle type (`174`/`175`):
    /// [`MLeaderTextAngle::Horizontal`] keeps the stored rotation (the writer's
    /// default, so every existing leader is unchanged), and the two
    /// leader-relative modes take the last leader segment's in-plane angle —
    /// `Optimized` additionally flips it upright. The mapping of `174` onto the
    /// drawn rotation is **unverified against AutoCAD** (the same standing
    /// limitation as the attachment-to-alignment mapping), and the stored
    /// `MLeaderText::rotation` is still what the exporter writes.
    fn text_geometry(&self) -> SemanticGeometry {
        SemanticGeometry::Text {
            text: self.text.string.clone(),
            position: self.text.location,
            style: self.style.text_style,
            height: self.text.height,
            rotation: self.display_text_rotation(),
            font: self.style.text_font.clone(),
            h_align: self.text.h_align(),
            v_align: self.text.v_align(),
            wrap_width: crate::wrap_width_from_dxf(self.text.width),
            width_factor: crate::DEFAULT_TEXT_WIDTH_FACTOR,
            // MULTILEADER line spacing (CONTEXT_DATA 45/170) is outside this
            // model; the neutral spacing matches what the exporter writes.
            line_spacing: crate::TextLineSpacing::default(),
            mirrored: false,
        }
    }
}
