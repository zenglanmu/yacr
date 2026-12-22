//! Layer, text-style, linetype and dimension-style tables for the DXF export.
//!
//! Entities reference layers/styles/linetypes/dim styles by name, so every table
//! entry an exported entity can name must exist before the entities are added.
//! Missing text-style names are substituted with `Standard` (with a diagnostic),
//! never written as a dangling reference.
//!
//! # DIMSTYLE rows: the table pass writes the row, the entity pass the snapshot
//!
//! Every stored [`cad_db::DimStyle`] row is written here, so a row created by
//! `DIMSTYLE NEW` (or edited by `DIMSTYLE MODIFY`) survives SAVE → OPEN even
//! when no dimension references it yet. A dimension then writes (replaces) the
//! record for the style **it names** from its own resolved snapshot
//! ([`super::dimension`]): DXF has exactly one DIMSTYLE record per name, so a
//! non-retroactive table edit cannot be represented separately from the entity
//! that still carries the old values. That conflict is reported, never silent.

use acadrust::tables::{
    DimStyle as DxfDimStyle, Layer as DxfLayer, LineType as DxfLineType, LineTypeElement, TextStyle,
};
use acadrust::{CadDocument, Color as DxfColor, LineWeight as DxfLineWeight, Transparency};
use cad_db::{
    DimStyle as DbDimStyle, DrawingDatabase, LayerAttributes, LayerLineWeight,
    LineType as DbLineType,
};
use cad_domain::Unit;

use super::report::{ExportDiagnostic, ExportFormat, ExportOutcome, ExportReport};
use crate::style::is_continuous_linetype;

/// DXF `$INSUNITS` code for a source unit, when representable.
///
/// `None` for a unit this build cannot represent (or `DrawingUnits`), so the
/// caller reports the fallback rather than inventing a code.
pub(crate) fn unit_insunits(unit: &Unit) -> Option<i16> {
    match unit {
        Unit::Inch => Some(1),
        Unit::Foot => Some(2),
        Unit::Millimeter => Some(4),
        Unit::Centimeter => Some(5),
        Unit::Meter => Some(6),
        Unit::DrawingUnits => None,
    }
}

