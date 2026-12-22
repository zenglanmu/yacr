//! The DIMSTYLE table (ADR 0017 B.1/B.2).
//!
//! A [`DimStyle`] is the stored style model: the full B.2(a) display-driving
//! variable set plus the B.2(b) "snapshot only" set. The entity-level snapshot
//! ([`cad_domain::DimensionStyleValues`]) carries only B.2(a); the B.2(b) fields
//! exist here so the DIMSTYLE table can be written and resolved without a
//! dangling group-3 reference, and they are declared as not driving the display
//! (ADR 0017 B.2(b), decision B.3).
//!
//! ## Pinned defaults (ADR 0017 N7)
//!
//! The repository previously carried **two contradictory** default sets
//! (acadrust's `DimStyle::dxf_defaults` and `DimStyle::new`) plus a third set in
//! the importer's fallbacks. This table pins **one** source: the Autodesk
//! *Standard* dimension-style initial values, **metric** — the rest of the
//! repository is metric. [`DimStyle::standard_metric`] is that set.
//!
//! Rows the ADR names as known-wrong are reconciled here and why:
//!
//! - `DIMTIH`/`DIMTOH` are **not** "ON/OFF"-by-name and not acadrust's split
//!   (`dxf_defaults` `true/true`, `DimStyle::new` `false/false`): the Autodesk
//!   metric Standard initial values are both **On**, so `text_inside_horizontal`
//!   and `text_outside_horizontal` are `true`.
//! - `DIMPOST`'s Autodesk Standard initial value is the **empty** template (no
//!   prefix/suffix); acadrust's `"<>"` renders the same bare measurement, so we
//!   pin `""` and let the renderer treat `""` and `"<>"` identically.
//! - `DIMTOFL`'s "OFF–ON" notation is ambiguous, so it is pinned to a **single**
//!   value (`true`, the metric Standard).
//! - `DIMCEN`'s metric default is **unverified** (ADR 0017 U-4: the variable page
//!   and command pages disagree), so it is pinned to `0.0` — the neutral value
//!   that does not add a centre mark to an otherwise unchanged display — rather
//!   than inventing an unverified constant. Its consumption is pinned by a
//!   non-default test in `cad-domain`.
//!
//! ## Extended display variables
//!
//! The 2026 style form also exposes `DIMLTYPE`, `DIMLWD`, `DIMLWE`, `DIMTFAC`,
//! `DIMFRAC`, `DIMARCSYM`, `DIMBLK1`, `DIMBLK2` and `DIMLDRBLK`. They are stored
//! here (and persisted by the DIMSTYLE table codec) with the documented initial
//! values: the linetype/lineweights are the symbolic `ByBlock` token (DXF group
//! 345/371/372 initial state), `DIMTFAC` is `1.0`, `DIMFRAC`/`DIMARCSYM` are
//! `0`, and the three arrow-block names are empty (the built-in arrow).
//!
//! They are **stored, not display-driving** in this build: the entity-level
//! snapshot ([`cad_domain::DimensionStyleValues`]) has no slots for them, the
//! synthesizer draws its own line geometry and built-in arrows, no tolerance or
//! arc-length dimension is synthesized, and the measurement formatter still
//! prints scientific/architectural/fractional formats as decimal. They
//! round-trip through save/open and the DXF table record so a later renderer can
//! consume them without a format change.
//!
//! ## Batch A1 stored-only variables (minor 71)
//!
//! The 12 Batch A1 controls add these DIMSTYLE table columns:
//! `DIMFXLON` (290) / `DIMFXL` (49) fixed-length extension lines,
//! `DIMJOGANG` (50, stored in **degrees**) radius jog angle,
//! `DIMTFILL` (69) / `DIMTFILLCLR` (70, second group) text background fill,
//! `DIMTXTDIRECTION` (295) text view direction, `DIMSOXD` (175) suppress
//! outside arrows, `DIMTMOVE` (279) text movement, `DIMUPT` (288) user-placed
//! text, and `DIMAUNIT` (275) / `DIMADEC` (179) / `DIMAZIN` (79) angular
//! formatting. They are **stored-only** in this build: [`DimStyle::resolved`]
//! does not read them, the entity-level snapshot carries no slot for them, and
//! the synthesizer draws the same dimension geometry and text whether or not
//! one of them is non-default. They round-trip through save/open and the DXF
//! table record so a later renderer can consume them without a format change.
//!
//! Two round-trip boundaries are declared rather than hidden: the fill colour
//! true-colour override is DWG-only and not stored here (the ACI code is), and
//! the upstream DXF writer emits groups 69+70 only when `DIMTFILL != 0` and
//! clamps `DIMJOGANG` to `5..=90` degrees. The import path normalises an
//! out-of-range source value to its pinned default with a diagnostic so the
//! stored row always satisfies the same range the modify grammar enforces.
//!
//! ## Batch A2 stored-only variables (minor 73): Alternate Units + Tolerances
//!
//! The 16 Batch A2 columns cover the Alternate Units and Tolerances tabs:
//! `DIMALT` (170) / `DIMALTU` (273) / `DIMALTD` (171) / `DIMALTF` (143) /
//! `DIMALTRND` (148) / `DIMAPOST` (4) / `DIMALTZ` (285), and `DIMTOL` (71) /
//! `DIMLIM` (72) / `DIMTDEC` (272) / `DIMTP` (47) / `DIMTM` (48) /
//! `DIMTOLJ` (283) / `DIMTZIN` (284) / `DIMALTTD` (274) / `DIMALTTZ` (286).
//! They are **stored-only** in this build: [`DimStyle::resolved`] does not read
//! them, the entity-level snapshot has no slot for them, and the synthesizer
//! draws the same dimension whether or not one is non-default.
//!
//! The Tolerances `Method` is **derived** from the stored variables, exactly as
//! the official dialog describes it: None = `DIMTOL=0, DIMLIM=0` with a
//! non-negative `DIMGAP`; Symmetrical = `DIMTOL=1, DIMLIM=0` with the upper
//! value repeated in the lower value; Deviation = `DIMTOL=1, DIMLIM=0` with
//! distinct upper/lower values; Limits = `DIMTOL=0, DIMLIM=1`; Basic =
//! `DIMTOL=0, DIMLIM=0` with a negative `DIMGAP` (the existing text-frame
//! flag). There is no separate stored method column: the mapping is lossy when
//! Symmetrical and Deviation carry the same value, which is declared here and
//! pinned by tests rather than hidden.
//!
//! Zero suppression (`DIMALTZ`/`DIMTZIN`/`DIMALTTZ`) is one shared bit field
//! per variable: low bits `0..=3` are the official feet/inch combination,
//! bit `4` is leading and bit `8` is trailing (0..=15).
//!
//! Pinned metric defaults follow the official metric Standard initial values,
//! not acadrust's `new()`/`dxf_defaults()` where they disagree:
//! `DIMALTD`/`DIMALTTD` = 3 (acadrust `new()` 3, `dxf_defaults` 2; imperial 2),
//! `DIMALTF` = 0.0394 (imperial 25.4), `DIMTDEC` = 2 (dxf_defaults 4),
//! `DIMTOLJ` = 1 Middle (official; acadrust `new()` 0, `dxf_defaults` 1) and
//! `DIMTZIN` = 8 (acadrust `new()` 8, `dxf_defaults` 0). Every field is
//! round-tripped through save/open and the DXF table record.
//!
//! ## Batch A3 stored-only variables (minor 75): Annotative, extension-line
//! linetypes and sub-units
//!
//! The seven Batch A3 columns are `annotative` (`DIMANNO`, stored as the
//! `AcadAnnotative` XDATA flag), `ext_line1_linetype`/`ext_line2_linetype`
//! (`DIMLTEX1`/`DIMLTEX2`: `ByLayer`, `ByBlock` or a LTYPE-table name; the DXF
//! record carries the resolved handle in groups 346/347) and the primary /
//! alternate sub-unit pairs (`sub_units_factor`/`sub_unit_suffix` =
//! `DIMTMZF`/`DIMTMZS`, `alt_sub_units_factor`/`alt_sub_unit_suffix` =
//! `DIMALTMZF`/`DIMALTMZS`; factor default `100`, suffix default empty).
//! They are **stored-only** in this build: [`DimStyle::resolved`] does not read
//! them, the entity-level snapshot has no slot for them, and the synthesizer
//! draws the same dimension whether or not one is non-default. Annotative is a
//! stored flag only — no annotation-scale display is claimed — and `DIMSCALE 0`
//! ("scale dimensions to layout") keeps the existing positive fallback of `1.0`
//! in `resolved` so the display does not collapse.
//!
//! The sub-unit variables have **no DIMSTYLE DXF group code**: they round-trip
//! through `.ymodel` and the DWG table record, while the DXF export reports
//! `export.dimstyle_subunits_not_written` instead of claiming a DXF round-trip.

