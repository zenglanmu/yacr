#![allow(unused_imports, unused_macros)]
use super::*;
use acadrust::objects::{BlockContentConnectionType as StyleBlockConnection, Dictionary};
use cad_db::{DrawingDatabase, MLeaderStyle as DbMLeaderStyle};
use crate::export::report::{ExportDiagnostic, ExportOutcome, ExportReport};
use crate::export::tables::lineweight_code;

/// Write every stored `MLEADERSTYLE` row as a real `MLEADERSTYLE` object in the
/// `ACAD_MLEADERSTYLE` dictionary — including rows no MULTILEADER references, so
/// a style created by `MLEADERSTYLE NEW` or edited by `MLEADERSTYLE MODIFY`
/// survives SAVE → OPEN.
///
/// An entity later updates only the creation-read values of the record it
/// names ([`ensure_style_record`]); the extended columns written here stay
/// untouched. Unresolved block/linetype/text-style references are reported with
/// stable `export.mleader_style_*` codes and fall back to the declared default,
/// never written as a dangling handle.
pub(crate) fn write_mleader_styles(
    doc: &mut CadDocument,
    database: &DrawingDatabase,
    report: &mut ExportReport,
) {
    let styles: Vec<DbMLeaderStyle> = database.mleader_styles().cloned().collect();
    if styles.is_empty() {
        return;
    }
    ensure_classes(doc);
    let dictionary = ensure_style_dictionary(doc);
    for style in styles {
        let name = style.name.trim().to_string();
        if name.is_empty() {
            continue;
        }
        let font = database
            .style_by_name(style.text_style_name.trim())
            .and_then(|text| text.resource_keys.first().map(String::as_str));
        let (text_style, reasons) = ensure_text_style(doc, &style.text_style_name, font);
        let text_style_handle = ensure_style_handle(doc, &text_style);
        for reason in reasons {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.mleader_style_text_style".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "multileader style '{name}': {reason}; group 342 names '{text_style}'"
                ),
            });
        }
        let handle = match existing_style_handle(doc, &name) {
            Some(handle) => handle,
            None => {
                let handle = doc.allocate_handle();
                if let Some(ObjectType::Dictionary(dict)) = doc.objects.get_mut(&dictionary) {
                    dict.add_entry(name.clone(), handle);
                }
                handle
            }
        };
        let mut record = mleader_style_record(doc, &style, text_style_handle, report);
        record.handle = handle;
        record.owner_handle = dictionary;
        doc.objects
            .insert(handle, ObjectType::MultiLeaderStyle(record));
    }
}

/// The `ACAD_MLEADERSTYLE` dictionary handle, created under the named-objects
/// root when the document has none.
fn ensure_style_dictionary(doc: &mut CadDocument) -> Handle {
    if let Some(handle) = style_dictionary(doc) {
        return handle;
    }
    let root = doc.header.named_objects_dict_handle;
    let handle = doc.allocate_handle();
    let mut dict = Dictionary::new();
    dict.handle = handle;
    dict.owner = root;
    doc.objects.insert(handle, ObjectType::Dictionary(dict));
    if let Some(ObjectType::Dictionary(root_dict)) = doc.objects.get_mut(&root) {
        root_dict.add_entry("ACAD_MLEADERSTYLE", handle);
    }
    handle
}

