//! Long-form notes for [`crate::CommandId::Hatch`] (`HATCH`).
//!
//! Split out of `command_id.rs` to keep that catalogue inside the code-size
//! limit; the variant itself keeps a compact doc and links here.
//!
//! ## Input
//!
//! HATCH fills a boundary set with the session fill parameters. Three payloads
//! reach this one command id:
//!
//! * `Hatch { refs }` — the **pre-selected** boundary entities (ADR 0018 decision
//!   D, P6b). The `Hatch` tool captures no points (its arity is the zero-point
//!   exact complement, like ARRAYRECT) and takes no in-command picks;
//! * `HatchPattern { refs, request }` — the same pre-selection plus the typed
//!   pattern name/file selection;
//! * `HatchPoints { seeds, options }` — the **Pick points** form: the internal
//!   point(s) the running HATCH command captured, resolved by the shared
//!   HATCHPOINT discovery pipeline plus the creation-time
//!   [`HatchPickOptions`] boundary options (see below).

//! ## Pick points (`HatchPoints`, P0)
//!
//! `DrawToolKind::HatchPick` is HATCH's internal-point capture: it captures
//! free points (no entity picks, no selection) and commits through
//! `CommandId::Hatch` with `HatchPoints { seeds, options }`. The capture arity is
//! `Exact(1)` in P0 — one point, then **Enter** applies (Esc cancels through the
//! generic capture cancel) — while the command layer already accepts N seeds and
//! merges their loop sets into **one** hatch. Every seed runs the HATCHPOINT
//! pipeline (`discover_candidates` → `choose_boundary` → outer loop plus all
//! nested islands) in the first seed's `+Z` plane; a loop contributed twice is
//! collapsed, so picking the same region again is not a duplicate-ring refusal.
//! The discovered boundary entities are retained with a recorded boundary
//! association (record only: boundary edits do not update the hatch
//! automatically), and the hatch is one entity in one transaction / one undo
//! step.
//!
//! ## Creation-time boundary options (`HatchPickOptions`)
//!
//! [`HatchPickOptions`] rides the `HatchPoints` payload and is applied inside the
//! one resolve/create pipeline. The interactive `HatchPick` capture carries the
//! same options in its capture state: the session-only
//! `HATCHBOUNDARYSET` / `HATCHREMOVEBOUNDARIES` / `HATCHADDBOUNDARIES`
//! selectors append the **current real selection** to the option lists, and the
//! confirmed intent hands them to this payload. The capture still collects the
//! internal points; no object is fabricated:
//!
//! * **Boundary set** — `Some(refs)` limits the discovery candidates to exactly
//!   those visible, directly addressable, model-space sources (whole closed
//!   shapes or `LINE`/`ARC` edges in the seed's `+Z` plane). An empty set is
//!   `hatch.set_empty`; a non-candidate ref is `hatch.set_not_candidate`; the
//!   search never falls back to the whole drawing. The default is the whole
//!   drawing (the current-viewport default is not modelled in P0). Select
//!   Objects (`Hatch { refs }`) never reads these options.
//! * **Remove boundaries** — `excluded` removes source entities from the
//!   boundary definition *before* discovery, so the boundary is re-discovered
//!   from the remaining sources (never a forced loop deletion). Source entities
//!   are retained. Removing an island grows the filled area; removing every
//!   containing boundary is the shared `hatch.boundary_not_found` refusal. An
//!   invalid ref is `hatch.remove_not_candidate`.
//! * **Add boundaries** — `additions` converts whole closed shapes in the seed
//!   plane into loops and merges them into the discovered loop set (a new island
//!   or a new enclosing outer loop). Additions are merged after the
//!   `boundary_set`-filtered discovery and are not required to be in
//!   `boundary_set`; adding an entity also listed in `excluded` or a loop that
//!   duplicates the existing boundary definition is `hatch.add_conflict`;
//!   touching/crossing loops are refused by the creation validator; an invalid
//!   ref is `hatch.add_not_candidate`.
//!
//! Pick-points refusals (stable, nothing written): `hatch.points` (empty seed
//! list), `hatch.points_not_model` (non-model active space),
//! `hatch.points_mixed_plane` (a seed on another elevation), the boundary-option
//! refusals above, plus the shared `hatch.boundary_invalid` /
//! `hatch.boundary_on_edge` / `hatch.boundary_not_found` (the official "a closed
//! boundary could not be determined" case) / `hatch.boundary_ambiguous` /
//! `hatch.boundary_face_degenerate` and every `HatchGeometry::new` rejection.
//! The summary diagnostics are `hatch.points_boundary`, plus
//! `hatch.points_boundary_set`, `hatch.points_removed` and `hatch.points_added`
//! when the corresponding option was used, and `hatch.gap_bridged` when
//! `HPGAPTOL > 0` bridged at least one open endpoint gap.
//!
//! Deliberate limits: the capture is open-ended with a one-point minimum
//! (`AtLeast(1)`), the boundary options are applied from the **existing
//! selection** through the session option selectors (there is no in-canvas
//! option pick mode; a click still captures an internal point), no
//! current-viewport default boundary set, no `HPASSOC`-specific toggle here and
//! no live preview (the persisted `HPASSOC` system variable controls whether
//! creation records the association: `SETVAR HPASSOC 0|1`; the React host cannot
//! paint
//! an overlay above the native CAD partition). The selection is read only by
//! the three option selectors, never as the hatch boundary itself.
//!
//! ## Boundary subset
//!
//! Each accepted selected entity becomes exactly one loop in the hatch plane's
//! OCS 2D frame: a `Circle` (an exact four-quarter-arc bulged loop), a full
//! `Ellipse` (sampled chords — declared, a true ellipse is not a circular arc) or
//! a **closed** `Polyline` (its own points and bulges, including a 3D entity that
//! lies in one plane).
//!
//! Selected `Line`/`Arc` entities (in any mix with the kinds above) are
//! **stitched** into one loop per closed chain: endpoints are matched at the
//! absolute `1e-6` world-unit tolerance, an edge may be consumed in either
//! direction, and every `Arc` stays an **exact bulge segment**
//! (`bulge = tan(sweep / 4)` — never sampled). A node where more than two edges
//! meet is refused as `hatch.boundary_branch` (no pairing is guessed), edges left
//! outside every loop as `hatch.boundary_open` (naming how many), and a
//! zero-length `Line` / zero-sweep `Arc` as `hatch.boundary_degenerate`. An open
//! polyline, spline, text, block, dimension or any other kind is an explicit
//! refusal that opens no transaction; so is a selection that is not coplanar with
//! a **single consistent normal**.
//!
//! ## Parameters
//!
//! The fill, spacing, angle (degrees on the channel), double flag and style are
//! the session typed channel
//! (`crate::draw_tool::ToolParameter::HatchPatternType` … `HatchStyle`), read
//! here so the session stays the single authority. A user-defined pattern is
//! synthesized from angle/spacing/double exactly like the import path (one
//! definition row at offset `(0, 1)` with the spacing as the pattern scale) and
//! recorded as `cad_domain::HatchPatternType::UserDefined`; a solid fill is
//! recorded as `Predefined` (`76=1`, matching the committed SOLID fixtures).
//! Pattern type code `2` (predefined) takes the `hatchPattern` **1-based** index
//! into the implemented `ANSI31`/`ANSI32`/`ANSI37` table, records `Predefined`
//! (`76=1`) and refuses an index outside that table by name.
//!
//! ## Commit
//!
//! The display is derived by the unique constructor `HatchGeometry::new`, which
//! rejects the ADR A.3 creation-path defects (self-intersecting,
//! touching/shared vertex, duplicate, partially overlapping, unclosed,
//! degenerate, non-finite) as a **whole-command** refusal. One entity
//! (`type_key`/`class_name` = `AcDbHatch`) is inserted through the shared create
//! funnel in one transaction / one undo step on the active layer.
//!
//! ## Typed pattern name (`HATCH PATTERN` / `HATCH PATTERNFILE`)
//!
//! The `hatchPattern` channel above is a **closed numeric** set, so it cannot
//! carry a name. The command line therefore has a second, **one-shot** spelling
//! that travels on [`crate::CommandPayload::HatchPattern`] instead of the
//! channel:
//!
//! * `HATCH PATTERN <name>` — a **built-in** `.pat` library name (the same table
//!   `HATCHEDIT PATTERN` resolves);
//! * `HATCH PATTERNFILE <path.pat> [<name>]` — a **user** pattern file. The host
//!   read the text (this crate never opens a file), and the resolution is
//!   exactly `HATCHEDIT PATTERNFILE`'s: the file is searched first, the built-in
//!   library second, and without a name the file must hold exactly one pattern.
//!
//! Creation keeps the rest of the session channel: spacing is the pattern scale
//! (`HPSCALE`), `hatchAngle` the hatch-level rotation and `hatchDouble` the
//! perpendicular family, so a built-in name and the same name via the index
//! produce the same rows. The recorded DXF pattern type follows the source: a
//! built-in definition is `Predefined` (`76 = 1`), a definition that came from
//! the user's file is `Custom` (`76 = 2`).
//!
//! Named refusals (nothing written, no transaction):
//! `hatch.needs_pattern_name` (a bare `PATTERN`), `hatch.unknown_pattern`
//! (naming whether the file and/or the built-in table was searched),
//! `hatch.pattern_file_invalid` / `hatch.pattern_file_ambiguous` (the parser's
//! own `.pat` codes), the session-side `hatch.pattern_file_missing` /
//! `_unreadable` / `_encoding` / `_unavailable` (the host could not deliver the
//! file) and `hatch.fill_not_pattern` (a typed `HATCH SOLID` / `HATCH GRADIENT`
//! request: the typed form carries a pattern name only, and a gradient has its
//! own `GRADIENT` command). `-HATCH` accepts the same two forms.
//!
//! ## Gap tolerance (`HPGAPTOL`)
//!
//! `HPGAPTOL` is a persisted session system variable (`SETVAR HPGAPTOL
//! <decimal>` / `SYSVDLG HPGAPTOL <decimal>`, root preference `hpgapTol`,
//! default `0.0` world units, plain non-negative finite decimal; `0` bridges
//! nothing and keeps the pre-tolerance behaviour and refusal text). There is
//! **no new `HATCH` argument**: both creation forms read the session mirror.
//!
//! * **What is bridged** — free endpoints (nodes of degree one) of the open
//!   `LINE`/`ARC` chains the selection stitcher or the internal-point face walk
//!   found, whose distance is `<= HPGAPTOL`. Endpoints already within the
//!   absolute stitching tolerance `1e-6` are the same node and are not a gap;
//!   gaps larger than `HPGAPTOL` stay open (`hatch.boundary_open` for the
//!   selection form, `hatch.boundary_not_found` for a pick point).
//! * **How** — every accepted pair is closed by a straight segment (bulge `0`)
//!   between the two free endpoints. No source entity is moved, extended,
//!   trimmed or replaced; the bridge is part of the derived hatch loop only, is
//!   not written as a drawing entity and is never recorded as an association
//!   source. Arcs keep their exact `tan(sweep / 4)` bulges.
//! * **Matching rule** (deterministic) — candidate pairs are processed from the
//!   smallest gap up (ties by ascending node-index pair); a pair is accepted
//!   when both endpoints are still free, and each endpoint is used at most
//!   once. This greedy nearest matching is not a global optimum and may join
//!   two separate open chains into one loop or leave an endpoint unmatched.
//! * **Several gaps** — each gap is one bridge; a chain with several gaps can
//!   need several bridges, and a chain that still cannot close after the
//!   matching is refused as open (selection form).
//! * **Too large a tolerance** — endpoints the user did not intend may be
//!   paired by the same nearest-gap rule. If the resulting loop is
//!   self-intersecting, degenerate or cannot be filled, the creation chain
//!   refuses the whole command by name with zero writes; it is never repaired or
//!   trimmed (self-intersection and an unfillable loop are `HatchGeometry::new`
//!   rejections; a plane-less zero-area loop such as a single LINE closed by its
//!   own bridge is `resolve_plane`'s `hatch.boundary_degenerate`). A two-vertex
//!   bridged loop with an arc is split exactly into two half-arcs (same circle,
//!   `tan(sweep / 8)` each) so the validator sees three vertices.
//! * **Diagnostic** — `hatch.gap_bridged` names the gap count and the tolerance
//!   (e.g. `HPGAPTOL 0.5`); `HPGAPTOL 0` or a gap-free creation emits no such
//!   row.
//!
//! ## NOT IMPLEMENTED
//!
//! An `HPASSOC`-specific toggle command (use the
//! modelled system variable `SETVAR HPASSOC 0|1`; `HATCHEDIT ASSOCIATE`/
//! `DISASSOCIATE` edit the recorded association), automatic boundary updates, an in-canvas
//! creation-time Remove/Add object-pick mode (the option selectors consume the
//! current selection instead) and the current-viewport boundary-set default,
//! per-seed undo/remove, the `-HATCH` Draw Boundary polyline form,
//! self-intersecting boundary loops (refused, never trimmed or repaired), a
//! pattern picker dialog, gradient creation from `HATCH` (that is
//! [`crate::CommandId::Gradient`]), a live preview and a per-span dash phase
//! reset. Work-only. The standalone internal-point selector remains
//! [`crate::CommandId::HatchPoint`]; the HATCH command's own pick-points form is
//! `HatchPoints` above. The boundary association is recorded (loop index plus
//! source entity ids, persisted as `assoc.paths` in minor 64 and DXF groups
//! `71`/`97`/`330`) when `HPASSOC` is `1` (the default; `0` creates the hatch
//! non-associative), but it is provenance only: this build has no reactor or
//! automatic rebuild model, so editing a boundary entity never updates the
//! hatch.

