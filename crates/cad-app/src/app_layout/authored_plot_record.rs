#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the authored `PLOTSETTINGS` row the page-setup writes store.
///
/// `prefix` is the stable diagnostic namespace of the caller (`pagesetup` or
/// `layoutwizard`). Every field not carried by the grammar uses the documented
/// authored default: zero margins, `PlotType::Layout`, millimetre paper units and
/// `PlotProvenance::Authored` (never `Imported`/`DefaultPage`). The typed record
/// form seeds a new layout from these defaults and then preserves the existing
/// record's margins/plot area (see `page_setup_write`).
pub(crate) fn authored_plot_record(
    layout: LayoutId,
    paper: &PaperSetup,
    scale: Option<(f64, f64)>,
    rotation: PlotRotation,
    prefix: &str,
) -> CadResult<cad_db::PlotSettingsRecord> {
    validate_paper_setup(paper, prefix)?;
    let (numerator, denominator) = scale.unwrap_or((1.0, 1.0));
    if !numerator.is_finite() || !denominator.is_finite() || numerator <= 0.0 || denominator <= 0.0
    {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.invalid_scale: the page-setup scale must be finite and > 0"
        )));
    }
    Ok(cad_db::PlotSettingsRecord {
        layout,
        paper_size_name: paper.name.trim().to_string(),
        paper_width: paper.width,
        paper_height: paper.height,
        margins: cad_db::PlotMargins::default(),
        rotation,
        scale_numerator: numerator,
        scale_denominator: denominator,
        plot_type: cad_db::PlotType::Layout,
        paper_units: cad_db::PlotPaperUnits::Millimeters,
        device_name: None,
        plot_style_sheet: None,
        page_setup_name: None,
        provenance: cad_db::PlotProvenance::Authored,
    })
}
/// Validate page-setup name/numbers for one command namespace.
pub(crate) fn validate_paper_setup(paper: &PaperSetup, prefix: &str) -> CadResult<()> {
    if paper.name.trim().is_empty() {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.invalid_paper: the paper name must not be empty"
        )));
    }
    if !paper.width.is_finite()
        || !paper.height.is_finite()
        || paper.width <= 0.0
        || paper.height <= 0.0
    {
        return Err(CadError::InvalidInput(format!(
            "{prefix}.invalid_paper: paper width and height must be finite and > 0"
        )));
    }
    Ok(())
}
