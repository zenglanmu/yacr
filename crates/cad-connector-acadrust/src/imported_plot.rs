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
///
/// This code covers only what is still unmodelled (the CTB/STB pen table
/// itself, and the shade-plot request below). The document-level current plot
/// style selection (`$CEPSNTYPE`/`$CEPSNID`, including a named plot style)
/// is preserved in the header and never reported with this code; only an
/// unresolvable/unknown header selection falls back to ByLayer with its own
/// `import.current_plot_style_*` diagnostic.
pub(crate) const PLOT_STYLE_UNSUPPORTED_CODE: &str = "import.plot_style_unsupported";

/// Stable diagnostic code: the layout requests a non-default shade plot whose
/// shading this build does not produce (the plot path renders 2D linework).
pub(crate) const SHADE_PLOT_UNSUPPORTED_CODE: &str = "import.shade_plot_unsupported";

/// Stable diagnostic code: the layout's plot scale type is not the custom
/// numerator:denominator ratio this build stores (it is scale-to-fit or a
/// standard scale code), so the fit/standard selection is not reproduced.
pub(crate) const PLOT_SCALE_UNSUPPORTED_CODE: &str = "import.plot_scale_unsupported";

/// Stable diagnostic code: the layout stores a non-default plot offset or the
/// plot-centered flag; this build does not model plot offset/centering.
pub(crate) const PLOT_OFFSET_UNSUPPORTED_CODE: &str = "import.plot_offset_unsupported";

/// Stable diagnostic code: the layout stores plot window bounds; this build
/// models only the plot-area kind, not the window rectangle.
pub(crate) const PLOT_WINDOW_UNSUPPORTED_CODE: &str = "import.plot_window_unsupported";

/// Stable diagnostic code: the layout names a plot view; this build models
/// only the plot-area kind, not the named view.
pub(crate) const PLOT_VIEW_UNSUPPORTED_CODE: &str = "import.plot_view_unsupported";

/// Stable diagnostic code: the layout sets plot flags this build does not
/// model or apply (borders, hidden-line plot, lineweight scaling, ...).
pub(crate) const PLOT_FLAGS_UNSUPPORTED_CODE: &str = "import.plot_flags_unsupported";

/// Stable diagnostic code: the file carries a page-setup name that cannot be a
/// stored binding name (control characters or over the name bound), so no
/// binding is recorded instead of storing an invalid/truncated name.
pub(crate) const PAGE_SETUP_NAME_UNSUPPORTED_CODE: &str = "import.page_setup_name_unsupported";

/// The plot-style fields of whichever source won a layout's priority.
///
/// `plot_style_sheet`, `shade_plot_mode` and `page_setup_name` are read and
/// (for the name) stored; the remaining fields are read only so an unsupported
/// request is reported by value instead of silently dropped. They all belong to
/// the same winning source: a standalone `PLOTSETTINGS` object overrides the
/// layout's embedded fields as a whole.
struct PlotSource {
    /// CTB/STB plot style table reference (`""` = none/default).
    plot_style_sheet: String,
    /// Shade plot mode code (`0` = as displayed/default).
    shade_plot_mode: i16,
    /// Page setup name the source carries (DXF group 1), kept raw so an
    /// unrepresentable name is reported instead of silently dropped.
    page_setup_name: String,
    /// Plot scale type (DXF group 75): `1` = custom scale, the only type this
    /// build stores as a ratio; `0` = scale to fit and `16..=31` = standard.
    plot_scale_type: i16,
    /// Plot origin offset (DXF groups 46/47), in paper units.
    plot_origin_x: f64,
    plot_origin_y: f64,
    /// Plot window rectangle (DXF groups 48/49/140/141).
    plot_window: [f64; 4],
    /// Named plot view (DXF group 6 / DWG plot-view reference).
    plot_view_name: String,
    /// Raw plot flags (DXF group 70).
    plot_flags: acadrust::objects::PlotFlags,
}

