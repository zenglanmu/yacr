#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub id: LayerId,
    pub name: String,
    pub visible: bool,
}
/// A layer's colour: the AutoCAD Color Index identity **and** its sRGB value.
///
/// Both are carried because they answer different questions. `aci` is the
/// identity the source drawing used (DXF `62`, sign stripped; the sign itself
/// is the off flag, see [`LayerAttributes::off`]) and is what a re-export must
/// write to keep the drawing's colour *index* stable — for example a
/// `ByLayer`-coloured entity on an ACI 1 layer must stay red, not become some
/// nearest-RGB approximation. `rgb` is the resolved display value.
///
/// The pair can disagree by construction: `cad-db` may not depend on `cad-app`
/// (architecture gate), so its ACI→sRGB table is unavailable here; a true-colour
/// source layer (DXF `62` plus `420`) has `aci = None` and only `rgb`, and an
/// ACI source has both. `cad-db` never derives one from the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerColor {
    /// The source ACI index, when the layer had one. `None` for a true-colour
    /// layer.
    pub aci: Option<u8>,
    /// Resolved sRGB display value.
    pub rgb: [u8; 3],
}
impl Default for LayerColor {
    fn default() -> Self {
        // ACI 7 is AutoCAD's nominal white/black entity default.
        LayerColor {
            aci: Some(7),
            rgb: [255, 255, 255],
        }
    }
}
/// A layer's lineweight, kept in the source's own scale and vocabulary.
///
/// The concrete variant stores **1/100 mm** — the DXF `370` / DWG unit — and not
/// millimetres, so a re-export writes back the exact integer it read instead of
/// a rounded float. `ByLayer`/`ByBlock` are degenerate on a layer record; they
/// are modelled rather than collapsed so a source that carries them is not
/// rewritten as an invented concrete weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LayerLineWeight {
    /// DXF `370` value, in 1/100 mm.
    Hundredths(u16),
    /// The linetype's "default" weight (DXF `370` = `-3`).
    Default,
    /// Symbolic inheritance (DXF `370` = `-1`).
    #[default]
    ByLayer,
}
/// The drawing's default linetype name.
///
/// It is the implicit `DXF 6` value of a layer row that has no stored
/// attributes (`LayerAttributes::default`) and the pattern the representation
/// falls back to for an unresolvable name, so it is the one linetype row a
/// rename refuses (`linetype.continuous_unrenameable`).
pub const DEFAULT_LINETYPE_NAME: &str = "Continuous";
/// Import-time attributes of a layer table row.
///
/// These live **beside** [`Layer`] in the database (map keyed by [`LayerId`]),
/// exactly like [`EntityRenderAttributes`](crate::EntityRenderAttributes) live
/// beside `DbEntity`, so adding an attribute never ripples into the hundreds of
/// `Layer { .. }` literals across the workspace, and [`Layer`] itself stays the
/// three-field row every existing consumer already reads.
///
/// # Invariant
///
/// `Layer::visible == !(off || frozen)` for every row the importer produces and
/// for every row [`DrawingDatabase::create_layer`](crate::DrawingDatabase::create_layer)
/// creates. `visible` remains the single answered question the rest of the
/// build consumes; `off` and `frozen` are recorded **separately** because the
/// drawing distinguishes them (a frozen layer is not an off layer) even though
/// this phase treats both as "not visible".
///
/// # Nothing reads these yet
///
/// `locked` is enforced on the entity write path (`crate::drawing::lock`), and
/// `off`/`frozen` drive the derived `Layer::visible`. `frozen_in_new_viewport`,
/// `plottable` and `plot_style` are storage plus round-trip only: freeze-specific
/// regeneration, plotting and named plot styles are **not implemented**.
///
/// `color`, `linetype`, `lineweight` and `opacity` **are** read: the representation
/// resolves a `ByLayer` entity's colour, linetype (name → pattern in the drawing's
/// linetype table) and lineweight from this row, so editing any of them updates
/// its `ByLayer` entities without writing a single entity. `opacity` is resolved
/// the same way (it is the `ByLayer` transparency), so a layer opacity edit also
/// reaches its `ByLayer` entities with no entity write.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerAttributes {
    /// Layer is off (DXF: the **sign** of group `62`; there is no off bit in
    /// group `70`).
    pub off: bool,
    /// Layer is frozen (DXF group `70` bit `1`).
    pub frozen: bool,
    /// Frozen in newly created viewports (DXF group `70` bit `2`).
    ///
    /// This is **not** the off state; the DXF reader explicitly warns against
    /// conflating them.
    pub frozen_in_new_viewport: bool,
    /// Layer is locked (DXF group `70` bit `4`).
    pub locked: bool,
    /// Layer came from an external reference (DXF group `70` bit `0x10`).
    pub xref_dependent: bool,
    /// Whether the layer plots (DXF group `290`). `true` by default.
    pub plottable: bool,
    /// Layer colour (DXF group `62` for the ACI, `420` for true colour).
    pub color: LayerColor,
    /// Linetype **name** (DXF group `6`). Resolved through the drawing's
    /// linetype table, never a dangling reference.
    pub linetype: String,
    /// Lineweight (DXF group `370`).
    pub lineweight: LayerLineWeight,
    /// Opacity in `[0, 1]`, `1.0` fully opaque.
    ///
    /// The source stores transparency as an `AcCmTransparency` XDATA pair where
    /// `0` is opaque and `255` is fully transparent; the sign of the meaning is
    /// flipped here so every other opacity in the build compares the same way.
    ///
    /// Read by the representation for an entity whose
    /// [`EntityTransparency`](crate::EntityTransparency) is `ByLayer`, so a layer
    /// opacity edit reaches its `ByLayer` entities on the next expansion with no
    /// entity write.
    pub opacity: f32,
    /// Plot style **name** (DXF group `390` is a handle, not a name).
    ///
    /// Stored because the importer can read it, but a name **cannot survive
    /// export**: the DXF/DWG writers emit the plot-style *handle* only, so an
    /// export writes the default and reports the dropped name. `None` means the
    /// source declared no name.
    pub plot_style: Option<String>,
}
impl Default for LayerAttributes {
    fn default() -> Self {
        // The state of a freshly created layer: on, thawed, unlocked, not
        // xref-dependent, plottable, ACI 7 white, solid, ByLayer weight, fully
        // opaque, no plot style. Every flag default is `false` **except**
        // `plottable`.
        LayerAttributes {
            off: false,
            frozen: false,
            frozen_in_new_viewport: false,
            locked: false,
            xref_dependent: false,
            plottable: true,
            color: LayerColor::default(),
            linetype: DEFAULT_LINETYPE_NAME.to_string(),
            lineweight: LayerLineWeight::ByLayer,
            opacity: 1.0,
            plot_style: None,
        }
    }
}
impl LayerAttributes {
    /// Whether this attribute set makes the layer visible.
    ///
    /// The same predicate the importer uses for [`Layer::visible`]: a frozen
    /// layer is as invisible as an off one.
    pub fn is_visible(&self) -> bool {
        !self.off && !self.frozen
    }
}
/// A named linetype table entry (spec §3.2 / §7.1).
///
/// `pattern` is the resolved dash pattern; `complex` records whether the source
/// linetype carried shape/text elements that this build cannot draw. A complex
/// linetype still stores its dash segments so the line is at least dashed, and
/// the importer reports the omitted glyphs as a `Partial` reason.
#[derive(Debug, Clone, PartialEq)]
pub struct LineType {
    pub id: LinetypeId,
    pub name: String,
    pub pattern: LinetypePattern,
    /// `true` when the source linetype had embedded shape/text content.
    pub complex: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct BlockDefinition {
    pub id: BlockId,
    pub entities: Vec<EntityId>,
    /// Optional dynamic-block visibility descriptor (spec §3.2).
    ///
    /// `None` for an ordinary block, so non-dynamic definitions are unchanged.
    /// When present, the active state selects which member entities are drawn.
    pub dynamic_visibility: Option<DynamicBlockVisibility>,
}
/// Import-time metadata of a named block definition.
///
/// Kept **beside** [`BlockDefinition`] in the database (map keyed by
/// [`BlockId`]), exactly like
/// [`EntityRenderAttributes`](crate::EntityRenderAttributes) live beside
/// `DbEntity`, so adding the name/base-point pair never ripples into the many
/// `BlockDefinition { .. }` literals across the workspace.
///
/// The importer bakes the base point into every reference transform
/// (`transform = T(insertion) · T(−base_point)`), so a reference created by a
/// command must use the same convention. A block with no metadata is simply not
/// addressable by name; no zero base point is invented.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockMetadata {
    /// The block's table name, trimmed. Never empty for a registered row.
    pub name: String,
    /// The block's insertion base point in block space.
    pub base_point: Point3,
}
/// One named visibility state of a dynamic block definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicBlockState {
    /// State name exactly as stored in the drawing's lookup list.
    pub name: String,
    /// Member entities visible while this state is active.
    pub entities: Vec<EntityId>,
}
/// The visibility descriptor of a dynamic block definition.
///
/// This mirrors acadrust's `BlockVisibilityParameter`: the drawing keeps the
/// geometry for every state in one anonymous block and marks the other states'
/// entities invisible. The descriptor records which member entities each state
/// makes visible and which state is currently active, so switching never has to
/// re-import or re-evaluate the base drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DynamicBlockVisibility {
    /// Member entities the parameter governs (the union of every state). These
    /// are the only entities the active state may hide; entities outside this
    /// set (structural markers, ungoverned geometry) always remain visible.
    pub member_entities: Vec<EntityId>,
    /// Selectable states, in list order.
    pub states: Vec<DynamicBlockState>,
    /// The currently active state, when it could be determined honestly.
    ///
    /// `None` means the importer could not resolve it (reported as `Partial`
    /// with a stable reason code); the descriptor then exposes no restricted
    /// set and every governed entity is drawn rather than guessing a state.
    pub active_state: Option<String>,
}
impl DynamicBlockVisibility {
    /// Names of every selectable state, in list order.
    pub fn state_names(&self) -> Vec<&str> {
        self.states.iter().map(|s| s.name.as_str()).collect()
    }

