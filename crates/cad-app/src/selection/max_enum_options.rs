#![allow(unused_imports, unused_macros)]
use super::*;

/// Maximum number of `enum` options emitted for one property row.
///
/// A drawing can carry thousands of layers or linetypes; the panel is a picker,
/// not a table dump, so options are capped after sorting. The cap is a hard,
/// documented bound (not a silent truncation of the wire shape): a consumer
/// that needs the full table uses the layer/linetype queries instead.
pub const MAX_ENUM_OPTIONS: usize = 256;
/// The panel group a property row belongs to (stable machine key, never text).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyGroup {
    /// Object identity and placement: id/handle/type/layer/space/draw order.
    Entity,
    /// Per-geometry values (start/end/length/radius/...).
    Geometry,
    /// Text-content and text-style values.
    Text,
    /// Display attributes and appearance flags.
    Display,
    /// BIM semantics attached to the element (ADR-0042 D4).
    Bim,
    /// Document parameters the element's bindings reference (ADR-0043 D9).
    Param,
}
impl PropertyGroup {
    /// Stable machine key carried on the wire (`entity`, `geometry`, …).
    pub const fn key(self) -> &'static str {
        match self {
            PropertyGroup::Entity => "entity",
            PropertyGroup::Geometry => "geometry",
            PropertyGroup::Text => "text",
            PropertyGroup::Display => "display",
            PropertyGroup::Bim => "bim",
            PropertyGroup::Param => "param",
        }
    }

    /// The group for a property key.
    ///
    /// This is the single mapping for every key the module emits. `style` is
    /// text by default (MULTILEADER style names) and is overridden to
    /// [`PropertyGroup::Display`] for the hatch style row. The read-only text
    /// formatting rows (`rotation`, `attachment`, `wrap_width`, `width_factor`,
    /// `line_spacing`) belong to [`PropertyGroup::Text`] like `height`/`font`.
    /// `color`, `linetype`,
    /// `lineweight` and `transparency` are the display-attribute rows emitted by
    /// [`display_property_rows`]. The `bim_*` keys are the fixed BIM rows of
    /// [`crate::selection_bim`] (ADR-0042 D4); `bim_properties` is the retired
    /// one-line PSet summary key, kept mapped so an older wire sample still
    /// groups the same way. A dynamic PSet row is placed in
    /// [`PropertyGroup::Bim`] explicitly by [`crate::selection_bim`], and a
    /// `param.<name>` key (ADR-0043 D9) is
    /// [`PropertyGroup::Param`].
    pub fn for_key(key: &str) -> Self {
        match key {
            "id"
            | "handle"
            | "type"
            | "layer"
            | "space"
            | "draw_order"
            | "instance"
            | "sub_element"
            | "status"
            | "viewport_layout"
            | "viewport_locked"
            | "viewport_hide_plot"
            | "viewport_off"
            | "viewport_source_handle" => PropertyGroup::Entity,
            "text" | "height" | "font" | "shape" | "size" | "style" | "rotation" | "attachment"
            | "wrap_width" | "width_factor" | "line_spacing" => PropertyGroup::Text,
            "fill" | "visible" | "color" | "linetype" | "lineweight" | "transparency" => {
                PropertyGroup::Display
            }
            "bim_category" | "bim_name" | "bim_level" | "bim_type" | "bim_material"
            | "bim_source" | "bim_properties" | "bim_evidence" => PropertyGroup::Bim,
            key if key.starts_with("param.") => PropertyGroup::Param,
            _ => PropertyGroup::Geometry,
        }
    }
}
/// The editing control a future write path would use for a property row.
///
/// This is machine metadata, not display text. It says nothing about whether
/// the row is **currently** writable — see [`PropertyRow::editable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Text,
    Number,
    Enum,
    Bool,
}
impl PropertyKind {
    /// Stable machine key carried on the wire (`text`, `number`, …).
    pub const fn key(self) -> &'static str {
        match self {
            PropertyKind::Text => "text",
            PropertyKind::Number => "number",
            PropertyKind::Enum => "enum",
            PropertyKind::Bool => "bool",
        }
    }

    /// The control kind for a property key.
    ///
    /// `color` is `text` because its grammar (`ByLayer`, `ByBlock`, `aci:N`,
    /// `#rrggbb`) is free-form, and `transparency` is `number` because its
    /// grammar is an integer percentage. `linetype` and `lineweight` are `enum`
    /// pickers over their accepted value sets.
    pub fn for_key(key: &str) -> Self {
        match key {
            "closed"
            | "inverted"
            | "visible"
            | "viewport_locked"
            | "viewport_hide_plot"
            | "viewport_off" => {
                PropertyKind::Bool
            }
            "draw_order" | "length" | "vertices" | "bulges" | "radius" | "start_angle"
            | "sweep" | "ratio" | "degree" | "control_points" | "triangles" | "height" | "size"
            | "rotation" | "width_factor" | "opaque_version" | "payload_bytes" | "boundary"
            | "measurement" | "display" | "loops" | "roots" | "lines" | "children"
            | "transparency" | "rows" | "columns" | "cells" => PropertyKind::Number,
            "layer" | "linetype" | "lineweight" | "space" | "status" => PropertyKind::Enum,
            _ => PropertyKind::Text,
        }
    }
}
/// One read-only property row for the properties panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyRow {
    /// Stable machine key (never translated): `id`, `handle`, `type`, …
    ///
    /// A static key borrows its literal at zero cost; a source-derived row (a
    /// PSet property, for example) owns a stable generated key instead. Keys are
    /// unique inside one selection: the multi-selection intersection looks a row
    /// up by key, so a duplicate would silently drop a row.
    pub key: Cow<'static, str>,
    /// The source's own name for a **dynamic** row (`IsExternal`,
    /// `Pset_WallCommon.IsExternal`), or `None` for a static machine key.
    ///
    /// This is source data, not catalog copy: it is never translated and never
    /// enters the i18n catalog. A consumer shows it verbatim when present and
    /// falls back to the machine key's catalog label otherwise. `None` **iff**
    /// the row is static, or the label differs across a multi-selection (the row
    /// is mixed and its source names no longer describe one property).
    pub label: Option<String>,
    /// Human-facing value; numbers are formatted by the caller's unit policy
    /// only where the value is a length, otherwise raw drawing units.
    ///
    /// `None` **iff** [`Self::mixed`] is `true`: at least one selected object
    /// has a different value. There is never a fabricated empty string.
    pub value: Option<String>,
    /// Stable panel group machine key (never translated).
    pub group: PropertyGroup,
    /// Whether the value differs across a multi-selection (`value` is `None`).
    pub mixed: bool,
    /// Whether a future write path can change this value for **this**
    /// selection. Read-side metadata only: nothing here writes.
    pub editable: bool,
    /// The control kind a future editor would use.
    pub kind: PropertyKind,
    /// Allowed values for an `enum` row, from the real drawing tables (sorted,
    /// capped at [`MAX_ENUM_OPTIONS`]). Empty for every other kind.
    pub options: Vec<String>,
}
impl PropertyRow {
    pub fn new(key: impl Into<Cow<'static, str>>, value: impl Into<String>) -> Self {
        let key = key.into();
        PropertyRow {
            group: PropertyGroup::for_key(&key),
            kind: PropertyKind::for_key(&key),
            key,
            label: None,
            value: Some(value.into()),
            mixed: false,
            editable: false,
            options: Vec::new(),
        }
    }