impl Default for PlotSource {
    /// The clean source: a custom-scale ratio and no offset/window/view/flags.
    /// This is the shape the exporter writes for a fully modelled page setup,
    /// so an unsupported-feature unit test can vary one field at a time.
    fn default() -> Self {
        PlotSource {
            plot_style_sheet: String::new(),
            shade_plot_mode: 0,
            page_setup_name: String::new(),
            plot_scale_type: acadrust::objects::ScaledType::CustomScale.to_code(),
            plot_origin_x: 0.0,
            plot_origin_y: 0.0,
            plot_window: [0.0; 4],
            plot_view_name: String::new(),
            plot_flags: acadrust::objects::PlotFlags::default(),
        }
    }
}

/// Collect the read-only fields of a standalone `PLOTSETTINGS` object.
fn source_from_plot_settings(settings: &acadrust::objects::PlotSettings) -> PlotSource {
    PlotSource {
        plot_style_sheet: settings.current_style_sheet.clone(),
        shade_plot_mode: settings.shade_plot_mode.to_code(),
        page_setup_name: settings.page_name.clone(),
        plot_scale_type: settings.scale_type.to_code(),
        plot_origin_x: settings.origin_x,
        plot_origin_y: settings.origin_y,
        plot_window: [
            settings.plot_window.lower_left_x,
            settings.plot_window.lower_left_y,
            settings.plot_window.upper_right_x,
            settings.plot_window.upper_right_y,
        ],
        plot_view_name: settings.plot_view_name.clone(),
        plot_flags: settings.flags,
    }
}

/// Collect the read-only fields of a layout's embedded plot settings.
fn source_from_layout(layout: &acadrust::objects::Layout) -> PlotSource {
    PlotSource {
        plot_style_sheet: layout.plot_style_sheet.clone(),
        shade_plot_mode: layout.shade_plot_mode,
        page_setup_name: layout.plot_page_name.clone(),
        plot_scale_type: layout.plot_scale_type,
        plot_origin_x: layout.plot_origin_x,
        plot_origin_y: layout.plot_origin_y,
        plot_window: [
            layout.plot_window_min_x,
            layout.plot_window_min_y,
            layout.plot_window_max_x,
            layout.plot_window_max_y,
        ],
        plot_view_name: layout.plot_view_name.clone(),
        plot_flags: layout.plot_flags,
    }
}

