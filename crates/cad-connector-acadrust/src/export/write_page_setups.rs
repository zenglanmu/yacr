#![allow(unused_imports, unused_macros)]
use super::*;

/// Stable export diagnostic: one stored page setup could not be written because
/// the output document has no `LAYOUT` record to attach it to.
pub(crate) const PLOT_SETTINGS_NOT_WRITTEN_CODE: &str = "export.plot_settings_not_written";

/// Stable export diagnostic: one named page setup (the `DocumentPageSetups`
/// library) could not be written because the output document has no usable
/// `ACAD_PLOTSETTINGS` dictionary (or already holds that name).
pub(crate) const NAMED_PAGE_SETUP_NOT_WRITTEN_CODE: &str = "export.page_setup_not_written";

/// Stable export note: the page setup of the database's only layout was written
/// to the output's single default paper tab because the layout display name is
/// not part of the layout-less export.
pub(crate) const PLOT_SETTINGS_SINGLE_TAB_CODE: &str = "export.plot_settings_single_tab";

/// Carry the stored page setups into the output document: the **named
/// page-setup library** as `PLOTSETTINGS` objects in the `ACAD_PLOTSETTINGS`
/// dictionary, and every layout's **`PlotSettingsRecord`** into the matching
/// paper-space `LAYOUT` record's embedded plot settings.
///
/// # Named page-setup library
///
/// In DXF/DWG a named page setup is a standalone `PLOTSETTINGS` object owned by
/// the `ACAD_PLOTSETTINGS` dictionary (entry key = the setup name); a layout's
/// own page setup is the `AcDbPlotSettings` data embedded in its `LAYOUT`
/// record. Both are written, with the same modelled-field mapping as the layout
/// (see the table below; the named object's `page_name` is the setup name and
/// its `owner` is the dictionary handle). The **empty** library is the default:
/// an ordinary document adds no `PlotSettings` object and leaves the output's
/// (already empty) `ACAD_PLOTSETTINGS` dictionary untouched, so its bytes stay
/// as they were. A named setup that cannot be stored (no dictionary in the
/// output, or a name the dictionary already holds) is dropped with a named
/// `export.page_setup_not_written` entry.
///
/// # Layout page setups
///
/// The output is a fresh `CadDocument` whose `Layout1` already embeds an
/// `AcDbPlotSettings` subclass and whose writer emits those typed fields (the
/// layout does not use a standalone object). For every database layout that
/// stores a `PlotSettingsRecord` (provenance `Imported` or `Authored` — the
/// query-time `DefaultPage` fallback is never stored data) the modelled fields
/// are copied verbatim into the matching output `LAYOUT`:
///
/// | database field | output `Layout` field |
/// |---|---|
/// | `paper_size_name` / `paper_width` / `paper_height` | `paper_size` / `paper_width` / `paper_height` |
/// | `margins.{left,bottom,right,top}` | `plot_margin_{left,bottom,right,top}` |
/// | `paper_units` | `plot_paper_units` (DXF group 72 code) |
/// | `rotation` | `plot_rotation` (DXF group 73 code) |
/// | `plot_type` | `plot_type` (DXF group 74 code) |
/// | `scale_numerator` / `scale_denominator` | `plot_scale_numerator` / `plot_scale_denominator` (groups 142/143) |
/// | `device_name` (`None` = empty) | `plot_printer_name` (group 2) |
/// | `plot_style_sheet` (`None` = empty) | `plot_style_sheet` (group 7) |
/// | `page_setup_name` (`None` = empty) | `plot_page_name` (group 1) |
///
/// The stored scale is a custom ratio, so `plot_scale_type` is written as
/// `CustomScale` (the writer's `Layout::new` default would otherwise claim
/// scale-to-fit). Nothing else is touched: plot origin/centering, the plot
/// window rectangle, plot view name, plot flags and shade-plot fields are not
/// modelled by the database, so they keep the output document's defaults
/// instead of being invented from a default value.
///
/// # Association
///
/// The database carries no layout export, so the output document only has its
/// default paper tab (`Layout1`). A database layout is written to the output
/// layout with the same display name (case-insensitive). When the database has
/// exactly one layout and the output has exactly one paper tab, that single tab
/// receives the setup even when its display name differs (the stored values —
/// including the `page_setup_name` binding — are preserved; the name loss is
/// stated in a report note). Any other stored page setup is **dropped with a
/// named entry**, never attached to the wrong layout.
///
/// # Default documents
///
/// A database without a stored `PlotSettingsRecord` and with an empty named
/// library (the ordinary document and the default page fallback) writes nothing
/// and emits nothing, so the output bytes and objects are unchanged.
///
/// Returns the number of dropped page setups so the caller can fold them into
/// the report's dropped count (which drives `Completeness`).
pub(crate) fn write_page_setups(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) -> usize {
    let named_dropped = write_named_page_setups(doc, database, report);
    let layout_dropped = write_layout_plot_settings(doc, database, report);
    named_dropped + layout_dropped
}

