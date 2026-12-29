
/// A plot configuration read from the document, keyed by the layout it belongs
/// to.
pub(crate) struct ImportedPlotSettings {
    /// The layout handle; also carried inside `record` for the builder.
    pub(crate) layout: LayoutId,
    pub(crate) record: PlotSettingsRecord,
    /// Plot features the winning source carries that this build reads but does
    /// not apply. Empty when the source asks for nothing unsupported.
    pub(crate) unsupported: Vec<UnsupportedPlotFeature>,
}

/// A plot feature read from the file that this build cannot honour.
///
/// Mirrors the crate's other explicit-unsupported modelling (for example the
/// `gradient_kind_not_supported` reason a HATCH reports): a stable diagnostic
/// code plus the offending value, carried out of the reader so the caller emits
/// a real finding instead of reporting silent success.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnsupportedPlotFeature {
    /// Stable `import.*` diagnostic code.
    pub(crate) code: &'static str,
    /// Human-facing detail naming the layout and the ignored request.
    pub(crate) detail: String,
}

/// Stable diagnostic code: the layout references a CTB/STB plot style table
/// whose colours/lineweights/screening this build does not apply.
pub(crate) const PLOT_STYLE_UNSUPPORTED_CODE: &str = "import.plot_style_unsupported";

/// Stable diagnostic code: the layout requests a non-default shade plot whose
/// shading this build does not produce (the plot path renders 2D linework).
pub(crate) const SHADE_PLOT_UNSUPPORTED_CODE: &str = "import.shade_plot_unsupported";

/// Stable diagnostic code: the file carries a page-setup name that cannot be a
/// stored binding name (control characters or over the name bound), so no
/// binding is recorded instead of storing an invalid/truncated name.
pub(crate) const PAGE_SETUP_NAME_UNSUPPORTED_CODE: &str = "import.page_setup_name_unsupported";

/// The plot-style fields of whichever source won a layout's priority.
struct PlotSource {
    /// CTB/STB plot style table reference (`""` = none/default).
    plot_style_sheet: String,
    /// Shade plot mode code (`0` = as displayed/default).
    shade_plot_mode: i16,
    /// Page setup name the source carries (DXF group 1), kept raw so an
    /// unrepresentable name is reported instead of silently dropped.
    page_setup_name: String,
}

/// Collect the explicit `Unsupported` findings a source's plot-style fields
/// imply. A referenced plot style table or a non-default shade plot are both
/// read but not applied, so neither may look like a silent success.
fn unsupported_plot_features(
    layout_name: &str,
    source: &PlotSource,
) -> Vec<UnsupportedPlotFeature> {
    let mut out = Vec::new();
    let style = source.plot_style_sheet.trim();
    if !style.is_empty() {
        out.push(UnsupportedPlotFeature {
            code: PLOT_STYLE_UNSUPPORTED_CODE,
            detail: format!(
                "layout '{layout_name}' references plot style table '{style}'; \
                 CTB/STB colours and lineweights are not applied"
            ),
        });
    }
    let shade = acadrust::objects::ShadePlotMode::from_code(source.shade_plot_mode);
    if shade != acadrust::objects::ShadePlotMode::AsDisplayed {
        out.push(UnsupportedPlotFeature {
            code: SHADE_PLOT_UNSUPPORTED_CODE,
            detail: format!(
                "layout '{layout_name}' requests shade plot mode {shade:?}; \
                 the plot path renders 2D linework only"
            ),
        });
    }
    let page = source.page_setup_name.trim();
    if !page.is_empty() && cad_db::validate_page_setup_name(page).is_err() {
        out.push(UnsupportedPlotFeature {
            code: PAGE_SETUP_NAME_UNSUPPORTED_CODE,
            detail: format!(
                "layout '{layout_name}' carries page setup name {:?} that cannot be stored as a \
                 binding name; no binding was recorded",
                source.page_setup_name
            ),
        });
    }
    out
}

/// Map the acadrust rotation code onto the database enum.
fn rotation_from_str(rotation: AcadRotation) -> PlotRotation {
    match rotation {
        AcadRotation::None => PlotRotation::None,
        AcadRotation::Degrees90 => PlotRotation::Degrees90,
        AcadRotation::Degrees180 => PlotRotation::Degrees180,
        AcadRotation::Degrees270 => PlotRotation::Degrees270,
    }
}