/// Create the layer and linetype tables from the database.
///
/// Text styles are created lazily by [`ensure_text_style`] as text entities are
/// mapped: the DXF writer serialises the whole TABLES section independently of
/// when an entry was added, so the style exists before any entity that names it
/// is written.
pub(crate) fn write_tables(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    // Layers. The document already defines layer "0"; add_or_replace keeps a
    // database layer named "0" from erroring as a duplicate.
    for layer in database.layers() {
        let attributes = database.layer_attributes(layer.id);
        let mut entry = DxfLayer::new(layer.name.clone());
        write_layer_attributes(&mut entry, &layer.name, &attributes, database, report);
        doc.layers.add_or_replace(entry);
    }

    // Linetypes, so an explicit entity linetype name is never dangling.
    for linetype in database.linetypes() {
        let mut entry = linetype_entry(linetype);
        // Give the entry its handle now, so a DIMSTYLE row can write the
        // DIMLTEX1/DIMLTEX2 handle (groups 346/347) that points at this LTYPE
        // entry. The writer would otherwise assign handles later on its output
        // copy; a NULL handle here would make the DIMSTYLE reference impossible.
        if entry.handle.is_null() {
            entry.handle = doc.allocate_handle();
        }
        doc.line_types.add_or_replace(entry);
    }

    // Dimension styles. Entities are emitted after this pass, and a dimension
    // replaces its own style's record with the entity's baked snapshot, so an
    // unreferenced row (a `DIMSTYLE NEW` row, or one whose only dimension was
    // deleted) is written exactly as stored.
    for style in database.dim_styles() {
        let font = database
            .style_by_name(style.text_style_name.trim())
            .and_then(|text| text.resource_keys.first().map(String::as_str));
        let (text_style, reasons) = ensure_text_style(doc, &style.text_style_name, font);
        for reason in reasons {
            report.notes.push(super::report::ExportDiagnostic {
                object: None,
                code: "export.dimstyle_text_style".into(),
                outcome: super::report::ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': {reason}; group 340 names '{text_style}'",
                    style.name
                ),
            });
        }
        let mut entry = dimstyle_entry(style, doc, report);
        entry.dimtxsty = text_style;
        // Declared round-trip boundaries of the Batch A1 fields (minor 71):
        // the upstream writer emits groups 69+70 only when DIMTFILL != 0 and
        // clamps DIMJOGANG to 5..=90 degrees. Report instead of losing silently.
        if style.text_fill == 0 && style.text_fill_color != 0 {
            report.notes.push(super::report::ExportDiagnostic {
                object: None,
                code: "export.dimstyle_text_fill_color_dropped".into(),
                outcome: super::report::ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': DIMTFILL is 0 (no background), so the DXF writer \
                     omits groups 69 and 70 and DIMTFILLCLR {} does not round-trip",
                    style.name, style.text_fill_color
                ),
            });
        }
        if !style.radius_jog_angle.is_finite() || !(5.0..=90.0).contains(&style.radius_jog_angle) {
            report.notes.push(super::report::ExportDiagnostic {
                object: None,
                code: "export.dimstyle_jog_angle_clamped".into(),
                outcome: super::report::ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': DIMJOGANG {} is outside 5..=90 degrees; the DXF \
                     writer clamps it to the supported range",
                    style.name, style.radius_jog_angle
                ),
            });
        }
        // Batch A3 (minor 75): the sub-unit variables have no DIMSTYLE DXF
        // group code, so a DXF table record cannot carry them. The values are
        // still set on the acadrust record (the DWG table writer emits them);
        // for DXF say so instead of claiming a round-trip.
        if report.format == ExportFormat::DxfText && style_has_nondefault_subunits(style) {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.dimstyle_subunits_not_written".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': DIMTMZF/DIMTMZS/DIMALTMZF/DIMALTMZS have no DIMSTYLE \
                     DXF group code, so the stored sub-unit values (factor {}, suffix '{}', \
                     alternate factor {}, alternate suffix '{}') are not written to the DXF \
                     table record and will not round-trip through DXF; the saved drawing keeps \
                     them",
                    style.name,
                    style.sub_units_factor,
                    style.sub_unit_suffix,
                    style.alt_sub_units_factor,
                    style.alt_sub_unit_suffix
                ),
            });
        }
        doc.dim_styles.add_or_replace(entry);
    }
}

/// Whether a row carries a non-default Batch A3 sub-unit value (the values
/// with no DIMSTYLE DXF group code).
pub(super) fn style_has_nondefault_subunits(style: &DbDimStyle) -> bool {
    (style.sub_units_factor - 100.0).abs() > 1e-9
        || !style.sub_unit_suffix.is_empty()
        || (style.alt_sub_units_factor - 100.0).abs() > 1e-9
        || !style.alt_sub_unit_suffix.is_empty()
}

/// Resolve a stored DIMSTYLE linetype token to the LTYPE handle written in
/// groups 346/347.
///
/// The upstream DXF writer emits 346/347 only for an AC1021+ target and only
/// when the handle is non-null, so a pre-AC1021 target, an unknown name or a
/// still-null table handle all return `None` rather than a dangling reference.
pub(super) fn resolve_dimstyle_linetype_handle(
    doc: &CadDocument,
    token: &str,
) -> Option<acadrust::Handle> {
    if doc.version < acadrust::DxfVersion::AC1021 {
        return None;
    }
    let name = token.trim();
    if name.is_empty() {
        return None;
    }
    doc.line_types
        .get(name)
        .map(|linetype| linetype.handle)
        .filter(|handle| !handle.is_null())
}

