#![allow(unused_imports, unused_macros)]
use super::*;

/// A dimension entity: subtype, definition points, resolved style snapshot,
/// measurement and derived display geometry.
///
/// All fields are private; the only writers are [`DimensionGeometry::synthesized`],
/// [`DimensionGeometry::from_picture`] and [`DimensionGeometry::transformed`],
/// so a caller cannot store a display that disagrees with the definition (ADR
/// 0017 A.1/A.4).
#[derive(Debug, Clone, PartialEq)]
pub struct DimensionGeometry {
    pub(crate) definition: DimensionDefinition,
    pub(crate) style_name: String,
    pub(crate) style: DimensionStyleValues,
    pub(crate) measurement: f64,
    pub(crate) text_override: Option<String>,
    pub(crate) display: Vec<SemanticGeometry>,
    /// The glyph-level horizontal alignment of the measurement text.
    ///
    /// The anchor (`definition.text_middle`, DXF group 11) and the glyph
    /// alignment are separate: `DIMTEDIT LEFT|RIGHT|CENTER` moves the anchor
    /// *and* selects which side of it the glyphs extend from. Synthesis itself
    /// is centred (AutoCAD's default), so this is `Center` unless an edit sets
    /// it. Imported dimensions default to `Center`; DXF group 72 is not parsed
    /// or written by this build (declared).
    pub(crate) text_h_align: TextAlignH,
    pub(crate) source: DisplaySource,
    /// The bounded associative-dimension record (`None` = non-associative).
    /// Stored with the entity, validated by [`DimensionGeometry::with_associativity`]
    /// and rebuilt by the shared write path when the source changes.
    pub(crate) assoc: Option<DimensionAssociativity>,
    /// The optional `DIMJOGLINE` jog symbol on the dimension line (`None` = no
    /// jog). Independent of the measurement and text; rebuilt into the display
    /// by the shared synthesis and validated by
    /// [`DimensionGeometry::with_line_decorations`].
    pub(crate) jog: Option<DimensionJog>,
    /// The `DIMBREAK` gap records on the dimension/extension lines (empty = no
    /// breaks). Stored as world-space intervals, validated by
    /// [`DimensionGeometry::with_line_decorations`].
    pub(crate) breaks: Vec<DimensionBreak>,
}
impl DimensionGeometry {
    /// Build a dimension whose display is our synthesis of `definition` under
    /// `style` (ADR 0017 A.4 invariant 1).
    pub fn synthesized(
        definition: DimensionDefinition,
        style_name: String,
        style: DimensionStyleValues,
        text_override: Option<String>,
    ) -> CadResult<Self> {
        Self::synthesized_with_decorations(
            definition,
            style_name,
            style,
            text_override,
            None,
            Vec::new(),
        )
    }

    /// The shared builder behind [`Self::synthesized`] and the line-decoration
    /// builders: synthesize the definition, decorate the line children (jog /
    /// breaks), then append the measurement text. The measurement and the text
    /// placement are computed before/independently of the decorations, so a jog
    /// or a break never changes the measured value or the drawn number.
    fn synthesized_with_decorations(
        definition: DimensionDefinition,
        style_name: String,
        style: DimensionStyleValues,
        text_override: Option<String>,
        jog: Option<DimensionJog>,
        breaks: Vec<DimensionBreak>,
    ) -> CadResult<Self> {
        validate_line_decorations(definition.kind, jog.as_ref(), &breaks)?;
        let synthesized = synthesize(&definition, &style)?;
        let (prefix, suffix) = kind_affix(definition.kind);
        let text = place_text(
            &definition,
            &synthesized,
            &style,
            text_override.as_deref(),
            prefix,
            suffix,
            TextAlignH::Center,
        );
        let measurement = synthesized.measurement;
        let mut display =
            decorate_children(&definition, synthesized.children, jog.as_ref(), &breaks)?;
        display.push(text);
        Ok(DimensionGeometry {
            definition,
            style_name,
            style,
            measurement,
            text_override,
            display,
            text_h_align: TextAlignH::Center,
            source: DisplaySource::Synthesized,
            assoc: None,
            jog,
            breaks,
        })
    }