/// Collect the explicit `Unsupported` findings a source's plot-style fields
/// imply. Every field the source carries beyond the modelled record
/// (paper/rotation/type/scale ratio/margins/device/style/page-setup name) is
/// reported with its own stable code, so a lossy import never looks like a
/// silent success.
fn unsupported_plot_features(subject: &str, source: &PlotSource) -> Vec<UnsupportedPlotFeature> {
    let mut out = Vec::new();
    let style = source.plot_style_sheet.trim();
    if !style.is_empty() {
        out.push(UnsupportedPlotFeature {
            code: PLOT_STYLE_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} references plot style table '{style}'; \
                 CTB/STB colours and lineweights are not applied"
            ),
        });
    }
    let shade = acadrust::objects::ShadePlotMode::from_code(source.shade_plot_mode);
    if shade != acadrust::objects::ShadePlotMode::AsDisplayed {
        out.push(UnsupportedPlotFeature {
            code: SHADE_PLOT_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} requests shade plot mode {shade:?}; \
                 the plot path renders 2D linework only"
            ),
        });
    }
    // The record stores only a custom numerator:denominator ratio. A
    // scale-to-fit or standard-scale selection has no record field, so the
    // imported ratio stays as the file wrote it and the selection is reported.
    let custom_scale = acadrust::objects::ScaledType::CustomScale.to_code();
    if source.plot_scale_type != custom_scale {
        let kind = acadrust::objects::ScaledType::from_code(source.plot_scale_type);
        out.push(UnsupportedPlotFeature {
            code: PLOT_SCALE_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} requests plot scale type {kind:?} (DXF group 75 = {}); \
                 this build stores only the custom scale ratio (numerator:denominator), so the \
                 fit/standard-scale selection is not reproduced (the ratio is imported as stored)",
                source.plot_scale_type
            ),
        });
    }
    if source.plot_origin_x != 0.0 || source.plot_origin_y != 0.0 || source.plot_flags.plot_centered
    {
        out.push(UnsupportedPlotFeature {
            code: PLOT_OFFSET_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} stores a plot offset/centering (origin ({}, {}), \
                 centered {}); this build does not model the plot offset, so the sheet is still \
                 centred on the printable area",
                source.plot_origin_x, source.plot_origin_y, source.plot_flags.plot_centered
            ),
        });
    }
    if source.plot_window.iter().any(|value| *value != 0.0) {
        out.push(UnsupportedPlotFeature {
            code: PLOT_WINDOW_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} stores plot window bounds [{}, {}, {}, {}]; this build \
                 models only the plot-area kind, not the window rectangle",
                source.plot_window[0],
                source.plot_window[1],
                source.plot_window[2],
                source.plot_window[3]
            ),
        });
    }
    if !source.plot_view_name.trim().is_empty() {
        out.push(UnsupportedPlotFeature {
            code: PLOT_VIEW_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} names plot view '{}'; this build models only the \
                 plot-area kind, not the named view",
                source.plot_view_name
            ),
        });
    }
    // `plot_centered` has its own offset finding and `use_standard_scale` is
    // covered by the scale-type finding; the rest are reported together when
    // set. Runtime state flags (update_paper, zoom_to_paper_on_update,
    // initializing, prev_plot_init) and the model-type bit do not describe the
    // plotted result and are not reported.
    let flags = &source.plot_flags;
    let mut set_flags: Vec<&str> = Vec::new();
    if flags.plot_viewport_borders {
        set_flags.push("plot_viewport_borders");
    }
    if flags.show_plot_styles {
        set_flags.push("show_plot_styles");
    }
    if flags.plot_hidden {
        set_flags.push("plot_hidden");
    }
    if flags.plot_plot_styles {
        set_flags.push("plot_plot_styles");
    }
    if flags.scale_lineweights {
        set_flags.push("scale_lineweights");
    }
    if flags.print_lineweights {
        set_flags.push("print_lineweights");
    }
    if flags.draw_viewports_first {
        set_flags.push("draw_viewports_first");
    }
    if !set_flags.is_empty() || flags.unknown_bits != 0 {
        let mut parts: Vec<String> = set_flags.iter().map(|name| (*name).to_string()).collect();
        if flags.unknown_bits != 0 {
            parts.push(format!("unknown bits 0x{:X}", flags.unknown_bits));
        }
        let listed = parts.join(", ");
        out.push(UnsupportedPlotFeature {
            code: PLOT_FLAGS_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} sets plot flags this build does not model: {listed}; \
                 the flags are read but not applied"
            ),
        });
    }
    let page = source.page_setup_name.trim();
    if !page.is_empty() && cad_db::validate_page_setup_name(page).is_err() {
        out.push(UnsupportedPlotFeature {
            code: PAGE_SETUP_NAME_UNSUPPORTED_CODE,
            detail: format!(
                "{subject} carries page setup name {:?} that cannot be stored as a \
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
                    let source = source_from_plot_settings(settings);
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
                    let source = source_from_layout(object);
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
                let subject = format!("layout '{layout_name}'");
                let unsupported = unsupported_plot_features(&subject, &source);
                ImportedPlotSettings {
                    layout,
                    record,
                    unsupported,
                }
            })
        })
        .collect())
}

// ---- current plot style (`$CEPSNTYPE` / `$CEPSNID` / CPSNID / `$PSTYLEMODE`) ----

/// Stable diagnostic code: the header's current plot style names a dictionary
/// default (`$CEPSNTYPE` 2) or a placeholder handle (`$CEPSNTYPE` 3) that does
/// not resolve to an `ACAD_PLOTSTYLENAME` dictionary key; the importer fell
/// back to ByLayer (the upstream DWG writer's fallback for an unemitted
/// CPSNID).
pub(crate) const CURRENT_PLOT_STYLE_DANGLING_CODE: &str = "import.current_plot_style_dangling";