/// Resolve one extension-line linetype for the DXF record, reporting every
/// handle that cannot be written (unknown name, missing handle, or a pre-AC1021
/// target) as a Note instead of silently dropping it.
fn dimstyle_linetype_handle(
    doc: &CadDocument,
    style: &DbDimStyle,
    variable: &str,
    group: &str,
    token: &str,
    report: &mut ExportReport,
) -> acadrust::Handle {
    if doc.version < acadrust::DxfVersion::AC1021 {
        if !token.eq_ignore_ascii_case("ByBlock") {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.dimstyle_linetype_not_written".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': {variable} ({group}) cannot be written to a DXF \
                     target older than AC1021; the handle is left unset and reads back as \
                     ByBlock (the stored linetype '{}' is kept in the drawing)",
                    style.name, token
                ),
            });
        }
        return acadrust::Handle::NULL;
    }
    match resolve_dimstyle_linetype_handle(doc, token) {
        Some(handle) => handle,
        None => {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.dimstyle_linetype_unresolved".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "dimension style '{}': {variable} ({group}) names linetype '{}', which this \
                     drawing's linetype table does not define; the handle is left unset and \
                     reads back as ByBlock",
                    style.name, token
                ),
            });
            acadrust::Handle::NULL
        }
    }
}

/// One DXF DIMSTYLE record from a stored table row, field for field.
///
/// `DIMSCALE` is written as the row's own scale and the distance variables
/// unscaled, so [`cad_db::DimStyle::resolved`] reproduces the row exactly on
/// re-import (unlike the entity pass, which writes the already-scaled snapshot
/// with `DIMSCALE = 1`).
///
/// Two declared drops: `DIMCONTINUEMODE` is drawing-level and has no acadrust
/// `DimStyle` field (ADR 0017 B.2(b)), and the acadrust record carries no field
/// for a true-colour override of `DIMCLRD`/`DIMCLRE`/`DIMCLRT`, so the ACI
/// values are written and an RGB override cannot round-trip.
///
/// The extended 2026 variables are written where acadrust models them: the
/// lineweights as DXF codes, `DIMTFAC`/`DIMFRAC`/`DIMARCSYM` verbatim and the
/// first/second arrow-block names (acadrust writes those name groups only for
/// the R13/R14 targets; a modern target uses handles, so the name is a declared
/// drop there). Three more declared drops: acadrust stores `DIMLTYPE` only as a
/// handle (no name field), `DIMLDRBLK` only as a handle, and the database's
/// block name cannot be resolved to a handle here.
///
/// The 12 stored-only Batch A1 fields (minor 71) are written where acadrust
/// models them: `DIMFXLON`/`DIMFXL`, `DIMJOGANG` converted from the stored
/// degrees to radians, `DIMTFILL`/`DIMTFILLCLR`, `DIMTXTDIRECTION`, `DIMSOXD`,
/// `DIMTMOVE`, `DIMUPT`, `DIMAUNIT`, `DIMADEC` and `DIMAZIN`. Two boundaries
/// are reported by the caller: `DIMTFILLCLR` is not written when
/// `DIMTFILL == 0`, and `DIMJOGANG` outside `5..=90` is clamped by the
/// upstream writer. The `DIMTFILLCLR` true-colour override is DWG-only and not
/// stored.
///
/// The 16 stored-only Batch A2 fields (minor 73; Alternate Units + Tolerances)
/// are written where acadrust models them: `DIMALT` (170), `DIMALTU` (273),
/// `DIMALTD` (171), `DIMALTF` (143), `DIMALTRND` (148), `DIMAPOST` (4),
/// `DIMALTZ` (285), `DIMTOL` (71), `DIMLIM` (72), `DIMTDEC` (272), `DIMTP` (47),
/// `DIMTM` (48), `DIMTOLJ` (283), `DIMTZIN` (284), `DIMALTTD` (274) and
/// `DIMALTTZ` (286). The DXF writer emits all of these groups (group 4 only
/// when non-empty and group 148 only when non-zero, which match the source
/// defaults), so every stored value round-trips.
///
/// The seven stored-only Batch A3 fields (minor 75) are written where acadrust
/// models them: `annotative` as the `AcadAnnotative` XDATA flag,
/// `ext_line1_linetype`/`ext_line2_linetype` as the LTYPE handles in groups
/// 346/347 (resolved through the document's LTYPE table; an unresolvable name
/// is reported and left unset), and the four sub-unit values on the acadrust
/// record (no DXF group code exists; the caller reports the DXF drop for
/// non-default values).
fn dimstyle_entry(
    style: &DbDimStyle,
    doc: &CadDocument,
    report: &mut ExportReport,
) -> DxfDimStyle {
    let mut entry = DxfDimStyle::new(style.name.trim());
    // B.2(a): display-driving values, verbatim.
    entry.dimscale = style.scale;
    entry.dimtxt = style.text_height;
    entry.dimasz = style.arrow_size;
    entry.dimexo = style.ext_offset;
    entry.dimexe = style.ext_beyond;
    entry.dimgap = style.text_gap;
    entry.dimtad = style.text_vertical;
    entry.dimtvp = style.text_vertical_position;
    entry.dimdec = style.decimals;
    entry.dimzin = style.zero_suppression;
    entry.dimlfac = style.linear_factor;
    entry.dimrnd = style.rounding;
    entry.dimpost = style.postfix.clone();
    entry.dimcen = style.center_mark;
    entry.dimtxsty = style.text_style_name.trim().to_string();
    entry.dimse1 = style.suppress_ext1;
    entry.dimse2 = style.suppress_ext2;
    entry.dimsd1 = style.suppress_dim1;
    entry.dimsd2 = style.suppress_dim2;
    // B.2(b): snapshot-only values, written for table fidelity.
    entry.dimlunit = style.linear_unit_format;
    entry.dimdsep = style.decimal_separator;
    entry.dimjust = style.text_justification;
    entry.dimtih = style.text_inside_horizontal;
    entry.dimtoh = style.text_outside_horizontal;
    entry.dimatfit = style.text_fit;
    entry.dimtix = style.text_inside_extensions;
    entry.dimtofl = style.text_outside_flow_line;
    entry.dimclrd = style.dim_line_color;
    entry.dimclre = style.ext_line_color;
    entry.dimclrt = style.text_color;
    entry.dimdle = style.dim_line_extension;
    entry.dimdli = style.dim_line_increment;
    // Extended variables the acadrust record can carry.
    entry.dimlwd = lineweight_code(style.dim_line_lineweight());
    entry.dimlwe = lineweight_code(style.ext_line_lineweight());
    entry.dimtfac = style.text_fraction_scale();
    entry.dimfrac = style.fraction_format();
    entry.dimarcsym = style.arc_length_symbol();
    entry.dimblk1_name = style.arrow_block_1().to_string();
    entry.dimblk2_name = style.arrow_block_2().to_string();
    // Batch A1 stored-only fields (minor 71).
    entry.dimfxl = style.fixed_length_ext_length;
    entry.dimfxlon = style.fixed_length_ext;
    entry.dimjogang = style.radius_jog_angle.to_radians();
    entry.dimtfill = style.text_fill;
    entry.dimtfillclr = style.text_fill_color;
    entry.dimtxtdirection = style.text_direction;
    entry.dimsoxd = style.suppress_outside_arrows;
    entry.dimtmove = style.text_move;
    entry.dimupt = style.place_text_manually;
    entry.dimaunit = style.angular_unit_format;
    entry.dimadec = style.angular_decimals;
    entry.dimazin = style.angular_zero_suppression;
    // Batch A2 stored-only fields (minor 73).
    entry.dimalt = style.display_alternate_units;
    entry.dimaltu = style.alt_unit_format;
    entry.dimaltd = style.alt_decimals;
    entry.dimaltf = style.alt_multiplier;
    entry.dimaltrnd = style.alt_round;
    entry.dimapost = style.alt_post.clone();
    entry.dimaltz = style.alt_zero_suppression;
    entry.dimtol = style.tolerance_generate;
    entry.dimlim = style.tolerance_limits;
    entry.dimtdec = style.tolerance_decimals;
    entry.dimtp = style.tolerance_upper;
    entry.dimtm = style.tolerance_lower;
    entry.dimtolj = style.tolerance_vertical;
    entry.dimtzin = style.tolerance_zero_suppression;
    entry.dimalttd = style.alt_tolerance_decimals;
    entry.dimalttz = style.alt_tolerance_zero_suppression;
    // Batch A3 stored-only fields (minor 75).
    entry.annotative = style.annotative;
    entry.dimltex1_handle = dimstyle_linetype_handle(
        doc,
        style,
        "DIMLTEX1",
        "346",
        &style.ext_line1_linetype,
        report,
    );
    entry.dimltex2_handle = dimstyle_linetype_handle(
        doc,
        style,
        "DIMLTEX2",
        "347",
        &style.ext_line2_linetype,
        report,
    );
    entry.dimmzf = style.sub_units_factor;
    entry.dimmzs = style.sub_unit_suffix.clone();
    entry.dimaltmzf = style.alt_sub_units_factor;
    entry.dimaltmzs = style.alt_sub_unit_suffix.clone();
    entry
}