    /// Build a dimension whose display is an external picture block's expanded
    /// members (ADR 0017 A.6, the anonymous-block branch). The measurement is
    /// still computed from `definition`; the display is not our synthesis, so
    /// invariant 1 does not apply to it.
    pub fn from_picture(
        definition: DimensionDefinition,
        style_name: String,
        style: DimensionStyleValues,
        text_override: Option<String>,
        members: Vec<SemanticGeometry>,
    ) -> CadResult<Self> {
        let measurement = compute_measurement(&definition, &style)?;
        Ok(DimensionGeometry {
            definition,
            style_name,
            style,
            measurement,
            text_override,
            display: members,
            text_h_align: TextAlignH::Center,
            source: DisplaySource::Picture,
            assoc: None,
            jog: None,
            breaks: Vec::new(),
        })
    }

    /// Mark the synthesized measurement `TEXT` child as glyph-mirrored.
    ///
    /// This is the `MIRRTEXT=1` half of a dimension mirror: the definition
    /// points were already reflected, so the display is rebuilt first and this
    /// only sets the one extra glyph-frame bit on its `Text` child. A
    /// picture-branch display (external block members) is left untouched: its
    /// members are the source picture, not our synthesized measurement text.
    pub fn with_mirrored_text(mut self, mirrored: bool) -> Self {
        for child in &mut self.display {
            if let SemanticGeometry::Text { mirrored: flag, .. } = child {
                *flag = mirrored;
            }
        }
        self
    }

    /// Transform definition points, display children (including `Text`) and the
    /// measurement together (ADR 0017 A.5).
    ///
    /// Refuses the whole entity (never a partial transform) when the transform
    /// is not a rotation + uniform scale (mirror/non-uniform scale), or when a
    /// picture-branch child cannot be transformed (`Spline`/`Shape`/`Opaque`).
    pub fn transformed(&self, transform: &Transform3) -> CadResult<Self> {
        if !transform.is_uniform_scale(1e-9) || transform.determinant() <= 0.0 {
            return Err(CadError::Unsupported(
                "dimension transform requires a rotation and uniform scale; mirror or \
                 non-uniform scale cannot be represented"
                    .to_string(),
            ));
        }
        let scale_factor = transform.max_scale();
        let delta = rotation_delta(transform);
        let definition = self.definition.transformed(transform, delta);
        // ADR 0017 A.5 (F-2) / review B1: the synthesized branch recomputes the
        // measurement from the transformed definition and re-derives the text so
        // group 42 and the drawn number stay in step. The picture branch freezes
        // both: the picture is the authoritative display, and a uniform scale is
        // the only case where they could diverge (these measurements are rigid
        // under translation and rotation; the ordinate projection is
        // datum-relative and translation-invariant), so freezing keeps
        // `measurement == drawn number` rather than inventing a value the picture
        // does not show.
        let measurement = if self.source == DisplaySource::Synthesized {
            compute_measurement(&definition, &self.style)?
        } else {
            self.measurement
        };
        let (prefix, suffix) = kind_affix(definition.kind);
        // Decorations transform with the geometry: the jog position moves and
        // the height scales; both gap endpoints move. The display children are
        // already the decorated lines, so no re-synthesis is needed here.
        let jog = self
            .jog
            .as_ref()
            .map(|jog| jog.transformed(transform, scale_factor));
        let breaks = self
            .breaks
            .iter()
            .map(|gap| gap.transformed(transform))
            .collect();
        let mut display = Vec::with_capacity(self.display.len());
        for child in &self.display {
            let mut child = transform_child(child, transform, scale_factor, delta)?;
            if self.source == DisplaySource::Synthesized {
                if let SemanticGeometry::Text { text, .. } = &mut child {
                    *text = resolve_measurement_text(
                        self.text_override.as_deref(),
                        prefix,
                        suffix,
                        measurement,
                        &self.style,
                    );
                }
            }
            display.push(child);
        }
        Ok(DimensionGeometry {
            definition,
            style_name: self.style_name.clone(),
            style: self.style.scaled(scale_factor),
            measurement,
            text_override: self.text_override.clone(),
            display,
            text_h_align: self.text_h_align,
            source: self.source,
            assoc: self.assoc.clone(),
            jog,
            breaks,
        })
    }

