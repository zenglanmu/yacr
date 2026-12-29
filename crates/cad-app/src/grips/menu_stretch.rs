
/// The label key of the polyline-vertex `Stretch Vertex` row.
pub const MENU_STRETCH_VERTEX: &str = "grip.menu.stretch_vertex";
/// The label key of the plain `Stretch` row (segment midpoint / arc / hatch).
pub const MENU_STRETCH: &str = "grip.menu.stretch";
/// The label key of the `Add Vertex` row (pending).
pub const MENU_ADD_VERTEX: &str = "grip.menu.add_vertex";
/// The label key of the `Remove Vertex` row (pending).
pub const MENU_REMOVE_VERTEX: &str = "grip.menu.remove_vertex";
/// The label key of the `Convert to Arc` row (pending).
pub const MENU_CONVERT_TO_ARC: &str = "grip.menu.convert_to_arc";
/// The label key of the arc-endpoint `Lengthen` row.
pub const MENU_LENGTHEN: &str = "grip.menu.lengthen";
/// The label key of the hatch `Origin Point` row.
pub const MENU_ORIGIN_POINT: &str = "grip.menu.origin_point";
/// The label key of the hatch `Hatch Angle` row.
pub const MENU_HATCH_ANGLE: &str = "grip.menu.hatch_angle";
/// The label key of the hatch `Hatch Scale` row.
pub const MENU_HATCH_SCALE: &str = "grip.menu.hatch_scale";

/// Stable pending key of the `Add Vertex` row: no backend command exists.
pub const PENDING_ADD_VERTEX: &str = "grip.menu.pending.add_vertex";
/// Stable pending key of the `Remove Vertex` row: no backend command exists.
pub const PENDING_REMOVE_VERTEX: &str = "grip.menu.pending.remove_vertex";
/// Stable pending key of the `Convert to Arc` row: no backend command exists.
pub const PENDING_CONVERT_TO_ARC: &str = "grip.menu.pending.convert_to_arc";

/// The action a grip-menu row performs.
///
/// The three variants are deliberately different shapes: a mode row is always
/// executable in the model, a command row names a real [`CommandId`] (the host
/// still owns payload/option words), and a pending row can never be dispatched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GripMenuAction {
    /// Enter one of the five grip modes (or, for `Stretch Vertex`, the default
    /// `Stretch` mode under the vertex-specific label).
    Mode(GripMode),
    /// Run an existing backend command. The row names the command; a
    /// parameterized command's option word (for example `HATCHEDIT ANGLE`) is
    /// part of the host's payload, not of this row.
    Command(CommandId),
    /// A row this build cannot execute yet: the payload is the stable pending
    /// key of the refusal/disabled sentence.
    Pending(&'static str),
}

/// One row of an evidenced grip menu: a label key plus its action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GripMenuItem {
    /// Stable catalogue key of the row label.
    pub label_key: &'static str,
    /// What the row does (mode, real command, or pending).
    pub action: GripMenuAction,
}

impl GripMenuItem {
    /// A row that enters `mode` under `label_key`.
    #[must_use]
    pub const fn mode(label_key: &'static str, mode: GripMode) -> Self {
        Self {
            label_key,
            action: GripMenuAction::Mode(mode),
        }
    }

    /// A row backed by `command`.
    #[must_use]
    pub const fn command(label_key: &'static str, command: CommandId) -> Self {
        Self {
            label_key,
            action: GripMenuAction::Command(command),
        }
    }

    /// A row that stays disabled under `pending_key`.
    #[must_use]
    pub const fn pending(label_key: &'static str, pending_key: &'static str) -> Self {
        Self {
            label_key,
            action: GripMenuAction::Pending(pending_key),
        }
    }

    /// The stable pending key, when the row cannot run in this build.
    #[must_use]
    pub const fn pending_key(self) -> Option<&'static str> {
        match self.action {
            GripMenuAction::Pending(key) => Some(key),
            GripMenuAction::Mode(_) | GripMenuAction::Command(_) => None,
        }
    }

    /// Whether this row is a pending (always-disabled) row.
    #[must_use]
    pub const fn is_pending(self) -> bool {
        self.pending_key().is_some()
    }
}

/// The handle contexts that have a screenshot-backed menu table.
///
/// Only four contexts exist because only four have evidence; see the module doc.
/// Adding a variant is a claim that a new screenshot exists, not a code detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GripMenuContext {
    /// A polyline's stored vertex handle (`Stretch Vertex` / `Add Vertex` /
    /// `Remove Vertex`).
    PolylineVertex,
    /// A polyline segment's midpoint handle — **no such handle exists in this
    /// build**, so the table is model-only evidence (see the module doc).
    PolylineSegmentMidpoint,
    /// An arc's start/end endpoint handle (`Stretch` / `Lengthen`).
    ArcEndpoint,
    /// A hatch grip — **hatches expose no handle in this build**, so the table is
    /// model-only evidence (see the module doc).
    Hatch,
}