/// Write the named page-setup library into the output `ACAD_PLOTSETTINGS`
/// dictionary as standalone `PlotSettings` objects (file order = save order).
fn write_named_page_setups(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) -> usize {
    let library = database.page_setups();
    if library.is_empty() {
        return 0;
    }
    let dictionary = plotsettings_dictionary_handle(doc);
    let mut dropped = 0usize;
    for setup in library.setups() {
        let Some(dictionary) = dictionary else {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: NAMED_PAGE_SETUP_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named page setup '{}' was not written: the output document has no usable \
                     ACAD_PLOTSETTINGS dictionary to own the PLOTSETTINGS object",
                    setup.name
                ),
            });
            continue;
        };
        let duplicate = match doc.objects.get(&dictionary) {
            Some(acadrust::objects::ObjectType::Dictionary(dict)) => dict.contains_key(&setup.name),
            _ => false,
        };
        if duplicate {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: NAMED_PAGE_SETUP_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "named page setup '{}' was not written: the output ACAD_PLOTSETTINGS \
                     dictionary already holds an entry with that name",
                    setup.name
                ),
            });
            continue;
        }
        let handle = doc.allocate_handle();
        let settings = plot_settings_from_named_setup(setup, handle, dictionary);
        doc.objects.insert(
            handle,
            acadrust::objects::ObjectType::PlotSettings(Box::new(settings)),
        );
        if let Some(acadrust::objects::ObjectType::Dictionary(dict)) =
            doc.objects.get_mut(&dictionary)
        {
            dict.add_entry(setup.name.clone(), handle);
        }
    }
    dropped
}

/// The output document's `ACAD_PLOTSETTINGS` dictionary handle when it names an
/// existing `Dictionary` (the header field, else the root named-objects
/// dictionary's entry).
fn plotsettings_dictionary_handle(doc: &CadDocument) -> Option<acadrust::Handle> {
    let declared = doc.header.acad_plotsettings_dict_handle;
    if !declared.is_null()
        && matches!(
            doc.objects.get(&declared),
            Some(acadrust::objects::ObjectType::Dictionary(_))
        )
    {
        return Some(declared);
    }
    let handle = doc.named_objects_dictionary()?.get("ACAD_PLOTSETTINGS")?;
    matches!(
        doc.objects.get(&handle),
        Some(acadrust::objects::ObjectType::Dictionary(_))
    )
    .then_some(handle)
}