use crate::PatternFileText;
use cad_domain::SelectionRef;

/// The pattern a typed `HATCH PATTERN` / `HATCH PATTERNFILE` line selected.
///
/// It is the **creation-time** counterpart of
/// [`crate::HatchEditOption::Pattern`]/`PatternFile`: the same `.pat` library,
/// the same by-name resolution and the same source rules, carried on
/// [`crate::CommandPayload::HatchPattern`] because the closed numeric
/// `hatchPattern` channel has no room for a name.
///
/// The file variant carries the text the **host** read (this crate never touches
/// the filesystem), so a request that reaches the command always has content: a
/// read the host could not perform is refused in the session, before any
/// command is dispatched.
#[derive(Debug, Clone, PartialEq)]
pub enum HatchPatternRequest {
    /// A built-in `.pat` library name (matched ASCII case-insensitively).
    Named(String),
    /// A user `.pat` file, searched first; `name` selects one entry and its
    /// absence requires the file to hold exactly one pattern.
    File {
        /// The path as typed (echoed in diagnostics/refusals).
        path: String,
        /// The optional entry name inside the file.
        name: Option<String>,
        /// The file content the host read.
        text: PatternFileText,
    },
}

/// The creation-time boundary options of HATCH **Pick points**.
///
/// The options ride [`crate::CommandPayload::HatchPoints`] and are applied
/// inside the one resolve/create pipeline; the interactive `HatchPick` capture
/// fills them through its session option entry points (`hatch.pick_not_active`
/// / `hatch.set_empty` / `hatch.remove_empty` / `hatch.add_empty` refusals) and
/// the Select Objects form (`Hatch { refs }`) never reads them. The default is
/// still the pre-option behavior: whole-drawing discovery, nothing removed,
/// nothing added.
///
/// Full contract: the module docs above (`Creation-time boundary options`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HatchPickOptions {
    /// `Boundary set`: `None` (the default) searches every visible closed
    /// candidate (whole closed shapes and `LINE`/`ARC` edge faces) in the seed's
    /// `+Z` plane; `Some(refs)` searches exactly those source entities and
    /// never widens back to the whole drawing. An empty `Some` is
    /// `hatch.set_empty`; an invalid ref is `hatch.set_not_candidate`.
    pub boundary_set: Option<Vec<SelectionRef>>,
    /// **Remove boundaries**: source entities excluded from the boundary
    /// definition before the boundary is re-discovered. Source entities are
    /// retained (never deleted); removing an island drops the island loop,
    /// removing every containing boundary is `hatch.boundary_not_found`.
    /// Invalid refs are `hatch.remove_not_candidate`.
    pub excluded: Vec<SelectionRef>,
    /// **Add boundaries**: whole closed shapes appended to the discovered loop
    /// set after the `boundary_set`-filtered discovery. Additions do not have to
    /// belong to `boundary_set`; an addition also listed in `excluded`, or a
    /// loop duplicating the existing boundary definition, is
    /// `hatch.add_conflict`; crossing/touching loops are refused by the
    /// creation validator; invalid refs are `hatch.add_not_candidate`.
    pub additions: Vec<SelectionRef>,
}

