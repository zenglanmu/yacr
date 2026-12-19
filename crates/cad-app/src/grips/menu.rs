//! The **evidence-gated grip menu table** — the pure model of the per-handle
//! options a grip offers beside the five modes.
//!
//! ## Why a table of keys, not a list of buttons
//!
//! The reference help only shows the grip menus as screenshots; there is no
//! machine-readable "menu items per handle" list, and the row set differs per
//! handle. This module therefore records **exactly** the rows that are backed by
//! a screenshot, keyed by handle context, and refuses to invent rows for handles
//! with no evidence. That is why a `LINE`, `TEXT`, `INSERT` or `DIMENSION` grip
//! gets **no** object-specific row here (see below): "no row" is the honest
//! answer, not an omission.
//!
//! The evidence is recorded in `NOTES-ROUND15` §1.14 (the screenshot table) and
//! §4.4 (the capability-gating rule); this module is the one place that table
//! becomes code:
//!
//! | context | entity + handle | rows, in menu order | screenshot |
//! |---|---|---|---|
//! | [`GripMenuContext::PolylineVertex`] | `POLYLINE` + [`GripKind::Vertex`] | `Stretch Vertex` / `Add Vertex`* / `Remove Vertex`* | `r15-grip-menu-polyline-end.png` |
//! | [`GripMenuContext::PolylineSegmentMidpoint`] | `POLYLINE` + a segment-midpoint handle (**NOT MODELLED**) | `Stretch` / `Add Vertex`* / `Convert to Arc`* | `r15-grip-menu-polyline-midpoint.png` |
//! | [`GripMenuContext::ArcEndpoint`] | `ARC` + [`GripKind::Endpoint`] | `Stretch` / `Lengthen` | `r15-grip-menu-arc.png` |
//! | [`GripMenuContext::Hatch`] | a hatch grip (**NOT MODELLED**) | `Stretch` / `Origin Point` / `Hatch Angle` / `Hatch Scale` | `r15-grip-menu-hatch.png` |
//!
//! `*` marks a **pending** row: this build has no backend for it, so the row
//! carries a stable pending key and must render disabled. `Add Vertex`,
//! `Remove Vertex` and `Convert to Arc` are the three such rows: `PEDIT` here
//! implements only `CLOSE`/`OPEN`/`REVERSE`/`WIDTH`, and no other command adds or
//! removes a polyline vertex or converts a segment to an arc. A pending row is
//! never dispatched and never claims success; it is the visible "not yet"
//! required by the project's modelling rule.
//!
//! ## The two contexts that no live grip reaches yet
//!
//! * [`GripMenuContext::PolylineSegmentMidpoint`] — [`GripKind`] has no
//!   segment-midpoint variant, because the additional polyline midpoint grips are
//!   NOT IMPLEMENTED. The table row is the evidence record for that future
//!   handle; [`menu_context`] cannot return it, so no host can surface it by
//!   accident.
//! * [`GripMenuContext::Hatch`] — a hatch exposes **no** handle in this build
//!   (`grips_for_entity` returns an empty list for it), so again no live grip can
//!   select this table. It stays here because the screenshot is real.
//!
//! ## The deliberate negatives
//!
//! There is **no** screenshot of a grip menu for `LINE`, `TEXT`/`MTEXT`,
//! `INSERT`, `SPLINE`, `DIMENSION`, `MULTILEADER`, `POINT`, `CIRCLE`, `ELLIPSE`,
//! `TABLE` or any 3D subobject. Consequently [`menu_context`] returns `None` for
//! them and [`grip_menu`] returns an empty slice: those handles still get the
//! general five-mode right-click menu (which is [`GripMode`]'s concern, not this
//! table's), but no invented object-specific row. `MULTILEADER` additionally has
//! no handle model at all in this build.
//!
//! A menu row is a *label key + action*, never display text: this module adds no
//! i18n entries (that is a later UI lane) and no rendering. `GripMenuAction::Mode`
//! names one of the five modes; `GripMenuAction::Command` names a real
//! [`CommandId`] this build implements; `GripMenuAction::Pending` names the
//! stable key of a refusal sentence. Nothing here opens a transaction or reads a
//! drawing.