/// The DXF code for one stored lineweight token (`-1` ByLayer, `-2` ByBlock,
/// `-3` Default, otherwise hundredths of a millimetre).
pub(super) fn lineweight_code(token: &str) -> i16 {
    if token.eq_ignore_ascii_case("ByLayer") {
        return -1;
    }
    if token.eq_ignore_ascii_case("Default") {
        return -3;
    }
    token
        .parse::<f64>()
        .ok()
        .filter(|millimetres| millimetres.is_finite() && *millimetres >= 0.0)
        .map(|millimetres| (millimetres * 100.0).round() as i16)
        .unwrap_or(-2)
}

/// Copy the stored attribute row onto the DXF layer entry.
///
/// # The off bit versus `!visible`
///
/// The pre-attribute exporter wrote `flags.off = !layer.visible`, which
/// *conflated* a frozen layer with an off one (both made `visible == false`).
/// The stored row lets the two be written distinctly: `flags.off` now comes from
/// [`LayerAttributes::off`] and the frozen bits from their own fields.
///
/// Because the importer defines `visible == !(off || frozen)`, re-importing the
/// output still yields exactly the same `visible` value as before, so no
/// drawing's **effective visibility** changes. What does change is that a frozen
/// layer now round-trips as frozen instead of being rewritten as off — a
/// previously-lost attribute, which is the point of this phase.
fn write_layer_attributes(
    entry: &mut DxfLayer,
    layer_name: &str,
    attributes: &LayerAttributes,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    entry.flags.off = attributes.off;
    entry.flags.frozen = attributes.frozen;
    entry.flags.frozen_in_new_viewport = attributes.frozen_in_new_viewport;
    entry.flags.locked = attributes.locked;
    entry.flags.xref_dependent = attributes.xref_dependent;
    entry.is_plottable = attributes.plottable;

    // ACI identity when the source had one (group 62), otherwise the resolved
    // sRGB value (group 420). Never both invented: a true-colour source keeps
    // its RGB and reports no index.
    entry.color = match attributes.color.aci {
        Some(index) => DxfColor::Index(index),
        None => {
            let [r, g, b] = attributes.color.rgb;
            DxfColor::Rgb { r, g, b }
        }
    };

    entry.line_type = exportable_linetype(&attributes.linetype, database, layer_name, report);

    entry.line_weight = match attributes.lineweight {
        LayerLineWeight::Hundredths(value) => DxfLineWeight::Value(value as i16),
        LayerLineWeight::Default => DxfLineWeight::Default,
        LayerLineWeight::ByLayer => DxfLineWeight::ByLayer,
    };

    // The source stores transparency with `0` meaning opaque; `opacity` is its
    // complement, so the DWG byte scale is restored by inverting it. Fully
    // opaque maps to `Explicit(0)`, which the writer omits entirely, so an
    // opaque layer still writes no XDATA.
    let alpha = ((1.0 - attributes.opacity.clamp(0.0, 1.0)) * 255.0).round() as u8;
    entry.transparency = Transparency::Explicit(alpha);

    // A plot-style **name** cannot survive export: both writers emit the
    // plot-style *handle* (group 390), never the name. The entry therefore keeps
    // the writer's default handle and the dropped name is reported.
    if let Some(name) = attributes.plot_style.as_deref() {
        report.notes.push(super::report::ExportDiagnostic {
            object: None,
            code: "export.layer_plot_style_dropped".into(),
            outcome: super::report::ExportOutcome::Note,
            message: format!(
                "layer '{layer_name}' plot style '{name}' cannot be written (the DXF writer \
                 emits a plot-style handle, not a name); the default plot style is used"
            ),
        });
    }
}