/// One creation-time boundary option requested while a `HatchPick` capture
/// runs.
///
/// The option consumes the session's **current selection** (never a reference
/// list supplied by a caller): `BoundarySet` replaces the boundary set,
/// `RemoveBoundaries` appends to `excluded` and `AddBoundaries` appends to
/// `additions`. Each is a capture-state edit on [`crate::draw_tool::DrawTool`];
/// the confirmed intent carries the accumulated [`HatchPickOptions`] to the
/// `HatchPoints` payload. Nothing is written to the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchPickOption {
    /// Replace the boundary set with the current selection.
    BoundarySet,
    /// Append the current selection to the Remove-boundaries list.
    RemoveBoundaries,
    /// Append the current selection to the Add-boundaries list.
    AddBoundaries,
}

/// The distinct-entity counts of a capture's [`HatchPickOptions`].
///
/// The counts use distinct `EntityId`s, matching how the resolve pipeline
/// de-duplicates a repeated selection. `boundary_set` is `None` when discovery
/// is the whole drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HatchPickOptionCounts {
    /// Distinct named boundary-set entities, or `None` for whole-drawing
    /// discovery.
    pub boundary_set: Option<usize>,
    /// Distinct excluded (Remove) entities.
    pub removed: usize,
    /// Distinct added (Add) entities.
    pub added: usize,
}

impl HatchPickOptions {
    /// Count the distinct entities each option currently names.
    pub fn counts(&self) -> HatchPickOptionCounts {
        use std::collections::BTreeSet;
        let distinct = |refs: &[SelectionRef]| {
            refs.iter()
                .map(|reference| reference.entity)
                .collect::<BTreeSet<_>>()
                .len()
        };
        HatchPickOptionCounts {
            boundary_set: self.boundary_set.as_ref().map(|refs| distinct(refs)),
            removed: distinct(&self.excluded),
            added: distinct(&self.additions),
        }
    }
}