/// Build one DXF `MLEADERSTYLE` object from a stored row, field for field.
///
/// The single stored block scale is written to all three axes; a non-uniform
/// source was collapsed on import with a diagnostic. The block-scale-enable
/// flag (`293`), `enable_dogleg` (`291`) and the text attachment direction
/// (`271`) are not stored columns: the declared defaults (`false`, `true`,
/// horizontal) are written. `extendLeader` has no group code and is not written.
fn mleader_style_record(
    doc: &mut CadDocument,
    style: &DbMLeaderStyle,
    text_style_handle: Handle,
    report: &mut ExportReport,
) -> MultiLeaderStyle {
    let mut record = MultiLeaderStyle::new(style.name.trim());
    record.path_type = style_path_type(style.path_type);
    record.line_color = acad_style_color(
        &style.leader_color,
        "leader-line",
        &style.name,
        report,
    );
    record.line_type_handle =
        resolve_linetype_handle(doc, &style.leader_linetype, &style.name, report);
    record.line_weight = LineWeight::from_value(lineweight_code(&style.leader_lineweight));
    record.enable_landing = style.enable_landing;
    record.enable_dogleg = true;
    record.landing_distance = style.dogleg_length;
    record.landing_gap = style.landing_gap;
    record.arrowhead_handle =
        resolve_block_handle(doc, &style.arrowhead_block, &style.name, "arrowhead", report);
    record.arrowhead_size = style.arrowhead_size;
    record.content_type = StyleContentType::from(style.content_type);
    record.text_style_handle = Some(text_style_handle);
    record.text_left_attachment = StyleTextAttachment::from(style.left_attachment);
    record.text_right_attachment = StyleTextAttachment::from(style.right_attachment);
    record.text_top_attachment = StyleTextAttachment::from(style.top_attachment);
    record.text_bottom_attachment = StyleTextAttachment::from(style.bottom_attachment);
    record.text_angle_type = style_text_angle(style.text_angle_type);
    record.text_color = acad_style_color(&style.text_color, "text", &style.name, report);
    record.text_height = style.text_height;
    record.text_frame = style.text_frame;
    record.text_always_left = style.text_always_left;
    record.default_text = style.default_text.clone();
    record.block_content_handle =
        resolve_block_handle(doc, &style.block_name, &style.name, "block-content", report);
    record.block_content_color =
        acad_style_color(&style.block_color, "block-content", &style.name, report);
    record.block_content_connection = StyleBlockConnection::from(style.block_connection);
    record.set_block_scale(style.block_scale);
    record.enable_block_scale = false;
    record.scale_factor = style.scale_factor;
    record.max_leader_points = style.max_leader_points;
    record.first_segment_angle = style.first_segment_angle;
    record.second_segment_angle = style.second_segment_angle;
    record.break_gap_size = style.break_size;
    record.is_annotative = style.annotative;
    // The style object's direction enum lives in `acadrust::objects`, a
    // different type from the entity's `acadrust::entities` mirror imported by
    // the parent module.
    record.text_attachment_direction =
        acadrust::objects::TextAttachmentDirectionType::Horizontal;
    record
}

/// One style colour for acadrust's single-method DXF colour word.
///
/// acadrust's `Color` is either an ACI index or a true colour, and the DXF
/// colour word (`91`/`93`/`94`) stores one method byte. A stored row that
/// carries both (possible from a raw source CCR/CMC pair) therefore writes the
/// true colour; the ACI index is **reported as dropped**, never silently lost.
/// A `ByBlock` index (`0`) beside a true colour is the row's default, not a
/// separate value, so it is not reported.
fn acad_style_color(
    color: &MLeaderColor,
    role: &str,
    style_name: &str,
    report: &mut ExportReport,
) -> Color {
    if color.true_color.is_some() && color.index.is_some_and(|index| index != 0) {
        report.notes.push(ExportDiagnostic {
            object: None,
            code: "export.mleader_style_color_index_dropped".into(),
            outcome: ExportOutcome::Note,
            message: format!(
                "multileader style '{style_name}': {role} colour carries both an ACI index ({}) \
                 and a true colour; the DXF colour word stores one method, so the true colour is \
                 written and the ACI index is not round-tripped",
                color.index.unwrap_or_default()
            ),
        });
    }
    acad_color(color)
}

/// The LTYPE handle for a stored token; `ByBlock`/`ByLayer` resolve to their
/// table entries (allocating a handle if the entry has none), a named linetype
/// to its entry. An unknown name is reported and written as the explicit
/// `ByBlock` handle (never acadrust's `None` → ByLayer fallback).
fn resolve_linetype_handle(
    doc: &mut CadDocument,
    token: &str,
    style_name: &str,
    report: &mut ExportReport,
) -> Option<Handle> {
    let token = token.trim();
    let standard = if token.is_empty() || token.eq_ignore_ascii_case("ByBlock") {
        Some("ByBlock")
    } else if token.eq_ignore_ascii_case("ByLayer") {
        Some("ByLayer")
    } else {
        None
    };
    if let Some(name) = standard {
        return Some(ensure_linetype_handle(doc, name));
    }
    let found = doc
        .line_types
        .iter()
        .find(|linetype| linetype.name.eq_ignore_ascii_case(token))
        .map(|linetype| linetype.name.clone());
    match found {
        Some(name) => Some(ensure_linetype_handle(doc, &name)),
        None => {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.mleader_style_unknown_linetype".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "multileader style '{style_name}': linetype '{token}' is not in the exported \
                     LINETYPE table; the explicit ByBlock handle is written instead of a dangling \
                     reference"
                ),
            });
            Some(ensure_linetype_handle(doc, "ByBlock"))
        }
    }
}

/// Ensure a linetype entry exists with a non-null handle and return it.
fn ensure_linetype_handle(doc: &mut CadDocument, name: &str) -> Handle {
    if let Some(linetype) = doc.line_types.get(name) {
        if !linetype.handle.is_null() {
            return linetype.handle;
        }
    }
    let handle = doc.allocate_handle();
    match doc.line_types.get_mut(name) {
        Some(linetype) => linetype.handle = handle,
        None => {
            let mut linetype = acadrust::tables::LineType::new(name);
            linetype.handle = handle;
            doc.line_types.add_or_replace(linetype);
        }
    }
    handle
}