use cad_domain::{DimStyleId, DimensionStyleValues, StyleId};

/// One DIMSTYLE table entry: the B.2(a) display-driving variables plus the
/// B.2(b) snapshot-only variables (ADR 0017 B.2).
#[derive(Debug, Clone, PartialEq)]
pub struct DimStyle {
    pub id: DimStyleId,
    pub name: String,

    // ─── B.2(a): display-driving ───
    /// `DIMTXT` (140): measurement text height.
    pub text_height: f64,
    /// `DIMASZ` (41): arrowhead size.
    pub arrow_size: f64,
    /// `DIMEXO` (42): extension-line offset from the origin point.
    pub ext_offset: f64,
    /// `DIMEXE` (44): extension-line extension past the dimension line.
    pub ext_beyond: f64,
    /// `DIMGAP` (147): gap between the dimension line and the measurement text.
    pub text_gap: f64,
    /// `DIMTAD` (77): vertical text position (0..4).
    pub text_vertical: i16,
    /// `DIMTVP` (145): text vertical offset as a fraction of the text height.
    pub text_vertical_position: f64,
    /// `DIMSCALE` (40): overall size/offset scale (not the measurement).
    pub scale: f64,
    /// `DIMDEC` (271): primary-unit decimal places.
    pub decimals: i16,
    /// `DIMZIN` (78): zero-suppression bit field.
    pub zero_suppression: i16,
    /// `DIMLFAC` (144): linear measurement scale factor.
    pub linear_factor: f64,
    /// `DIMRND` (45): distance rounding.
    pub rounding: f64,
    /// `DIMPOST` (3): measurement prefix/suffix template.
    pub postfix: String,
    /// `DIMCEN` (141): centre mark/line size (`>0` mark, `<0` lines, `0` none).
    pub center_mark: f64,
    /// `DIMTXSTY` (340): text-style name.
    pub text_style_name: String,
    /// `DIMSE1` (75): suppress the first extension line.
    pub suppress_ext1: bool,
    /// `DIMSE2` (76): suppress the second extension line.
    pub suppress_ext2: bool,
    /// `DIMSD1` (281): suppress the first dimension line and its arrow.
    pub suppress_dim1: bool,
    /// `DIMSD2` (282): suppress the second dimension line and its arrow.
    pub suppress_dim2: bool,

