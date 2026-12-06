#![allow(unused_imports, unused_macros)]
use super::*;

/// One typed property write of `CHPROP` / `CHANGE`.
///
/// `key` is one of [`crate::property_value::SUPPORTED_KEYS`] (`layer`, `color`,
/// `linetype`, `lineweight`, `transparency`) and `value` follows that key's
/// grammar exactly like [`crate::CommandPayload::EntityProperty`]. A key outside
/// that set is refused **by name** (`chprop.unsupported_property`) instead of
/// being ignored: `text` has its own `TEXTEDIT` path, and thickness, material
/// and plot style are not modelled at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntityPropertyWrite {
    pub key: String,
    pub value: String,
}
/// `CHPROP` / `CHANGE` typed property list.
///
/// The whole list is resolved against the drawing's tables **before** anything
/// is staged and then applied to every selected entity in one transaction / one
/// undo step. An empty list is a named refusal (`*.no_properties`), not a
/// silent no-op: this build has no interactive property prompt, so a caller
/// that names no property asked for nothing to happen.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChangePropertiesRequest {
    pub properties: Vec<EntityPropertyWrite>,
}
/// Typed payloads of the selection-based commands and of the commands that
/// share this already-boxed channel because [`crate::CommandPayload`] is at its
/// code-size ceiling (`OVERKILL`, `SSX`, `AUDIT`, `CHPROP`/`CHANGE`).
///
/// Each command accepts only its own arm and refuses any other, so the union can
/// never make one command read another's settings. The older
/// `CommandPayload::SelectFilter` form stays the one-shot `PROPERTY VALUE`
/// command line; both are handled by [`crate::select_filter`].
#[derive(Debug, Clone, PartialEq)]
pub enum SelectionToolPayload {
    /// `SELECTSIMILAR` property dimensions.
    SelectSimilar(SelectSimilarSettings),
    /// `MATCHPROP` Settings subset.
    MatchProp(MatchPropSettings),
    /// `SETBYLAYER` options.
    SetByLayer(SetByLayerSettings),
    /// Structured `QSELECT` (dialog semantics without a dialog).
    QSelect(Box<QSelectRequest>),
    /// Structured `FILTER` (logical expression over the shared property set).
    Filter(Box<FilterRequest>),
    /// `OVERKILL` (Delete Duplicate Objects) tolerance/ignore/option set. This is
    /// not a selection *tool*; it rides this already-boxed payload channel
    /// because [`crate::CommandPayload`] is at its code-size ceiling and adding a
    /// top-level variant is not possible without a sibling refactor. The typed
    /// settings are [`crate::OverkillSettings`]; the handler is
    /// `Application::overkill`.
    Overkill(Box<crate::app_drawing::OverkillSettings>),
    /// `SSX` Express-Tool filter edit + apply. Contract:
    /// [`crate::command_id::select_filter`] and [`crate::ssx`].
    Ssx(crate::ssx::SsxRequest),
    /// `AUDIT` answers (the `Fix any errors detected?` prompt and `AUDITCTL`).
    /// Contract: [`crate::app_audit`].
    Audit(crate::app_audit::AuditRequest),
    /// `LAYFRZ`'s **Viewports** option (AutoCAD's Settings ▸ Viewports, the
    /// `Vpfreeze` column): freeze the selected layers' per-viewport overrides
    /// instead of the drawing-level layer table.
    ///
    /// The list is the **zero-based** viewport indices of the active paper
    /// layout (the numbering `cad_db::Layout::viewports`, `CVPORT`'s payload
    /// side and `LAYVPI`'s explicit form already use). An empty list is the
    /// documented "every viewport of the active layout" scope; a model-space
    /// session is refused (`layfrz.paper_space_required`) because a per-viewport
    /// freeze needs a viewport to live in.
    ///
    /// Nothing here is a dialog: the option set is the same typed channel every
    /// other selection tool uses, and the write goes to
    /// [`cad_db::PaperViewport::layer_overrides`] — the state `VPLAYER` /
    /// `LAYVPI` / `LAYTHW` already read and write — so there is no second
    /// per-viewport model.
    LayFrzViewports(Vec<usize>),
    /// `CHPROP` / `CHANGE` typed property list (see
    /// [`ChangePropertiesRequest`]). Not a selection *tool*: it rides this
    /// already-boxed channel because [`crate::CommandPayload`] is at its
    /// code-size ceiling.
    ChangeProperties(ChangePropertiesRequest),
    /// `XPLODE` typed controls (see [`XPlodeSettings`]). Rides the same boxed
    /// selection channel as `CHPROP`/`CHANGE`.
    XPlode(XPlodeSettings),
}
/// A property QSELECT/FILTER can compare.
///
/// The set is the **shared modelled set**: object type, layer, colour, linetype,
/// lineweight, linetype scale, transparency, space, plus the text content and
/// the block name where this build models them. AutoCAD does not document
/// `FILTER` and `QSELECT` property sets as identical, so this is a declared
/// common subset rather than a claim of parity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionProperty {
    /// The object type (stored DXF type key or geometry alias).
    Type,
    Layer,
    Color,
    Linetype,
    Lineweight,
    /// The entity's own linetype scale (DXF group 48).
    LinetypeScale,
    /// Transparency percentage (`0..=90`, or the symbolic ByLayer/ByBlock).
    Transparency,
    /// The entity's space (`Model` or a paper-layout name).
    Space,
    /// TEXT/MTEXT content, or a MULTILEADER's annotation text.
    Text,
    /// An INSERT's block name.
    Name,
}
/// The comparison operators AutoCAD's Quick Select exposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionOperator {
    Equals,
    NotEqual,
    GreaterThan,
    LessThan,
    GreaterThanOrEqual,
    LessThanOrEqual,
    /// `*Wildcard Match*`: anchored ASCII-case-insensitive `*`/`?` matching.
    WildcardMatch,
    /// `Select All`: matches every candidate (the value is ignored).
    SelectAll,
}
/// Where the query reads its candidates from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionScope {
    /// Every entity in the current space, with block-instance members expanded
    /// at every nested level (the top-level `INSERT` stays a candidate too). The
    /// AutoCAD wording is "entire drawing"; this build declares **current-space**
    /// semantics.
    EntireDrawing,
    /// The current selection (member refs are kept; sub-elements are not
    /// candidates).
    CurrentSelection,
}
/// How the matches change the selection set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionApply {
    /// `Include in New Selection Set`.
    IncludeNew,
    /// `Exclude from New Selection Set`.
    ExcludeNew,
    /// `Append to Current Selection Set`.
    Append,
}
/// One `PROPERTY <operator> VALUE` clause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionPredicate {
    pub property: SelectionProperty,
    pub operator: SelectionOperator,
    pub value: String,
}
/// The structured `QSELECT` request: an optional object-type restriction plus
/// one predicate, the candidate scope and the apply mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QSelectRequest {
    /// AutoCAD's "Object type" dropdown; `None` is "Multiple".
    pub object_type: Option<String>,
    pub predicate: SelectionPredicate,
    pub scope: SelectionScope,
    pub apply: SelectionApply,
}
/// The logical connectives of a FILTER expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterLogic {
    /// One or more members.
    And,
    /// One or more members.
    Or,
    /// Exactly two members.
    Xor,
    /// Exactly one member.
    Not,
}
/// A FILTER criterion tree.
///
/// `Group` is the typed form of the dialog's balanced Begin/End pair: the tree
/// cannot be unbalanced by construction, and [`crate::select_filter`] validates
/// the arity rules (AND/OR ≥ 1, XOR exactly 2, NOT exactly 1) before matching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterExpression {
    Predicate(SelectionPredicate),
    Group {
        logic: FilterLogic,
        members: Vec<FilterExpression>,
    },
}
/// The structured `FILTER` request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterRequest {
    pub expression: FilterExpression,
    pub scope: SelectionScope,
    pub apply: SelectionApply,
}
/// The declared AutoCAD 2026 `PEDIT` v1 option subset used by `MPEDIT`.
///
/// The command line carries the option (`PEDIT CLOSE|OPEN|REVERSE`) because this
/// build has no in-command option prompt. `MPEDIT` applies it to every selected
/// polyline; the full single-polyline option set (JOIN, WIDTH, FIT, SPLINE,
/// DECURVE, …) is [`PeditEditOption`]. Full contract:
/// [`crate::command_id::pedit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeditOption {
    /// `CLOSE` / `C`: close the one selected open polyline (at least 3 vertices).
    Close,
    /// `OPEN` / `O`: open the one selected closed polyline.
    Open,
    /// `REVERSE` / `R`: reverse vertex order and bulges exactly like `REVERSE`.
    Reverse,
}
/// One typed option of the full AutoCAD 2026 `PEDIT` line form.
///
/// This is the command-line argument form (`PEDIT JOIN`, `PEDIT FIT`,
/// `PEDIT SPLINE 32`, …). The current selection is still the input; the first
/// selected entity is the polyline being edited and (for `Join`) the remaining
/// picks are the objects welded into it. Full contract:
/// [`crate::command_id::pedit`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PeditEditOption {
    /// `CLOSE` / `C`: close the polyline.
    Close,
    /// `OPEN` / `O`: open the polyline.
    Open,
    /// `JOIN` / `J`: weld touching LINEs, ARCs and open polylines into the base
    /// polyline (touch-only; no fuzz distance in this build).
    Join,
    /// `WIDTH <w>`: set the **uniform** polyline width (centred on the
    /// vertices; `0` = hairline) on every selected polyline, in one
    /// transaction. The `Edit vertex` start/end form is
    /// [`PeditVertexAction::Width`]. Full contract: [`crate::command_id::pedit`].
    Width(f64),
    /// `EDIT` / `E` with no sub-menu action: named refusal. The sub-menu itself
    /// is the [`PeditVertexCommand`] form (`PEDIT EDIT NEXT|PREVIOUS|INSERT|
    /// MOVE|STRAIGHTEN|TANGENT|WIDTH`); a bare `EDIT` names no action, and this
    /// build has no interactive vertex marker prompt.
    EditVertex,
    /// `EDIT <sub-menu action>`: one typed `Edit vertex` operation. Full
    /// contract: [`PeditVertexAction`].
    Vertex(PeditVertexCommand),
    /// `FIT` / `F`: replace the segments with a tangent-continuous arc chain
    /// through every vertex (open polylines only).
    Fit,
    /// `SPLINE` / `S`: store the vertices as the control frame of an
    /// approximating clamped B-spline. `precision` is AutoCAD's 0–99 prompt,
    /// validated and recorded but geometrically inert (the result is an exact
    /// B-spline, not a tessellation).
    Spline { precision: u8 },
    /// `DECURVE` / `D`: remove fit/spline data and restore the straight frame.
    Decurve,
    /// `LTYPE GEN ON|OFF`: named capability refusal (no `plinegen` flag in the
    /// entity model). Shared by `PEDIT` and `MPEDIT`, so a batch gets the same
    /// reason.
    LtypeGen { enabled: bool },
    /// `REVERSE` / `R`: reverse vertex order and bulges.
    Reverse,
    /// `UNDO` / `U`: apply the document undo step (this build has no
    /// in-command PEDIT option stack).
    Undo,
}
/// One `PEDIT Edit vertex` sub-menu action.
///
/// AutoCAD's `Edit vertex` sub-menu is interactive: a marked vertex moves with
/// `Next`/`Previous` and every action applies to the mark. This build has no
/// in-command marker state, so the typed form **names the vertex (and point)
/// explicitly** — one action per command line, applied to the stored vertex
/// list in one transaction. Indices are 0-based into the stored vertex array.
///
/// `Tangent` acts on data this build does not model (a stored fit tangent) and
/// is a stable named refusal. `Width` accepts the per-vertex start/end pair
/// (DXF groups 40/41); the domain stores one **uniform** width, so only the
/// pair's representable case (`start == end` on a single-segment polyline) is
/// written, and any taper is refused by name.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PeditVertexAction {
    /// `NEXT <from>`: report the vertex after `from` (wraps on a closed ring).
    Next { from: usize },
    /// `PREVIOUS <from>`: report the vertex before `from` (wraps on a closed
    /// ring).
    Previous { from: usize },
    /// `INSERT <after> <x> <y> [z]`: insert a vertex on the segment that starts
    /// at vertex `after`, at the projection of the typed point. The curve's
    /// shape is preserved exactly (a bulged segment splits into two arcs of the
    /// same circle); a point that projects onto another segment is refused.
    Insert { after: usize, point: Point3 },
    /// `MOVE <vertex> <x> <y> [z]`: move one vertex to the typed point; the
    /// segment bulges are kept (a bulge is defined by its two endpoints).
    Move { vertex: usize, point: Point3 },
    /// `STRAIGHTEN <first> <last>`: remove the vertices strictly between
    /// `first` and `last` and make `first → last` a straight segment.
    Straighten { first: usize, last: usize },
    /// `TANGENT <vertex> <degrees>`: named capability refusal (no stored
    /// fit-tangent field on a polyline).
    Tangent { vertex: usize, angle_degrees: f64 },
    /// `WIDTH <segment> <start> <end>`: the per-vertex start/end widths of one
    /// segment (DXF groups 40/41).
    ///
    /// The domain stores a single uniform width, so the only exact write is a
    /// `start == end` pair on a polyline with that one segment: the pair **is**
    /// the constant width. A taper (`start != end`) or a per-segment width that
    /// would differ from the other segments is refused by name
    /// (`pedit.vertex_width_unsupported`), never averaged or flattened.
    Width {
        segment: usize,
        start_width: f64,
        end_width: f64,
    },
    /// `WIDTH` with no arguments: names the required `<segment> <start> <end>`
    /// typed form (this build has no interactive vertex marker prompt).
    WidthNeedsArguments,
}
/// The typed `PEDIT Edit vertex` request (see [`PeditVertexAction`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeditVertexCommand {
    pub action: PeditVertexAction,
}
/// The input of one full `PEDIT <option>` invocation.
///
/// [`convert`](Self::convert) is the `PEDITACCEPT` answer: `true` converts the
/// selected LINE/ARC/SPLINE into a polyline before the option runs; `false`
/// keeps the named `pedit.not_polyline` refusal. This build has no dialog, so
/// the answer is part of the typed command line rather than an interactive
/// prompt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeditEditCommand {
    pub option: PeditEditOption,
    /// The `PEDITACCEPT` answer (convert LINE/ARC/SPLINE, then apply the option).
    pub convert: bool,
}
/// Which JOIN input mode the command line selected.
///
/// `SourceObject` is AutoCAD's default: the **first** picked object's type
/// decides the accepted kinds and the result type. `Multiple` is the explicit
/// `JOIN MULTIPLE` mode where the whole selection is classified together
/// (this is the only mode where a LINE plus an ARC becomes a POLYLINE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinMode {
    SourceObject,
    Multiple,
}
/// The typed options of the AutoCAD 2026 `JOIN` command.
///
/// A bare `JOIN` (`CommandPayload::None`) is
/// `JoinOptions { close: false, mode: SourceObject }`. `close` is AutoCAD's
/// `Close` sub-option (form a CIRCLE/ELLIPSE when the picks close a full turn).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JoinOptions {
    pub close: bool,
    pub mode: JoinMode,
}
impl Default for JoinOptions {
    fn default() -> Self {
        JoinOptions {
            close: false,
            mode: JoinMode::SourceObject,
        }
    }
}
impl SelectionProperty {
    /// Parse one property word, ASCII case-insensitive. The accepted spellings
    /// include the DXF-style short names (`LTSCALE`) and the dialog labels.
    pub fn parse(text: &str) -> Option<Self> {
        let word: String = text
            .trim()
            .chars()
            .filter(|c| !c.is_ascii_whitespace() && *c != '_' && *c != '-')
            .collect();
        if word.eq_ignore_ascii_case("TYPE")
            || word.eq_ignore_ascii_case("OBJECTTYPE")
            || word.eq_ignore_ascii_case("CLASS")
        {
            Some(Self::Type)
        } else if word.eq_ignore_ascii_case("LAYER") {
            Some(Self::Layer)
        } else if word.eq_ignore_ascii_case("COLOR") || word.eq_ignore_ascii_case("COLOUR") {
            Some(Self::Color)
        } else if word.eq_ignore_ascii_case("LINETYPE") {
            Some(Self::Linetype)
        } else if word.eq_ignore_ascii_case("LINEWEIGHT") {
            Some(Self::Lineweight)
        } else if word.eq_ignore_ascii_case("LINETYPESCALE") || word.eq_ignore_ascii_case("LTSCALE")
        {
            Some(Self::LinetypeScale)
        } else if word.eq_ignore_ascii_case("TRANSPARENCY") {
            Some(Self::Transparency)
        } else if word.eq_ignore_ascii_case("SPACE") {
            Some(Self::Space)
        } else if word.eq_ignore_ascii_case("TEXT") || word.eq_ignore_ascii_case("CONTENT") {
            Some(Self::Text)
        } else if word.eq_ignore_ascii_case("NAME") || word.eq_ignore_ascii_case("BLOCKNAME") {
            Some(Self::Name)
        } else {
            None
        }
    }

    /// Whether the property is compared numerically by the relative operators.
    pub fn is_numeric(self) -> bool {
        matches!(
            self,
            Self::Lineweight | Self::LinetypeScale | Self::Transparency
        )
    }
}