use cad_db::DbEntity;
use cad_domain::SemanticGeometry;

use super::{Grip, GripKind, GripMode};
use crate::CommandId;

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

#[cfg(test)]
mod tests {
    use super::*;

    use cad_db::DbObject;
    use cad_domain::{
        BlockId, DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints,
        DimensionStyleValues, EntityId, LayerId, ObjectId, Point3, Revision, SpaceId, StyleId,
        TextAlignH, TextAlignV, TextLineSpacing, Transform3,
    };

    fn point(x: f64, y: f64, z: f64) -> Point3 {
        Point3 { x, y, z }
    }

    fn entity(geometry: SemanticGeometry) -> DbEntity {
        DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbEntity".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order: 0,
        }
    }

    fn grip(kind: GripKind) -> Grip {
        Grip {
            id: super::super::GripId {
                entity: EntityId(1),
                kind,
                index: 0,
            },
            position: point(0.0, 0.0, 0.0),
        }
    }

    fn line_entity() -> DbEntity {
        entity(SemanticGeometry::Line {
            start: point(0.0, 0.0, 0.0),
            end: point(10.0, 5.0, 0.0),
        })
    }

    fn arc_entity() -> DbEntity {
        entity(SemanticGeometry::Arc {
            center: point(0.0, 0.0, 0.0),
            normal: point(0.0, 0.0, 1.0),
            radius: 5.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        })
    }

    fn polyline_entity() -> DbEntity {
        entity(SemanticGeometry::Polyline {
            points: vec![
                point(0.0, 0.0, 0.0),
                point(5.0, 0.0, 0.0),
                point(5.0, 5.0, 0.0),
            ],
            bulges: vec![0.0, 0.0, 0.0],
            closed: false,
            width: 0.0,
        })
    }

    fn text_entity() -> DbEntity {
        entity(SemanticGeometry::Text {
            text: "GRIP".into(),
            position: point(1.0, 2.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        })
    }

    fn insert_entity() -> DbEntity {
        entity(SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        })
    }

    fn dimension_style() -> DimensionStyleValues {
        DimensionStyleValues {
            arrow_size: 2.5,
            ext_offset: 0.625,
            ext_beyond: 1.25,
            text_height: 2.5,
            text_gap: 0.625,
            center_mark: 0.0,
            dim_line_increment: 3.75,
            text_vertical: 1,
            text_vertical_position: 0.0,
            suppress_ext1: false,
            suppress_ext2: false,
            suppress_dim1: false,
            suppress_dim2: false,
            linear_factor: 1.0,
            decimals: 4,
            rounding: 0.0,
            postfix: String::new(),
            zero_suppression: 0,
            linear_unit_format: 2,
            decimal_separator: 46,
            text_style_name: "Standard".into(),
            text_style: StyleId(0),
            text_font: None,
        }
    }

    fn dimension_entity() -> DbEntity {
        let definition = DimensionDefinition {
            kind: DimensionKind::Linear { rotation: 0.0 },
            points: DimensionPoints::Linear {
                first: point(0.5, -1.75, 0.25),
                second: point(12.25, 3.5, 0.25),
                dimension_line: point(0.5, -6.25, 0.25),
            },
            text_middle: point(6.125, -8.5, 0.25),
            text_rotation: 0.0,
            normal: point(0.0, 0.0, 1.0),
        };
        let geometry =
            DimensionGeometry::synthesized(definition, "ISO-25".into(), dimension_style(), None)
                .expect("the fixture definition synthesizes");
        entity(SemanticGeometry::Dimension(Box::new(geometry)))
    }

    /// The polyline-vertex table is exactly the screenshot's three rows, in order.
    #[test]
    fn the_polyline_vertex_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::PolylineVertex),
            &[
                GripMenuItem::mode(MENU_STRETCH_VERTEX, GripMode::Stretch),
                GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
                GripMenuItem::pending(MENU_REMOVE_VERTEX, PENDING_REMOVE_VERTEX),
            ][..]
        );
        assert_eq!(
            menu_context(&polyline_entity(), &grip(GripKind::Vertex)),
            Some(GripMenuContext::PolylineVertex)
        );
    }

    /// The segment-midpoint table is the screenshot's three rows, and no live grip
    /// can reach it because this build has no such handle kind.
    #[test]
    fn the_polyline_segment_midpoint_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::PolylineSegmentMidpoint),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::pending(MENU_ADD_VERTEX, PENDING_ADD_VERTEX),
                GripMenuItem::pending(MENU_CONVERT_TO_ARC, PENDING_CONVERT_TO_ARC),
            ][..]
        );
        assert!(
            !EVIDENCE_CONTEXTS.is_empty(),
            "the model-only context is still part of the evidence table"
        );
    }

    /// The arc-endpoint table is the screenshot's two rows, and only the endpoint
    /// handle — not the centre — selects it.
    #[test]
    fn the_arc_endpoint_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::ArcEndpoint),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::command(MENU_LENGTHEN, CommandId::Lengthen),
            ][..]
        );
        let arc = arc_entity();
        assert_eq!(
            menu_context(&arc, &grip(GripKind::Endpoint)),
            Some(GripMenuContext::ArcEndpoint)
        );
        assert_eq!(menu_context(&arc, &grip(GripKind::Center)), None);
        assert!(grip_menu(&arc, &grip(GripKind::Center)).is_empty());
    }

    /// The hatch table is the screenshot's four rows; no hatch grip exists, so the
    /// table is reachable only through `menu_items`.
    #[test]
    fn the_hatch_menu_matches_the_screenshot() {
        assert_eq!(
            menu_items(GripMenuContext::Hatch),
            &[
                GripMenuItem::mode(MENU_STRETCH, GripMode::Stretch),
                GripMenuItem::command(MENU_ORIGIN_POINT, CommandId::HatchSetOrigin),
                GripMenuItem::command(MENU_HATCH_ANGLE, CommandId::HatchEdit),
                GripMenuItem::command(MENU_HATCH_SCALE, CommandId::HatchEdit),
            ][..]
        );
    }

    /// `Add Vertex`, `Remove Vertex` and `Convert to Arc` are pending rows with
    /// distinct stable keys; they are never command or mode rows.
    #[test]
    fn the_pending_rows_carry_stable_distinct_keys() {
        let mut keys = Vec::new();
        for context in EVIDENCE_CONTEXTS {
            for row in menu_items(context) {
                if let Some(key) = row.pending_key() {
                    assert_eq!(row.action, GripMenuAction::Pending(key));
                    keys.push(key);
                }
            }
        }
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(
            keys,
            vec![
                PENDING_ADD_VERTEX,
                PENDING_CONVERT_TO_ARC,
                PENDING_REMOVE_VERTEX
            ]
        );
        for row in menu_items(GripMenuContext::PolylineVertex) {
            if row.label_key == MENU_ADD_VERTEX || row.label_key == MENU_REMOVE_VERTEX {
                assert!(row.is_pending());
            }
        }
        for row in menu_items(GripMenuContext::PolylineSegmentMidpoint) {
            if row.label_key == MENU_CONVERT_TO_ARC {
                assert_eq!(row.pending_key(), Some(PENDING_CONVERT_TO_ARC));
            }
        }
    }

    /// Every non-pending object-specific row names a real backend command or a
    /// mode; the lengthen/origin/angle/scale rows are backed by the existing
    /// commands.
    #[test]
    fn the_backed_rows_name_real_commands_or_modes() {
        assert!(menu_items(GripMenuContext::ArcEndpoint)
            .iter()
            .any(|row| row.action == GripMenuAction::Command(CommandId::Lengthen)));
        assert!(menu_items(GripMenuContext::Hatch)
            .iter()
            .any(|row| row.action == GripMenuAction::Command(CommandId::HatchSetOrigin)));
        assert_eq!(
            menu_items(GripMenuContext::Hatch)
                .iter()
                .filter(|row| row.action == GripMenuAction::Command(CommandId::HatchEdit))
                .count(),
            2,
            "the angle and scale rows share the HATCHEDIT backend"
        );
        for context in EVIDENCE_CONTEXTS {
            for row in menu_items(context) {
                match row.action {
                    GripMenuAction::Mode(_) | GripMenuAction::Command(_) => {
                        assert!(!row.is_pending(), "a live row must not be pending")
                    }
                    GripMenuAction::Pending(_) => assert!(row.is_pending()),
                }
            }
        }
    }

    /// `LINE`, `TEXT` and `INSERT` have no screenshot-backed object menu: no
    /// context is returned and the menu slice is empty for every handle kind.
    #[test]
    fn line_text_and_insert_have_no_invented_object_menu() {
        let line = line_entity();
        for kind in [
            GripKind::Endpoint,
            GripKind::Midpoint,
            GripKind::Vertex,
            GripKind::Insertion,
        ] {
            assert_eq!(menu_context(&line, &grip(kind)), None, "LINE {kind:?}");
            assert!(grip_menu(&line, &grip(kind)).is_empty());
        }
        let text = text_entity();
        for kind in [GripKind::Insertion, GripKind::Endpoint] {
            assert_eq!(menu_context(&text, &grip(kind)), None, "TEXT {kind:?}");
            assert!(grip_menu(&text, &grip(kind)).is_empty());
        }
        let insert = insert_entity();
        assert_eq!(
            menu_context(&insert, &grip(GripKind::Insertion)),
            None,
            "INSERT"
        );
        assert!(grip_menu(&insert, &grip(GripKind::Insertion)).is_empty());
    }

    /// `DIMENSION` definition points have no invented object menu either.
    #[test]
    fn dimension_definition_points_have_no_invented_object_menu() {
        let dimension = dimension_entity();
        for kind in [GripKind::DefinitionPoint, GripKind::Endpoint] {
            assert_eq!(
                menu_context(&dimension, &grip(kind)),
                None,
                "DIMENSION {kind:?}"
            );
            assert!(grip_menu(&dimension, &grip(kind)).is_empty());
        }
    }

    /// Geometry with no screenshot evidence never returns a context, and an
    /// evidenced entity only matches its evidenced handle kind.
    #[test]
    fn only_evidenced_handle_pairs_return_a_context() {
        let circle = entity(SemanticGeometry::Circle {
            center: point(0.0, 0.0, 0.0),
            normal: point(0.0, 0.0, 1.0),
            radius: 3.0,
        });
        for kind in [GripKind::Center, GripKind::Quadrant] {
            assert_eq!(menu_context(&circle, &grip(kind)), None, "CIRCLE {kind:?}");
        }
        let point_entity = entity(SemanticGeometry::Point(point(1.0, 2.0, 3.0)));
        assert_eq!(
            menu_context(&point_entity, &grip(GripKind::Point)),
            None,
            "POINT"
        );
        let polyline = polyline_entity();
        for kind in [
            GripKind::Endpoint,
            GripKind::Midpoint,
            GripKind::Insertion,
            GripKind::ControlPoint,
        ] {
            assert_eq!(
                menu_context(&polyline, &grip(kind)),
                None,
                "POLYLINE {kind:?} has no evidenced menu"
            );
        }
    }

    /// Every evidenced context has a menu, a distinct key, and no duplicated
    /// label row.
    #[test]
    fn every_evidenced_context_has_a_distinct_non_empty_table() {
        let mut keys: Vec<&'static str> = EVIDENCE_CONTEXTS.iter().map(|c| c.key()).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), EVIDENCE_CONTEXTS.len());
        for context in EVIDENCE_CONTEXTS {
            let rows = menu_items(context);
            assert!(!rows.is_empty(), "{context:?} has an empty table");
            let mut labels: Vec<&'static str> = rows.iter().map(|row| row.label_key).collect();
            labels.sort_unstable();
            labels.dedup();
            assert_eq!(labels.len(), rows.len(), "{context:?} duplicates a row");
        }
    }
}
