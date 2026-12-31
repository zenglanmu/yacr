//! Named page-setup library (`ACAD_PLOTSETTINGS` dictionary) import.
//!
//! In DXF/DWG a **named page setup** is a standalone `PLOTSETTINGS` object whose
//! owner is the `ACAD_PLOTSETTINGS` dictionary (the entry key is the page-setup
//! name); a layout's own page setup is the `AcDbPlotSettings` data embedded in
//! its `LAYOUT` record (or, in some writers, a standalone object owned by the
//! layout). The layout data is read by [`read_plot_settings`]; this module reads
//! the named library into [`cad_db::DocumentPageSetups`], the same
//! `variables.page_setups` model `PAGESETUP SAVE/APPLY` and the `.ymodel` header
//! use.
//!
//! The dictionary is resolved through the header handle when it names an
//! existing `Dictionary`, else through the root named-objects dictionary's
//! `ACAD_PLOTSETTINGS` entry (the DXF reader does not fill the header field from
//! the OBJECTS section). Rows are validated with the exact stored-name / paper /
//! scale / margin / plot-name rules of [`cad_db::NamedPageSetup`]; an entry
//! outside those rules is skipped with a named finding instead of being repaired
//! or truncated, and the model's [`cad_db::PAGE_SETUP_CAP`] keeps the first rows
//! in dictionary order while reporting the rest.
//!
//! Like the layout reader, a named setup's unmodelled plot fields (CTB/STB
//! table, shade plot, fit/standard scale, offset/centering, window, view name,
//! flags) produce the shared `import.*` findings under a
//! `named page setup '<name>'` subject, so the library import is not silently
//! lossy.

/// The named page-setup library read from the file plus its findings.
pub(crate) struct ImportedPageSetupLibrary {
    pub(crate) setups: cad_db::DocumentPageSetups,
    pub(crate) unsupported: Vec<UnsupportedPlotFeature>,
}

/// Stable diagnostic code: a named page-setup dictionary entry cannot be
/// represented/validated as a stored [`cad_db::NamedPageSetup`] row and is
/// skipped (or the excess beyond the stored cap is skipped).
pub(crate) const PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE: &str =
    "import.page_setup_library_unsupported";

/// The `ACAD_PLOTSETTINGS` dictionary handle of the parsed document.
fn plotsettings_dictionary_handle(acad: &CadDocument) -> Option<acadrust::Handle> {
    let declared = acad.header.acad_plotsettings_dict_handle;
    if !declared.is_null() && matches!(acad.objects.get(&declared), Some(ObjectType::Dictionary(_)))
    {
        return Some(declared);
    }
    let handle = acad.named_objects_dictionary()?.get("ACAD_PLOTSETTINGS")?;
    matches!(acad.objects.get(&handle), Some(ObjectType::Dictionary(_))).then_some(handle)
}

/// Build the library row from one named `PLOTSETTINGS` object.
///
/// `name` is the dictionary key (the page-setup name). The modelled fields are
/// copied exactly as the layout reader does; the unmodelled fields are reported
/// separately through [`unsupported_plot_features`].
fn named_page_setup_from_plot_settings(
    name: &str,
    settings: &acadrust::objects::PlotSettings,
) -> cad_db::NamedPageSetup {
    cad_db::NamedPageSetup {
        name: name.to_string(),
        paper_size_name: settings.paper_size.clone(),
        paper_width: settings.paper_width,
        paper_height: settings.paper_height,
        margins: PlotMargins {
            left: settings.margins.left,
            bottom: settings.margins.bottom,
            right: settings.margins.right,
            top: settings.margins.top,
        },
        rotation: rotation_from_str(settings.rotation),
        scale_numerator: settings.scale_numerator,
        scale_denominator: settings.scale_denominator,
        plot_type: plot_type_from_code(settings.plot_type.to_code()),
        paper_units: resolve_paper_units(&settings.paper_size, settings.paper_units.to_code()),
        device_name: plot_name_or_none(&settings.printer_name),
        plot_style_sheet: plot_name_or_none(&settings.current_style_sheet),
    }
}