    // ─── B.2(b): snapshot only, display explicitly ignored ───
    /// `DIMLUNIT` (277): linear unit format (`2` = decimal).
    pub linear_unit_format: i16,
    /// `DIMDSEP` (278): decimal separator character code.
    pub decimal_separator: i16,
    /// `DIMJUST` (280): horizontal text justification.
    pub text_justification: i16,
    /// `DIMTIH` (73): text inside extensions is horizontal.
    pub text_inside_horizontal: bool,
    /// `DIMTOH` (74): text outside extensions is horizontal.
    pub text_outside_horizontal: bool,
    /// `DIMATFIT` (289): text/arrow fit.
    pub text_fit: i16,
    /// `DIMTIX` (174): force text inside the extension lines.
    pub text_inside_extensions: bool,
    /// `DIMTOFL` (172): draw the dimension line inside even when text is outside.
    pub text_outside_flow_line: bool,
    /// `DIMCLRD` (176): dimension-line colour.
    pub dim_line_color: i16,
    /// `DIMCLRE` (177): extension-line colour.
    pub ext_line_color: i16,
    /// `DIMCLRT` (178): text colour.
    pub text_color: i16,
    /// `DIMDLE` (46): dimension-line extension past the arrows.
    pub dim_line_extension: f64,
    /// `DIMDLI` (43): baseline spacing (P5f demoted; stored for fidelity).
    pub dim_line_increment: f64,
    /// `DIMCONTINUEMODE` (drawing-level; not a DIMSTYLE member acadrust models).
    pub continue_mode: bool,

    // ─── Extended stored variables (see the module docs) ───
    /// `DIMLTYPE` (345): dimension-line linetype token — `ByBlock`, `ByLayer`
    /// or a linetype-table name. Empty is never stored (the write path resolves
    /// it first).
    pub dim_line_linetype: String,
    /// `DIMLWD` (371): dimension-line lineweight token — `ByBlock`, `ByLayer`,
    /// `Default` or a canonical millimetre value.
    pub dim_line_lineweight: String,
    /// `DIMLWE` (372): extension-line lineweight token, same grammar as
    /// [`Self::dim_line_lineweight`].
    pub ext_line_lineweight: String,
    /// `DIMTFAC` (146): fraction/tolerance text height as a multiple of
    /// `DIMTXT`; strictly positive.
    pub text_fraction_scale: f64,
    /// `DIMFRAC` (276): stacked-fraction format code (`0..=4`).
    pub fraction_format: i16,
    /// `DIMARCSYM` (90): arc-length symbol position (`0..=2`).
    pub arc_length_symbol: i16,
    /// `DIMBLK1` (343): first arrowhead block name; empty means the built-in
    /// arrow.
    pub arrow_block_1: String,
    /// `DIMBLK2` (344): second arrowhead block name; empty means the built-in
    /// arrow.
    pub arrow_block_2: String,
    /// `DIMLDRBLK` (341): leader arrowhead block name; empty means the built-in
    /// arrow.
    pub leader_arrow_block: String,

