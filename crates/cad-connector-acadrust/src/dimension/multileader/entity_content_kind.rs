#![allow(unused_imports, unused_macros)]
use super::*;

/// The domain content kind of a source entity `172` value.
///
/// `LeaderContentType::None` is what acadrust 0.6.8's reader reports for **both**
/// `172 = 0` and `172 = 3` (see the module docs); the tolerance kind is recovered
/// from the style record and the text payload instead of guessing here.
pub(crate) fn entity_content_kind(
    content: acadrust::entities::LeaderContentType,
) -> Option<MLeaderContentKind> {
    match content {
        acadrust::entities::LeaderContentType::None => None,
        acadrust::entities::LeaderContentType::Block => Some(MLeaderContentKind::Block),
        acadrust::entities::LeaderContentType::MText => Some(MLeaderContentKind::Text),
        acadrust::entities::LeaderContentType::Tolerance => Some(MLeaderContentKind::Tolerance),
    }
}
/// The domain content kind of a source **style** `170` value.
pub(crate) fn style_content_kind(
    content: acadrust::objects::LeaderContentType,
) -> MLeaderContentKind {
    match content {
        acadrust::objects::LeaderContentType::None => MLeaderContentKind::None,
        acadrust::objects::LeaderContentType::Block => MLeaderContentKind::Block,
        acadrust::objects::LeaderContentType::MText => MLeaderContentKind::Text,
        acadrust::objects::LeaderContentType::Tolerance => MLeaderContentKind::Tolerance,
    }
}
/// The effective style object, if the entity references a resolvable
/// `MultiLeaderStyle` object.
pub(crate) fn style_object<'a>(
    acad: &'a acadrust::CadDocument,
    ml: &acadrust::entities::MultiLeader,
) -> Option<&'a acadrust::objects::MultiLeaderStyle> {
    // MLEADER styles live in the document's object map, not a typed table.
    let handle = ml.style_handle?;
    if handle.is_null() {
        return None;
    }
    match acad.objects.get(&handle) {
        Some(acadrust::objects::ObjectType::MultiLeaderStyle(style)) => Some(style),
        _ => None,
    }
}
/// The domain path-type mirror of the acadrust entity enum.
pub(crate) fn domain_path_type(path_type: AcadPathType) -> MLeaderPathType {
    match path_type {
        AcadPathType::Invisible => MLeaderPathType::Invisible,
        AcadPathType::StraightLineSegments => MLeaderPathType::StraightLineSegments,
        AcadPathType::Spline => MLeaderPathType::Spline,
    }
}
/// A source colour as the domain's raw CCR/CMC pair.
pub(crate) fn domain_color(color: acadrust::types::Color) -> MLeaderColor {
    MLeaderColor {
        index: color.index(),
        true_color: color.to_true_color_value(),
    }
}
/// A non-null source handle as its raw value.
pub(crate) fn handle_value(handle: Option<acadrust::types::Handle>) -> Option<u64> {
    handle
        .filter(|handle| !handle.is_null())
        .map(|handle| handle.value())
}
/// Map source break pairs into the domain's verbatim record.
pub(crate) fn domain_breaks(points: &[acadrust::entities::StartEndPointPair]) -> Vec<MLeaderBreak> {
    points
        .iter()
        .map(|pair| MLeaderBreak {
            start: p3(pair.start_point),
            end: p3(pair.end_point),
        })
        .collect()
}
/// Background-fill parameters, when the source carried any non-default value.
///
/// The `reserved` partition rule forbids synthesised entries, so an entirely
/// default background is reported as absent. acadrust's defaults are
/// indistinguishable from a source that set the same values.
pub(crate) fn background_params(
    context: &acadrust::entities::MultiLeaderAnnotContext,
) -> Option<MLeaderBackground> {
    let defaults = acadrust::entities::MultiLeaderAnnotContext::new();
    let touched = context.background_fill_enabled
        || context.background_mask_fill_on
        || context.background_fill_color != defaults.background_fill_color
        || context.background_scale_factor != defaults.background_scale_factor
        || context.background_transparency != defaults.background_transparency;
    touched.then(|| MLeaderBackground {
        fill_enabled: context.background_fill_enabled,
        mask_fill_on: context.background_mask_fill_on,
        fill_color: domain_color(context.background_fill_color),
        scale_factor: context.background_scale_factor,
        transparency: context.background_transparency,
    })
}
/// Column-layout parameters, when the source carried any non-default value.
pub(crate) fn column_params(
    context: &acadrust::entities::MultiLeaderAnnotContext,
) -> Option<MLeaderColumns> {
    let touched = context.column_type != 0
        || context.column_width != 0.0
        || context.column_gutter != 0.0
        || context.column_flow_reversed
        || !context.column_sizes.is_empty();
    touched.then(|| MLeaderColumns {
        column_type: context.column_type,
        width: context.column_width,
        gutter: context.column_gutter,
        flow_reversed: context.column_flow_reversed,
        sizes: context.column_sizes.clone(),
    })
}
/// Named deviation reused verbatim from the pre-P7b `Compound` path: a custom
/// arrowhead block is not expanded.
pub(crate) const CUSTOM_ARROWHEAD_REASON: &str =
    "custom multileader arrowhead blocks are not expanded";
/// The variant path's named deviations for custom arrowhead blocks.
///
/// The source carries a custom arrowhead block handle at two levels: the
/// entity-level handle (entity-tail `342`) and the per-line handles (`341`).
/// The display honours neither as a block — it always draws the built-in
/// arrowhead mesh — but only the per-line handles reach the model
/// ([`MLeaderLine::arrowhead_handle`]). The entity-level handle has no model
/// home yet, and the pre-P7b `Compound` path named exactly that loss, so the
/// variant reports it too instead of dropping it silently. When per-line
/// handles disagree with the entity-level one, both are named rather than
/// silently picking one.
pub(crate) fn custom_arrowhead_reasons(ml: &acadrust::entities::MultiLeader) -> Vec<String> {
    let Some(entity_handle) = handle_value(ml.arrowhead_handle) else {
        return Vec::new();
    };
    let mut line_handles: Vec<u64> = ml
        .context
        .leader_roots
        .iter()
        .flat_map(|root| root.lines.iter())
        .filter_map(|line| handle_value(line.arrowhead_handle))
        .collect();
    line_handles.sort_unstable();
    line_handles.dedup();

    let mut reasons = vec![format!(
        "{CUSTOM_ARROWHEAD_REASON}: the entity-level arrowhead block handle {entity_handle:X} \
         (entity-tail 342) is not modelled, so the built-in default arrowhead is rendered \
         instead"
    )];
    let disagreeing: Vec<u64> = line_handles
        .into_iter()
        .filter(|handle| *handle != entity_handle)
        .collect();
    if !disagreeing.is_empty() {
        let listed = disagreeing
            .iter()
            .map(|handle| format!("{handle:X}"))
            .collect::<Vec<_>>()
            .join(", ");
        reasons.push(format!(
            "entity-level arrowhead block handle {entity_handle:X} and per-line arrowhead block \
             handle(s) {listed} disagree; the per-line handles are preserved verbatim and the \
             entity-level handle is not modelled, so the built-in default arrowhead is rendered"
        ));
    }
    reasons
}