    /// A row whose value differs across the selection: no value, explicit marker.
    pub fn mixed(key: impl Into<Cow<'static, str>>) -> Self {
        let key = key.into();
        PropertyRow {
            group: PropertyGroup::for_key(&key),
            kind: PropertyKind::for_key(&key),
            key,
            label: None,
            value: None,
            mixed: true,
            editable: false,
            options: Vec::new(),
        }
    }

    /// A row in an explicit group rather than the key's default group.
    pub fn in_group(
        key: impl Into<Cow<'static, str>>,
        value: impl Into<String>,
        group: PropertyGroup,
    ) -> Self {
        PropertyRow {
            group,
            ..PropertyRow::new(key, value)
        }
    }
}
/// A selection with well-defined identity.
///
/// Order is preserved (the order the user picked), and duplicates — including
/// the same entity reached through two different `InstancePath`s — are rejected
/// so the panel count is honest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionSet {
    refs: Vec<SelectionRef>,
}
impl SelectionSet {
    pub fn new() -> Self {
        Self::default()
    }

    /// Build from refs, dropping duplicates while keeping first-seen order.
    pub fn from_refs(refs: impl IntoIterator<Item = SelectionRef>) -> Self {
        let mut set = SelectionSet::new();
        for r in refs {
            set.insert(r);
        }
        set
    }

    /// Whether two refs denote the same selected object.
    pub fn same_object(a: &SelectionRef, b: &SelectionRef) -> bool {
        a.entity == b.entity && a.instance == b.instance && a.sub_element == b.sub_element
    }

