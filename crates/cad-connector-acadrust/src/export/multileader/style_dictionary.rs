#![allow(unused_imports, unused_macros)]
use super::*;

/// The ACAD_MLEADERSTYLE dictionary handle.
pub(crate) fn style_dictionary(doc: &CadDocument) -> Option<Handle> {
    let root = doc.header.named_objects_dict_handle;
    match doc.objects.get(&root) {
        Some(ObjectType::Dictionary(dictionary)) => dictionary
            .entries
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("ACAD_MLEADERSTYLE"))
            .map(|(_, handle)| *handle),
        _ => None,
    }
}
/// The handle of the style object already carrying `name`, if any.
pub(crate) fn existing_style_handle(doc: &CadDocument, name: &str) -> Option<Handle> {
    doc.objects
        .iter()
        .find_map(|(handle, object)| match object {
            ObjectType::MultiLeaderStyle(style) if style.name.eq_ignore_ascii_case(name) => {
                Some(*handle)
            }
            _ => None,
        })
}
/// Write (or update) the `MLEADERSTYLE` record for `style_name` and return its
/// handle plus the deviations this entity contributes.
///
/// One record per distinct name (ADR 0019 D). When two entities share a name
/// with different snapshots the **first** one wins and the second is reported:
/// with the mask verbatim, its masked-out fields re-resolve to the first
/// snapshot on load.
pub(crate) fn ensure_style_record(
    doc: &mut CadDocument,
    acc: &mut ExportAccumulator,
    style_name: &str,
    geometry: &MultiLeaderGeometry,
    text_style_handle: Handle,
) -> (Handle, Vec<String>) {
    let key = style_name.to_ascii_lowercase();
    if let Some((_, first_values)) = acc.mleader_styles.get(&key) {
        let mut reasons = Vec::new();
        if first_values != geometry.style() {
            reasons.push(format!(
                "MLEADERSTYLE record '{style_name}' was written from the first entity's \
                 snapshot; this entity's style values differ, so the fields its 90 mask does \
                 not override re-resolve to the first snapshot on reload"
            ));
        }
        let handle = existing_style_handle(doc, style_name).unwrap_or(Handle::NULL);
        return (handle, reasons);
    }

    let record = style_record(style_name, geometry, text_style_handle);
    let mut reasons = Vec::new();

    let handle = match existing_style_handle(doc, style_name) {
        Some(handle) => {
            // The document already carries this style (the initial `Standard`
            // object): keep its identity and replace only the values, so the
            // name still has exactly one record.
            let owner = doc
                .objects
                .get(&handle)
                .and_then(|object| match object {
                    ObjectType::MultiLeaderStyle(style) => Some(style.owner_handle),
                    _ => None,
                })
                .or_else(|| style_dictionary(doc))
                .unwrap_or(Handle::NULL);
            let mut record = record;
            record.handle = handle;
            record.owner_handle = owner;
            doc.objects
                .insert(handle, ObjectType::MultiLeaderStyle(record));
            handle
        }
        None => {
            let handle = doc.allocate_handle();
            let mut record = record;
            record.handle = handle;
            match style_dictionary(doc) {
                Some(owner) => {
                    record.owner_handle = owner;
                    if let Some(ObjectType::Dictionary(dictionary)) = doc.objects.get_mut(&owner) {
                        dictionary.add_entry(style_name.to_string(), handle);
                    }
                }
                None => {
                    reasons.push(
                        "the ACAD_MLEADERSTYLE dictionary is missing; the style record is written \
                         with a null owner"
                            .into(),
                    );
                }
            }
            doc.objects
                .insert(handle, ObjectType::MultiLeaderStyle(record));
            handle
        }
    };

    acc.mleader_styles
        .insert(key, (style_name.to_string(), geometry.style().clone()));
    (handle, reasons)
}
/// Build the `MLEADERSTYLE` object from the resolved snapshot.
///
/// Values that the entity also writes are derived from the same placeholders as
/// the entity, so a mask-unset field re-resolves to the value the entity shows.
pub(crate) fn style_record(
    name: &str,
    geometry: &MultiLeaderGeometry,
    text_style_handle: Handle,
) -> MultiLeaderStyle {
    let style = geometry.style();
    let text = geometry.text();
    let mut record = MultiLeaderStyle::new(name);
    record.path_type = style_path_type(style.path_type);
    // `91`/`340`/`92` are the style's own colour/linetype/lineweight, which the
    // model does not carry; the entity writes the same defaults.
    record.line_color = Color::ByBlock;
    record.line_type_handle = None;
    record.line_weight = LineWeight::ByLayer;
    record.enable_landing = style.enable_landing;
    record.enable_dogleg = style.enable_dogleg;
    record.landing_distance = style.landing_distance;
    record.landing_gap = style.landing_gap;
    record.arrowhead_size = style.arrowhead_size;
    record.content_type = style_content_type(geometry.content());
    record.text_style_handle = Some(text_style_handle);
    record.text_left_attachment = StyleTextAttachment::from(text.left_attachment);
    record.text_right_attachment = UNMODELLED_STYLE_RIGHT_ATTACHMENT;
    // Style `175`: the same effective mode the entity writes as `174`, so a
    // mask-unset field re-resolves to the value the entity shows.
    record.text_angle_type = style_text_angle(style.text_angle_type);
    record.text_alignment = StyleTextAlignment::Left;
    record.text_color = Color::ByBlock;
    // The effective text height the entity shows (CONTEXT_DATA 41) wins over the
    // snapshot field so the record and the entity never disagree when the mask
    // leaves TEXT_HEIGHT to the style.
    record.text_height = text.height;
    // The style's 142 scale is not in the snapshot (only the entity's tail `45`
    // is); leave the acadrust default rather than invent a second value.
    record.scale_factor = 1.0;
    record
}
/// The entity `172` code of a content kind (`0` none, `1` block, `2` MText,
/// `3` tolerance).
///
/// The writer emits the code verbatim, including `3`: acadrust's writer has no
/// opinion about it, so a tolerance leader is a real `172 = 3` record. Its
/// **reader** is the narrow end (see [`REASON_TOLERANCE_READER`]).
pub(crate) fn content_type(content: &MLeaderContent) -> acadrust::entities::LeaderContentType {
    match content.kind() {
        MLeaderContentKind::None => acadrust::entities::LeaderContentType::None,
        MLeaderContentKind::Block => acadrust::entities::LeaderContentType::Block,
        MLeaderContentKind::Text => acadrust::entities::LeaderContentType::MText,
        MLeaderContentKind::Tolerance => acadrust::entities::LeaderContentType::Tolerance,
    }
}
/// The style `170` code of a content kind — the same value, in the style
/// record's own enum.
pub(crate) fn style_content_type(content: &MLeaderContent) -> StyleContentType {
    match content.kind() {
        MLeaderContentKind::None => StyleContentType::None,
        MLeaderContentKind::Block => StyleContentType::Block,
        MLeaderContentKind::Text => StyleContentType::MText,
        MLeaderContentKind::Tolerance => StyleContentType::Tolerance,
    }
}
pub(crate) fn acad_path_type(path_type: MLeaderPathType) -> AcadPathType {
    match path_type {
        MLeaderPathType::Invisible => AcadPathType::Invisible,
        MLeaderPathType::StraightLineSegments => AcadPathType::StraightLineSegments,
        MLeaderPathType::Spline => AcadPathType::Spline,
    }
}
pub(crate) fn style_path_type(path_type: MLeaderPathType) -> StylePathType {
    match path_type {
        MLeaderPathType::Invisible => StylePathType::Invisible,
        MLeaderPathType::StraightLineSegments => StylePathType::StraightLineSegments,
        MLeaderPathType::Spline => StylePathType::Spline,
    }
}
/// The entity mirror of the text angle type (`174`).
pub(crate) fn acad_text_angle(angle: MLeaderTextAngle) -> AcadTextAngle {
    match angle {
        MLeaderTextAngle::ParallelToLastLeaderLine => AcadTextAngle::ParallelToLastLeaderLine,
        MLeaderTextAngle::Horizontal => AcadTextAngle::Horizontal,
        MLeaderTextAngle::Optimized => AcadTextAngle::Optimized,
    }
}
/// The style mirror of the text angle type (`175`).
pub(crate) fn style_text_angle(angle: MLeaderTextAngle) -> StyleTextAngle {
    match angle {
        MLeaderTextAngle::ParallelToLastLeaderLine => StyleTextAngle::ParallelToLastLeaderLine,
        MLeaderTextAngle::Horizontal => StyleTextAngle::Horizontal,
        MLeaderTextAngle::Optimized => StyleTextAngle::Optimized,
    }
}
pub(crate) fn attachment_direction(value: i16) -> TextAttachmentDirectionType {
    TextAttachmentDirectionType::from(value)
}
/// The raw `reserved` colour as an acadrust colour.
pub(crate) fn acad_color(color: &MLeaderColor) -> Color {
    if let Some(rgb) = color.true_color {
        Color::from_true_color_value(rgb)
    } else if let Some(index) = color.index {
        Color::from_index(index as i16)
    } else {
        Color::ByBlock
    }
}
pub(crate) fn reserved_root(
    geometry: &MultiLeaderGeometry,
    root_index: usize,
) -> Option<&MLeaderRootExtras> {
    geometry
        .reserved()
        .roots
        .iter()
        .find(|extras| extras.root_index == root_index)
}
pub(crate) fn has_breaks(geometry: &MultiLeaderGeometry) -> bool {
    let reserved = geometry.reserved();
    reserved.roots.iter().any(|root| !root.breaks.is_empty())
        || reserved
            .lines
            .iter()
            .any(|line| !line.breaks.is_empty() || !line.legacy_breaks.is_empty())
}
pub(crate) fn pair(points: &MLeaderBreak) -> StartEndPointPair {
    StartEndPointPair::new(v3(points.start), v3(points.end))
}
/// The plane's normal: the text normal is not stored, so it is derived from the
/// frame axes rather than written as a contradictory `+Z`.
pub(crate) fn plane_normal(plane: &PlaneFrame) -> Vector3 {
    let normal = Vector3::new(
        plane.u.y * plane.v.z - plane.u.z * plane.v.y,
        plane.u.z * plane.v.x - plane.u.x * plane.v.z,
        plane.u.x * plane.v.y - plane.u.y * plane.v.x,
    );
    if normal.length() > 1e-12 {
        normal.normalize()
    } else {
        Vector3::UNIT_Z
    }
}
/// The in-plane text direction for a rotation angle (`u cos + v sin`).
pub(crate) fn text_direction(plane: &PlaneFrame, rotation: f64) -> Vector3 {
    let (sin, cos) = rotation.sin_cos();
    let direction = Vector3::new(
        plane.u.x * cos + plane.v.x * sin,
        plane.u.y * cos + plane.v.y * sin,
        plane.u.z * cos + plane.v.z * sin,
    );
    if direction.length() > 1e-12 {
        direction.normalize()
    } else {
        Vector3::UNIT_X
    }
}
/// Build `CONTEXT_DATA` from the definition (decision E).
pub(crate) fn build_context(
    geometry: &MultiLeaderGeometry,
    style: &MLeaderStyleValues,
    text: &MLeaderText,
    text_style_handle: Handle,
) -> MultiLeaderAnnotContext {
    let plane = geometry.plane();
    let mut context = MultiLeaderAnnotContext::new();
    context.scale_factor = style.scale_factor;
    context.content_base_point = v3(text.location);
    context.text_height = text.height;
    context.arrowhead_size = style.arrowhead_size;
    context.landing_gap = style.landing_gap;
    context.text_left_attachment = TextAttachmentType::from(text.left_attachment);
    context.text_right_attachment = UNMODELLED_RIGHT_ATTACHMENT;
    context.text_alignment = acadrust::entities::TextAlignmentType::Left;
    let content = geometry.content();
    // The text fields carry the annotation string of **both** text-bearing kinds:
    // DXF has no separate tolerance payload, so a tolerance leader stores its
    // frame string (and cell height) in exactly the MText fields, with entity
    // `172 = 3` naming how to draw it.
    context.has_text_contents = matches!(
        content.kind(),
        MLeaderContentKind::Text | MLeaderContentKind::Tolerance
    );
    context.text_string = match content.tolerance() {
        Some(tolerance) => tolerance.text.clone(),
        None => text.string.clone(),
    };
    context.text_normal = plane_normal(&plane);
    context.text_location = v3(text.location);
    context.text_direction = text_direction(&plane, text.rotation);
    context.text_rotation = text.rotation;
    context.text_width = text.width;
    // Line spacing and the background/column block are not modelled beyond the
    // preserved `reserved` data; the defaults are written when the source had
    // none, so a reload sees the same values.
    context.line_spacing_factor = 1.0;
    context.line_spacing_style = acadrust::entities::LineSpacingStyle::AtLeast;
    context.text_color = Color::ByBlock;
    context.text_attachment_point = TextAttachmentPointType::from(text.attachment_point);
    context.text_flow_direction = UNMODELLED_FLOW_DIRECTION;
    context.text_top_attachment = TextAttachmentType::CenterOfText;
    context.text_bottom_attachment = TextAttachmentType::CenterOfText;
    context.text_style_handle = Some(text_style_handle);
    if let Some(background) = &geometry.reserved().background {
        context.background_fill_enabled = background.fill_enabled;
        context.background_mask_fill_on = background.mask_fill_on;
        context.background_fill_color = acad_color(&background.fill_color);
        context.background_scale_factor = background.scale_factor;
        context.background_transparency = background.transparency;
    }
    if let Some(columns) = &geometry.reserved().columns {
        context.column_type = columns.column_type;
        context.column_width = columns.width;
        context.column_gutter = columns.gutter;
        context.column_flow_reversed = columns.flow_reversed;
        context.column_sizes = columns.sizes.clone();
    }
    if let Some(block) = content.block() {
        // `block_content_handle` is filled by the caller (it allocates the
        // BLOCK_RECORD first); the placement groups are the model's own values.
        context.has_block_contents = true;
        context.block_content_location = v3(block.location);
        context.block_content_scale = v3(block.scale);
        context.block_rotation = block.rotation;
        context.block_content_color = Color::ByBlock;
        context.block_connection_type =
            acadrust::entities::BlockContentConnectionType::from(block.connection);
        context.content_base_point = v3(block.location);
    }
    context.base_point = v3(plane.origin);
    context.base_direction = v3(plane.u);
    context.base_vertical = v3(plane.v);
    context.normal_reversed = plane.normal_reversed;
    context
}
/// Build the `LEADER{}` roots and their `LEADER_LINE{}` members.
///
/// Vertices are written one by one, the per-line override word and arrowhead
/// fields are the model's own values, and unmodelled root/line data comes from
/// the verbatim `reserved` bag (each source group is written once). Break pairs
/// stored as complete records are written through `break_infos`; the legacy
/// `break_points` mirror is only written when no complete record exists, so the
/// same pair is never written twice — the writer derives `segment_index` and
/// `break_info_count` from what it writes.
pub(crate) fn build_roots(geometry: &MultiLeaderGeometry) -> Vec<AcadLeaderRoot> {
    let reserved = geometry.reserved();
    let mut roots = Vec::with_capacity(geometry.roots().len());
    for (root_index, root) in geometry.roots().iter().enumerate() {
        let extras = reserved_root(geometry, root_index);
        let mut leader = AcadLeaderRoot::new(root.leader_index);
        leader.content_valid = extras.map(|extras| extras.content_valid).unwrap_or(true);
        leader.unknown = extras.map(|extras| extras.unknown).unwrap_or(true);
        leader.connection_point = v3(root.landing_point);
        leader.direction = v3(root.dogleg_vector);
        leader.landing_distance = root.dogleg_length;
        leader.text_attachment_direction = extras
            .map(|extras| attachment_direction(extras.text_attachment_direction))
            .unwrap_or(TextAttachmentDirectionType::Horizontal);
        leader.break_points = extras
            .map(|extras| extras.breaks.iter().map(pair).collect())
            .unwrap_or_default();

        for (line_index, line) in geometry
            .lines()
            .iter()
            .enumerate()
            .filter(|(_, line)| line.root_index == root_index)
        {
            let line_extras = reserved
                .lines
                .iter()
                .find(|extras| extras.root_index == root_index && extras.line_index == line_index);
            let points = line.points.iter().map(|point| v3(*point)).collect();
            let mut written = AcadLeaderLine::from_points(line.index, points);
            written.path_type = acad_path_type(line.path_type);
            written.override_flags =
                acadrust::entities::LeaderLinePropertyOverrideFlags::from_bits_retain(
                    line.override_flags,
                );
            written.arrowhead_size = line.arrowhead_size;
            written.arrowhead_handle = line.arrowhead_handle.map(Handle::from);
            if let Some(extras) = line_extras {
                written.segment_index = extras.segment_index;
                written.break_info_count = extras.break_info_count;
                written.break_infos = extras
                    .breaks
                    .iter()
                    .map(|record| LeaderLineBreakInfo {
                        segment_index: record.segment_index,
                        break_points: record.points.iter().map(pair).collect(),
                    })
                    .collect();
                written.break_points = extras.legacy_breaks.iter().map(pair).collect();
                written.line_color = acad_color(&extras.line_color);
                written.line_type_handle = extras.line_type_handle.map(Handle::from);
                written.line_weight = LineWeight::from_value(extras.line_weight);
            }
            leader.lines.push(written);
        }
        roots.push(leader);
    }
    roots
}
