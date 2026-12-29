
/// Merge a saved layer attribute row into the current row according to the
/// restore-property `mask`.
///
/// Only the documented bits this build models are applied; unchecked fields
/// keep their current value. `xref_dependent` has no mask bit and the
/// current-viewport visibility bit is not captured by a layer state, so neither
/// is ever rewritten from the snapshot; unknown bits have no effect.
fn merge_restored_layer_attributes(
    current: &LayerAttributes,
    saved: &LayerAttributes,
    mask: i32,
) -> LayerAttributes {
    let mut merged = current.clone();
    if mask & cad_db::LAYER_STATE_MASK_ON_OFF != 0 {
        merged.off = saved.off;
    }
    if mask & cad_db::LAYER_STATE_MASK_FROZEN != 0 {
        merged.frozen = saved.frozen;
    }
    if mask & cad_db::LAYER_STATE_MASK_LOCKED != 0 {
        merged.locked = saved.locked;
    }
    if mask & cad_db::LAYER_STATE_MASK_PLOT != 0 {
        merged.plottable = saved.plottable;
    }
    if mask & cad_db::LAYER_STATE_MASK_NEW_VIEWPORT != 0 {
        merged.frozen_in_new_viewport = saved.frozen_in_new_viewport;
    }
    if mask & cad_db::LAYER_STATE_MASK_COLOR != 0 {
        merged.color = saved.color.clone();
    }
    if mask & cad_db::LAYER_STATE_MASK_LINETYPE != 0 {
        merged.linetype = saved.linetype.clone();
    }
    if mask & cad_db::LAYER_STATE_MASK_LINEWEIGHT != 0 {
        merged.lineweight = saved.lineweight;
    }
    if mask & cad_db::LAYER_STATE_MASK_PLOT_STYLE != 0 {
        merged.plot_style = saved.plot_style.clone();
    }
    if mask & cad_db::LAYER_STATE_MASK_TRANSPARENCY != 0 {
        merged.opacity = saved.opacity;
    }
    merged
}
