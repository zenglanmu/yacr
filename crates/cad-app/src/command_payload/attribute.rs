//! Block-attribute command payloads (ADR-0055 M3).
//!
//! These are the **typed inputs** of the attribute command family. They carry
//! data only: [`crate::app_drawing::attribute_commands`] validates every field
//! against the authoritative drawing and then writes or refuses. The
//! definitions/values themselves live in `cad-domain`; this module never
//! duplicates their shape.
//!
//! The grammar that fills these fields is `cad-ui-core`'s typed-line parser
//! (`session::commands::attribute`). A host may also construct a payload
//! directly (tests and IPC do), and the command layer re-validates it either
//! way.

use cad_domain::{AttributeFlags, Point3, TextAlignH, TextAlignV};

/// What one `ATTDEF`/`ATTREDEF` invocation defines.
///
/// `order: None` appends after the block's current highest order; `Some` stores
/// the given key verbatim (equal keys are legal — the stable member order then
/// breaks the tie, exactly like [`cad_db::DrawingDatabase::default_attribute_values`]).
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeDefinitionCommand {
    /// The target block **name**; resolved by the command layer with the
    /// database's one name rule (exact, then ASCII case-insensitive).
    pub block: String,
    pub tag: String,
    pub prompt: String,
    pub default_value: String,
    pub flags: AttributeFlags,
    pub order: Option<u32>,
    pub position: Point3,
    pub height: f64,
    pub rotation: f64,
    pub width_factor: f64,
    pub wrap_width: Option<f64>,
    pub oblique: f64,
    /// `BACKWARDS`: DXF group 71 bit 2, mirror the whole run in X.
    pub backwards: bool,
    /// `UPSIDE_DOWN`: DXF group 71 bit 4, mirror the whole run in Y.
    pub upside_down: bool,
    /// `STYLE <name>`: the text style the definition resolves through; `None`
    /// keeps the session's current text style (the historical behaviour).
    pub style: Option<String>,
    /// `JUSTIFY <horizontal> <vertical>`: the definition's text alignment.
    pub h_align: TextAlignH,
    pub v_align: TextAlignV,
}

impl Default for AttributeDefinitionCommand {
    fn default() -> Self {
        AttributeDefinitionCommand {
            block: String::new(),
            tag: String::new(),
            prompt: String::new(),
            default_value: String::new(),
            flags: AttributeFlags::default(),
            order: None,
            position: Point3::default(),
            height: 1.0,
            rotation: 0.0,
            width_factor: 1.0,
            wrap_width: None,
            oblique: 0.0,
            backwards: false,
            upside_down: false,
            style: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
        }
    }
}

/// Which references a value edit reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeEditScope {
    /// The current selection; every selected object must be a direct reference
    /// to the named block. The individual commands additionally require exactly
    /// one reference.
    Selection,
    /// Every `INSERT` of the block in the document, nested references included
    /// (`GATTE`, `-ATTEDIT`).
    AllInstances,
}

/// One `TAG <new value>` assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeAssignment {
    pub tag: String,
    pub value: String,
}