/// Stable diagnostic code: the header's `$CEPSNTYPE` is outside the four
/// modelled values (0 ByLayer, 1 ByBlock, 2 dictionary default, 3 handle), so
/// there is no faithful selection to store and the importer fell back to
/// ByLayer.
pub(crate) const CURRENT_PLOT_STYLE_UNSUPPORTED_CODE: &str =
    "import.current_plot_style_unsupported";

/// The document-level current plot style read from the header.
pub(crate) struct ImportedPlotStyle {
    pub(crate) plot_style: cad_db::DocumentPlotStyle,
    /// Findings for a selection that had to fall back to ByLayer.
    pub(crate) unsupported: Vec<UnsupportedPlotFeature>,
}

/// The `ACAD_PLOTSTYLENAME` dictionary handle: the header field when it names
/// an existing object, else the root named-objects dictionary's entry (the DXF
/// reader does not fill the header field from the OBJECTS section).
fn plotstyle_dictionary_handle(acad: &CadDocument) -> Option<acadrust::Handle> {
    let declared = acad.header.acad_plotstylename_dict_handle;
    if !declared.is_null() && acad.objects.contains_key(&declared) {
        return Some(declared);
    }
    acad.named_objects_dictionary()?
        .get("ACAD_PLOTSTYLENAME")
        .filter(|handle| acad.objects.contains_key(handle))
}

/// The key of the dictionary entry whose handle is `target`.
fn plotstyle_entry_name(
    acad: &CadDocument,
    dictionary: acadrust::Handle,
    target: acadrust::Handle,
) -> Option<String> {
    let entries = match acad.objects.get(&dictionary)? {
        ObjectType::DictionaryWithDefault(dict) => &dict.entries,
        ObjectType::Dictionary(dict) => &dict.entries,
        _ => return None,
    };
    entries
        .iter()
        .find(|(_, handle)| *handle == target)
        .map(|(name, _)| name.clone())
}

/// The name of the `ACAD_PLOTSTYLENAME` dictionary default (`$CEPSNTYPE` 2).
///
/// A `DictionaryWithDefault` names it through `default_handle`; a plain
/// `Dictionary` from another program is promoted by upstream with `Normal` as
/// the default, else its first entry (the same rule the writers apply).
fn plotstyle_default_name(acad: &CadDocument) -> Option<String> {
    let dictionary = plotstyle_dictionary_handle(acad)?;
    match acad.objects.get(&dictionary)? {
        ObjectType::DictionaryWithDefault(dict) => {
            let default = dict.default_handle;
            if default.is_null() {
                return None;
            }
            dict.entries
                .iter()
                .find(|(_, handle)| *handle == default)
                .map(|(name, _)| name.clone())
        }
        ObjectType::Dictionary(dict) => {
            let default = dict
                .get("Normal")
                .or_else(|| dict.entries.first().map(|(_, handle)| *handle))?;
            dict.entries
                .iter()
                .find(|(_, handle)| *handle == default)
                .map(|(name, _)| name.clone())
        }
        _ => None,
    }
}

/// Resolve a `$CEPSNID` placeholder handle to its `ACAD_PLOTSTYLENAME`
/// dictionary key.
///
/// The dictionary's entries are the authority (the handle points at a
/// placeholder owned by the dictionary). When the header field is unset the
/// placeholder's owner dictionary and then any dictionary holding the handle
/// are consulted; two dictionaries disagreeing about the name is ambiguous and
/// resolves to `None` rather than a guess.
fn resolve_plotstyle_name(acad: &CadDocument, handle: acadrust::Handle) -> Option<String> {
    if handle.is_null() {
        return None;
    }
    if let Some(dictionary) = plotstyle_dictionary_handle(acad) {
        if let Some(name) = plotstyle_entry_name(acad, dictionary, handle) {
            return Some(name);
        }
    }
    if let Some(ObjectType::PlaceHolder(placeholder)) = acad.objects.get(&handle) {
        if let Some(name) = plotstyle_entry_name(acad, placeholder.owner, handle) {
            return Some(name);
        }
    }
    let mut found: Option<String> = None;
    for object in acad.objects.values() {
        let entries = match object {
            ObjectType::Dictionary(dict) => &dict.entries,
            ObjectType::DictionaryWithDefault(dict) => &dict.entries,
            _ => continue,
        };
        for (name, entry) in entries {
            if *entry != handle {
                continue;
            }
            match &found {
                Some(existing) if existing != name => return None,
                _ => found = Some(name.clone()),
            }
        }
    }
    found
}