    // ─── Batch A1 stored-only variables (minor 71) ───
    /// `DIMFXLON` (290): fixed-length extension lines enabled.
    pub fixed_length_ext: bool,
    /// `DIMFXL` (49): fixed extension-line length; strictly positive, default `1.0`.
    pub fixed_length_ext_length: f64,
    /// `DIMJOGANG` (50): radius-dimension jog angle in degrees (`5..=90`,
    /// default `45`). The connector converts to radians for acadrust.
    pub radius_jog_angle: f64,
    /// `DIMTFILL` (69): text background fill (`0` none, `1` drawing background,
    /// `2` use [`Self::text_fill_color`]).
    pub text_fill: i16,
    /// `DIMTFILLCLR` (70, second group): text background fill colour ACI
    /// (`0` ByBlock, `1..=255` ACI, `256` ByLayer). The true-colour override is
    /// not stored.
    pub text_fill_color: i16,
    /// `DIMTXTDIRECTION` (295): text view direction (`false` left-to-right,
    /// `true` right-to-left).
    pub text_direction: bool,
    /// `DIMSOXD` (175): suppress arrows when they do not fit inside the
    /// extension lines.
    pub suppress_outside_arrows: bool,
    /// `DIMTMOVE` (279): text movement (`0` beside, `1` over with leader,
    /// `2` over without leader).
    pub text_move: i16,
    /// `DIMUPT` (288): user-positioned text.
    pub place_text_manually: bool,
    /// `DIMAUNIT` (275): angular unit format (`0` decimal degrees, `1` deg/min/sec,
    /// `2` gradians, `3` radians).
    pub angular_unit_format: i16,
    /// `DIMADEC` (179): angular precision (`-1` follows `DIMDEC`, `0..=8`).
    pub angular_decimals: i16,
    /// `DIMAZIN` (79): angle zero suppression (`0` none, `1` leading,
    /// `2` trailing, `3` both).
    pub angular_zero_suppression: i16,

    // ─── Batch A2 stored-only variables (minor 73): Alternate Units + Tolerances ───
    /// `DIMALT` (170): display alternate units.
    pub display_alternate_units: bool,
    /// `DIMALTU` (273): alternate unit format (`1..=8`; `2` decimal).
    pub alt_unit_format: i16,
    /// `DIMALTD` (171): alternate unit precision (`0..=8`; metric default `3`).
    pub alt_decimals: i16,
    /// `DIMALTF` (143): alternate unit multiplier (metric default `0.0394`).
    pub alt_multiplier: f64,
    /// `DIMALTRND` (148): alternate distance rounding (`>= 0`, default `0`).
    pub alt_round: f64,
    /// `DIMAPOST` (4): alternate prefix/suffix template around `<>`.
    pub alt_post: String,
    /// `DIMALTZ` (285): alternate zero-suppression bit field (`0..=15`).
    pub alt_zero_suppression: i16,
    /// `DIMTOL` (71): generate tolerance values (Symmetrical/Deviation).
    pub tolerance_generate: bool,
    /// `DIMLIM` (72): generate limit dimensions.
    pub tolerance_limits: bool,
    /// `DIMTDEC` (272): tolerance precision (`0..=8`, default `2`).
    pub tolerance_decimals: i16,
    /// `DIMTP` (47): upper tolerance value.
    pub tolerance_upper: f64,
    /// `DIMTM` (48): lower tolerance value.
    pub tolerance_lower: f64,
    /// `DIMTOLJ` (283): tolerance vertical position (`0` bottom, `1` middle,
    /// `2` top; official default `1`).
    pub tolerance_vertical: i16,
    /// `DIMTZIN` (284): tolerance zero-suppression bit field (`0..=15`,
    /// metric default `8`).
    pub tolerance_zero_suppression: i16,
    /// `DIMALTTD` (274): alternate tolerance precision (`0..=8`, metric
    /// default `3`).
    pub alt_tolerance_decimals: i16,
    /// `DIMALTTZ` (286): alternate tolerance zero-suppression bit field
    /// (`0..=15`).
    pub alt_tolerance_zero_suppression: i16,

    // ─── Batch A3 stored-only variables (minor 75): Annotative, extension-line
    // linetypes and sub-units ───
    /// `DIMANNO`: annotative style flag (`AcadAnnotative` XDATA). Stored only;
    /// no annotation-scale display is applied by this build.
    pub annotative: bool,
    /// `DIMLTEX1` (346): extension-line 1 linetype token — `ByBlock`,
    /// `ByLayer` or a linetype-table name. Empty is never stored.
    pub ext_line1_linetype: String,
    /// `DIMLTEX2` (347): extension-line 2 linetype token, same grammar as
    /// [`Self::ext_line1_linetype`].
    pub ext_line2_linetype: String,
    /// `DIMTMZF`: primary sub-unit factor; strictly positive, default `100.0`.
    pub sub_units_factor: f64,
    /// `DIMTMZS`: primary sub-unit suffix, default empty.
    pub sub_unit_suffix: String,
    /// `DIMALTMZF`: alternate sub-unit factor; strictly positive, default
    /// `100.0`.
    pub alt_sub_units_factor: f64,
    /// `DIMALTMZS`: alternate sub-unit suffix, default empty.
    pub alt_sub_unit_suffix: String,
}