/// Every context with screenshot evidence, in a fixed order for tests and
/// documentation.
pub const EVIDENCE_CONTEXTS: [GripMenuContext; 4] = [
    GripMenuContext::PolylineVertex,
    GripMenuContext::PolylineSegmentMidpoint,
    GripMenuContext::ArcEndpoint,
    GripMenuContext::Hatch,
];

impl GripMenuContext {
    /// The stable catalogue key naming this context (a diagnostic label, not a
    /// visible string).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::PolylineVertex => "grip.menu.context.polyline_vertex",
            Self::PolylineSegmentMidpoint => "grip.menu.context.polyline_segment_midpoint",
            Self::ArcEndpoint => "grip.menu.context.arc_endpoint",
            Self::Hatch => "grip.menu.context.hatch",
        }
    }
}

/// The polyline-vertex menu, in screenshot order.
const POLYLINE_VERTEX_MENU: [GripMenuItem; 3] = [
    GripMenuItem::mode(MENU_STRETCH_VERTEX, GripMode::Stretch),
    GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
    GripMenuItem::pending(MENU_REMOVE_VERTEX, PENDING_REMOVE_VERTEX),
];

/// The polyline-segment-midpoint menu, in screenshot order.
const POLYLINE_SEGMENT_MIDPOINT_MENU: [GripMenuItem; 3] = [
    GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
    GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
    GripMenuItem::pending(MENU_CONVERT_TO_ARC, PENDING_CONVERT_TO_ARC),
];

/// The arc-endpoint menu, in screenshot order.
const ARC_ENDPOINT_MENU: [GripMenuItem; 2] = [
    GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
    GripMenuItem::command(MENU_LENGTHEN, CommandId::Lengthen),
];

/// The hatch menu, in screenshot order.
///
/// `Origin Point` is backed by `HATCHSETORIGIN`; `Hatch Angle` / `Hatch Scale` by
/// the existing `HATCHEDIT` typed options (`ANGLE <deg>` / `SCALE <factor>`). The
/// row names the command only — the option word belongs to the host payload.
const HATCH_MENU: [GripMenuItem; 4] = [
    GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
    GripMenuItem::command(MENU_ORIGIN_POINT, CommandId::HatchSetOrigin),
    GripMenuItem::command(MENU_HATCH_ANGLE, CommandId::HatchEdit),
    GripMenuItem::command(MENU_HATCH_SCALE, CommandId::HatchEdit),
];

/// The evidenced rows for `context`, in menu order.
///
/// The return is a `'static` slice because the tables are compile-time constants;
/// a caller cannot get a partial or reordered table.
#[must_use]
pub fn menu_items(context: GripMenuContext) -> &'static [GripMenuItem] {
    match context {
        GripMenuContext::PolylineVertex => &POLYLINE_VERTEX_MENU,
        GripMenuContext::PolylineSegmentMidpoint => &POLYLINE_SEGMENT_MIDPOINT_MENU,
        GripMenuContext::ArcEndpoint => &ARC_ENDPOINT_MENU,
        GripMenuContext::Hatch => &HATCH_MENU,
    }
}

/// The evidenced menu context of one live `(entity, grip)` pair, if any.
///
/// The test is **both** halves of the identity, because the screenshot is for a
/// handle, not for an entity: a polyline's vertex has a menu but its (future)
/// midpoint or a stray kind does not, and an arc's **endpoint** has one while its
/// centre has none. The exhaustive `match` gives every other geometry/handle pair
/// `None`; there is no fallback that guesses a context.
#[must_use]
pub fn menu_context(entity: &DbEntity, grip: &Grip) -> Option<GripMenuContext> {
    match (&entity.geometry, grip.id.kind) {
        (SemanticGeometry::Polyline { .. }, GripKind::Vertex) => {
            Some(GripMenuContext::PolylineVertex)
        }
        (SemanticGeometry::Arc { .. }, GripKind::Endpoint) => Some(GripMenuContext::ArcEndpoint),
        _ => None,
    }
}

/// The evidenced rows for one live `(entity, grip)` pair.
///
/// An empty slice means "no object-specific rows were ever evidenced for this
/// handle", never "the handle is unknown" (the inputs are fully typed) and never
/// "the grip has no menu at all": the general five-mode menu from `grips/mode.rs`
/// still applies. The caller must not substitute a fabricated row for the empty
/// slice.
#[must_use]
pub fn grip_menu(entity: &DbEntity, grip: &Grip) -> &'static [GripMenuItem] {
    match menu_context(entity, grip) {
        Some(context) => menu_items(context),
        None => &[],
    }
}