/// Map an integer DXF code onto the database rotation enum.
fn rotation_from_code(code: i16) -> PlotRotation {
    // The acadrust enum owns the code interpretation; its degrees are mapped
    // back so the two cannot disagree about which way is 90°.
    rotate_degrees(AcadRotation::from_code(code).to_degrees())
}

fn rotate_degrees(degrees: f64) -> PlotRotation {
    // `to_degrees` only ever returns one of four exact values, but round to be
    // robust against a derived value.
    match degrees.round() as i64 {
        90 => PlotRotation::Degrees90,
        180 => PlotRotation::Degrees180,
        270 => PlotRotation::Degrees270,
        _ => PlotRotation::None,
    }
}

fn units_from_code(code: i16) -> PlotPaperUnits {
    match AcadUnits::from_code(code) {
        AcadUnits::Inches => PlotPaperUnits::Inches,
        AcadUnits::Millimeters => PlotPaperUnits::Millimeters,
        AcadUnits::Pixels => PlotPaperUnits::Pixels,
    }
}

/// Paper units implied by the standard AutoCAD paper-size name.
///
/// Names carry the unit as a suffix (`ISO_A4_(210.00_x_297.00_MM)`,
/// `Letter_(8.50_x_11.00_Inches)`). acadrust does apply `group 72` to LAYOUT
/// records, but the name is the more reliable source when it carries a unit
/// token; the parsed code is only a fallback. Returns `None` when the name
/// carries no unit token.
fn units_from_paper_name(name: &str) -> Option<PlotPaperUnits> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("_mm)") || lower.ends_with("_mm") {
        Some(PlotPaperUnits::Millimeters)
    } else if lower.contains("_inches)") || lower.ends_with("_inches") {
        Some(PlotPaperUnits::Inches)
    } else {
        None
    }
}

/// Resolve the paper units for a record from its name (preferred) or the code.
fn resolve_paper_units(name: &str, code: i16) -> PlotPaperUnits {
    units_from_paper_name(name).unwrap_or_else(|| units_from_code(code))
}

fn plot_type_from_code(code: i16) -> PlotType {
    use acadrust::objects::PlotType as Acad;
    match Acad::from_code(code) {
        Acad::LastScreenDisplay => PlotType::LastScreenDisplay,
        Acad::Extents => PlotType::Extents,
        Acad::Limits => PlotType::Limits,
        Acad::View => PlotType::View,
        Acad::Window => PlotType::Window,
        Acad::Layout => PlotType::Layout,
    }
}

/// A stored plot name is kept verbatim only when the file names one.
///
/// Empty/whitespace values and acadrust's canonical `none_device` device
/// sentinel are the file's "no value" forms, so the record stores `None`
/// instead of a fabricated name. These names are read-only provenance: the
/// importer stores them and the UI shows them, but this build applies no
/// device/PC3 configuration or CTB/STB pen assignments.
fn plot_name_or_none(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none_device") {
        None
    } else {
        Some(raw.to_string())
    }
}

/// A stored page setup name is kept (trimmed) only when the file names a valid
/// one; empty/whitespace values and names outside the stored-name rules become
/// `None` instead of an invented or malformed binding.
fn page_setup_name_or_none(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    cad_db::validate_page_setup_name(trimmed).ok()?;
    Some(trimmed.to_string())
}

/// Build a database record from a standalone PLOTSETTINGS object.
fn record_from_plot_settings(
    layout: LayoutId,
    settings: &acadrust::objects::PlotSettings,
) -> PlotSettingsRecord {
    PlotSettingsRecord {
        layout,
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
        page_setup_name: page_setup_name_or_none(&settings.page_name),
        provenance: PlotProvenance::Imported,
    }
}

/// Build a database record from a layout's embedded plot fields.
fn record_from_layout(layout: LayoutId, object: &acadrust::objects::Layout) -> PlotSettingsRecord {
    PlotSettingsRecord {
        layout,
        paper_size_name: object.paper_size.clone(),
        paper_width: object.paper_width,
        paper_height: object.paper_height,
        margins: PlotMargins {
            left: object.plot_margin_left,
            bottom: object.plot_margin_bottom,
            right: object.plot_margin_right,
            top: object.plot_margin_top,
        },
        rotation: rotation_from_code(object.plot_rotation),
        scale_numerator: object.plot_scale_numerator,
        scale_denominator: object.plot_scale_denominator,
        plot_type: plot_type_from_code(object.plot_type),
        paper_units: resolve_paper_units(&object.paper_size, object.plot_paper_units),
        device_name: plot_name_or_none(&object.plot_printer_name),
        plot_style_sheet: plot_name_or_none(&object.plot_style_sheet),
        page_setup_name: page_setup_name_or_none(&object.plot_page_name),
        provenance: PlotProvenance::Imported,
    }
}