impl DimStyle {
    /// The pinned Autodesk *Standard* dimension style, **metric** (ADR 0017 N7).
    ///
    /// This is the single default set: it is what a hand-built database's
    /// `Standard` uses and what the importer falls back to when a referenced
    /// style is absent. See the module docs for the reconciled rows.
    pub fn standard_metric(id: DimStyleId) -> Self {
        DimStyle {
            id,
            name: "Standard".to_string(),
            text_height: 2.5,
            arrow_size: 2.5,
            ext_offset: 0.625,
            ext_beyond: 1.25,
            text_gap: 0.625,
            text_vertical: 1,
            text_vertical_position: 0.0,
            scale: 1.0,
            decimals: 2,
            zero_suppression: 8,
            linear_factor: 1.0,
            rounding: 0.0,
            postfix: String::new(),
            center_mark: 0.0,
            text_style_name: "Standard".to_string(),
            suppress_ext1: false,
            suppress_ext2: false,
            suppress_dim1: false,
            suppress_dim2: false,
            linear_unit_format: 2,
            decimal_separator: 46,
            text_justification: 0,
            text_inside_horizontal: true,
            text_outside_horizontal: true,
            text_fit: 3,
            text_inside_extensions: false,
            text_outside_flow_line: true,
            dim_line_color: 0,
            ext_line_color: 0,
            text_color: 0,
            dim_line_extension: 0.0,
            dim_line_increment: 3.75,
            continue_mode: true,
            dim_line_linetype: "ByBlock".to_string(),
            dim_line_lineweight: "ByBlock".to_string(),
            ext_line_lineweight: "ByBlock".to_string(),
            text_fraction_scale: 1.0,
            fraction_format: 0,
            arc_length_symbol: 0,
            arrow_block_1: String::new(),
            arrow_block_2: String::new(),
            leader_arrow_block: String::new(),
            fixed_length_ext: false,
            fixed_length_ext_length: 1.0,
            radius_jog_angle: 45.0,
            text_fill: 0,
            text_fill_color: 0,
            text_direction: false,
            suppress_outside_arrows: false,
            text_move: 0,
            place_text_manually: false,
            angular_unit_format: 0,
            angular_decimals: 0,
            angular_zero_suppression: 0,
            display_alternate_units: false,
            alt_unit_format: 2,
            alt_decimals: 3,
            alt_multiplier: 0.0394,
            alt_round: 0.0,
            alt_post: String::new(),
            alt_zero_suppression: 0,
            tolerance_generate: false,
            tolerance_limits: false,
            tolerance_decimals: 2,
            tolerance_upper: 0.0,
            tolerance_lower: 0.0,
            tolerance_vertical: 1,
            tolerance_zero_suppression: 8,
            alt_tolerance_decimals: 3,
            alt_tolerance_zero_suppression: 0,
            annotative: false,
            ext_line1_linetype: "ByBlock".to_string(),
            ext_line2_linetype: "ByBlock".to_string(),
            sub_units_factor: 100.0,
            sub_unit_suffix: String::new(),
            alt_sub_units_factor: 100.0,
            alt_sub_unit_suffix: String::new(),
        }
    }

    /// `DIMLTYPE`: the stored dimension-line linetype token.
    pub fn dim_line_linetype(&self) -> &str {
        &self.dim_line_linetype
    }

    /// `DIMLWD`: the stored dimension-line lineweight token.
    pub fn dim_line_lineweight(&self) -> &str {
        &self.dim_line_lineweight
    }

    /// `DIMLWE`: the stored extension-line lineweight token.
    pub fn ext_line_lineweight(&self) -> &str {
        &self.ext_line_lineweight
    }

    /// `DIMTFAC`: the stored fraction/tolerance height scale.
    pub fn text_fraction_scale(&self) -> f64 {
        self.text_fraction_scale
    }

    /// `DIMFRAC`: the stored stacked-fraction format code.
    pub fn fraction_format(&self) -> i16 {
        self.fraction_format
    }

    /// `DIMARCSYM`: the stored arc-length symbol position code.
    pub fn arc_length_symbol(&self) -> i16 {
        self.arc_length_symbol
    }

    /// `DIMBLK1`: the first arrowhead block name (`""` = built-in arrow).
    pub fn arrow_block_1(&self) -> &str {
        &self.arrow_block_1
    }

