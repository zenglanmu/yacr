#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether `name` resolves to a layer of the drawing (exact, else any
/// case-insensitive match).
pub(crate) fn name_is_a_layer(drawing: &DrawingDatabase, name: &str) -> bool {
    drawing.layer_id_by_name(name).is_some()
        || drawing
            .layers()
            .any(|layer| layer.name.eq_ignore_ascii_case(name))
}
/// Resolve one `VPLAYER` layer name with the `vplayer.*` refusal namespace.
///
/// The lookup rule is `LAYVPI`'s (`app_layout_names::resolve_layer_name`): exact
/// name first, then a unique ASCII case-insensitive match. It is restated here
/// only because that helper carries `layvpi.*` in its messages; the rule itself
/// is not duplicated by intent.
pub(crate) fn resolve_vplayer_layer(drawing: &DrawingDatabase, name: &str) -> CadResult<LayerId> {
    if let Some(id) = drawing.layer_id_by_name(name) {
        return Ok(id);
    }
    let matches: Vec<LayerId> = drawing
        .layers()
        .filter(|layer| layer.name.eq_ignore_ascii_case(name))
        .map(|layer| layer.id)
        .collect();
    match matches.as_slice() {
        [id] => Ok(*id),
        [] => Err(CadError::InvalidInput(format!(
            "vplayer.unknown_layer: no layer named {:?}",
            name
        ))),
        _ => Err(CadError::InvalidInput(format!(
            "vplayer.ambiguous_layer: more than one layer matches {:?} case-insensitively",
            name
        ))),
    }
}
