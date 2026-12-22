#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// One external reference by its xref block name (exact match).
    ///
    /// The name is the key recorded at import; this lookup does not guess a
    /// case-insensitive spelling, so a caller comparing source names must use
    /// the same spelling the importer used.
    pub fn external_reference(&self, name: &str) -> Option<&ExternalReference> {
        self.external_references.get(name)
    }

    /// The external reference whose provenance block is `id`, if any.
    ///
    /// At most one reference should own a block; should a malformed import
    /// record two, the first by name order is returned rather than inventing a
    /// merge.
    pub fn external_reference_for_block(&self, id: BlockId) -> Option<&ExternalReference> {
        self.external_references
            .values()
            .find(|reference| reference.block == Some(id))
    }

    /// Whether `id` is a block whose members are owned by an external reference.
    pub fn is_xref_block(&self, id: BlockId) -> bool {
        self.external_reference_for_block(id).is_some()
    }

    /// Resolve a block definition by name, exact match first and then ASCII
    /// case-insensitively, after trimming surrounding whitespace.
    ///
    /// Duplicate names are legal (the importer's own name map is last-wins), so
    /// the **last registered** match wins within each phase. An empty/whitespace
    /// name resolves to nothing: unnamed blocks are never addressable by name.
    pub fn block_by_name(&self, name: &str) -> Option<&BlockDefinition> {
        self.block_id_by_name(name)
            .and_then(|id| self.blocks.get(&id))
    }

    /// The id [`Self::block_by_name`] resolves `name` to.
    ///
    /// One resolution rule for both the query and the write path: the **last**
    /// registered exact match wins, else the **last** registered ASCII
    /// case-insensitive match, after trimming; an empty name resolves to nothing.
    /// Callers that need to reject a duplicate name read the id (a create must
    /// not resolve to any id).
    pub(crate) fn block_id_by_name(&self, name: &str) -> Option<BlockId> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let exact = self
            .block_name_order
            .iter()
            .rev()
            .find(|(registered, _)| registered == name)
            .map(|(_, id)| *id);
        exact.or_else(|| {
            self.block_name_order
                .iter()
                .rev()
                .find(|(registered, _)| registered.eq_ignore_ascii_case(name))
                .map(|(_, id)| *id)
        })
    }

    pub fn layout(&self, id: LayoutId) -> Option<&Layout> {
        self.layouts.get(&id)
    }

    pub fn layouts(&self) -> impl Iterator<Item = &Layout> {
        self.layouts.values()
    }

    /// Plot settings stored for a layout, exactly as read.
    ///
    /// `None` means the drawing carried no PLOTSETTINGS data for that layout;
    /// callers that need to render must use [`Self::plot_settings_for`], which
    /// makes the fallback explicit instead of inventing values.
    pub fn plot_settings(&self, id: LayoutId) -> Option<&PlotSettingsRecord> {
        self.plot_settings.get(&id)
    }

    /// Plot settings for a layout, or an explicit documented default page.
    ///
    /// The default is the ISO A4 sheet (210 × 297 mm) with zero margins and no
    /// rotation, marked [`PlotProvenance::DefaultPage`]. A4 is an ISO standard,
    /// not a vendor value; it is chosen as a neutral canvas so a layout that
    /// carries no plot data is still plottable, and the provenance makes clear
    /// that nothing was read from the file.
    pub fn plot_settings_for(&self, id: LayoutId) -> PlotSettingsRecord {
        if let Some(record) = self.plot_settings.get(&id) {
            return record.clone();
        }
        PlotSettingsRecord {
            layout: id,
            paper_size_name: "ISO_A4_(210.00_x_297.00_MM)".to_string(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: PlotMargins::default(),
            rotation: PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: None,
            plot_style_sheet: None,
            page_setup_name: None,
            provenance: PlotProvenance::DefaultPage {
                reason: "layout has no PLOTSETTINGS object or embedded plot data; \
                         using the ISO A4 (210x297 mm) default page"
                    .to_string(),
            },
        }
    }

    pub fn style(&self, id: StyleId) -> Option<&Style> {
        self.styles.get(&id)
    }

    /// Named text-style table entries.
    pub fn styles(&self) -> impl Iterator<Item = &Style> {
        self.styles.values()
    }

    /// The extra fields stored beside a text-style row.
    ///
    /// A missing entry resolves to [`StyleAttributes::default`] — no font token,
    /// no fixed height, unit width factor, upright, every flag off — so a
    /// hand-built database and an archive written before these fields existed
    /// both read back the documented defaults without a migration. Cloned rather
    /// than borrowed, mirroring [`Self::layer_attributes`].
    pub fn style_attributes(&self, id: StyleId) -> StyleAttributes {
        self.style_attributes.get(&id).cloned().unwrap_or_default()
    }

    /// Borrowing variant of [`Self::style_attributes`].
    ///
    /// `None` when this database stored no extra fields for `id`; the caller then
    /// applies [`StyleAttributes::default`] explicitly instead of receiving a
    /// silently fabricated row (the projection and the exporter both do this).
    pub fn style_attributes_ref(&self, id: StyleId) -> Option<&StyleAttributes> {
        self.style_attributes.get(&id)
    }

    /// Named linetype table entries.
    pub fn linetypes(&self) -> impl Iterator<Item = &LineType> {
        self.linetypes.values()
    }

    /// A linetype table entry by identity.
    pub fn linetype(&self, id: LinetypeId) -> Option<&LineType> {
        self.linetypes.get(&id)
    }

    /// Drawing-global linetype scale (`$LTSCALE`). Defaults to `1.0`.
    pub fn linetype_scale(&self) -> f64 {
        self.linetype_scale
    }

    /// Drawing-global POINT display mode (`$PDMODE`), raw as stored. `0` (dot)
    /// is the DWG default.
    ///
    /// This is a **display** value only: it changes how the `cad-app` overlay
    /// marker is drawn, not the point's geometry, and there is no `SETVAR`
    /// equivalent, so it can only arrive from the source drawing.
    pub fn point_display_mode(&self) -> i16 {
        self.point_display_mode
    }

    /// Drawing-global POINT display size (`$PDSIZE`), raw as stored. `0.0` is
    /// the DWG default ("viewport-relative"); the sign is interpreted by the
    /// display layer, which also sanitises a non-finite/absurd value.
    pub fn point_display_size(&self) -> f64 {
        self.point_display_size
    }

    /// Named annotation scales from the drawing's `ACAD_SCALELIST`.
    pub fn scales(&self) -> impl Iterator<Item = &Scale> {
        self.scales.values()
    }

    /// A named annotation scale by identity.
    pub fn scale(&self, id: ScaleId) -> Option<&Scale> {
        self.scales.get(&id)
    }

    /// A named annotation scale by name, matched exactly then case-insensitively.
    ///
    /// Drawing scale names are case-sensitive in principle but vendor exports
    /// vary; the case-insensitive pass is the documented fallback and never
    /// invents a factor.
    pub fn scale_by_name(&self, name: &str) -> Option<&Scale> {
        if let Some(scale) = self.scales.values().find(|s| s.name == name) {
            return Some(scale);
        }
        self.scales
            .values()
            .find(|s| s.name.eq_ignore_ascii_case(name.trim()))
    }

    /// The raw active annotation scale as set by the importer, when present.
    pub fn active_annotation_scale(&self) -> Option<&ActiveAnnotationScale> {
        self.active_annotation_scale.as_ref()
    }

    /// DIMSTYLE table entries (ADR 0017 B.1).
    pub fn dim_styles(&self) -> impl Iterator<Item = &DimStyle> {
        self.dim_styles.values()
    }

    /// A DIMSTYLE table entry by identity.
    pub fn dim_style(&self, id: DimStyleId) -> Option<&DimStyle> {
        self.dim_styles.get(&id)
    }

    /// A DIMSTYLE table entry by name, matched exactly then case-insensitively.
    ///
    /// The name index resolves the common case; the case-insensitive fallback
    /// mirrors [`Self::scale_by_name`] and never invents a style.
    pub fn dim_style_by_name(&self, name: &str) -> Option<&DimStyle> {
        if let Some(id) = self.dim_style_ids_by_name.get(name) {
            return self.dim_styles.get(id);
        }
        self.dim_styles
            .values()
            .find(|style| style.name.eq_ignore_ascii_case(name.trim()))
    }

    /// Resolve a named DIMSTYLE into the entity-level snapshot the creation path
    /// (P5c) uses, applying `DIMSCALE` and resolving the text-style identity
    /// from the STYLE table.
    ///
    /// The text style is resolved by name (exact then case-insensitive); its
    /// font key is the first resource key. When the text style is absent the
    /// snapshot falls back to `StyleId(0)` with no font rather than failing —
    /// the measurement text is still drawn (its font is a host-gated `Partial`,
    /// ADR 0017 D.2).
    pub fn resolve_dim_style(&self, name: &str) -> Option<DimensionStyleValues> {
        let style = self.dim_style_by_name(name)?;
        let text_style_name = style.text_style_name.clone();
        let resolved = self.style_by_name(&text_style_name);
        let text_style = resolved.map(|s| s.id).unwrap_or(StyleId(0));
        let text_font = resolved.and_then(|s| s.resource_keys.first().cloned());
        Some(style.resolved(text_style_name, text_style, text_font))
    }

    /// MLEADERSTYLE table entries (ADR 0019 decision D, P7c).
    pub fn mleader_styles(&self) -> impl Iterator<Item = &MLeaderStyle> {
        self.mleader_styles.values()
    }

    /// A MLEADERSTYLE table entry by identity.
    pub fn mleader_style(&self, id: MLeaderStyleId) -> Option<&MLeaderStyle> {
        self.mleader_styles.get(&id)
    }

    /// A MLEADERSTYLE table entry by name, matched exactly then
    /// case-insensitively (the [`Self::dim_style_by_name`] rule).
    pub fn mleader_style_by_name(&self, name: &str) -> Option<&MLeaderStyle> {
        if let Some(id) = self.mleader_style_ids_by_name.get(name) {
            return self.mleader_styles.get(id);
        }
        self.mleader_styles
            .values()
            .find(|style| style.name.trim() == name.trim())
            .or_else(|| {
                self.mleader_styles
                    .values()
                    .find(|style| style.name.eq_ignore_ascii_case(name.trim()))
            })
    }

    /// Resolve a named MLEADERSTYLE into the creation snapshot the `MLEADER`
    /// command stores (ADR 0019 decision D/F.2, P7c).
    ///
    /// The text style is resolved by name (exact then case-insensitive); its
    /// font key is the first resource key. When the text style is absent the
    /// snapshot falls back to `StyleId(0)` with no font, mirroring
    /// [`Self::resolve_dim_style`] — the leader text is still drawn.
    pub fn resolve_mleader_style(&self, name: &str) -> Option<MLeaderStyleResolution> {
        let style = self.mleader_style_by_name(name)?;
        let text_style_name = style.text_style_name.clone();
        let resolved = self.style_by_name(&text_style_name);
        let text_style = resolved.map(|s| s.id).unwrap_or(StyleId(0));
        let text_font = resolved.and_then(|s| s.resource_keys.first().cloned());
        Some(style.resolved(text_style_name, text_style, text_font))
    }

    /// A text style table entry by name, matched exactly then case-insensitively.
    pub fn style_by_name(&self, name: &str) -> Option<&Style> {
        if let Some(style) = self.styles.values().find(|s| s.name == name) {
            return Some(style);
        }
        self.styles
            .values()
            .find(|s| s.name.eq_ignore_ascii_case(name.trim()))
    }

    /// The active annotation scale name, when one is set.
    pub fn annotation_scale_name(&self) -> Option<&str> {
        self.active_annotation_scale
            .as_ref()
            .map(|s| s.name.as_str())
            .filter(|name| !name.is_empty())
    }

    /// The drawing's active annotation scale, resolved for rendering.
    ///
    /// Resolution order:
    /// 1. A named [`Scale`] in the table matching the active name — the table is
    ///    authoritative and its [`Scale::factor`] is used.
    /// 2. The header `CANNOSCALEVALUE`, when finite and positive.
    /// 3. `1.0` (no scaling), the safe fallback for a database with no scale
    ///    information at all.
    ///
    /// Returns `(name, factor, resolved)`. `resolved` is `false` only when the
    /// name was set but neither the table nor a valid header value could supply
    /// a factor; callers that render annotative entities must report that as an
    /// explicit `Partial` rather than silently scaling by `1.0`.
    pub fn annotation_scale(&self) -> (Option<String>, f64, bool) {
        let Some(active) = &self.active_annotation_scale else {
            return (None, 1.0, true);
        };
        let name = (!active.name.is_empty()).then(|| active.name.clone());
        if let Some(scale) = self.scale_by_name(&active.name) {
            return (name, scale.factor(), true);
        }
        if active.value.is_finite() && active.value > 0.0 {
            return (name, active.value, false);
        }
        (name, 1.0, false)
    }

    /// Entities in model space, in draw order.
    pub fn model_space(&self) -> Vec<&DbEntity> {
        let mut v: Vec<&DbEntity> = self
            .entities
            .values()
            .filter(|e| matches!(e.space, SpaceId::Model))
            .collect();
        v.sort_by_key(|e| e.draw_order);
        v
    }

    /// Entities of a block definition, in draw order.
    ///
    /// For a dynamic block with a resolved active visibility state, only the
    /// entities that state makes visible are returned (spec §3.2). When no state
    /// could be resolved (or the block has no descriptor), the source file's
    /// baked `invisible` flags decide: hidden members are skipped instead of
    /// stacking under the visible ones. A block with neither signal returns
    /// every member, so a guess can never hide geometry. See
    /// [`Self::block_member_visible`] for the priority rule.
    pub fn block_entities(&self, id: BlockId) -> Vec<&DbEntity> {
        let Some(block) = self.blocks.get(&id) else {
            return Vec::new();
        };
        let mut v: Vec<&DbEntity> = block
            .entities
            .iter()
            .filter(|e| self.block_member_visible(id, **e))
            .filter_map(|e| self.entities.get(e))
            .collect();
        v.sort_by_key(|e| e.draw_order);
        v
    }

    /// Entities belonging to a layout, in draw order.
    pub fn layout_entities(&self, id: LayoutId) -> Vec<&DbEntity> {
        let mut v: Vec<&DbEntity> = self
            .entities
            .values()
            .filter(|e| matches!(&e.space, SpaceId::Paper(l) if *l == id))
            .collect();
        v.sort_by_key(|e| e.draw_order);
        v
    }
}
