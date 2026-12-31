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
            // Text-format subset (`.ymodel` minor 123, extended by minor 126
            // with DIMTOLJ/DIMFRAC): tolerances/limits, alternate units,
            // angular formatting, the tolerance-stack vertical alignment and
            // the fraction format are consumed by the synthesis text
            // composition. The sanitisation mirrors the other resolved fields:
            // positive factors fall back to their pinned metric defaults,
            // precisions clamp to 0..=8 (DIMADEC -1 stays -1 so "follow
            // DIMDEC" is preserved), DIMTOLJ falls back to 1 and DIMFRAC to 0
            // outside their official ranges, and zero-suppression bit fields
            // are carried verbatim (decimal bits 4/8 and feet/inch low bits
            // 0..=3 are the consumed subset).
            text_format: DimensionTextFormat {
                text_fraction_scale: positive(self.text_fraction_scale, 1.0),
                display_alternate_units: self.display_alternate_units,
                alt_unit_format: self.alt_unit_format,
                alt_decimals: self.alt_decimals.clamp(0, 8) as usize,
                alt_multiplier: positive(self.alt_multiplier, 0.0394),
                alt_round: if self.alt_round.is_finite() && self.alt_round > 0.0 {
                    self.alt_round
                } else {
                    0.0
                },
                alt_post: self.alt_post.clone(),
                alt_zero_suppression: self.alt_zero_suppression,
                tolerance_generate: self.tolerance_generate,
                tolerance_limits: self.tolerance_limits,
                tolerance_decimals: self.tolerance_decimals.clamp(0, 8) as usize,
                tolerance_upper: if self.tolerance_upper.is_finite() {
                    self.tolerance_upper
                } else {
                    0.0
                },
                tolerance_lower: if self.tolerance_lower.is_finite() {
                    self.tolerance_lower
                } else {
                    0.0
                },
                tolerance_zero_suppression: self.tolerance_zero_suppression,
                tolerance_vertical: if (0..=2).contains(&self.tolerance_vertical) {
                    self.tolerance_vertical
                } else {
                    1
                },
                fraction_format: if (0..=4).contains(&self.fraction_format) {
                    self.fraction_format
                } else {
                    0
                },
                alt_tolerance_decimals: self.alt_tolerance_decimals.clamp(0, 8) as usize,
                alt_tolerance_zero_suppression: self.alt_tolerance_zero_suppression,
                angular_unit_format: self.angular_unit_format,
                angular_decimals: self.angular_decimals.clamp(-1, 8),
                angular_zero_suppression: self.angular_zero_suppression,
            },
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