    /// The subtype with its kind-specific scalars.
    pub fn kind(&self) -> DimensionKind {
        self.definition.kind
    }

    /// The DXF-equivalent definition points and common text fields.
    pub fn definition(&self) -> &DimensionDefinition {
        &self.definition
    }

    /// The derived display geometry (extension lines, dimension line, arrows,
    /// text).
    pub fn display(&self) -> &[SemanticGeometry] {
        &self.display
    }

    /// The raw measurement (before `DIMLFAC`/formatting), written to DXF group 42.
    pub fn measurement(&self) -> f64 {
        self.measurement
    }

    /// The dimension style name (DXF group 3).
    pub fn style_name(&self) -> &str {
        &self.style_name
    }

    /// The resolved style snapshot.
    pub fn style(&self) -> &DimensionStyleValues {
        &self.style
    }

    /// The user text override (DXF group 1), if any.
    pub fn text_override(&self) -> Option<&str> {
        self.text_override.as_deref()
    }

    /// The glyph-level horizontal alignment of the measurement text.
    ///
    /// Defaults to [`TextAlignH::Center`] (the synthesis's own placement) and is
    /// only changed by `DIMTEDIT LEFT|RIGHT|CENTER`.
    pub fn text_h_align(&self) -> TextAlignH {
        self.text_h_align
    }

    /// Return this dimension with another glyph-level horizontal alignment.
    ///
    /// The stored anchor (`definition.text_middle`) is **not** moved: callers
    /// that want AutoCAD's LEFT/RIGHT/CENTER behaviour move the anchor
    /// themselves and pass the matching alignment here. The display is not
    /// rebuilt; only the existing `Text` child's `h_align` is rewritten, so
    /// position/rotation/height/style/font/vertical alignment are unchanged.
    pub fn with_text_h_align(mut self, h_align: TextAlignH) -> Self {
        self.text_h_align = h_align;
        for child in &mut self.display {
            if let SemanticGeometry::Text { h_align: slot, .. } = child {
                *slot = h_align;
            }
        }
        self
    }

    /// Rebuild this dimension under another DIMSTYLE snapshot.
    ///
    /// The definition (including the per-entity text middle/rotation), the text
    /// override and the display provenance are kept; only the style name and the
    /// resolved style snapshot change. A synthesized dimension is re-synthesized
    /// so its display and measurement follow the new style; a picture-branch
    /// dimension keeps its authoritative picture display and has only its
    /// measurement/style snapshot recomputed.
    pub fn with_style(&self, style_name: String, style: DimensionStyleValues) -> CadResult<Self> {
        let mut rebuilt = match self.source {
            DisplaySource::Synthesized => Self::synthesized_with_decorations(
                self.definition.clone(),
                style_name,
                style,
                self.text_override.clone(),
                self.jog.clone(),
                self.breaks.clone(),
            )?
            .with_text_h_align(self.text_h_align),
            DisplaySource::Picture => {
                let mut rebuilt = Self::from_picture(
                    self.definition.clone(),
                    style_name,
                    style,
                    self.text_override.clone(),
                    self.display.clone(),
                )?;
                // The picture is authoritative for its own text placement; keep
                // the stored alignment without rewriting the picture's children.
                rebuilt.text_h_align = self.text_h_align;
                // A valid picture dimension carries no decoration; keep the
                // fields verbatim for the defensive path.
                rebuilt.jog = self.jog.clone();
                rebuilt.breaks = self.breaks.clone();
                rebuilt
            }
        };
        // A style stopgap re-synthesizes the display, not the association: an
        // associated dimension stays associated across a DIMSTYLE change.
        rebuilt.assoc = self.assoc.clone();
        Ok(rebuilt)
    }

    /// The stored `DIMJOGLINE` jog symbol, if any.
    pub fn jog(&self) -> Option<&DimensionJog> {
        self.jog.as_ref()
    }

    /// The stored `DIMBREAK` gap records (empty = no breaks).
    pub fn breaks(&self) -> &[DimensionBreak] {
        &self.breaks
    }

