#![allow(unused_imports, unused_macros)]
use super::*;

/// Camera block of the frontend status (`{center, scale}`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct CadCamera {
    /// World point at the centre of the viewport.
    pub center: [f64; 2],
    /// World units per logical pixel (strictly positive).
    pub scale: f64,
}
/// One row of the [`CadSelection`] block: a value plus its **stable machine
/// key** (`id`, `handle`, `type`, …), its panel group and its read-side editing
/// metadata.
///
/// The key, group and kind are never translated by the host; the UI maps each
/// to a catalog label. `value` is `null` **iff** `mixed` is `true` (a
/// multi-selection whose values differ); it is never an empty-string stand-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CadSelectionRow {
    pub key: String,
    /// The source's own name for a dynamic row (`Pset_WallCommon.IsExternal`),
    /// or `null` for a static machine key.
    ///
    /// Source data, never catalog copy: the UI shows it verbatim when present and
    /// falls back to the key's catalog label otherwise. It is **omitted** for a
    /// static key (like `openedSource`), so a selection without a dynamic row
    /// keeps its previous wire shape byte for byte.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Shared value, or `null` when the values differ across the selection.
    pub value: Option<String>,
    /// Stable panel group machine key (`entity`, `geometry`, `text`, `display`).
    pub group: String,
    /// Whether the values differ across the selection (`value` is `null`).
    pub mixed: bool,
    /// Whether a future write path can change the value for every selected ref.
    pub editable: bool,
    /// Stable editing-control machine key (`text`, `number`, `enum`, `bool`).
    pub kind: String,
    /// Real named-table values for an `enum` row (sorted, capped by the app).
    pub options: Vec<String>,
}
/// The `selection` block of [`CadStatus`] (frozen frontend shape).
///
/// The key is **always** present — never omitted and never `null` — and it
/// describes a real selection instead of a fabricated one:
///
/// * `count >= 0` and `empty == (count == 0)`;
/// * `rows` carries property rows for any `count >= 1`. A single object gets its
///   full row set; a multi-selection gets the intersection of the refs' row
///   keys, where a differing value is `value: null` with `mixed: true`. A single
///   ref that no longer resolves still reports its honest `status: "unresolved"`
///   row rather than invented geometry;
/// * `mixedKeys` is exactly the keys of the rows with `mixed: true` (empty for a
///   single selection).
///
/// A session with no document (or no selection) carries the honest empty block
/// ([`CadSelection::empty`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadSelection {
    /// Number of selected objects.
    pub count: u64,
    /// Whether nothing is selected (`count == 0`).
    pub empty: bool,
    /// Property rows of the selection; empty only for an empty selection.
    pub rows: Vec<CadSelectionRow>,
    /// Machine keys of the mixed rows; empty for any single selection.
    pub mixed_keys: Vec<String>,
    /// The **round-trippable** current text of a single selected `Text` entity
    /// (ADR 0020 amendment B), or `null`.
    ///
    /// Distinct from [`Self::rows`]: those values are display-formatted, while
    /// this is the exact string the edit channel
    /// ([`cad_app::interaction::InteractionRequest::SetSelectedText`]) replaces.
    /// Empty for every other selection — nothing selected, a multi-selection, a
    /// non-text entity, and a block-instance member or sub-element (text editing
    /// never reaches into block internals).
    pub text: Option<String>,
    /// Whether [`Self::text`] is a **multi-line** text target: the editable
    /// string comes from `AcDbMText` or from a `MultiLeader` with text content.
    ///
    /// Always present, never `null`; `false` for an `AcDbText` and **always
    /// `false` whenever [`Self::text`] is `None`** (nothing editable). It is a
    /// **capability of the current text target**, not a display property: the
    /// docked panel and the popup apply one rule from this field instead of
    /// reading a display row such as `type`.
    ///
    /// Wire name: **`text_multiline`**. Like [`CadTool::awaiting_text`] it
    /// deliberately overrides the block's camelCase convention because that is
    /// the name the UI lane reads; emitting `textMultiline` would silently make
    /// the panel and the popup disagree.
    #[serde(rename = "text_multiline")]
    pub text_multiline: bool,
}
impl CadSelection {
    /// The honest empty selection: nothing is selected and nothing is invented.
    pub fn empty() -> Self {
        Self {
            count: 0,
            empty: true,
            rows: Vec::new(),
            mixed_keys: Vec::new(),
            text: None,
            // Nothing editable: no text capability.
            text_multiline: false,
        }
    }