/// The linetype name to write, never a dangling reference.
///
/// `Continuous` is the DXF-implied solid linetype and is always defined, so it
/// is always writable. Any other name is written only when the database's
/// linetype table carries it (case-insensitively, as AutoCAD names are); an
/// unresolvable name is substituted with `Continuous` and reported, because a
/// layer naming a linetype the file does not define is a broken reference.
fn exportable_linetype(
    name: &str,
    database: &DrawingDatabase,
    layer_name: &str,
    report: &mut ExportReport,
) -> String {
    let name = name.trim();
    if name.is_empty() || is_continuous_linetype(name) {
        return "Continuous".to_string();
    }
    let known = database
        .linetypes()
        .any(|linetype| linetype.name.trim().eq_ignore_ascii_case(name));
    if known {
        return name.to_string();
    }
    report.notes.push(super::report::ExportDiagnostic {
        object: None,
        code: "export.layer_linetype_substituted".into(),
        outcome: super::report::ExportOutcome::Note,
        message: format!(
            "layer '{layer_name}' names linetype '{name}', which this drawing's linetype table \
             does not define; written as 'Continuous'"
        ),
    });
    "Continuous".to_string()
}

/// Ensure a text style named `name` exists, returning the name to reference and
/// any conversion reasons.
///
/// A missing or empty name is substituted with `Standard`; a later different
/// font key on an already-defined style is ignored. Both are returned as
/// reasons so the caller can fold them into that one entity's `Converted`
/// outcome (never counted twice, never reported as `Exact`).
pub(crate) fn ensure_text_style(
    doc: &mut CadDocument,
    name: &str,
    font_key: Option<&str>,
) -> (String, Vec<String>) {
    let name = name.trim();
    if name.is_empty() {
        return (
            "Standard".to_string(),
            vec!["text has no style name; written with 'Standard'".to_string()],
        );
    }
    if let Some(existing) = doc.text_styles.get_mut(name) {
        // The resource key is a logical font key, not a platform path. First
        // writer wins; a later different key is reported, not silently ignored.
        if existing.font_file.is_empty() {
            if let Some(key) = font_key {
                existing.font_file = key.to_string();
            }
            return (name.to_string(), Vec::new());
        }
        if let Some(key) = font_key {
            if existing.font_file != key {
                return (
                    name.to_string(),
                    vec![format!(
                        "text style '{name}' already maps font '{}'; this text's font '{key}' is \
                         ignored",
                        existing.font_file
                    )],
                );
            }
        }
        return (name.to_string(), Vec::new());
    }
    let mut entry = TextStyle::new(name);
    if let Some(key) = font_key {
        entry.font_file = key.to_string();
    }
    doc.text_styles.add_or_replace(entry);
    (name.to_string(), Vec::new())
}

fn linetype_entry(linetype: &DbLineType) -> DxfLineType {
    let mut entry = DxfLineType::new(linetype.name.clone());
    entry.elements = linetype
        .pattern
        .elements
        .iter()
        .map(|length| LineTypeElement {
            length: *length,
            complex: None,
        })
        .collect();
    entry.pattern_length = linetype.pattern.cycle;
    entry
}