/// The BLOCK_RECORD handle for a stored block name; empty is `None`, and an
/// unknown name is reported and left `None` (never a dangling handle).
fn resolve_block_handle(
    doc: &CadDocument,
    name: &str,
    style_name: &str,
    role: &str,
    report: &mut ExportReport,
) -> Option<Handle> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    match doc.block_records.get(name) {
        Some(record) => Some(record.handle),
        None => {
            report.notes.push(ExportDiagnostic {
                object: None,
                code: "export.mleader_style_unknown_block".into(),
                outcome: ExportOutcome::Note,
                message: format!(
                    "multileader style '{style_name}': {role} block '{name}' is not in the \
                     exported BLOCK_RECORD table; no handle is written (the default is used on \
                     reload)"
                ),
            });
            None
        }
    }
}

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
    database: &DrawingDatabase,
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

    let mut reasons = Vec::new();

    let handle = match existing_style_handle(doc, style_name) {
        Some(handle) => {
            // The table pass (or an earlier object) already wrote this style.
            // Keep its identity and its extended minor-70 columns, and update
            // only the creation-read values from the entity's resolved
            // snapshot so a mask-unset field re-resolves to what the entity
            // shows. A stored row that differs from the snapshot is reported.
            let owner = doc
                .objects
                .get(&handle)
                .and_then(|object| match object {
                    ObjectType::MultiLeaderStyle(style) => Some(style.owner_handle),
                    _ => None,
                })
                .or_else(|| style_dictionary(doc))
                .unwrap_or(Handle::NULL);
            let mut record = match doc.objects.get(&handle) {
                Some(ObjectType::MultiLeaderStyle(existing)) => existing.clone(),
                _ => style_record(style_name, geometry, text_style_handle),
            };
            if let Some(stored) = database.mleader_style_by_name(style_name) {
                let mismatch = stored.path_type != geometry.style().path_type
                    || stored.content_type != content_type_code(geometry.content())
                    || stored.enable_landing != geometry.style().enable_landing
                    || stored.dogleg_length != geometry.style().landing_distance
                    || stored.landing_gap != geometry.style().landing_gap
                    || stored.arrowhead_size != geometry.style().arrowhead_size
                    || stored.text_height != geometry.text().height
                    || stored.left_attachment != geometry.text().left_attachment
                    || stored.text_angle_type != geometry.style().text_angle_type;
                if mismatch {
                    reasons.push(format!(
                        "MLEADERSTYLE record '{style_name}' was stored with different \
                         creation values than this entity's resolved snapshot; the DXF has one \
                         record per name, so the creation-read fields are written from the \
                         entity's snapshot while the stored extended fields are kept"
                    ));
                }
            }
            apply_entity_style_values(&mut record, geometry, text_style_handle);
            record.handle = handle;
            record.owner_handle = owner;
            doc.objects
                .insert(handle, ObjectType::MultiLeaderStyle(record));
            handle
        }
        None => {
            let handle = doc.allocate_handle();
            let mut record = style_record(style_name, geometry, text_style_handle);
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

/// The `content_type` code of a content kind, mirroring `style_content_type`.
fn content_type_code(content: &MLeaderContent) -> i16 {
    match content.kind() {
        MLeaderContentKind::None => 0,
        MLeaderContentKind::Block => 1,
        MLeaderContentKind::Text => 2,
        MLeaderContentKind::Tolerance => 3,
    }
}

/// Copy the creation-read values of one entity snapshot onto an existing style
/// record, leaving every extended column (colour, linetype, attachment, block,
/// scale, annotative, default text, …) as stored.
fn apply_entity_style_values(
    record: &mut MultiLeaderStyle,
    geometry: &MultiLeaderGeometry,
    text_style_handle: Handle,
) {
    let style = geometry.style();
    let text = geometry.text();
    record.path_type = style_path_type(style.path_type);
    record.enable_landing = style.enable_landing;
    record.enable_dogleg = style.enable_dogleg;
    record.landing_distance = style.landing_distance;
    record.landing_gap = style.landing_gap;
    record.arrowhead_size = style.arrowhead_size;
    record.content_type = style_content_type(geometry.content());
    record.text_style_handle = Some(text_style_handle);
    record.text_left_attachment = StyleTextAttachment::from(text.left_attachment);
    record.text_angle_type = style_text_angle(style.text_angle_type);
    record.text_height = text.height;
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
    // A style with no stored row (the entity names an unknown style): the
    // declared defaults are ByBlock colour, an explicit ByBlock linetype and
    // the ByBlock lineweight.
    record.line_color = Color::ByBlock;
    record.line_type_handle = None;
    record.line_weight = LineWeight::ByBlock;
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
    // The resolved snapshot carries the effective scale factor (`142`); write
    // it so a mask-unset field re-resolves to what the entity shows.
    record.scale_factor = style.scale_factor;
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