/// Read the drawing's named page-setup library from `ACAD_PLOTSETTINGS`.
///
/// A file without that dictionary (or a `Dictionary` with no entries) yields an
/// empty library and no findings. Every skipped row is reported, never silently
/// dropped or clamped.
pub(crate) fn read_page_setup_library(acad: &CadDocument) -> ImportedPageSetupLibrary {
    let mut unsupported = Vec::new();
    let Some(dictionary) = plotsettings_dictionary_handle(acad) else {
        return ImportedPageSetupLibrary {
            setups: cad_db::DocumentPageSetups::default(),
            unsupported,
        };
    };
    let Some(ObjectType::Dictionary(dict)) = acad.objects.get(&dictionary) else {
        return ImportedPageSetupLibrary {
            setups: cad_db::DocumentPageSetups::default(),
            unsupported,
        };
    };

    let mut rows: Vec<cad_db::NamedPageSetup> = Vec::new();
    let mut skipped_over_cap = false;
    for (key, handle) in &dict.entries {
        let name = key.trim();
        if let Err(error) = cad_db::validate_page_setup_name(name) {
            unsupported.push(UnsupportedPlotFeature {
                code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                detail: format!(
                    "ACAD_PLOTSETTINGS entry {:?} cannot be stored as a page-setup name ({error}); \
                     the row was skipped",
                    key
                ),
            });
            continue;
        }
        if rows.len() >= cad_db::PAGE_SETUP_CAP {
            if !skipped_over_cap {
                skipped_over_cap = true;
                unsupported.push(UnsupportedPlotFeature {
                    code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                    detail: format!(
                        "the ACAD_PLOTSETTINGS dictionary carries more than {} named page \
                         setups; '{}' and any later rows were not imported (the stored library \
                         holds at most {} entries)",
                        cad_db::PAGE_SETUP_CAP,
                        name,
                        cad_db::PAGE_SETUP_CAP
                    ),
                });
            }
            continue;
        }
        if rows.iter().any(|row| row.name.eq_ignore_ascii_case(name)) {
            unsupported.push(UnsupportedPlotFeature {
                code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                detail: format!(
                    "the ACAD_PLOTSETTINGS dictionary names '{name}' more than once \
                     (case-insensitively); the duplicate row was skipped"
                ),
            });
            continue;
        }
        let Some(ObjectType::PlotSettings(settings)) = acad.objects.get(handle) else {
            unsupported.push(UnsupportedPlotFeature {
                code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                detail: format!(
                    "named page setup '{name}' points at handle 0x{:X}, which is not a \
                     PLOTSETTINGS object; the row was skipped",
                    handle.value()
                ),
            });
            continue;
        };
        let setup = named_page_setup_from_plot_settings(name, settings);
        if let Err(error) = setup.validate() {
            unsupported.push(UnsupportedPlotFeature {
                code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                detail: format!(
                    "named page setup '{name}' cannot be stored as a page-setup row ({error}); \
                     the row was skipped"
                ),
            });
            continue;
        }
        let subject = format!("named page setup '{name}'");
        unsupported.extend(unsupported_plot_features(
            &subject,
            &source_from_plot_settings(settings),
        ));
        rows.push(setup);
    }

    let setups = match cad_db::DocumentPageSetups::new(rows) {
        Ok(block) => block,
        Err(error) => {
            unsupported.push(UnsupportedPlotFeature {
                code: PAGE_SETUP_LIBRARY_UNSUPPORTED_CODE,
                detail: format!(
                    "the named page-setup library cannot be stored ({error}); no named page \
                     setup was imported"
                ),
            });
            cad_db::DocumentPageSetups::default()
        }
    };
    ImportedPageSetupLibrary {
        setups,
        unsupported,
    }
}
