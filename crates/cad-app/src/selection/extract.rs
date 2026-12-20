#![allow(unused_imports, unused_macros)]
use super::*;

impl SelectionProperties {
    /// Extract properties for a selection from the drawing database.
    ///
    /// - empty selection → `empty = true`, no rows;
    /// - exactly one selected entity that exists → full row set;
    /// - single selection that no longer resolves (deleted/foreign) → explicit
    ///   `status = unresolved` row, never a fake entity;
    /// - multiple selected → the intersection of their row keys; a key whose
    ///   value differs across refs becomes a mixed row (`value = None`,
    ///   `mixed = true`) and appears in `mixed_keys`. Keys present on only some
    ///   refs are not listed — the panel never invents blanks.
    pub fn extract(database: &DrawingDatabase, selection: &SelectionSet) -> Self {
        if selection.is_empty() {
            return SelectionProperties {
                count: 0,
                rows: Vec::new(),
                mixed_keys: Vec::new(),
                text: None,
                // Nothing editable means no text capability at all.
                text_multiline: false,
                empty: true,
            };
        }

        if selection.len() == 1 {
            let reference = &selection.refs()[0];
            let (rows, text, text_multiline) = match database.entity(reference.entity) {
                Some(entity) => {
                    let rows = entity_property_rows(database, reference, entity);
                    match editable_text(reference, entity) {
                        Some((text, multiline)) => (rows, Some(text), multiline),
                        None => (rows, None, false),
                    }
                }
                None => (
                    vec![
                        PropertyRow::new("id", reference.entity.0.to_string()),
                        PropertyRow::new("status", "unresolved"),
                    ],
                    None,
                    // An unresolved entity has no text capability to report.
                    false,
                ),
            };
            return SelectionProperties {
                count: 1,
                rows,
                mixed_keys: Vec::new(),
                text,
                text_multiline,
                empty: false,
            };
        }

        // Multi-select: keep only the keys every ref reports (intersection),
        // then collapse equal values and mark the rest as mixed.
        let per_ref: Vec<Vec<PropertyRow>> = selection
            .refs()
            .iter()
            .map(|reference| match database.entity(reference.entity) {
                Some(entity) => entity_property_rows(database, reference, entity),
                None => vec![PropertyRow::new("status", "unresolved")],
            })
            .collect();
        let mut rows: Vec<PropertyRow> = Vec::new();
        for first_row in &per_ref[0] {
            let key = first_row.key.clone();
            let Some(members) = per_ref
                .iter()
                .map(|rows| rows.iter().find(|row| row.key == key))
                .collect::<Option<Vec<&PropertyRow>>>()
            else {
                // Not on every selected object: the intersection excludes it.
                continue;
            };
            // A dynamic row's label is source data: two objects at the same
            // position but with a different source name are not the same
            // property any more, so the row is mixed and carries no label.
            let label_differs = members.iter().any(|row| row.label != members[0].label);
            let first_value = members[0].value.clone();
            let mixed = label_differs
                || first_value.is_none()
                || members.iter().any(|row| row.value != first_value);
            let mut row = match first_value {
                Some(value) if !mixed => PropertyRow::new(key.clone(), value),
                _ => PropertyRow::mixed(key.clone()),
            };
            // Group and kind follow the key's stable mapping (the first ref's
            // row is authoritative for the per-geometry overrides, e.g. `style`).
            row.group = first_row.group;
            row.kind = first_row.kind;
            row.label = if label_differs {
                None
            } else {
                members[0].label.clone()
            };
            row.options = enum_options(database, &key);
            // Editable only when **every** selected ref supports the write path
            // **and** the row still names one property: two objects whose source
            // labels differ are a mixed slot, so no single write can address it.
            row.editable = !label_differs && members.iter().all(|row| row.editable);
            rows.push(row);
        }
        let mixed_keys: Vec<String> = rows
            .iter()
            .filter(|row| row.mixed)
            .map(|row| row.key.to_string())
            .collect();
        SelectionProperties {
            count: selection.len(),
            rows,
            mixed_keys,
            text: None,
            // A multi-selection has no single text target, so no capability.
            text_multiline: false,
            empty: false,
        }
    }
}
/// The round-trippable text of one selected entity and whether its source class
/// is multiline, or `None`.
///
/// Only a directly addressed text-bearing entity qualifies: `TEXTEDIT` replaces
/// the string of an **entity**, so a block-instance member (an instance path) or
/// a sub-element is not editable here (ADR 0020 amendment B). The value is the
/// stored string verbatim, never a formatted display row.
pub(crate) fn editable_text(reference: &SelectionRef, entity: &DbEntity) -> Option<(String, bool)> {
    if !is_addressable(reference) {
        return None;
    }
    editable_text_source(entity).map(|(text, multiline)| (text.to_string(), multiline))
}
/// Whether the write paths can address this selected object **directly**.
///
/// A top-level entity is addressable by its own identity; a block-instance member
/// (a non-empty instance path) and a sub-element are reached through an
/// indirection that no write path accepts (ADR 0020 amendment B), so they are
/// read-only whatever their value. This is the one addressability rule shared by
/// [`property_row_editable`], [`editable_text`] and the dynamic BIM rows of
/// [`crate::selection_bim`] — a capability of the target, not a display property.
pub(crate) fn is_addressable(reference: &SelectionRef) -> bool {
    reference.instance.0.is_empty() && reference.sub_element.is_none()
}
/// The raw, writable string of one directly addressable text-bearing entity and
/// whether its source class treats a line break as a paragraph break (ADR-0021
/// D4).
///
/// Qualifying kinds are a [`SemanticGeometry::Text`] (`AcDbText`: single-line;
/// `AcDbMText`: multiline) and a [`SemanticGeometry::MultiLeader`] whose content
/// is [`MLeaderContent::Text`] (always multiline). A content-less leader has no
/// string to replace, and block/tolerance content never reaches the first-class
/// leader at all, so both report `None`. Instance paths and sub-elements are the
/// caller's check: this helper looks at the entity only.
pub(crate) fn editable_text_source(entity: &DbEntity) -> Option<(&str, bool)> {
    match &entity.geometry {
        SemanticGeometry::Text { text, .. } => {
            Some((text.as_str(), entity.object.type_key == "AcDbMText"))
        }
        SemanticGeometry::MultiLeader(leader)
            if leader.content().kind() == MLeaderContentKind::Text =>
        {
            Some((leader.text().string.as_str(), true))
        }
        _ => None,
    }
}
/// Property rows for one resolved entity: identity + geometry basics.
pub fn entity_property_rows(
    database: &DrawingDatabase,
    reference: &SelectionRef,
    entity: &DbEntity,
) -> Vec<PropertyRow> {
    let mut rows = vec![
        PropertyRow::new("id", entity.id.0.to_string()),
        PropertyRow::new("handle", identity_handle(entity)),
        PropertyRow::new("type", entity.object.type_key.clone()),
        PropertyRow::new("layer", layer_label(database, entity.layer)),
        PropertyRow::new("space", space_label(&entity.space)),
        PropertyRow::new("draw_order", entity.draw_order.to_string()),
    ];
    if !reference.instance.0.is_empty() {
        rows.push(PropertyRow::new(
            "instance",
            SelectionSet::identity_label(reference),
        ));
    }
    if let Some(sub) = &reference.sub_element {
        rows.push(PropertyRow::new("sub_element", sub.source_key.clone()));
    }
    for row in &mut rows {
        if row.key == "layer" {
            row.editable = property_row_editable(database, reference, entity, "layer");
            row.options = enum_options(database, "layer");
        }
    }
    rows.extend(geometry_property_rows(&entity.geometry));
    rows.extend(display_property_rows(database, reference, entity));
    // An `AcDbViewport` frame is objectified viewport machinery: the real
    // viewport row contributes its locked / hide-plot / off / source-handle
    // fields. The three row flags (`viewport_locked`, `viewport_hide_plot`,
    // `viewport_off`) are writable through `SETENTITYPROPERTY` (they land on
    // the linked `PaperViewport` row); every other frame row stays read-only.
    // The lookup is by the 1:1 `frame` link; an unlinked imported frame (the
    // sheet viewport or a frame whose source handle was not imported) keeps
    // only the identity and geometry rows, all read-only.
    if entity.object.type_key == "AcDbViewport" {
        if let Some((layout, viewport)) = database.layouts().find_map(|layout| {
            layout
                .viewports
                .iter()
                .find(|viewport| viewport.frame == Some(entity.id))
                .map(|viewport| (layout, viewport))
        }) {
            rows.push(PropertyRow::new(
                "viewport_layout",
                format!("{} ({})", layout.name, layout.id.0),
            ));
            rows.push(PropertyRow::new(
                "viewport_locked",
                viewport.locked.to_string(),
            ));
            rows.push(PropertyRow::new(
                "viewport_hide_plot",
                viewport.hide_plot.to_string(),
            ));
            rows.push(PropertyRow::new("viewport_off", viewport.off.to_string()));
            rows.push(PropertyRow::new(
                "viewport_source_handle",
                viewport
                    .source_handle
                    .clone()
                    .unwrap_or_else(|| "none".to_string()),
            ));
        }
        for row in &mut rows {
            row.editable = matches!(
                row.key.as_ref(),
                "viewport_locked" | "viewport_hide_plot" | "viewport_off"
            );
        }
    }
    // BIM semantics (ADR-0042 D4) come last: an element without a `bim` block
    // adds nothing, so the existing row set is unchanged for every other entity.
    rows.extend(crate::selection_bim::bim_property_rows(
        database, reference, entity.id,
    ));
    // Parameter rows (ADR-0043 D9): an element with no bindings adds nothing, so
    // every other entity keeps its existing row set.
    rows.extend(crate::selection_param::param_property_rows(
        database, reference, entity.id,
    ));
    rows
}
/// The four display-attribute rows (`color`, `linetype`, `lineweight`,
/// `transparency`) for one resolved entity, appended after the geometry rows.
///
/// Every `value` comes from
/// [`property_value`](crate::property_value::property_value) — the **canonical,
/// round-trippable** projection of the stored attribute — so the row text a
/// consumer reads is exactly the string `SETENTITYPROPERTY` accepts, and writing
/// it back unchanged is a no-op. This is the documented behaviour for these four
/// keys; the `layer` row deliberately keeps its display text (`"WALLS (1)"`),
/// where a writer takes the bare name from `property_value` instead.
///
/// A row is emitted only when the entity really has a writable value: a
/// linetype whose stored pattern carries no name has no accepted grammar, so it
/// is omitted rather than shown as a fabricated blank. `editable` requires both
/// [`property_row_editable`] (directly addressed entity + a supported key) and
/// the parser's acceptance of the projected value
/// ([`property_value::accepts`](crate::property_value::accepts)), so a stored
/// value no grammar can express (a `ByBlock` transparency, an out-of-range
/// opacity) is shown read-only instead of offering a write that must fail. A
/// block-instance member or a sub-element likewise reports its true value but
/// cannot be written.
///
/// Order follows [`crate::property_value::SUPPORTED_KEYS`] without `layer`:
/// color, linetype, lineweight, transparency.
pub(crate) fn display_property_rows(
    database: &DrawingDatabase,
    reference: &SelectionRef,
    entity: &DbEntity,
) -> Vec<PropertyRow> {
    crate::property_value::SUPPORTED_KEYS
        .into_iter()
        .filter(|key| *key != "layer")
        .filter_map(|key| {
            let value = crate::property_value::property_value(database, entity, key)?;
            let editable = property_row_editable(database, reference, entity, key)
                && crate::property_value::accepts(database, key, &value);
            let mut row = PropertyRow::new(key, value);
            row.editable = editable;
            row.options = enum_options(database, key);
            Some(row)
        })
        .collect()
}
/// The sorted, capped option list for an `enum` property key.
///
/// `layer` and `linetype` come from the drawing's real tables; `linetype` and
/// `lineweight` additionally list the **symbolic** values their grammar accepts
/// (`ByLayer`, `ByBlock`, and `Default` for lineweight), because a row whose
/// value is symbolic must still be representable in the picker. The lineweight
/// millimetre entries are [`crate::property_value::lineweight_options`], i.e. the
/// same constant list the parser accepts — never a second copy of the table.
/// `color` and `transparency` report no options: their grammar is free-form, not
/// a named table. Names are deduplicated and sorted so the same drawing always
/// yields the same order.
pub fn enum_options(database: &DrawingDatabase, key: &str) -> Vec<String> {
    let mut names: BTreeSet<String> = match key {
        "layer" => database.layers().map(|layer| layer.name.clone()).collect(),
        "linetype" => database
            .linetypes()
            .map(|linetype| linetype.name.clone())
            .collect(),
        "lineweight" => crate::property_value::lineweight_options()
            .into_iter()
            .collect(),
        _ => return Vec::new(),
    };
    match key {
        "linetype" => names.extend(
            crate::property_value::LINETYPE_SYMBOLS
                .into_iter()
                .map(str::to_string),
        ),
        "lineweight" => names.extend(
            crate::property_value::LINEWEIGHT_SYMBOLS
                .into_iter()
                .map(str::to_string),
        ),
        _ => {}
    }
    names.into_iter().take(MAX_ENUM_OPTIONS).collect()
}
/// Whether the write path can change `key` for this selected object.
///
/// A row is editable when the write target is a directly addressable top-level
/// entity (the shared [`is_addressable`] rule: no instance path, no sub-element)
/// **and** the key is one of the five properties
/// [`crate::property_value::SUPPORTED_KEYS`] accepts: `layer`, `color`,
/// `linetype`, `lineweight`, `transparency`.
///
/// The current value does **not** restrict editability: the write path accepts a
/// symbolic value (`ByLayer`/`ByBlock`) as well as a concrete one, so a row
/// whose stored value is symbolic is still writable (and a concrete value can be
/// switched back to symbolic). Every other key is `false`: text content has its
/// own edit path (ADR 0020 amendment B), a dynamic BIM property key is dispatched
/// by [`crate::selection_bim`], and no other property is writable.
pub fn property_row_editable(
    _database: &DrawingDatabase,
    reference: &SelectionRef,
    _entity: &DbEntity,
    key: &str,
) -> bool {
    if !is_addressable(reference) {
        return false;
    }
    crate::property_value::is_supported_key(key)
}
/// The stored handle, or an explicit "none" — never a synthesized number.
pub(crate) fn identity_handle(entity: &DbEntity) -> String {
    entity
        .object
        .source_handle
        .clone()
        .filter(|h| !h.trim().is_empty())
        .unwrap_or_else(|| "none".to_string())
}
pub(crate) fn layer_label(database: &DrawingDatabase, layer: cad_domain::LayerId) -> String {
    match database.layer(layer) {
        Some(l) => format!("{} ({})", l.name, layer.0),
        None => format!("unresolved ({})", layer.0),
    }
}
pub(crate) fn space_label(space: &SpaceId) -> String {
    match space {
        SpaceId::Model => "model".to_string(),
        SpaceId::Paper(layout) => format!("paper({})", layout.0),
        SpaceId::Block(block) => format!("block({})", block.0),
    }
}