/// What one `ATTEDIT`/`-ATTEDIT`/`EATTEDIT`/`ATTIPEDIT`/`GATTE` invocation edits.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeEditCommand {
    pub block: String,
    pub assignments: Vec<AttributeAssignment>,
    pub scope: AttributeEditScope,
    /// `EATTEDIT` also lets the value's text placement move; `None` leaves the
    /// stored placement untouched. A definition flagged `locked_position`
    /// refuses a non-`None` position (`attribute.locked_position`) before any
    /// write.
    pub position: Option<Point3>,
    /// `EATTEDIT` text height override; `None` keeps the stored height.
    pub height: Option<f64>,
    /// `EATTEDIT` text rotation in radians; `None` keeps the stored rotation.
    pub rotation: Option<f64>,
    /// `EATTEDIT STYLE <name>`: the value's text style; an unknown style is
    /// refused by name.
    pub style: Option<String>,
    /// `EATTEDIT JUSTIFY <h> <v>`: the value's text alignment.
    pub h_align: Option<TextAlignH>,
    pub v_align: Option<TextAlignV>,
    /// `EATTEDIT WIDTH <factor>`: horizontal width scale.
    pub width_factor: Option<f64>,
    /// `EATTEDIT OBLIQUE <degrees>`: oblique angle in radians.
    pub oblique: Option<f64>,
    /// `EATTEDIT BACKWARDS ON|OFF`: mirror the text run in X (DXF group 71
    /// bit 2); `None` keeps the stored flag.
    pub backwards: Option<bool>,
    /// `EATTEDIT UPSIDEDOWN ON|OFF`: mirror the text run in Y (DXF group 71
    /// bit 4); `None` keeps the stored flag.
    pub upside_down: Option<bool>,
    /// `EATTEDIT WRAP <width>`: linear wrap boundary; `Some(0.0)` clears it.
    pub wrap_width: Option<f64>,
    /// `EATTEDIT ANNOTATIVE ON|OFF`: the value's own annotative flag.
    pub annotative: Option<bool>,
    /// `EATTEDIT LAYER <name>`: the value's layer; refused on a locked layer.
    pub layer: Option<String>,
    /// `EATTEDIT COLOR <token>`: ByLayer/ByBlock/aci:N/#RRGGBB.
    pub color: Option<String>,
    /// `EATTEDIT LINETYPE <token>`: ByLayer/ByBlock/a table linetype name.
    pub linetype: Option<String>,
    /// `EATTEDIT LINEWEIGHT <token>`: ByLayer/ByBlock/Default/a millimetre value.
    pub lineweight: Option<String>,
}

impl Default for AttributeEditCommand {
    fn default() -> Self {
        AttributeEditCommand {
            block: String::new(),
            assignments: Vec::new(),
            scope: AttributeEditScope::Selection,
            position: None,
            height: None,
            rotation: None,
            style: None,
            h_align: None,
            v_align: None,
            width_factor: None,
            oblique: None,
            backwards: None,
            upside_down: None,
            wrap_width: None,
            annotative: None,
            layer: None,
            color: None,
            linetype: None,
            lineweight: None,
        }
    }
}

impl AttributeEditCommand {
    /// Whether the payload carries any text-option or property edit beside the
    /// value assignments.
    pub fn has_option_edits(&self) -> bool {
        self.height.is_some()
            || self.rotation.is_some()
            || self.style.is_some()
            || self.h_align.is_some()
            || self.v_align.is_some()
            || self.width_factor.is_some()
            || self.oblique.is_some()
            || self.backwards.is_some()
            || self.upside_down.is_some()
            || self.wrap_width.is_some()
            || self.annotative.is_some()
            || self.layer.is_some()
            || self.color.is_some()
            || self.linetype.is_some()
            || self.lineweight.is_some()
    }
}

/// One row of an `ATTIN` import: a value to write onto one `INSERT`.
///
/// `entity` is the decimal [`cad_domain::EntityId`] of the target `INSERT` (the
/// stable in-drawing identity; a source handle is optional and not used as a
/// key). `block` is the referenced block's registered name, carried so the
/// command layer can refuse a row whose block disagrees with the `INSERT`'s
/// actual block instead of writing it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeImportRow {
    pub block: String,
    pub entity: u128,
    pub tag: String,
    pub value: String,
}

/// `ATTIN <path.csv>`: the parsed rows of one attribute-value file.
///
/// The path is consumed by the session (the host half); this payload is the
/// **validated file content**. The command layer treats the whole row list as
/// one transaction and one undo step, so a file that changes several `INSERT`s
/// never fans out into several commands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeImportCommand {
    pub rows: Vec<AttributeImportRow>,
}

/// `ATTSYNC`: the block whose definition is propagated to its references.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeSyncCommand {
    pub block: String,
}

/// `BATTORDER`: the block and its complete new tag order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeOrderCommand {
    pub block: String,
    pub tags: Vec<String>,
}