/// Read the drawing's current plot style from the header.
///
/// `$PSTYLEMODE` is mapped to [`cad_db::PlotStyleMode`] (upstream's
/// `plotstyle_mode` is `true` for color-dependent) and `$CEPSNTYPE` to the
/// current selection: 0 ByLayer, 1 ByBlock, 2 the dictionary default, 3 the
/// placeholder handle in `$CEPSNID` resolved to its dictionary key. A dangling
/// handle/default or an unknown type falls back to ByLayer with a stable
/// `import.current_plot_style_*` diagnostic instead of dropping the header
/// silently. The named plot style is only the selection: no CTB/STB pen table
/// is loaded or applied, so the layout plot-style-sheet diagnostic is
/// unchanged.
pub(crate) fn read_current_plot_style(acad: &CadDocument) -> ImportedPlotStyle {
    let mode = if acad.header.plotstyle_mode {
        cad_db::PlotStyleMode::ColorDependent
    } else {
        cad_db::PlotStyleMode::Named
    };
    let raw_type = acad.header.current_plotstyle_type;
    let mut unsupported = Vec::new();
    let current = match raw_type {
        0 => cad_db::CurrentPlotStyle::ByLayer,
        1 => cad_db::CurrentPlotStyle::ByBlock,
        2 => match plotstyle_default_name(acad) {
            Some(name) => cad_db::CurrentPlotStyle::DictionaryDefault { name },
            None => {
                unsupported.push(UnsupportedPlotFeature {
                    code: CURRENT_PLOT_STYLE_DANGLING_CODE,
                    detail: "the drawing's current plot style ($CEPSNTYPE 2) names the \
                             ACAD_PLOTSTYLENAME dictionary default, but no default entry could \
                             be resolved; fell back to ByLayer"
                        .into(),
                });
                cad_db::CurrentPlotStyle::ByLayer
            }
        },
        3 => match resolve_plotstyle_name(acad, acad.header.current_plotstyle_handle) {
            Some(name) => cad_db::CurrentPlotStyle::Named { name },
            None => {
                unsupported.push(UnsupportedPlotFeature {
                    code: CURRENT_PLOT_STYLE_DANGLING_CODE,
                    detail: format!(
                        "the drawing's current plot style ($CEPSNTYPE 3) references handle \
                         0x{:X}, which is not an ACAD_PLOTSTYLENAME dictionary entry; fell back \
                         to ByLayer",
                        acad.header.current_plotstyle_handle.value()
                    ),
                });
                cad_db::CurrentPlotStyle::ByLayer
            }
        },
        other => {
            unsupported.push(UnsupportedPlotFeature {
                code: CURRENT_PLOT_STYLE_UNSUPPORTED_CODE,
                detail: format!(
                    "the drawing's current plot style type $CEPSNTYPE {other} is not one of \
                     0 ByLayer, 1 ByBlock, 2 dictionary default or 3 handle; fell back to ByLayer"
                ),
            });
            cad_db::CurrentPlotStyle::ByLayer
        }
    };
    let plot_style = cad_db::DocumentPlotStyle { mode, current };
    if let Err(error) = plot_style.validate() {
        unsupported.push(UnsupportedPlotFeature {
            code: CURRENT_PLOT_STYLE_UNSUPPORTED_CODE,
            detail: format!(
                "the drawing's resolved current plot style cannot be stored ({error}); fell \
                 back to ByLayer"
            ),
        });
        return ImportedPlotStyle {
            plot_style: cad_db::DocumentPlotStyle {
                mode,
                current: cad_db::CurrentPlotStyle::ByLayer,
            },
            unsupported,
        };
    }
    ImportedPlotStyle {
        plot_style,
        unsupported,
    }
}