    /// Insert one ref if it is not already selected. Returns whether it was added.
    pub fn insert(&mut self, reference: SelectionRef) -> bool {
        if self
            .refs
            .iter()
            .any(|existing| Self::same_object(existing, &reference))
        {
            return false;
        }
        self.refs.push(reference);
        true
    }

    /// Remove one ref (exact identity). Returns whether it was present.
    pub fn remove(&mut self, reference: &SelectionRef) -> bool {
        let before = self.refs.len();
        self.refs
            .retain(|existing| !Self::same_object(existing, reference));
        self.refs.len() != before
    }

    /// Toggle one ref's membership.
    pub fn toggle(&mut self, reference: SelectionRef) {
        if !self.remove(&reference) {
            self.insert(reference);
        }
    }

    pub fn contains(&self, reference: &SelectionRef) -> bool {
        self.refs
            .iter()
            .any(|existing| Self::same_object(existing, reference))
    }

    pub fn replace(&mut self, refs: impl IntoIterator<Item = SelectionRef>) {
        self.refs = SelectionSet::from_refs(refs).refs;
    }

    pub fn clear(&mut self) {
        self.refs.clear();
    }

    /// Keep only the refs for which `keep` returns `true`, preserving order.
    ///
    /// Used to reconcile a session selection with the authoritative document
    /// after an edit that removed entities: the surviving refs keep their
    /// pick order, and only the removed ones are dropped (never a blanket
    /// clear).
    pub fn retain(&mut self, mut keep: impl FnMut(&SelectionRef) -> bool) {
        self.refs.retain(|reference| keep(reference));
    }

    pub fn len(&self) -> usize {
        self.refs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.refs.is_empty()
    }

    pub fn refs(&self) -> &[SelectionRef] {
        &self.refs
    }

    /// A stable, human-facing identity of one ref that distinguishes INSERT
    /// instances and sub-elements. Used for the panel and, critically, for
    /// "same object?" comparisons a UI can display.
    pub fn identity_label(reference: &SelectionRef) -> String {
        let mut label = format!("{}", reference.entity.0);
        if !reference.instance.0.is_empty() {
            let path: Vec<String> = reference
                .instance
                .0
                .iter()
                .map(|e| e.0.to_string())
                .collect();
            label.push_str(&format!(" @ [{}]", path.join(" > ")));
        }
        if let Some(sub) = &reference.sub_element {
            label.push_str(&format!(" #{}", sub.source_key));
        }
        label
    }
}
/// Read-only projection of a selection for the properties panel.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectionProperties {
    pub count: usize,
    /// Property rows of the selection.
    ///
    /// For one selected object this is the full ordered row set. For a
    /// multi-selection it is the **intersection**: every key present on all
    /// selected objects, in the first selected object's order, with a shared
    /// value or an explicit mixed marker. Empty only when nothing is selected.
    pub rows: Vec<PropertyRow>,
    /// Keys whose values differ across the selection (multi-select); exactly
    /// the keys of rows with [`PropertyRow::mixed`] set, in row order. Owned
    /// strings so a dynamic row key (a PSet property) can be carried too.
    pub mixed_keys: Vec<String>,
    /// The **round-trippable** current string of a single selected, directly
    /// addressable text entity (ADR 0020 amendment B; ADR-0021 D4 extends it to
    /// TEXT, MTEXT and MULTILEADER text), or `None` for every other selection.
    ///
    /// This is deliberately **not** one of the display [`PropertyRow`]s: those
    /// values are formatted for presentation and cannot be written back. An empty
    /// selection, a multi-selection, a non-text entity, a content-less
    /// MULTILEADER, a block-instance member (instance path) and a sub-element all
    /// report `None` — text editing is addressed by entity identity only and
    /// never reaches into block internals. The value is the stored **raw**
    /// string: `\P` is not interpreted here.
    pub text: Option<String>,
    /// Whether [`Self::text`] is a **multi-line** text target: its source class
    /// (`AcDbMText`, or a `MultiLeader` with text content) treats a line break
    /// as a paragraph break. `false` for `AcDbText`, and always `false` whenever
    /// [`Self::text`] is `None` (multi-selection, empty selection, unresolved
    /// entity, instance path, sub-element, content-less leader, non-text).
    ///
    /// This is a **capability of the current text target**, not a display
    /// property: the docked panel and the popup must apply the same rule from
    /// this single derived value (and from the corresponding status field)
    /// instead of inspecting a display row such as `type`.
    pub text_multiline: bool,
    /// `true` when the selection is empty, so the UI shows an explicit empty
    /// state instead of fabricated rows.
    pub empty: bool,
}