/// Build one standalone `PLOTSETTINGS` object for a named page setup: the
/// modelled record fields only, with the unmodelled fields left at the
/// type's own constructor defaults (never invented from a database default).
fn plot_settings_from_named_setup(
    setup: &cad_db::NamedPageSetup,
    handle: acadrust::Handle,
    owner: acadrust::Handle,
) -> acadrust::objects::PlotSettings {
    let mut settings = acadrust::objects::PlotSettings::new(setup.name.as_str());
    settings.handle = handle;
    settings.owner = owner;
    settings.paper_size = setup.paper_size_name.clone();
    settings.paper_width = setup.paper_width;
    settings.paper_height = setup.paper_height;
    settings.margins = acadrust::objects::PaperMargin::new(
        setup.margins.left,
        setup.margins.bottom,
        setup.margins.right,
        setup.margins.top,
    );
    settings.paper_units = acad_paper_units(setup.paper_units);
    settings.rotation = acad_rotation(setup.rotation);
    settings.plot_type = acad_plot_type(setup.plot_type);
    settings.scale_numerator = setup.scale_numerator;
    settings.scale_denominator = setup.scale_denominator;
    // The stored scale is a custom ratio; the type default is scale-to-fit.
    settings.scale_type = acadrust::objects::ScaledType::CustomScale;
    settings.printer_name = setup.device_name.clone().unwrap_or_default();
    settings.current_style_sheet = setup.plot_style_sheet.clone().unwrap_or_default();
    settings
}

/// Carry every layout's stored `PlotSettingsRecord` into the matching output
/// `LAYOUT` record.
fn write_layout_plot_settings(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) -> usize {
    let mut db_layouts: Vec<&cad_db::Layout> = database.layouts().collect();
    db_layouts.sort_by_key(|layout| layout.id.0);
    if db_layouts.is_empty() {
        return 0;
    }

    // Paper-space LAYOUT records of the output document, in tab order.
    let mut paper_layouts: Vec<(acadrust::Handle, i16, String)> = doc
        .objects
        .iter()
        .filter_map(|(handle, object)| match object {
            acadrust::objects::ObjectType::Layout(layout)
                if !layout.name.eq_ignore_ascii_case("Model") =>
            {
                Some((*handle, layout.tab_order, layout.name.clone()))
            }
            _ => None,
        })
        .collect();
    paper_layouts.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.2.cmp(&b.2)));

    // The synthetic `Model` row (`read_layouts` inserts it when a drawing has no
    // paper layouts) is not a paper sheet and is never mapped onto a paper tab.
    let single_db_layout = db_layouts
        .iter()
        .filter(|layout| !layout.name.eq_ignore_ascii_case("Model"))
        .count()
        == 1;
    let single_output_tab = paper_layouts.len() == 1;
    let mut dropped = 0usize;

    for layout in db_layouts {
        if layout.name.eq_ignore_ascii_case("Model") {
            continue;
        }
        let Some(record) = database.plot_settings(layout.id) else {
            continue;
        };
        // The default page is a query-time fallback, not stored page-setup
        // data: writing it would invent a page setup the document never had.
        if matches!(
            &record.provenance,
            cad_db::PlotProvenance::DefaultPage { .. }
        ) {
            continue;
        }

        let by_name = paper_layouts
            .iter()
            .find(|(_, _, name)| name.eq_ignore_ascii_case(&layout.name))
            .map(|(handle, _, _)| *handle);
        let target = match by_name {
            Some(handle) => Some(handle),
            None if single_db_layout && single_output_tab => {
                let handle = paper_layouts.first().map(|(handle, _, _)| *handle);
                if let Some(tab_name) = paper_layouts.first().map(|(_, _, name)| name.clone()) {
                    report.notes.push(ExportDiagnostic {
                        object: None,
                        code: PLOT_SETTINGS_SINGLE_TAB_CODE.into(),
                        outcome: report::ExportOutcome::Note,
                        message: format!(
                            "page setup of layout '{}' was written to the output document's \
                             single paper tab '{}': the layout display name is not part of this \
                             export (layout structure is not written), so the stored paper/plot \
                             settings ride on the default tab",
                            layout.name, tab_name
                        ),
                    });
                }
                handle
            }
            None => None,
        };

        let Some(handle) = target else {
            dropped += 1;
            report.entries.push(ExportDiagnostic {
                object: None,
                code: PLOT_SETTINGS_NOT_WRITTEN_CODE.into(),
                outcome: report::ExportOutcome::Dropped,
                message: format!(
                    "page setup of layout '{}' was not written: the output document has no \
                     LAYOUT record for it (layout structure is not exported), so its stored \
                     paper/plot settings could not be attached to a layout",
                    layout.name
                ),
            });
            continue;
        };
        let Some(acadrust::objects::ObjectType::Layout(target_layout)) =
            doc.objects.get_mut(&handle)
        else {
            continue;
        };
        apply_plot_record(target_layout, record);
    }
    dropped
}