    /// `DIMBLK2`: the second arrowhead block name (`""` = built-in arrow).
    pub fn arrow_block_2(&self) -> &str {
        &self.arrow_block_2
    }

    /// `DIMLDRBLK`: the leader arrowhead block name (`""` = built-in arrow).
    pub fn leader_arrow_block(&self) -> &str {
        &self.leader_arrow_block
    }

    /// Resolve this stored style into the entity-level snapshot the synthesis
    /// consumes, applying `DIMSCALE` to the sizes AutoCAD scales (ADR 0017
    /// B.2(a)). `text_style_name`/`text_style`/`text_font` are the resolved
    /// text-style identity, supplied by the caller because resolving a name to
    /// an identity needs the STYLE table.
    pub fn resolved(
        &self,
        text_style_name: String,
        text_style: StyleId,
        text_font: Option<String>,
    ) -> DimensionStyleValues {
        let scale = positive(self.scale, 1.0);
        DimensionStyleValues {
            arrow_size: positive(self.arrow_size, 2.5) * scale,
            ext_offset: positive(self.ext_offset, 0.625) * scale,
            ext_beyond: positive(self.ext_beyond, 1.25) * scale,
            text_height: positive(self.text_height, 2.5) * scale,
            text_gap: positive(self.text_gap, 0.625) * scale,
            center_mark: if self.center_mark.is_finite() {
                self.center_mark * scale
            } else {
                0.0
            },
            // DIMDLI: the baseline row spacing. Scaled by DIMSCALE like the other
            // distance variables (AutoCAD lists DIMDLI among them), and a
            // non-positive/non-finite table value falls back to the documented
            // 3.75 default rather than producing a zero-spacing stack.
            dim_line_increment: positive(self.dim_line_increment, 3.75) * scale,
            text_vertical: self.text_vertical,
            text_vertical_position: if self.text_vertical_position.is_finite() {
                self.text_vertical_position
            } else {
                0.0
            },
            suppress_ext1: self.suppress_ext1,
            suppress_ext2: self.suppress_ext2,
            suppress_dim1: self.suppress_dim1,
            suppress_dim2: self.suppress_dim2,
            linear_factor: positive_abs(self.linear_factor, 1.0),
            decimals: self.decimals.clamp(0, 8) as usize,
            rounding: if self.rounding.is_finite() && self.rounding > 0.0 {
                self.rounding
            } else {
                0.0
            },
            postfix: self.postfix.clone(),
            zero_suppression: self.zero_suppression,
            linear_unit_format: self.linear_unit_format,
            decimal_separator: self.decimal_separator,
            text_style_name,
            text_style,
            text_font,
        }
    }
}

/// A finite, strictly positive value, or `fallback` (for sizes a non-positive
/// value would degenerate).
fn positive(value: f64, fallback: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        fallback
    }
}

