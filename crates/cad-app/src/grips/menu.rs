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
include!("menu_stretch.rs");
include!("polyline_vertex.rs");