/// A record is worth storing only when the file actually supplied the sheet
/// size; a zero-size record is the same as "no data" and would otherwise look
/// like an imported but unusable configuration.
fn has_paper(record: &PlotSettingsRecord) -> bool {
    record.paper_width > 0.0 && record.paper_height > 0.0
}

/// Read every layout's plot configuration from the parsed document.
///
/// Returns the records that carry a real paper size, keyed by layout id. The
/// caller inserts them through [`cad_db::DrawingDatabaseBuilder::set_plot_settings`].
pub(crate) fn read_plot_settings(
    acad: &CadDocument,
    layout_ids: &HashMap<String, LayoutId>,
) -> CadResult<Vec<ImportedPlotSettings>> {
    // A layout's database id is keyed by its *block record* name ("*Paper_Space").
    // The `Layout` object carries the user-facing display name ("Layout1") and
    // links to the block record by handle, so correlation must go through the
    // handle, never by comparing the two names directly.
    let block_name_by_handle: HashMap<acadrust::Handle, String> = acad
        .block_records
        .iter()
        .map(|record| (record.handle, record.name.clone()))
        .collect();

    // Layout object handle → database LayoutId, and layout id → display name
    // (for unsupported-feature diagnostics).
    let mut layout_id_by_object: HashMap<acadrust::Handle, LayoutId> = HashMap::new();
    let mut layout_name_by_id: HashMap<LayoutId, String> = HashMap::new();
    for (handle, object) in &acad.objects {
        if let ObjectType::Layout(layout) = object {
            let Some(name) = block_name_by_handle.get(&layout.block_record) else {
                continue;
            };
            let Some(id) = layout_ids.get(name) else {
                continue;
            };
            layout_id_by_object.insert(*handle, *id);
            layout_name_by_id.insert(*id, layout.name.clone());
        }
    }

    // One record per layout, preferring a standalone PLOTSETTINGS object over
    // embedded layout data. Deterministic by layout id.
    let mut best: HashMap<LayoutId, (u8, PlotSettingsRecord, PlotSource)> = HashMap::new();
    let mut consider =
        |layout: LayoutId, priority: u8, record: PlotSettingsRecord, source: PlotSource| {
            if !has_paper(&record) {
                return;
            }
            match best.get(&layout) {
                Some((current, _, _)) if *current >= priority => {}
                _ => {
                    best.insert(layout, (priority, record, source));
                }
            }
        };

    for (handle, object) in &acad.objects {
        match object {
            ObjectType::PlotSettings(settings) => {
                // The owner handle is the only association: DXF group 1
                // (`page_name`) is the page setup name, not the layout display
                // name, and is imported as the binding below.
                let layout = layout_id_by_object.get(&settings.owner).copied();
                if let Some(layout) = layout {
                    let source = PlotSource {
                        plot_style_sheet: settings.current_style_sheet.clone(),
                        shade_plot_mode: settings.shade_plot_mode.to_code(),
                        page_setup_name: settings.page_name.clone(),
                    };
                    consider(
                        layout,
                        2,
                        record_from_plot_settings(layout, settings),
                        source,
                    );
                }
            }
            ObjectType::Layout(object) => {
                if let Some(layout) = layout_id_by_object.get(handle).copied() {
                    let source = PlotSource {
                        plot_style_sheet: object.plot_style_sheet.clone(),
                        shade_plot_mode: object.shade_plot_mode,
                        page_setup_name: object.plot_page_name.clone(),
                    };
                    consider(layout, 1, record_from_layout(layout, object), source);
                }
            }
            _ => {}
        }
    }

    let mut ids: Vec<LayoutId> = best.keys().copied().collect();
    ids.sort_by_key(|id| id.0);
    Ok(ids
        .into_iter()
        .filter_map(|layout| {
            best.remove(&layout).map(|(_, record, source)| {
                let layout_name = layout_name_by_id.get(&layout).cloned().unwrap_or_default();
                let unsupported = unsupported_plot_features(&layout_name, &source);
                ImportedPlotSettings {
                    layout,
                    record,
                    unsupported,
                }
            })
        })
        .collect())
}