/// A finite, non-zero value's magnitude, or `fallback` (`DIMLFAC`; the sign is
/// not modelled, matching the importer's historical behaviour).
fn positive_abs(value: f64, fallback: f64) -> f64 {
    if value.is_finite() && value.abs() > 1e-12 {
        value.abs()
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DrawingDatabaseBuilder;
    use cad_domain::DatabaseId;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn standard_metric_pins_the_metric_defaults() {
        let style = DimStyle::standard_metric(DimStyleId(0));
        assert_eq!(style.name, "Standard");
        assert!(approx(style.text_height, 2.5));
        assert!(approx(style.arrow_size, 2.5));
        assert!(approx(style.ext_offset, 0.625));
        assert!(approx(style.ext_beyond, 1.25));
        assert!(approx(style.text_gap, 0.625));
        assert_eq!(style.text_vertical, 1);
        assert_eq!(style.decimals, 2);
        assert_eq!(style.zero_suppression, 8);
        // Reconciled rows (ADR 0017 N7).
        assert_eq!(style.postfix, "");
        assert!(style.text_inside_horizontal && style.text_outside_horizontal);
        assert!(style.text_outside_flow_line);
        // DIMCEN is unverified (U-4): pinned to the neutral 0.
        assert!(approx(style.center_mark, 0.0));
        assert_eq!(style.linear_unit_format, 2);
        assert_eq!(style.decimal_separator, 46);
        // Extended variables keep their documented initial values.
        assert_eq!(style.dim_line_linetype(), "ByBlock");
        assert_eq!(style.dim_line_lineweight(), "ByBlock");
        assert_eq!(style.ext_line_lineweight(), "ByBlock");
        assert!(approx(style.text_fraction_scale(), 1.0));
        assert_eq!(style.fraction_format(), 0);
        assert_eq!(style.arc_length_symbol(), 0);
        for block in [
            style.arrow_block_1(),
            style.arrow_block_2(),
            style.leader_arrow_block(),
        ] {
            assert_eq!(block, "", "no arrow block is named by default");
        }
        // Batch A1 stored-only defaults (minor 71).
        assert!(!style.fixed_length_ext);
        assert!(approx(style.fixed_length_ext_length, 1.0));
        assert!(approx(style.radius_jog_angle, 45.0));
        assert_eq!(style.text_fill, 0);
        assert_eq!(style.text_fill_color, 0);
        assert!(!style.text_direction);
        assert!(!style.suppress_outside_arrows);
        assert_eq!(style.text_move, 0);
        assert!(!style.place_text_manually);
        assert_eq!(style.angular_unit_format, 0);
        assert_eq!(style.angular_decimals, 0);
        assert_eq!(style.angular_zero_suppression, 0);
        // Batch A2 stored-only defaults (minor 73): pinned metric values.
        assert!(!style.display_alternate_units);
        assert_eq!(style.alt_unit_format, 2);
        assert_eq!(style.alt_decimals, 3);
        assert!(approx(style.alt_multiplier, 0.0394));
        assert!(approx(style.alt_round, 0.0));
        assert_eq!(style.alt_post, "");
        assert_eq!(style.alt_zero_suppression, 0);
        assert!(!style.tolerance_generate);
        assert!(!style.tolerance_limits);
        assert_eq!(style.tolerance_decimals, 2);
        assert!(approx(style.tolerance_upper, 0.0));
        assert!(approx(style.tolerance_lower, 0.0));
        assert_eq!(style.tolerance_vertical, 1);
        assert_eq!(style.tolerance_zero_suppression, 8);
        assert_eq!(style.alt_tolerance_decimals, 3);
        assert_eq!(style.alt_tolerance_zero_suppression, 0);
        // Batch A3 stored-only defaults (minor 75).
        assert!(!style.annotative);
        assert_eq!(style.ext_line1_linetype, "ByBlock");
        assert_eq!(style.ext_line2_linetype, "ByBlock");
        assert!(approx(style.sub_units_factor, 100.0));
        assert_eq!(style.sub_unit_suffix, "");
        assert!(approx(style.alt_sub_units_factor, 100.0));
        assert_eq!(style.alt_sub_unit_suffix, "");
    }

    #[test]
    fn batch_a1_fields_are_stored_only_and_do_not_change_the_resolved_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.fixed_length_ext = true;
        style.fixed_length_ext_length = 2.0;
        style.radius_jog_angle = 60.0;
        style.text_fill = 2;
        style.text_fill_color = 3;
        style.text_direction = true;
        style.suppress_outside_arrows = true;
        style.text_move = 2;
        style.place_text_manually = true;
        style.angular_unit_format = 3;
        style.angular_decimals = 4;
        style.angular_zero_suppression = 3;
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            changed, base,
            "the Batch A1 fields are stored-only: resolved must not consume them"
        );
    }

    #[test]
    fn batch_a2_fields_are_stored_only_and_do_not_change_the_resolved_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.display_alternate_units = true;
        style.alt_unit_format = 3;
        style.alt_decimals = 4;
        style.alt_multiplier = 25.4;
        style.alt_round = 0.25;
        style.alt_post = "[]".to_string();
        style.alt_zero_suppression = 12;
        style.tolerance_generate = true;
        style.tolerance_limits = true;
        style.tolerance_decimals = 5;
        style.tolerance_upper = 0.2;
        style.tolerance_lower = 0.1;
        style.tolerance_vertical = 2;
        style.tolerance_zero_suppression = 15;
        style.alt_tolerance_decimals = 4;
        style.alt_tolerance_zero_suppression = 8;
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            changed, base,
            "the Batch A2 fields are stored-only: resolved must not consume them"
        );
    }

    #[test]
    fn batch_a3_fields_are_stored_only_and_do_not_change_the_resolved_snapshot() {
        let base =
            DimStyle::standard_metric(DimStyleId(0)).resolved("Standard".into(), StyleId(0), None);
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.annotative = true;
        style.scale = 0.0;
        style.ext_line1_linetype = "DASHED".to_string();
        style.ext_line2_linetype = "ByLayer".to_string();
        style.sub_units_factor = 10.0;
        style.sub_unit_suffix = "cm".to_string();
        style.alt_sub_units_factor = 25.4;
        style.alt_sub_unit_suffix = "in".to_string();
        let changed = style.resolved("Standard".into(), StyleId(0), None);
        assert_eq!(
            changed, base,
            "the Batch A3 fields are stored-only (and DIMSCALE 0 keeps resolved's positive \
             fallback of 1.0): resolved must not consume them"
        );
    }

    #[test]
    fn resolved_applies_dimscale_to_sizes_but_not_the_measurement() {
        let mut style = DimStyle::standard_metric(DimStyleId(0));
        style.scale = 2.0;
        style.linear_factor = 1.0;
        let values = style.resolved("Standard".to_string(), StyleId(0), None);
        // DIMSCALE scales the sizes and offsets...
        assert!(approx(values.text_height, 5.0));
        assert!(approx(values.arrow_size, 5.0));
        assert!(approx(values.ext_offset, 1.25));
        // ...but not the measurement scale factor.
        assert!(approx(values.linear_factor, 1.0));
        // A signed DIMCEN keeps its sign (mark vs centre line).
        let mut negative = DimStyle::standard_metric(DimStyleId(0));
        negative.center_mark = -2.5;
        assert!(approx(
            negative
                .resolved("Standard".to_string(), StyleId(0), None)
                .center_mark,
            -2.5
        ));
    }

    #[test]
    fn resolved_carries_the_creation_only_dline_increment() {
        // DIMDLI is the DIMBASELINE row spacing (ADR 0017 decision C, P5f): it is
        // resolved like the other distance variables (DIMSCALE-scaled) and its
        // documented default is 3.75.
        let standard = DimStyle::standard_metric(DimStyleId(0));
        assert!(approx(
            standard
                .resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            3.75
        ));
        let mut wide = DimStyle::standard_metric(DimStyleId(0));
        wide.dim_line_increment = 7.5;
        assert!(approx(
            wide.resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            7.5
        ));
        // DIMSCALE scales it (it is a distance variable), and a non-positive or
        // non-finite table value falls back to the documented default instead of
        // collapsing the stack to zero spacing.
        let mut scaled = DimStyle::standard_metric(DimStyleId(0));
        scaled.scale = 2.0;
        assert!(approx(
            scaled
                .resolved("Standard".to_string(), StyleId(0), None)
                .dim_line_increment,
            7.5
        ));
        for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            let mut broken = DimStyle::standard_metric(DimStyleId(0));
            broken.dim_line_increment = bad;
            assert!(
                approx(
                    broken
                        .resolved("Standard".to_string(), StyleId(0), None)
                        .dim_line_increment,
                    3.75
                ),
                "DIMDLI {bad} must fall back to 3.75"
            );
        }
    }

    #[test]
    fn builder_always_has_a_standard_and_a_source_style_replaces_it_by_name() {
        // A hand-built database still gets the pinned Standard.
        let db = DrawingDatabaseBuilder::new(DatabaseId(1))
            .finish()
            .expect("finished");
        let standard = db.dim_style_by_name("Standard").expect("Standard present");
        assert_eq!(standard.linear_unit_format, 2);

        // A source Standard replaces the pinned one in place (same id, one name
        // entry) rather than leaving a duplicate.
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(2));
        let mut source = DimStyle::standard_metric(DimStyleId(7));
        source.decimals = 5;
        builder.insert_dim_style(source).expect("insert");
        let db = builder.finish().expect("finished");
        let standard = db.dim_style_by_name("Standard").expect("Standard present");
        assert_eq!(standard.decimals, 5, "the source Standard wins");
        assert_eq!(db.dim_styles().count(), 1, "no duplicate Standard");
    }

    #[test]
    fn a_style_id_owned_by_another_name_is_rejected() {
        // Review N9: reusing an id owned by a different name would overwrite the
        // entry and orphan the old name's index entry, so it is refused.
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(4));
        let mut first = DimStyle::standard_metric(DimStyleId(1));
        first.name = "First".to_string();
        builder.insert_dim_style(first).expect("first insert");

        let mut second = DimStyle::standard_metric(DimStyleId(1));
        second.name = "Second".to_string();
        assert!(
            builder.insert_dim_style(second).is_err(),
            "an id already owned by another name must be rejected"
        );

        let db = builder.finish().expect("finished");
        assert_eq!(
            db.dim_style_by_name("First")
                .map(|style| style.name.as_str()),
            Some("First"),
            "the original owner keeps its name and entry"
        );
        assert!(
            db.dim_style_by_name("Second").is_none(),
            "the rejected style is not inserted"
        );
    }

    #[test]
    fn resolve_dim_style_resolves_the_text_style_from_the_style_table() {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(3));
        builder
            .insert_style(crate::Style {
                id: StyleId(4),
                name: "Note".to_string(),
                resource_keys: vec!["arial.ttf".to_string()],
            })
            .expect("style");
        let mut dim = DimStyle::standard_metric(DimStyleId(1));
        dim.name = "Fancy".to_string();
        dim.text_style_name = "Note".to_string();
        builder.insert_dim_style(dim).expect("dim style");
        let db = builder.finish().expect("finished");
        let values = db.resolve_dim_style("Fancy").expect("resolved");
        assert_eq!(values.text_style, StyleId(4));
        assert_eq!(values.text_font.as_deref(), Some("arial.ttf"));
        assert_eq!(values.text_style_name, "Note");
    }
}