/// `BATTMAN EDIT`: one definition-level patch of a single `ATTDEF` member.
///
/// Each `Some` field replaces the stored definition value; `None` leaves the
/// stored value untouched. The fields are exactly the ones the definition model
/// stores (`tag`, `prompt`, `default_value`, the six group-70 flag bits plus
/// the minor-74 `multiple_lines` flag). `multiple_lines` travels inside
/// [`AttributeFlags`] (`MODES MULTILINE`), like every other flag.
///
/// A tag rename also migrates every referencing `INSERT`'s stored value tag; the
/// command layer owns that migration and never relies on a display cache. A
/// `constant` definition refuses a tag or mode change (`attribute.constant_tag`
/// / `attribute.constant_mode`), as the reference manager does.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeManagerEditCommand {
    /// The target block **name**, resolved with the database's one name rule.
    pub block: String,
    /// The definition tag addressed by the edit (ASCII case-insensitive).
    pub tag: String,
    /// `TAG <new-tag>`: the new stored tag; `None` keeps the current one.
    pub new_tag: Option<String>,
    /// `PROMPT <text>`: the new insertion prompt; `None` keeps the current one.
    pub prompt: Option<String>,
    /// `DEFAULT <text>`: the new default value; `None` keeps the current one.
    pub default_value: Option<String>,
    /// `MODES <list>`: the complete new flag set; `None` keeps the current
    /// flags. The grammar decodes the list into all six stored bits, so a
    /// payload always carries a complete set rather than a partial toggle.
    pub flags: Option<AttributeFlags>,
}

/// `BATTMAN REMOVE <block> <tag>`: remove one attribute definition.
///
/// The last attribute definition of a block cannot be removed
/// (`attribute.last_attribute`); a successful removal drops the definition
/// member and every referencing `INSERT`'s stored value for that tag in one
/// transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeManagerRemoveCommand {
    /// The target block **name**, resolved with the database's one name rule.
    pub block: String,
    /// The definition tag to remove (ASCII case-insensitive).
    pub tag: String,
}

/// `BATTMAN APPLY <block>`: apply the block's attribute definition changes to
/// every existing reference (the manager's Apply action).
///
/// This is the manager-side propagation distinct from `ATTSYNC`: it rewrites
/// every referencing `INSERT` from the current definitions in one transaction,
/// preserving each stored value (constant definitions reset to their default,
/// a missing tag is materialized, a `locked_position` placement is kept) and
/// reports stale values. The session's "Apply changes to existing references"
/// switch gates this command; `ATTSYNC` deliberately ignores that switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeManagerApplyCommand {
    /// The target block **name**, resolved with the database's one name rule.
    pub block: String,
}

/// The `ATTDISP` display mode (AutoCAD's `Normal`/`On`/`Off`).
///
/// This is a **session display setting**, not document data: it never writes the
/// drawing, bumps no revision and records no undo step. `Normal` draws visible
/// values and honours a definition's `invisible` flag; `On` draws every value;
/// `Off` hides every value. The renderer lane (ADR-0055 M2) consumes this mode;
/// the command layer only stores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeDisplayMode {
    Normal,
    On,
    Off,
}

impl AttributeDisplayMode {
    /// The stable uppercase token used by the command line and diagnostics.
    pub fn as_str(self) -> &'static str {
        match self {
            AttributeDisplayMode::Normal => "NORMAL",
            AttributeDisplayMode::On => "ON",
            AttributeDisplayMode::Off => "OFF",
        }
    }
}

/// One block-attribute command payload (ADR-0055 M3).
///
/// The selectors keep their own `ExtendedCommandId`, but their inputs share one
/// payload family so the command layer can route one typed value and the
/// host-facing enum gains exactly one variant.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeCommand {
    /// `ATTDEF` / `-ATTDEF` / `ATTREDEF`.
    Definition(AttributeDefinitionCommand),
    /// `ATTEDIT` / `-ATTEDIT` / `EATTEDIT` / `ATTIPEDIT` / `GATTE`.
    Edit(AttributeEditCommand),
    /// `ATTIN <path.csv>`: every row of one file in one transaction.
    Import(AttributeImportCommand),
    /// `ATTSYNC`.
    Sync(AttributeSyncCommand),
    /// `BATTORDER`.
    Order(AttributeOrderCommand),
    /// `BATTMAN EDIT`: a definition-level tag/prompt/default/mode patch.
    ManagerEdit(AttributeManagerEditCommand),
    /// `BATTMAN REMOVE`: remove one definition tag and its stored values.
    ManagerRemove(AttributeManagerRemoveCommand),
    /// `BATTMAN APPLY`: apply definition changes to existing references.
    ManagerApply(AttributeManagerApplyCommand),
    /// `ATTDISP`.
    Display(AttributeDisplayMode),
}