    /// A state by exact name.
    pub fn state(&self, name: &str) -> Option<&DynamicBlockState> {
        self.states.iter().find(|s| s.name == name)
    }

    /// Whether the block defines a state with this exact name.
    pub fn has_state(&self, name: &str) -> bool {
        self.state(name).is_some()
    }

    /// Entities the active state makes visible, or `None` when no active state
    /// was resolved (the caller then draws every governed entity).
    pub fn active_entities(&self) -> Option<&[EntityId]> {
        let active = self.active_state.as_deref()?;
        self.state(active).map(|s| s.entities.as_slice())
    }

    /// Whether a member entity is visible under the active state.
    ///
    /// An entity outside `member_entities` is ungoverned and always visible. If
    /// no active state is known, every member stays visible: an unresolved
    /// active state must not hide geometry on a guess.
    pub fn is_visible(&self, entity: EntityId) -> bool {
        if !self.member_entities.contains(&entity) {
            return true;
        }
        match self.active_entities() {
            Some(visible) => visible.contains(&entity),
            None => true,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub id: LayoutId,
    pub name: String,
    pub viewports: Vec<PaperViewport>,
}
/// One paper-space viewport: its paper clip boundary, the stored model↔paper
/// view, and its own layer state.
///
/// [`PaperViewport::layer_overrides`] is **per-viewport** state, never the
/// global layer table: a `true` value freezes (hides) that layer in this
/// viewport only, and an absent key means the layer follows its global
/// [`Layer::visible`] state. Freezing a layer here never writes [`Layer`].
#[derive(Debug, Clone, PartialEq)]
pub struct PaperViewport {
    /// The paper-space clip boundary, as the source carries it.
    ///
    /// Four points that form an axis-aligned rectangle are the historical
    /// rectangle encoding; any other **simple polygon** (three or more points, no
    /// repeated closing vertex) is a `VPCLIP`/`MVIEW` boundary. The points are
    /// stored in source order — winding is not normalized here — and consumers
    /// validate the ring: the representation layer refuses a degenerate,
    /// self-intersecting or non-planar one with a stable `viewport.polygon_*`
    /// code rather than squaring it off.
    pub clip: Vec<Point3>,
    pub model_to_paper: Transform3,
    pub completeness: Completeness,
    /// Layer visibility overrides for this viewport only: `true` = frozen /
    /// hidden. A key absent from the map means the layer keeps its global
    /// state; this map is never the global layer authority.
    pub layer_overrides: std::collections::BTreeMap<LayerId, bool>,
    /// The paper-space frame entity that draws this viewport's boundary, when
    /// the document has one (minor 63).
    ///
    /// The link is **1:1**: the referenced entity is an `AcDbViewport` row in
    /// the same `SpaceId::Paper(layout)`, no two viewport rows may name the same
    /// frame, and the frame entity is owned by the viewport row (deleting one
    /// removes the other in the same write). `None` is the legacy/import state
    /// for a viewport that has no frame entity; old archives decode to `None`
    /// and encode no frame key, so their bytes are unchanged.
    pub frame: Option<EntityId>,
    /// The source file handle of the `AcDbViewport` entity this viewport was
    /// imported from (`None` for authored viewports and legacy archives). Kept
    /// as a token only; the live link is [`Self::frame`].
    pub source_handle: Option<String>,
    /// Display-locked flag: the viewport scale is locked for zooming/panning.
    /// Storage only at P0 — the semantic is recorded, the interaction lock is
    /// not enforced yet.
    pub locked: bool,
    /// Whether this viewport's frame is excluded from plotting (the "Hide plot"
    /// flag). Applied by the narrow plot rule for frame-scoped content only.
    pub hide_plot: bool,
    /// Whether model-space content is switched off in this viewport (minor 67).
    ///
    /// The default is `false` (the viewport is on) and the key is omitted from
    /// the archive at that default, so an old viewport row keeps its bytes and
    /// its lower minor. `true` hides only the model content seen through the
    /// viewport; the linked frame entity stays visible and plots unless
    /// [`Self::hide_plot`] (or the frame's own layer) removes it.
    pub off: bool,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub id: StyleId,
    pub name: String,
    pub resource_keys: Vec<String>,
}
/// The text-style fields a `DB.STYLE` row stores beside its name.
///
/// Kept **beside** [`Style`] in the database (map keyed by [`StyleId`]) exactly
/// like [`LayerAttributes`] beside [`Layer`], so adding these fields never
/// ripples into the many `Style { .. }` literals across the workspace. An absent
/// entry resolves to [`StyleAttributes::default`] everywhere, which is also the
/// state a row written before these fields existed decodes to.
///
/// # What each field is (and is not)
///
/// * `font_name` — the primary font file/family token (DXF group `3`). Stored as
///   a **token**, never a resolved path: `cad-db` does not touch the file system
///   and a path would not survive a machine change.
/// * `font_style` — the font style token (`Regular`, `Bold`, `Italic`, …). DWG's
///   text-style object carries it; the DXF `STYLE` record has **no group** for
///   it, so a DXF export cannot carry it back (the writer reports the drop; this
///   row still round-trips through `.ymodel`).
/// * `big_font` — the Asian big-font file/token (DXF group `4`). `Some` is
///   exactly what the dialog's **Use Big Font** checkbox means; there is no
///   second boolean that could disagree with it.
/// * `height` — the style's fixed cap height (DXF group `40`). `0.0` means "not
///   fixed": the entity's own height decides, which is the DWG default.
/// * `width_factor` — glyph width factor (DXF group `41`), `1.0` = unchanged.
/// * `oblique_angle` — glyph slant in **degrees** (DXF group `50`), `0.0` = upright.
/// * `backwards` / `upside_down` — DXF group `71` bits `2`/`4` (generation flags).
/// * `vertical` — DXF group `70` bit `4` (vertical text).
/// * `annotative` — the style is annotative (DWG text-style flag).
/// * `match_orientation` — the dialog's "Match text orientation to layout". Only
///   meaningful for an annotative style, so the write path refuses it on a
///   non-annotative row instead of storing a flag that cannot take effect.
///
/// Storage plus the `STYLE SET` write path; **glyph rendering is not
/// implemented** — no consumer in this build shapes text from these values, and
/// `cad-db` deliberately does not pretend otherwise (see the module report in
/// `docs/handoff-archive/`).
#[derive(Debug, Clone, PartialEq)]
pub struct StyleAttributes {
    /// Primary font file/family token (`None` = the source declared none).
    pub font_name: Option<String>,
    /// Font style token (`Regular`, `Bold`, …); storage only for DXF.
    pub font_style: Option<String>,
    /// Big-font file/token; `Some` == the dialog's Use Big Font.
    pub big_font: Option<String>,
    /// Fixed cap height; `0.0` means "not fixed".
    pub height: f64,
    /// Glyph width factor (`1.0` = unchanged).
    pub width_factor: f64,
    /// Oblique (slant) angle in degrees (`0.0` = upright).
    pub oblique_angle: f64,
    /// Generation flag: text runs backwards (mirrored in X).
    pub backwards: bool,
    /// Generation flag: text is upside down (mirrored in Y).
    pub upside_down: bool,
    /// Vertical text.
    pub vertical: bool,
    /// The style is annotative.
    pub annotative: bool,
    /// Match text orientation to layout (requires [`Self::annotative`]).
    pub match_orientation: bool,
}
impl Default for StyleAttributes {
    fn default() -> Self {
        // The state of a row that stores no extra fields: no font tokens, no
        // fixed height, unit width, upright, all flags off. Every value here is
        // the one an archive written before these fields existed decodes to.
        StyleAttributes {
            font_name: None,
            font_style: None,
            big_font: None,
            height: 0.0,
            width_factor: 1.0,
            oblique_angle: 0.0,
            backwards: false,
            upside_down: false,
            vertical: false,
            annotative: false,
            match_orientation: false,
        }
    }
}
impl StyleAttributes {
    /// Whether this row is the documented default (nothing to persist).
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Whether the row asks for a big font — the dialog's Use Big Font state.
    pub fn uses_big_font(&self) -> bool {
        self.big_font.is_some()
    }

    /// The fixed cap height, or `None` when the style does not fix one.
    pub fn fixed_height(&self) -> Option<f64> {
        (self.height > 0.0).then_some(self.height)
    }

    /// The DXF group-`70` standard flag bits this row needs (`4` = vertical).
    pub fn standard_flags(&self) -> i16 {
        if self.vertical {
            4
        } else {
            0
        }
    }

    /// The DXF group-`71` generation flag bits (`2` backwards, `4` upside down).
    pub fn generation_flags(&self) -> i16 {
        // `0x2` is "text is backward" and `0x4` "text is upside down" in the
        // DXF `STYLE` record; there is no other bit this build can emit.
        (if self.backwards { 2 } else { 0 }) + (if self.upside_down { 4 } else { 0 })
    }

    /// Whether every stored value is in the range this build can write.
    ///
    /// The ranges mirror the reference dialog's accepted inputs: a finite
    /// non-negative height, a positive width factor no larger than `100`, an
    /// oblique angle inside `±85°`, token-only font names and a big font that
    /// has a primary font to belong to. A row outside these ranges cannot be
    /// produced by the writer, so the decoder refuses it rather than laundering
    /// it into a value the drawing never had.
    pub fn is_well_formed(&self) -> bool {
        let token_ok = |name: &Option<String>| match name {
            None => true,
            Some(value) => !value.trim().is_empty() && value.len() <= FONT_TOKEN_MAX,
        };
        token_ok(&self.font_name)
            && token_ok(&self.font_style)
            && token_ok(&self.big_font)
            && self.height.is_finite()
            && self.height >= 0.0
            && self.height < HEIGHT_MAX
            && self.width_factor.is_finite()
            && self.width_factor > 0.0
            && self.width_factor <= WIDTH_FACTOR_MAX
            && self.oblique_angle.is_finite()
            && self.oblique_angle.abs() <= OBLIQUE_ANGLE_MAX
            && (self.big_font.is_none() || self.font_name.is_some())
            && (!self.match_orientation || self.annotative)
    }
}
/// Longest font token (`font_name`, `font_style`, `big_font`) this build stores.
pub const FONT_TOKEN_MAX: usize = 255;
/// Largest width factor the reference dialog accepts.
pub const WIDTH_FACTOR_MAX: f64 = 100.0;
/// Largest oblique angle (degrees) the reference dialog accepts.
pub const OBLIQUE_ANGLE_MAX: f64 = 85.0;
/// Exclusive upper bound for a fixed text height (`1e6` drawing units).
pub const HEIGHT_MAX: f64 = 1_000_000.0;

// ---------------------------------------------------------------------------
// Annotation scales (spec §3.2 / capability matrix)
// ---------------------------------------------------------------------------
/// A named annotation scale from the drawing's `ACAD_SCALELIST`.
///
/// The values mirror the DWG `AcDbScale` object without leaking the acadrust
/// type: `paper_units` / `drawing_units` are the raw ratio, and [`Scale::factor`]
/// is the paper/drawing ratio that scales an annotative entity's glyph height
/// (`1:100 -> 0.01`, `2:1 -> 2.0`, `1:1 -> 1.0`).
#[derive(Debug, Clone, PartialEq)]
pub struct Scale {
    pub id: ScaleId,
    pub name: String,
    pub paper_units: f64,
    pub drawing_units: f64,
}
impl Scale {
    /// The paper/drawing scale factor.
    ///
    /// A degenerate `0` drawing-units value falls back to `1.0` rather than
    /// producing an infinite factor, matching acadrust's `Scale::factor`.
    pub fn factor(&self) -> f64 {
        if self.drawing_units.abs() < 1e-10 {
            1.0
        } else {
            self.paper_units / self.drawing_units
        }
    }

    /// The drawing/paper inverse factor (`1:100 -> 100.0`).
    pub fn inverse_factor(&self) -> f64 {
        if self.paper_units.abs() < 1e-10 {
            1.0
        } else {
            self.drawing_units / self.paper_units
        }
    }

    /// Whether this is the unit scale (`1:1`) within tolerance.
    pub fn is_unit_scale(&self) -> bool {
        (self.factor() - 1.0).abs() < 1e-10
    }

    /// Whether this is a reduction (`factor < 1`, e.g. `1:100`).
    pub fn is_reduction(&self) -> bool {
        self.factor() < 1.0 - 1e-10
    }

    /// Whether this is an enlargement (`factor > 1`, e.g. `2:1`).
    pub fn is_enlargement(&self) -> bool {
        self.factor() > 1.0 + 1e-10
    }

    /// Whether both ratio components are finite.
    pub fn is_well_formed(&self) -> bool {
        self.paper_units.is_finite() && self.drawing_units.is_finite()
    }
}
/// The drawing's active annotation scale (`CANNOSCALE` + `CANNOSCALEVALUE`).
///
/// `name` is the source name (for example `"1:100"`); `factor` is the raw
/// paper/drawing value as stored in the header, kept so an unknown name still
/// carries the real ratio. [`DrawingDatabase::annotation_scale`] prefers the
/// named [`Scale`] from the table when it resolves, so the table is
/// authoritative and the header value is the documented fallback.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveAnnotationScale {
    pub name: String,
    /// Paper/drawing factor from the header (`CANNOSCALEVALUE`).
    pub value: f64,
    /// `true` when the name resolved to an entry in the drawing's Scale table.
    pub named: bool,
}

// ---------------------------------------------------------------------------
// Plot settings (paper-space output configuration)
// ---------------------------------------------------------------------------
/// Rotation applied to the sheet when plotting.
///
/// Mirrors the DWG `PlotRotation` codes without leaking the acadrust type into
/// the database. `to_degrees` is the only interpretation of a code, so the
/// importer and the planner cannot disagree about which way is 90°.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlotRotation {
    #[default]
    None,
    Degrees90,
    Degrees180,
    Degrees270,
}