/// Copy the modelled fields of one stored record into an output `LAYOUT`.
fn apply_plot_record(layout: &mut acadrust::objects::Layout, record: &cad_db::PlotSettingsRecord) {
    layout.paper_size = record.paper_size_name.clone();
    layout.paper_width = record.paper_width;
    layout.paper_height = record.paper_height;
    layout.plot_margin_left = record.margins.left;
    layout.plot_margin_bottom = record.margins.bottom;
    layout.plot_margin_right = record.margins.right;
    layout.plot_margin_top = record.margins.top;
    layout.plot_paper_units = paper_units_code(record.paper_units);
    layout.plot_rotation = rotation_code(record.rotation);
    layout.plot_type = plot_type_code(record.plot_type);
    layout.plot_scale_numerator = record.scale_numerator;
    layout.plot_scale_denominator = record.scale_denominator;
    // The record stores a custom numerator:denominator ratio; the output
    // `Layout::new` default is scale-to-fit, which would misstate it.
    layout.plot_scale_type = acadrust::objects::ScaledType::CustomScale.to_code();
    layout.plot_printer_name = record.device_name.clone().unwrap_or_default();
    layout.plot_style_sheet = record.plot_style_sheet.clone().unwrap_or_default();
    layout.plot_page_name = record.page_setup_name.clone().unwrap_or_default();
    // The writer must emit the typed fields above, never a raw replay captured
    // from some other document.
    layout.raw_plot_settings_codes = None;
}

/// acadrust paper-unit enum of the database paper unit.
fn acad_paper_units(units: cad_db::PlotPaperUnits) -> acadrust::objects::PlotPaperUnits {
    match units {
        cad_db::PlotPaperUnits::Inches => acadrust::objects::PlotPaperUnits::Inches,
        cad_db::PlotPaperUnits::Millimeters => acadrust::objects::PlotPaperUnits::Millimeters,
        cad_db::PlotPaperUnits::Pixels => acadrust::objects::PlotPaperUnits::Pixels,
    }
}

/// acadrust rotation enum of the database rotation.
fn acad_rotation(rotation: cad_db::PlotRotation) -> acadrust::objects::PlotRotation {
    match rotation {
        cad_db::PlotRotation::None => acadrust::objects::PlotRotation::None,
        cad_db::PlotRotation::Degrees90 => acadrust::objects::PlotRotation::Degrees90,
        cad_db::PlotRotation::Degrees180 => acadrust::objects::PlotRotation::Degrees180,
        cad_db::PlotRotation::Degrees270 => acadrust::objects::PlotRotation::Degrees270,
    }
}

/// acadrust plot-type enum of the database plot type.
fn acad_plot_type(plot_type: cad_db::PlotType) -> acadrust::objects::PlotType {
    match plot_type {
        cad_db::PlotType::LastScreenDisplay => acadrust::objects::PlotType::LastScreenDisplay,
        cad_db::PlotType::Extents => acadrust::objects::PlotType::Extents,
        cad_db::PlotType::Limits => acadrust::objects::PlotType::Limits,
        cad_db::PlotType::View => acadrust::objects::PlotType::View,
        cad_db::PlotType::Window => acadrust::objects::PlotType::Window,
        cad_db::PlotType::Layout => acadrust::objects::PlotType::Layout,
    }
}

/// DXF group 72 code of the database paper unit.
fn paper_units_code(units: cad_db::PlotPaperUnits) -> i16 {
    acad_paper_units(units).to_code()
}

/// DXF group 73 code of the database rotation.
fn rotation_code(rotation: cad_db::PlotRotation) -> i16 {
    acad_rotation(rotation).to_code()
}

/// DXF group 74 code of the database plot type.
fn plot_type_code(plot_type: cad_db::PlotType) -> i16 {
    acad_plot_type(plot_type).to_code()
}
