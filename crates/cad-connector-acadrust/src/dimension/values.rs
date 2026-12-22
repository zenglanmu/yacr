//! Resolved DIMSTYLE values used to draw a synthesized dimension, and the
//! acadrust -> database DIMSTYLE table mapping (ADR 0017 B.1/B.2).
//!
//! Submodule of [`crate::dimension`]. The domain owns the entity-level snapshot
//! ([`DimensionStyleValues`]); the database owns the style table
//! ([`cad_db::DimStyle`]). This module reads an acadrust `DimStyle`, maps it to
//! the table entry (full B.2(a) + B.2(b)), and resolves the snapshot the
//! synthesis consumes — so the importer, the database default and the creation
//! path share one resolution.

use super::*;
use acadrust::tables::DimStyle;

/// Map an acadrust `DimStyle` to the database DIMSTYLE table entry, carrying the
/// full B.2(a) display-driving set and the B.2(b) snapshot-only set (ADR 0017
/// B.2) plus the 12 stored-only Batch A1 fields (minor 71). The resolution to a
/// display snapshot happens in [`cad_db::DimStyle::resolved`].
///
/// A Batch A1 field whose source value is outside the range the modify grammar
/// accepts is stored as its pinned default and reported through `diagnostics`,
/// never clamped or silently kept: `DIMFXL` must be positive, `DIMJOGANG` in
/// `5..=90` degrees (acadrust holds radians), `DIMTFILL` `0..=2`, `DIMTFILLCLR`
/// `0..=256`, `DIMTMOVE` `0..=2`, `DIMAUNIT` `0..=3`, `DIMADEC` `-1..=8` and
/// `DIMAZIN` `0..=3`. The DWG-only `DIMTFILLCLR` true-colour override is not
/// stored and is reported when present.
///
/// The 16 stored-only Batch A2 fields (minor 73; Alternate Units + Tolerances)
/// use the same rule: `DIMALTU` `1..=8`, `DIMALTD`/`DIMTDEC`/`DIMALTTD`
/// `0..=8`, `DIMALTZ`/`DIMTZIN`/`DIMALTTZ` `0..=15`, `DIMTOLJ` `0..=2`,
/// `DIMALTF` strictly positive, `DIMALTRND` non-negative, and `DIMTP`/`DIMTM`
/// finite. A source with both `DIMTOL` and `DIMLIM` set is reported (they are
/// mutually exclusive in the official dialog).
///
/// The seven stored-only Batch A3 fields (minor 75) are mapped too:
/// `annotative` from `DimStyle::annotative`, `ext_line1_linetype`/
/// `ext_line2_linetype` from the `DIMLTEX1`/`DIMLTEX2` handles (resolved
/// through the LTYPE table; a dangling/non-null handle stores `ByBlock` with a
/// diagnostic), and the sub-unit pairs from `DIMTMZF`/`DIMTMZS` and
/// `DIMALTMZF`/`DIMALTMZS`. A non-finite/non-positive factor stores the pinned
/// `100.0` and a control-bearing/over-long suffix stores the empty string, each
/// with a named diagnostic.
pub(crate) fn db_dim_style(
    style: &DimStyle,
    id: DimStyleId,
    diagnostics: &mut Vec<(&'static str, String)>,
    linetype_name: &dyn Fn(acadrust::Handle) -> Option<String>,
) -> cad_db::DimStyle {
    // Batch A1 stored-only fields (minor 71). `DIMJOGANG` is stored in degrees
    // while acadrust holds radians; an out-of-range source value falls back to
    // the pinned default with a diagnostic instead of letting the upstream DXF
    // writer silently clamp it on export.
    let fixed_length_ext_length = if style.dimfxl.is_finite() && style.dimfxl > 0.0 {
        style.dimfxl
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_fixed_length",
            format!(
                "dimension style '{}': DIMFXL 49 is {:?}, which must be strictly positive; the \
                 pinned 1.0 default is stored",
                style.name, style.dimfxl
            ),
        ));
        1.0
    };
    let jog_degrees = style.dimjogang.to_degrees();
    let radius_jog_angle = if jog_degrees.is_finite() && (5.0..=90.0).contains(&jog_degrees) {
        jog_degrees
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_jog_angle",
            format!(
                "dimension style '{}': DIMJOGANG 50 is {:?} degrees, outside 5..=90; the pinned \
                 45 degree default is stored",
                style.name, jog_degrees
            ),
        ));
        45.0
    };
    let text_fill = if (0..=2).contains(&style.dimtfill) {
        style.dimtfill
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_text_fill",
            format!(
                "dimension style '{}': DIMTFILL 69 is {}, outside 0..=2; the pinned 0 default is \
                 stored",
                style.name, style.dimtfill
            ),
        ));
        0
    };
    let text_fill_color = if (0..=256).contains(&style.dimtfillclr) {
        style.dimtfillclr
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_text_fill_color",
            format!(
                "dimension style '{}': DIMTFILLCLR 70 is {}, outside 0..=256; the pinned 0 \
                 default is stored",
                style.name, style.dimtfillclr
            ),
        ));
        0
    };
    if style.dimtfillclr_true_color.is_some() {
        diagnostics.push((
            "import.dimstyle_text_fill_true_color_dropped",
            format!(
                "dimension style '{}': the source DIMTFILLCLR true-colour override is DWG-only \
                 and not stored; only the ACI index {text_fill_color} is kept",
                style.name
            ),
        ));
    }
    let text_move = if (0..=2).contains(&style.dimtmove) {
        style.dimtmove
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_text_move",
            format!(
                "dimension style '{}': DIMTMOVE 279 is {}, outside 0..=2; the pinned 0 default \
                 is stored",
                style.name, style.dimtmove
            ),
        ));
        0
    };
    let angular_unit_format = if (0..=3).contains(&style.dimaunit) {
        style.dimaunit
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_angular_unit_format",
            format!(
                "dimension style '{}': DIMAUNIT 275 is {}, outside 0..=3; the pinned 0 default \
                 is stored",
                style.name, style.dimaunit
            ),
        ));
        0
    };
    let angular_decimals = if (-1..=8).contains(&style.dimadec) {
        style.dimadec
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_angular_decimals",
            format!(
                "dimension style '{}': DIMADEC 179 is {}, outside -1..=8; the pinned 0 default \
                 is stored",
                style.name, style.dimadec
            ),
        ));
        0
    };
    let angular_zero_suppression = if (0..=3).contains(&style.dimazin) {
        style.dimazin
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_angular_zero_suppression",
            format!(
                "dimension style '{}': DIMAZIN 79 is {}, outside 0..=3; the pinned 0 default is \
                 stored",
                style.name, style.dimazin
            ),
        ));
        0
    };
    // Batch A2 stored-only fields (minor 73): Alternate Units + Tolerances.
    // Out-of-range source values fall back to the pinned metric default with a
    // diagnostic instead of being stored raw or silently clamped.
    let alt_unit_format = a2_ranged_i16(
        &style.name,
        style.dimaltu,
        1..=8,
        2,
        "import.dimstyle_invalid_alt_unit_format",
        "DIMALTU",
        "273",
        diagnostics,
    );
    let alt_decimals = a2_ranged_i16(
        &style.name,
        style.dimaltd,
        0..=8,
        3,
        "import.dimstyle_invalid_alt_decimals",
        "DIMALTD",
        "171",
        diagnostics,
    );
    let alt_multiplier = if style.dimaltf.is_finite() && style.dimaltf > 0.0 {
        style.dimaltf
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_alt_multiplier",
            format!(
                "dimension style '{}': DIMALTF 143 is {:?}, which must be strictly positive; the pinned 0.0394 metric default is stored",
                style.name, style.dimaltf
            ),
        ));
        0.0394
    };
    let alt_round = if style.dimaltrnd.is_finite() && style.dimaltrnd >= 0.0 {
        style.dimaltrnd
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_alt_round",
            format!(
                "dimension style '{}': DIMALTRND 148 is {:?}, which must be non-negative; the pinned 0.0 default is stored",
                style.name, style.dimaltrnd
            ),
        ));
        0.0
    };
    let alt_zero_suppression = a2_ranged_i16(
        &style.name,
        style.dimaltz,
        0..=15,
        0,
        "import.dimstyle_invalid_alt_zero_suppression",
        "DIMALTZ",
        "285",
        diagnostics,
    );
    let tolerance_decimals = a2_ranged_i16(
        &style.name,
        style.dimtdec,
        0..=8,
        2,
        "import.dimstyle_invalid_tolerance_decimals",
        "DIMTDEC",
        "272",
        diagnostics,
    );
    let tolerance_upper = if style.dimtp.is_finite() {
        style.dimtp
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_tolerance_upper",
            format!(
                "dimension style '{}': DIMTP 47 is {:?}, which must be finite; the pinned 0.0 default is stored",
                style.name, style.dimtp
            ),
        ));
        0.0
    };
    let tolerance_lower = if style.dimtm.is_finite() {
        style.dimtm
    } else {
        diagnostics.push((
            "import.dimstyle_invalid_tolerance_lower",
            format!(
                "dimension style '{}': DIMTM 48 is {:?}, which must be finite; the pinned 0.0 default is stored",
                style.name, style.dimtm
            ),
        ));
        0.0
    };
    let tolerance_vertical = a2_ranged_i16(
        &style.name,
        style.dimtolj,
        0..=2,
        1,
        "import.dimstyle_invalid_tolerance_vertical",
        "DIMTOLJ",
        "283",
        diagnostics,
    );
    let tolerance_zero_suppression = a2_ranged_i16(
        &style.name,
        style.dimtzin,
        0..=15,
        8,
        "import.dimstyle_invalid_tolerance_zero_suppression",
        "DIMTZIN",
        "284",
        diagnostics,
    );
    let alt_tolerance_decimals = a2_ranged_i16(
        &style.name,
        style.dimalttd,
        0..=8,
        3,
        "import.dimstyle_invalid_alt_tolerance_decimals",
        "DIMALTTD",
        "274",
        diagnostics,
    );
    let alt_tolerance_zero_suppression = a2_ranged_i16(
        &style.name,
        style.dimalttz,
        0..=15,
        0,
        "import.dimstyle_invalid_alt_tolerance_zero_suppression",
        "DIMALTTZ",
        "286",
        diagnostics,
    );
    if style.dimtol && style.dimlim {
        diagnostics.push((
            "import.dimstyle_tolerance_tol_and_lim_both_set",
            format!(
                "dimension style '{}': DIMTOL 71 and DIMLIM 72 are both set; the official dialog treats them as mutually exclusive, so the stored pair is reported rather than silently rewritten",
                style.name
            ),
        ));
    }
    // Batch A3 stored-only fields (minor 75).
    let annotative = style.annotative;
    let ext_line1_linetype = imported_ext_linetype(
        &style.name,
        style.dimltex1_handle,
        "DIMLTEX1",
        "346",
        linetype_name,
        diagnostics,
    );
    let ext_line2_linetype = imported_ext_linetype(
        &style.name,
        style.dimltex2_handle,
        "DIMLTEX2",
        "347",
        linetype_name,
        diagnostics,
    );
    let sub_units_factor = imported_sub_unit_factor(
        &style.name,
        style.dimmzf,
        "DIMTMZF",
        "import.dimstyle_invalid_sub_units_factor",
        diagnostics,
    );
    let sub_unit_suffix = imported_sub_unit_suffix(
        &style.name,
        &style.dimmzs,
        "DIMTMZS",
        "import.dimstyle_invalid_sub_unit_suffix",
        diagnostics,
    );
    let alt_sub_units_factor = imported_sub_unit_factor(
        &style.name,
        style.dimaltmzf,
        "DIMALTMZF",
        "import.dimstyle_invalid_alt_sub_units_factor",
        diagnostics,
    );
    let alt_sub_unit_suffix = imported_sub_unit_suffix(
        &style.name,
        &style.dimaltmzs,
        "DIMALTMZS",
        "import.dimstyle_invalid_alt_sub_unit_suffix",
        diagnostics,
    );
    cad_db::DimStyle {
        id,
        name: style.name.clone(),
        text_height: style.dimtxt,
        arrow_size: style.dimasz,
        ext_offset: style.dimexo,
        ext_beyond: style.dimexe,
        text_gap: style.dimgap,
        text_vertical: style.dimtad,
        text_vertical_position: style.dimtvp,
        scale: style.dimscale,
        decimals: style.dimdec,
        zero_suppression: style.dimzin,
        linear_factor: style.dimlfac,
        rounding: style.dimrnd,
        postfix: style.dimpost.clone(),
        center_mark: style.dimcen,
        text_style_name: style.dimtxsty.clone(),
        suppress_ext1: style.dimse1,
        suppress_ext2: style.dimse2,
        suppress_dim1: style.dimsd1,
        suppress_dim2: style.dimsd2,
        linear_unit_format: style.dimlunit,
        decimal_separator: style.dimdsep,
        text_justification: style.dimjust,
        text_inside_horizontal: style.dimtih,
        text_outside_horizontal: style.dimtoh,
        text_fit: style.dimatfit,
        text_inside_extensions: style.dimtix,
        text_outside_flow_line: style.dimtofl,
        dim_line_color: style.dimclrd,
        ext_line_color: style.dimclre,
        text_color: style.dimclrt,
        dim_line_extension: style.dimdle,
        dim_line_increment: style.dimdli,
        // DIMCONTINUEMODE is drawing-level and not modelled by acadrust; the
        // table carries the documented On default (declared, ADR 0017 B.2(b)).
        continue_mode: true,
        // Extended variables. acadrust stores the lineweights as DXF codes and
        // the arrow blocks as both handles and R13-style names; the database
        // row stores the tokens the DIMSTYLE grammar accepts.
        dim_line_linetype: "ByBlock".to_string(),
        dim_line_lineweight: lineweight_token(style.dimlwd),
        ext_line_lineweight: lineweight_token(style.dimlwe),
        text_fraction_scale: style.dimtfac,
        fraction_format: style.dimfrac,
        arc_length_symbol: style.dimarcsym,
        arrow_block_1: style.dimblk1_name.clone(),
        arrow_block_2: style.dimblk2_name.clone(),
        // acadrust carries only the DIMLDRBLK handle (no R13 name), so the name
        // cannot be recovered on import; the built-in arrow is the declared
        // fallback.
        leader_arrow_block: String::new(),
        fixed_length_ext: style.dimfxlon,
        fixed_length_ext_length,
        radius_jog_angle,
        text_fill,
        text_fill_color,
        text_direction: style.dimtxtdirection,
        suppress_outside_arrows: style.dimsoxd,
        text_move,
        place_text_manually: style.dimupt,
        angular_unit_format,
        angular_decimals,
        angular_zero_suppression,
        display_alternate_units: style.dimalt,
        alt_unit_format,
        alt_decimals,
        alt_multiplier,
        alt_round,
        alt_post: style.dimapost.clone(),
        alt_zero_suppression,
        tolerance_generate: style.dimtol,
        tolerance_limits: style.dimlim,
        tolerance_decimals,
        tolerance_upper,
        tolerance_lower,
        tolerance_vertical,
        tolerance_zero_suppression,
        alt_tolerance_decimals,
        alt_tolerance_zero_suppression,
        annotative,
        ext_line1_linetype,
        ext_line2_linetype,
        sub_units_factor,
        sub_unit_suffix,
        alt_sub_units_factor,
        alt_sub_unit_suffix,
    }
}

