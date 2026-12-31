/// Write the header variables into a freshly hydrated database.
///
/// Called after `DrawingDatabaseBuilder::finish` (the database is not shared
/// yet), but the revision-tagged bounds memo is still cleared: a caller can
/// compute bounds, apply variables through a database it kept alive, and would
/// otherwise serve an extent tagged with the same revision.
pub(crate) fn apply_to(
    db: &mut DrawingDatabase,
    value: &serde_json::Value,
) -> Result<(), SnapshotError> {
    let mut reader = Reader::new(value, ROOT)?;
    let linetype_scale = reader.f64("linetype_scale")?;
    let point_display_mode = reader.i16("point_display_mode")?;
    let point_display_size = reader.f64("point_display_size")?;
    let insertion_base = reader.opt_point3("insertion_base")?;
    let limits_min = reader.opt_f64x2("limits_min")?;
    let limits_max = reader.opt_f64x2("limits_max")?;
    let code_page = reader.opt_string("code_page")?;
    let active = reader.take_active_annotation_scale("active_annotation_scale", db)?;
    let metadata = reader.take_document_metadata("metadata")?;
    let units_display = reader.take_units_display("units_display")?;
    let layer_pmode = reader.take_bool_or("layer_pmode", true)?;
    let max_act_viewports = match reader.opt_integer_if_present("maxactvp")? {
        None => crate::DEFAULT_MAX_ACT_VIEWPORTS,
        Some(raw) => {
            let value = u16::try_from(raw).ok().filter(|value| {
                (crate::MIN_MAX_ACT_VIEWPORTS..=crate::MAX_MAX_ACT_VIEWPORTS).contains(value)
            });
            value.ok_or_else(|| {
                SnapshotError::invalid(format!(
                    "{ROOT} maxactvp: {raw} is outside the accepted range {}..={}",
                    crate::MIN_MAX_ACT_VIEWPORTS,
                    crate::MAX_MAX_ACT_VIEWPORTS
                ))
            })?
        }
    };
    let document_times = reader.take_document_times("document_times")?;
    let file_settings = reader.take_file_settings("file_settings")?;
    let named_ucs = reader.take_named_ucs("named_ucs")?;
    let multiline_styles = reader.take_multiline_styles("multiline_styles")?;
    let layer_states = reader.take_layer_states("layer_states")?;
    let page_setups = reader.take_page_setups("page_setups")?;
    let plot_style = reader.take_plot_style("plot_style")?;
    reader.finish()?;

    db.linetype_scale = linetype_scale;
    db.point_display_mode = point_display_mode;
    db.point_display_size = point_display_size;
    db.insertion_base = insertion_base;
    db.limits_min = limits_min;
    db.limits_max = limits_max;
    db.code_page = code_page;
    db.active_annotation_scale = active;
    db.document_metadata = metadata;
    db.units_display = units_display;
    db.layer_pmode = layer_pmode;
    db.max_act_viewports = max_act_viewports;
    db.document_times = document_times;
    db.file_settings = file_settings;
    db.named_ucs = named_ucs;
    db.multiline_styles = multiline_styles;
    db.layer_states = layer_states;
    db.page_setups = page_setups;
    db.plot_style = plot_style;

    // `DrawingDatabase::invalidate_bounds_cache` is `pub(super)` to the
    // `drawing` module, so a sibling module cannot call it. Replacing the memo
    // with the default is the same effect (`revision` and `bounds` both cleared)
    // and does not need access to the private field.
    *db.bounds_cache
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Default::default();
    Ok(())
}
pub(crate) const ROOT: &str = "document.json variables";
/// A strict reader for one header-variable object.
pub(crate) struct Reader {
    pub(crate) map: Map<String, Value>,
    pub(crate) context: String,
}