    /// A selection block with no property source: there is no authoritative
    /// document to read rows from, so only the **real** ref count is reported.
    ///
    /// No property row is fabricated, and a non-empty session selection is never
    /// hidden behind a `0` (a document replacement resets the session, so this
    /// normally *is* the empty block).
    pub(crate) fn refs_only(count: usize) -> Self {
        Self {
            count: count as u64,
            empty: count == 0,
            rows: Vec::new(),
            mixed_keys: Vec::new(),
            // No authoritative document means no editable string, never a guess.
            text: None,
            text_multiline: false,
        }
    }

    /// Project the application's read-only selection properties onto the frozen
    /// wire shape.
    ///
    /// `empty` is derived from `count` so the frozen invariant
    /// `empty == (count == 0)` holds by construction; the application derives
    /// both from the same selection set, so the two cannot disagree.
    pub(crate) fn from_properties(properties: &cad_app::SelectionProperties) -> Self {
        let count = properties.count as u64;
        let rows: Vec<CadSelectionRow> = properties
            .rows
            .iter()
            .map(|row| CadSelectionRow {
                key: row.key.to_string(),
                label: row.label.clone(),
                value: row.value.clone(),
                group: row.group.key().to_string(),
                mixed: row.mixed,
                editable: row.editable,
                kind: row.kind.key().to_string(),
                options: row.options.clone(),
            })
            .collect();
        // One source of truth: the wire's `mixedKeys` is derived from the rows
        // that are actually marked mixed, so the two fields cannot drift.
        let mixed_keys = if properties.count > 1 {
            rows.iter()
                .filter(|row| row.mixed)
                .map(|row| row.key.clone())
                .collect()
        } else {
            Vec::new()
        };
        // Only a single resolved text-bearing entity (TEXT / MTEXT /
        // MULTILEADER text) carries a write-back string; the application
        // leaves it `None` for every other selection.
        let text = if count == 1 {
            properties.text.clone()
        } else {
            None
        };
        // The multiline capability is meaningless without an editable string, so
        // it is forced `false` whenever `text` is absent — even if a caller
        // handed a stale flag in.
        let text_multiline = text.is_some() && properties.text_multiline;
        Self {
            count,
            empty: count == 0,
            rows,
            mixed_keys,
            text,
            text_multiline,
        }
    }
}
/// The active interactive tool, projected from `cad_app`'s real capture state.
///
/// Present only while a draw or measurement capture is active: an idle,
/// selecting or panning session carries `tool: null`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadTool {
    /// Stable machine key: `"draw.line"`..`"draw.offset"`, `"measure.distance"`,
    /// `"measure.polyline"`, `"measure.angle"`, `"measure.area"`, `"measure.id"`.
    pub key: String,
    /// Points captured so far (the real count from the preview).
    pub points: usize,
    /// Whether the tool can be confirmed right now, from `cad-app`'s own
    /// readiness ([`cad_app::DrawPreview::can_confirm`] /
    /// [`cad_app::MeasurementPreview::can_confirm`]).
    pub ready: bool,
    /// Whether the capture accepts points **past** its minimum (ADR 0015
    /// decision B), derived from `cad-app`'s own arity model
    /// ([`cad_app::DrawPreview::is_open_ended`]).
    ///
    /// `true` only for the open-ended draw kinds (PLINE, SPLINE) while their
    /// capture is active: they accept more points and finish with Enter, so the
    /// UI must not report a fixed "remaining" count for them. Every fixed-arity
    /// draw kind and **every** measurement tool reports `false` — never a
    /// fabricated open-ness.
    pub open_ended: bool,
    /// Whether the active tool is a text tool whose point complement is complete
    /// and whose text has not been submitted yet (ADR 0019 decision A.2).
    ///
    /// This is the **only** honest source for the text prompt phase; a UI must
    /// never infer it from `key` + `points`/`ready`, because `ready` alone cannot
    /// tell "missing points" from "missing text" and such an inference would
    /// drift from `cad_app`'s `requires_text()`. While it is `true` the UI enters
    /// its text-entry mode and `Confirm` is refused (the terminal step is
    /// `cad_set_tool_text`).
    ///
    /// Always `false` for a measurement capture and for `tool: null`.
    ///
    /// Wire name: **`awaiting_text`**. This field deliberately overrides the
    /// block's camelCase convention because it is the name the committed React
    /// contract reads (`apps/desktop-ui/src/text.mjs` / `cad.mjs` validate and
    /// consume `tool.awaiting_text`); emitting `awaitingText` would silently
    /// never open the text prompt.
    #[serde(rename = "awaiting_text")]
    pub awaiting_text: bool,
    /// The current string of the entity a `TEXTEDIT` capture will replace
    /// (ADR 0020 amendment A), or `null`.
    ///
    /// Present **only** while a text tool is active and only once `TEXTEDIT`'s
    /// entity pick resolved to a single `Text`: it is that entity's stored
    /// string, so the UI can show it for editing instead of making the user
    /// retype it. A fresh `TEXT` never carries one, nor does any non-text tool
    /// or a measurement capture. It is not a display row and is never
    /// fabricated.
    ///
    /// Wire name: **`text_prefill`** (like [`Self::awaiting_text`], it keeps the
    /// snake_case name the React contract reads: `tool.text_prefill`).
    #[serde(rename = "text_prefill")]
    pub text_prefill: Option<String>,
    /// The creation-time boundary options (boundary set / Remove / Add) of a
    /// live `draw.hatchpick` capture, or absent for every other tool.
    ///
    /// Omitted from the wire (byte-identical status) when no HatchPick capture
    /// is active. When present it carries the real distinct-entity counts from
    /// the capture state the option selectors filled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hatch_pick: Option<CadHatchPick>,
    /// The live `SLICE` cutting-plane option (`"xy"`, `"yz"`, `"zx"`,
    /// `"zaxis"`, `"view"`, `"object"` or `"surface"`), or absent for the
    /// default `3points` and every other tool. Omitted from the wire when no non-default plane option is
    /// active, so a default SLICE capture keeps its Round 58 status shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slice_plane: Option<String>,
    /// Typed tool parameters (see [`CadToolParams`]); always present, with `null`
    /// fields for a tool that has no such parameter.
    pub params: CadToolParams,
}
/// The open modal popup of the host (ADR-0021 D1/D2).
///
/// Wire shape: `{ kind, label, modal }`. It is the host's real popup state, not
/// a UI guess: `kind` is the allowlisted popup kind key, `label` the frozen
/// legacy wire label, and `modal` whether the host holds its input gate for it.
/// The block is `null` while no popup exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CadPopup {
    /// Stable popup kind key (`"about"`, `"textEdit"` or `"options"`).
    pub kind: String,
    /// Frozen legacy wire label (`"popup-1"`).
    ///
    /// The popup is an in-DOM overlay now, so there is no window to address. The
    /// field stays in the frozen `cad_status` shape and is **never** written from
    /// a second source of truth (no dual-write): every producer uses
    /// [`crate::popup::POPUP_LABEL`].
    #[deprecated(
        note = "the popup is an in-DOM overlay; this label is frozen wire state and addresses no window"
    )]
    pub label: String,
    /// Whether the host holds the modal input gate for this popup.
    pub modal: bool,
}
/// Which specification a connector's format was implemented from (ADR-0041
/// D5), as the wire names it.
///
/// Mirrors `cad_connector_core::SpecVisibility` (which deliberately carries no
/// serde) so the `openedSource.spec` value is `"public"` /
/// `"reverse_engineered"` and nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CadSpecVisibility {
    /// Published, freely implementable specification.
    Public,
    /// Not published; the reader is an independent reconstruction.
    ReverseEngineered,
}
/// Provenance of the connector that opened the current document (ADR-0041 D5).
///
/// Wire shape: `{ connector, spec, canWrite, experimental }`. It exists **only**
/// when the opened document's source connector has a
/// [`CadSpecVisibility::ReverseEngineered`] spec: a public-spec format produces
/// no object at all, so the key is absent (see
/// [`CadStatus::opened_source`]) and nothing about a DXF/STEP/IFC/glTF/mesh
/// document changes on the wire. Every value is the registry descriptor's own —
/// never an extension sniff or a UI guess.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedSource {
    /// Stable registry connector id (`"dwg"`, `"dgn"`, `"skp"`, `"rvt"`).
    pub connector: String,
    /// The format's spec visibility; always
    /// [`CadSpecVisibility::ReverseEngineered`] on the wire today.
    pub spec: CadSpecVisibility,
    /// Whether the connector declares an export direction
    /// (`descriptor.export.is_some()`).
    pub can_write: bool,
    /// Whether that writer is unverified/experimental; `false` without a writer.
    pub experimental: bool,
}
impl OpenedSource {
    /// Project the application's connector provenance onto the wire shape.
    pub(crate) fn from_app(source: cad_app::OpenedSource) -> Self {
        Self {
            connector: source.connector.to_string(),
            spec: if source.spec_is_public() {
                CadSpecVisibility::Public
            } else {
                CadSpecVisibility::ReverseEngineered
            },
            can_write: source.can_write,
            experimental: source.experimental,
        }
    }
}
/// The document's shared construction-guide presentation (`GUIDE STYLE`).
///
/// The colour is sRGB bytes and `dashed` is the shared line switch; point
/// markers stay solid regardless. Absent when there is no document.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadGuideStyle {
    pub color: [u8; 3],
    pub dashed: bool,
}