/// One Batch A3 sub-unit factor: kept when finite and strictly positive,
/// otherwise the pinned `100.0` default with a diagnostic.
fn imported_sub_unit_factor(
    style_name: &str,
    value: f64,
    variable: &str,
    code: &'static str,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        diagnostics.push((
            code,
            format!(
                "dimension style '{style_name}': {variable} is {value:?}, which must be strictly \
                 positive; the pinned 100.0 default is stored"
            ),
        ));
        100.0
    }
}

/// One Batch A3 sub-unit suffix: kept when it has no control characters and is
/// at most 255 characters, otherwise the empty default with a diagnostic.
fn imported_sub_unit_suffix(
    style_name: &str,
    value: &str,
    variable: &str,
    code: &'static str,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> String {
    if value.chars().count() <= 255 && !value.chars().any(char::is_control) {
        value.to_string()
    } else {
        diagnostics.push((
            code,
            format!(
                "dimension style '{style_name}': {variable} is not a storable suffix (at most \
                 255 characters, no control characters); the empty default is stored"
            ),
        ));
        String::new()
    }
}

/// One Batch A3 extension-line linetype from its `DIMLTEX1`/`DIMLTEX2` handle.
///
/// A null handle is the `ByBlock` default with no diagnostic. A non-null
/// handle that resolves in the LTYPE table stores the linetype's name; a
/// dangling handle stores `ByBlock` and reports it by name instead of silently
/// dropping the reference.
fn imported_ext_linetype(
    style_name: &str,
    handle: acadrust::Handle,
    variable: &str,
    group: &str,
    linetype_name: &dyn Fn(acadrust::Handle) -> Option<String>,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> String {
    if handle.is_null() {
        return "ByBlock".to_string();
    }
    match linetype_name(handle) {
        Some(name)
            if !name.is_empty()
                && name.trim() == name
                && name.chars().count() <= 255
                && !name.chars().any(char::is_control) =>
        {
            name
        }
        Some(name) => {
            diagnostics.push((
                "import.dimstyle_invalid_linetype_name",
                format!(
                    "dimension style '{style_name}': {variable} ({group}) resolves to the \
                     unstorable linetype name {name:?}; 'ByBlock' is stored"
                ),
            ));
            "ByBlock".to_string()
        }
        None => {
            diagnostics.push((
                "import.dimstyle_unknown_linetype_handle",
                format!(
                    "dimension style '{style_name}': {variable} ({group}) handle 0x{:X} does not \
                     resolve in this drawing's linetype table; 'ByBlock' is stored",
                    handle.value()
                ),
            ));
            "ByBlock".to_string()
        }
    }
}

/// Range-check one Batch A2 integer source value: keep it when inside
/// `range`, otherwise store the pinned `default` and report a diagnostic.
#[allow(clippy::too_many_arguments)]
fn a2_ranged_i16(
    style_name: &str,
    value: i16,
    range: std::ops::RangeInclusive<i16>,
    default: i16,
    code: &'static str,
    variable: &str,
    group: &str,
    diagnostics: &mut Vec<(&'static str, String)>,
) -> i16 {
    if range.contains(&value) {
        value
    } else {
        diagnostics.push((
            code,
            format!(
                "dimension style '{style_name}': {variable} {group} is {value}, outside {}..={}; the pinned {default} default is stored",
                range.start(),
                range.end()
            ),
        ));
        default
    }
}

/// A DXF lineweight code as the token the `DIMSTYLE` grammar stores.
///
/// `-3` is `Default`, `-2` `ByBlock`, `-1` `ByLayer`; a non-negative code is
/// hundredths of a millimetre and is printed with the two decimals the canonical
/// millimetre list uses. An unknown negative code falls back to the pinned
/// `ByBlock` default rather than inventing a token.
fn lineweight_token(code: i16) -> String {
    match code {
        -3 => "Default".to_string(),
        -2 => "ByBlock".to_string(),
        -1 => "ByLayer".to_string(),
        value if value >= 0 => format!("{:.2}", f64::from(value) / 100.0),
        _ => "ByBlock".to_string(),
    }
}

impl ImporterBuilder<'_> {
    /// Read the drawing's DIMSTYLE table into the database (ADR 0017 B.1),
    /// carrying the full B.2(a) + B.2(b) variable set. The pinned metric
    /// `Standard` is added by the builder at `finish` when the source carried
    /// none.
    pub(crate) fn read_dim_styles(&mut self) -> CadResult<()> {
        let mut rows = Vec::new();
        let mut all_diagnostics: Vec<(&'static str, String)> = Vec::new();
        for (index, style) in self.acad.dim_styles.iter().enumerate() {
            let id = DimStyleId(index as u128);
            let mut diagnostics: Vec<(&'static str, String)> = Vec::new();
            let row = db_dim_style(style, id, &mut diagnostics, &|handle: acadrust::Handle| {
                self.dimension_linetype_name_for_handle(handle)
            });
            rows.push(row);
            all_diagnostics.extend(diagnostics);
        }
        for row in rows {
            self.builder.insert_dim_style(row)?;
        }
        for (code, message) in all_diagnostics {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: code.into(),
                message,
            });
        }
        Ok(())
    }

    /// The LTYPE table name a `DIMLTEX1`/`DIMLTEX2` handle points at, if any.
    fn dimension_linetype_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        if handle.is_null() {
            return None;
        }
        self.acad
            .line_types
            .iter()
            .find(|linetype| linetype.handle.value() == handle.value())
            .map(|linetype| linetype.name.clone())
    }

    /// Resolve the DIMSTYLE for a dimension, falling back to the pinned metric
    /// `Standard` when the table entry is missing. The text style identity is
    /// resolved here so the domain synthesis never reaches back into the
    /// builder.
    pub(super) fn dim_style_values(&self, name: &str) -> DimensionStyleValues {
        let text_style_name = self.dim_text_style(name);
        let text_style = self.style_id(&text_style_name);
        let text_font = self.style_font(&text_style_name);
        let entry = match self.acad.dim_styles.get(name) {
            Some(style) => db_dim_style(
                style,
                DimStyleId(0),
                &mut Vec::new(),
                &|_: acadrust::Handle| None,
            ),
            None => cad_db::DimStyle::standard_metric(DimStyleId(0)),
        };
        entry.resolved(text_style_name, text_style, text_font)
    }

    /// The TEXTSTYLE table name a handle points at, if any.
    pub(crate) fn text_style_name_for_handle(&self, handle: acadrust::Handle) -> Option<String> {
        if handle.is_null() {
            return None;
        }
        self.acad
            .text_styles
            .iter()
            .find(|style| style.handle.value() == handle.value())
            .map(|style| style.name.clone())
    }

    /// The text-style name a dimension style points at.
    ///
    /// The DXF reader fills `dimtxsty_handle` (group 340) but may leave the name
    /// at its default; resolve the handle against the TEXTSTYLE table so the
    /// measurement text uses the right font instead of the Standard SHX style.
    pub(crate) fn dim_text_style(&self, name: &str) -> String {
        let Some(style) = self.acad.dim_styles.get(name) else {
            return "Standard".to_string();
        };
        if let Some(resolved) = self.text_style_name_for_handle(style.dimtxsty_handle) {
            return resolved;
        }
        if !style.dimtxsty.is_empty() {
            return style.dimtxsty.clone();
        }
        "Standard".to_string()
    }
}