    /// Whether the stored display is this build's synthesis (as opposed to an
    /// imported picture content block). Only a synthesized display can carry a
    /// jog or break decoration.
    pub fn is_synthesized_display(&self) -> bool {
        self.source == DisplaySource::Synthesized
    }

    /// Return this dimension with another jog record (`None` clears it).
    ///
    /// Only a linear or aligned synthesized dimension can carry a jog; the
    /// display is rebuilt through the shared synthesis, so the measurement and
    /// the measurement text stay exactly those of the same definition/style.
    pub fn with_jog(&self, jog: Option<DimensionJog>) -> CadResult<Self> {
        self.with_line_decorations(jog, self.breaks.clone())
    }

    /// Return this dimension with another break list (empty clears them).
    pub fn with_breaks(&self, breaks: Vec<DimensionBreak>) -> CadResult<Self> {
        self.with_line_decorations(self.jog.clone(), breaks)
    }

    /// Return this dimension with the given jog and break decorations.
    ///
    /// Strict: only a synthesized linear/aligned dimension accepts decorations,
    /// the records must be finite with positive heights/lengths, and two gaps on
    /// the same target line may not overlap. The display is rebuilt through the
    /// shared synthesis from the stored definition/style/text override — the
    /// measurement and text placement do not depend on the decorations. The
    /// association record (if any) is kept; a picture-display dimension is
    /// refused when a decoration is requested.
    pub fn with_line_decorations(
        &self,
        jog: Option<DimensionJog>,
        breaks: Vec<DimensionBreak>,
    ) -> CadResult<Self> {
        if self.source != DisplaySource::Synthesized {
            if jog.is_some() || !breaks.is_empty() {
                return Err(CadError::InvalidInput(
                    "dimension decoration: a picture-display dimension has no synthesized \
                     dimension line to jog or break"
                        .to_string(),
                ));
            }
            return Ok(self.clone());
        }
        validate_line_decorations(self.definition.kind, jog.as_ref(), &breaks)?;
        let mut rebuilt = Self::synthesized_with_decorations(
            self.definition.clone(),
            self.style_name.clone(),
            self.style.clone(),
            self.text_override.clone(),
            jog,
            breaks,
        )?
        .with_text_h_align(self.text_h_align);
        rebuilt.assoc = self.assoc.clone();
        Ok(rebuilt)
    }
}
pub(crate) fn place_text(
    definition: &DimensionDefinition,
    synthesized: &SynthesizedDimension,
    style: &DimensionStyleValues,
    text_override: Option<&str>,
    prefix: &str,
    suffix: &str,
    h_align: TextAlignH,
) -> SemanticGeometry {
    let explicit = definition.text_middle;
    let position = if length(explicit) > 1e-9 {
        explicit
    } else {
        synthesized.text_position
    };
    let rotation = if definition.text_rotation.abs() > 1e-12 {
        definition.text_rotation
    } else {
        synthesized.text_rotation
    };
    let content = resolve_measurement_text(
        text_override,
        prefix,
        suffix,
        synthesized.measurement,
        style,
    );
    SemanticGeometry::Text {
        text: content,
        position,
        style: style.text_style,
        height: style.text_height,
        rotation,
        font: style.text_font.clone(),
        h_align,
        v_align: crate::TextAlignV::Middle,
        // Dimension text has no source width boundary.
        wrap_width: None,
        // Dimension text is not horizontally stretched.
        width_factor: crate::DEFAULT_TEXT_WIDTH_FACTOR,
        // A synthesized dimension run has one line; the neutral spacing keeps
        // the pre-line-spacing layout.
        line_spacing: crate::TextLineSpacing::default(),
        mirrored: false,
    }
}
/// The rotation the transform applies to the XY plane, in radians.
pub(crate) fn rotation_delta(transform: &Transform3) -> f64 {
    let v = transform.apply_vector(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    v.y.atan2(v.x)
}
/// The plane normal a similarity maps `normal` onto.
pub(crate) fn mapped_normal(normal: Point3, transform: &Transform3) -> Point3 {
    normalize(transform.apply_vector(normal))
}
