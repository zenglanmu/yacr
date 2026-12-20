#![allow(unused_imports, unused_macros)]
use super::*;

/// The first OFFSET prompt: a fixed offset distance, or `Through` (the pick
/// point defines the distance, so the offset passes through it).
///
/// `Through` is the **legacy** behaviour of the bare `CommandPayload::Offset`
/// variant: the side point both chooses the side and fixes the distance. A
/// fixed `Distance` keeps the pick as the side selector only.
// The variants are constructed by the option entry points, the typed grammar
// and the tests; `pub(crate)` use keeps the enum out of the host surface while
// `command_payload.rs` is at its line ceiling.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OffsetMode {
    /// A user-supplied constant distance (must be finite and positive).
    Distance(f64),
    /// Derive the distance from each pick point (AutoCAD's `Through` prompt).
    Through,
}
/// The OFFSET `Layer` option: where the new entities land.
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetLayer {
    /// The source entity's layer (the bare command's behaviour).
    Source,
    /// The current layer, resolved by the caller at capture time
    /// (`SessionState::active_layer`). The layer must exist.
    Current(LayerId),
}
/// The OFFSET `OFFSETGAPTYPE` option for polyline joins.
///
/// All three documented values are implemented: [`OffsetGapType::Sharp`]
/// (AutoCAD `OFFSETGAPTYPE` 0, the analytic miter join), [`OffsetGapType::Fillet`]
/// (1, a tangent arc of radius equal to the offset distance filling each real
/// gap) and [`OffsetGapType::Chamfer`] (2, a straight segment across each real
/// gap). Where two offset segments already cross (a concave corner) every value
/// keeps the miter, because there is no gap to fill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetGapType {
    Sharp,
    Fillet,
    Chamfer,
}
/// The complete OFFSET option set: the payload data behind the documented
/// `[Through/Erase/Layer]` first prompt and the `[Exit/Multiple/Undo]` side
/// point loop.
///
/// `side_points` is the `Multiple` loop: each point creates one offset from the
/// **same** source in the same transaction. There is no interactive prompt loop
/// in this build, so the loop is expressed as a list.
///
/// Wiring: [`crate::CommandPayload::OffsetOptions`] routes to
/// [`crate::Application::offset_entities_with_options`]; the typed `OFFSET`
/// argument lines store the session defaults and the capture map emits this
/// variant when they differ from the legacy defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct OffsetOptions {
    pub refs: Vec<SelectionRef>,
    pub side_points: Vec<Point3>,
    pub mode: OffsetMode,
    /// AutoCAD `Erase`: delete the source after every offset is created, in the
    /// same transaction / undo step.
    pub erase_source: bool,
    pub layer: OffsetLayer,
    pub gap: OffsetGapType,
}
/// The complete MIRROR option set.
///
/// `mirrortext` is AutoCAD's `MIRRTEXT`: `false` keeps a reflected text run
/// readable (the position mirrors, the glyph order does not reverse), `true`
/// would mirror the glyphs themselves.
///
/// Wiring: like [`OffsetOptions`], [`crate::CommandPayload::MirrorOptions`]
/// routes to [`crate::Application::mirror_entities_with_options`]; a bare
/// `Mirror` payload keeps the defaults and delegates to the same entry point.
#[derive(Debug, Clone, PartialEq)]
pub struct MirrorOptions {
    pub refs: Vec<SelectionRef>,
    pub axis_start: Point3,
    pub axis_end: Point3,
    /// `MIRRTEXT`: `false` keeps text readable (the default); `true` toggles the
    /// stored glyph-mirror bit and turns the baseline a half turn.
    pub mirrortext: bool,
    /// AutoCAD's `Erase source objects? Yes/No`.
    pub erase_source: bool,
}
/// The input of a DIMBASELINE/DIMCONTINUE command (ADR 0017 decision C, P5f):
/// the picked linear base dimension plus the N picked points, in pick order.
///
/// Boxed inside [`crate::CommandPayload::DimChain`] so the command enum stays
/// small (the same reason `TwoLineCommand` is boxed).
/// Which of the two commands it is comes from the [`crate::CommandId`], so the
/// payload carries no kind field (a second source of truth).
///
/// The base is the ref resolved **at pick time**; the command re-reads it, so a
/// base that was deleted (or replaced) since the pick is refused by name and
/// nothing is written. The entity stores **no** base identity and no row index
/// (the ADR's non-associative boundary): each created dimension is an ordinary,
/// independent `DIMENSION`.
pub struct DimensionChainCommand {
    pub base: SelectionRef,
    /// The picked points in pick order; the command refuses an empty list.
    pub points: Vec<Point3>,
}
/// The input of a `GRIPSTRETCH` command: a handle drag on one or more hot
/// handles (multi-hot `Stretch`).
///
/// `id` is the handle resolved at pick time (which entity, which kind of handle,
/// which one — see [`crate::grips::GripId`]) and `to` the world point the drag
/// resolved to. Boxed inside [`crate::CommandPayload::GripStretch`] so the
/// payload enum stays small (the same reason [`TwoLineCommand`] and
/// [`DimensionChainCommand`] are boxed).
///
/// `others` carries the **other** hot handles of a multi-hot `Stretch` session
/// (empty for the single-handle gesture). Each one moves by the same
/// displacement as `id` (`to - id`'s current handle position), addressed by its
/// own `kind`/`index`; the command re-resolves every id against the current
/// geometry and stages at most one update per affected entity in one
/// transaction, so a coincident vertex at another index is never moved by a
/// position match. An id listed twice is applied once.
///
/// `id` is a caller-held reference into geometry that may have moved or been
/// deleted since it was read, so the command re-reads the entity and re-validates
/// the handle against the **current** geometry instead of trusting it.
#[derive(Debug, Clone, PartialEq)]
pub struct GripStretchCommand {
    pub id: GripId,
    pub to: Point3,
    /// Additional hot handles moved by the same displacement (`id` excluded).
    pub others: Vec<GripId>,
}
/// The named-object kind a `PURGE`/`RENAME` line targets.
///
/// `RENAME` addresses every kind with a post-import write API; `PURGE` covers
/// layers, blocks, text styles, linetypes, dimension styles and multileader
/// styles, so any other kind is refused by name rather than silently ignored or
/// treated as a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedObjectKind {
    Layer,
    Block,
    Style,
    Linetype,
    /// The `DB.DIMSTYLE` table (post-import write API exists).
    DimStyle,
    /// The `DB.MLEADERSTYLE` table (post-import write API exists).
    MLeaderStyle,
}
/// The target of a `PURGE` line.
///
/// `All` is the bare `PURGE` form: every kind the build can safely purge is
/// attempted and the kinds without a delete API are reported by name. An
/// explicit `Layer`/`Block`/`Style`/`Linetype`/`DimStyle`/`MLeaderStyle`/
/// `Material`/`Group` narrows the attempt to that kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurgeTarget {
    All,
    Layer,
    Block,
    Style,
    Linetype,
    DimStyle,
    MLeaderStyle,
    Material,
    /// Empty persisted groups (`tables/groups.json`); a group with members is
    /// in use and stays.
    Group,
}
/// The input of a typed `RENAME <kind> <old> <new>` line.
///
/// Names are passed through verbatim: the database trims and validates them, so
/// an empty, illegal or duplicate name is refused there rather than repaired
/// here. A name containing whitespace must be quoted on the command line; the
/// `cad-ui-core` parser owns that tokenisation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameCommand {
    pub kind: NamedObjectKind,
    pub old: String,
    pub new: String,
}
/// The option of a typed `LAYERSTATE <option>` line: `SAVE <name>`,
/// `SAVE "<name>" [DESCRIPTION "<text>"] [MASK <mask>]`, `UPDATE <name>`,
/// `RENAME <old> <new>`, `RESTORE <name>`, `RESTORE "<name>" MASK <mask>`,
/// `LIST`, `DELETE <name>`, `EXPORT <name> <path.las>` or
/// `IMPORT <path.las> [REPLACE]` (grammar in `cad-ui-core`; the two file
/// options are handled by the session's host-file bridge).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerStateCommand {
    /// Snapshot the layer attributes, active layer and overrides.
    Save(String),
    /// Snapshot the current layer table under `name` with an optional
    /// description and restore mask (`None` keeps the documented default:
    /// empty description, full mask, raw space 0).
    SaveWithMetadata {
        name: String,
        description: Option<String>,
        restore_mask: Option<i32>,
    },
    /// Replace an existing state with the current layer table, keeping the
    /// existing description/mask unless the option supplies a new value.
    Update {
        name: String,
        description: Option<String>,
        restore_mask: Option<i32>,
    },
    /// Rename one stored state in place (order, layers and metadata kept).
    Rename { old: String, new: String },
    /// Apply a saved snapshot (layer-table write; records one layer-patch undo
    /// step for the changed rows). The stored `restore_mask` decides which
    /// properties are applied; the active layer is restored independently of the
    /// mask when it still exists and would be visible.
    Restore(String),
    /// Apply a saved snapshot with an explicit restore mask instead of the
    /// stored one (`RESTORE "<name>" MASK <mask>`); the reported mask is also
    /// written back to the state, preserving unknown upper bits.
    RestoreWithMask { name: String, restore_mask: i32 },
    /// Report the saved names; writes nothing.
    List,
    /// Drop one saved snapshot.
    Delete(String),
    /// Import one decoded `.las` state (with the `REPLACE` decision) into the
    /// session store after the drawing-level validation.
    Import(crate::layer_state_las::LayerStateImportCommand),
}
/// The camera target of a typed `VPOINT` line.
///
/// The six plain words reuse the existing standard-view path (`TOP` is the 2D
/// plan); the vector form names a viewing direction in world coordinates and
/// always produces a 3D observation. A zero or non-finite vector is refused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VPointInput {
    /// `TOP|BOTTOM|FRONT|BACK|LEFT|RIGHT`.
    Standard(crate::StandardView),
    /// `<x> <y> <z>`, the eye direction from the target.
    Vector(Point3),
}
/// The axis a DIMORDINATE measures (ADR 0017 decision C/E, P5e).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrdinateAxis {
    /// X ordinate: group 70 bit `0x40` set.
    X,
    /// Y ordinate: group 70 bit `0x40` clear.
    Y,
}
/// The input of a DIMORDINATE command (ADR 0017 decision C, P5e): the feature
/// point, the leader endpoint and an optional explicit axis.
///
/// `axis = None` is the interactive form and applies the documented auto rule —
/// "if the Y difference is greater, measure the X ordinate" — comparing the
/// feature and leader points. Autodesk does not state the equal case; our
/// declared reading is **Y** (the documented rule's "otherwise" branch).
#[derive(Debug, Clone, PartialEq)]
pub struct OrdinateDimensionCommand {
    pub feature: Point3,
    pub leader: Point3,
    pub axis: Option<OrdinateAxis>,
}
/// The 2026-11-07 annotation/group batch. Grouped into one
/// [`crate::CommandPayload::Annotation`] variant so the payload enum stays inside
/// the file-size budget; every contract lives in
/// [`crate::command_id::annot_batch`].
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotationBatchPayload {
    /// `GROUP CREATE|LIST|DELETE <name>`; bare `GROUP` is `None` and lists.
    Group(GroupCommand),
    /// `UNGROUP <name>`.
    Ungroup(String),
    /// `GROUPEDIT <name> ADD|REMOVE|RENAME <arg>`.
    GroupEdit(GroupEditCommand),
    /// `QLEADER` / `LEADER` typed geometry and text.
    Leader(LeaderCommand),
    /// `TEXTFIT <target width>`.
    TextFit(TextFitCommand),
    /// `HATCHSETORIGIN <x> <y>`.
    HatchSetOrigin(HatchOriginCommand),
    /// The 2026-11 text/draw utilities (`REVCLOUD`, `WIPEOUT`, `TEXTMASK`,
    /// `TXT2MTXT`) grouped here so `CommandPayload` keeps its file-size budget.
    Utility(Box<UtilityPayload>),
}
/// The typed option of a `GROUP` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupCommand {
    /// Capture the current selection under a new session-only name.
    Create(String),
    /// Report every stored name (read-only).
    List,
    /// Remove one named group; the entities are retained.
    Delete(String),
}
/// The typed option of a `GROUPEDIT` line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupEditCommand {
    /// Add the current selection, or these typed model entity ids when the
    /// selection is empty.
    Add { name: String, entities: Vec<u128> },
    /// Remove the current selection, or these typed model entity ids.
    Remove { name: String, entities: Vec<u128> },
    /// Rename the group; membership is unchanged.
    Rename { name: String, new_name: String },
}
/// The input of a `TEXTFIT <target width>` line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextFitCommand {
    /// The requested estimated width in drawing units.
    pub target_width: f64,
}
/// The input of a `HATCHSETORIGIN <x> <y>` line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HatchOriginCommand {
    pub x: f64,
    pub y: f64,
}
/// The typed operation of one `MOCORO` line over the current selection.
///
/// This is the complete, non-interactive operation: there is no in-command
/// option loop or gizmo. `Copy` keeps the sources and inserts translated clones;
/// the other three transform the selection in place. All reuse the existing
/// `COPY`/`MOVE`/`ROTATE`/`SCALE` write paths and therefore their refusal rules.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MocoroCommand {
    /// `MOCORO MOVE <dx> <dy>`: translate in place.
    Move { delta: Point3 },
    /// `MOCORO COPY <dx> <dy>`: translated clones, sources retained.
    Copy { delta: Point3 },
    /// `MOCORO ROTATE <basex> <basey> <degrees>`: rotate in place.
    Rotate { base: Point3, degrees: f64 },
    /// `MOCORO SCALE <basex> <basey> <factor>`: scale in place.
    Scale { base: Point3, factor: f64 },
}
/// The typed option of one `LINETYPE` line.
///
/// `Create`/`Delete` write the drawing's linetype **table** (one transaction /
/// one undo step each); `List` is read-only and `Set` delegates to the single
/// entity-property write path. The pattern is the DXF group-49 element list: a
/// positive length is a dash, a negative one a gap, `0.0` a dot.
#[derive(Debug, Clone, PartialEq)]
pub enum LinetypeCommand {
    /// `LINETYPE LIST`: read-only report of the drawing's linetype table.
    List,
    /// `LINETYPE SET <name>`: write that linetype to every selected entity.
    Set(String),
    /// `LINETYPE CREATE <name> <dash>,<gap>,… [DESCRIPTION <text>]`.
    ///
    /// `description` is carried so the payload can express the DXF `2` field, but
    /// this build's linetype row has no description column: a non-empty value is
    /// the named `linetype.description_not_modelled` refusal rather than a silent
    /// drop (see `app_drawing::extras_batch::linetype`).
    Create {
        name: String,
        description: Option<String>,
        /// Group-49 element lengths in drawing units (positive dash, negative
        /// gap). Validated by the database: at least one element, every element
        /// finite and non-zero, and at least one visible dash.
        pattern: Vec<f64>,
    },
    /// `LINETYPE DELETE <name>`: remove one unused linetype row.
    Delete { name: String },
}
/// The optional property dimensions `SELECTSIMILAR` compares.
///
/// The modelled dimensions are **layer**, **colour**, **linetype**,
/// **linetype scale**, **lineweight**, **plot style**, **name** (block
/// references) and **object style** (text/dimension style). Object type is not
/// a toggle: only objects of the same type are considered at all.
///
/// The default mirrors AutoCAD's `SELECTSIMILARMODE` default `130` = **Layer +
/// Name**; every other dimension is opt-in. Plot style is resolved from the
/// entity's **effective layer** (entity-level plot style is not modelled in
/// this build). Transparency is deliberately *not* an AutoCAD similarity
/// criterion and has no field here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectSimilarSettings {
    /// Compare the entity's effective layer id (on by default).
    pub layer: bool,
    /// Compare the stored display colour (`EntityColor`).
    pub color: bool,
    /// Compare the stored display linetype (`EntityLineType`).
    pub linetype: bool,
    /// Compare the stored display lineweight (`EntityLineWeight`).
    pub lineweight: bool,
    /// Compare the sanitized entity linetype scale
    /// (`EntityRenderAttributes::linetype_scale`).
    pub linetype_scale: bool,
    /// Compare the plot-style name of the entity's **effective layer** (the
    /// entity-level plot style is not modelled).
    pub plot_style: bool,
    /// Compare the block name of `INSERT` references (AutoCAD's **Name**).
    pub name: bool,
    /// Compare the text style (TEXT/MTEXT) or dimension style (DIMENSION)
    /// name (AutoCAD's **Object style**).
    pub object_style: bool,
}
impl Default for SelectSimilarSettings {
    fn default() -> Self {
        // AutoCAD's default `SELECTSIMILARMODE` 130 = Layer + Name.
        SelectSimilarSettings {
            layer: true,
            color: false,
            linetype: false,
            lineweight: false,
            linetype_scale: false,
            plot_style: false,
            name: true,
            object_style: false,
        }
    }
}
/// The per-property `MATCHPROP` Settings subset.
///
/// [`Default`] copies every modelled property, matching AutoCAD's Match
/// Properties defaults. `basic` is the master switch for the Basic group
/// (colour, layer, linetype, linetype scale, lineweight, transparency); the
/// three Special groups are gated separately and only apply when the source and
/// destination are both of the group's object class.
///
/// `linetype_scale` is the entity's own scale factor, which this build stores
/// beside the linetype (`EntityRenderAttributes::linetype_scale`, mirrored
/// inside `EntityLineType::Explicit`); it is a separate toggle because AutoCAD's
/// dialog lists it separately. Plot style and thickness are **not modelled** on
/// an entity in this build, so they have no field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchPropSettings {
    /// The Basic group master switch.
    pub basic: bool,
    pub layer: bool,
    pub color: bool,
    pub linetype: bool,
    pub lineweight: bool,
    pub transparency: bool,
    pub linetype_scale: bool,
    /// Text Special group: copy the TEXT/MTEXT style reference (never height).
    pub text_style: bool,
    /// Dimension Special group: copy the DIMENSION style reference/snapshot
    /// (never overrides).
    pub dimension_style: bool,
    /// Hatch Special group: copy pattern/angle/scale/style (never the origin).
    pub hatch: bool,
}
impl Default for MatchPropSettings {
    fn default() -> Self {
        MatchPropSettings {
            basic: true,
            layer: true,
            color: true,
            linetype: true,
            lineweight: true,
            transparency: true,
            linetype_scale: true,
            text_style: true,
            dimension_style: true,
            hatch: true,
        }
    }
}
/// The `SETBYLAYER` options: AutoCAD's **Include blocks** switch.
///
/// The default is `false`, matching the bare command (only the selected
/// top-level entities are reset). `true` recurses into every selected `INSERT`
/// and rewrites the display attributes of its block members through the same
/// transaction/undo step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SetByLayerSettings {
    pub include_blocks: bool,
}
