//! Long-form contracts for the 2026-11-07 dimension-editing batch:
//! `DIMSTYLE`/`-DIMSTYLE`, `DIMTEDIT`, `DIMEDIT`, `DIMOVERRIDE`, `DIMREGEN`,
//! `DIMDISASSOCIATE`, `QDIM`, `DIMJOGLINE` and `DIMBREAK`.
//!
//! Split out of `command_id.rs` to keep that catalogue inside the code-size
//! limit. The implementation lives in [`crate::app_drawing::dimension_edit`];
//! this module is the contract, including the exact domain boundaries.
//!
//! # `DIMSTYLE` / `-DIMSTYLE`
//!
//! Payload is [`crate::DimensionBatchPayload::Style`] with the typed forms:
//!
//! | argument | behaviour |
//! | --- | --- |
//! | `DIMSTYLE LIST` | one `dimstyle.entry` diagnostic per stored DIMSTYLE row (read-only) |
//! | `DIMSTYLE CURRENT` | report the style dimension creation resolves (`Standard`, ADR 0017 B.3) |
//! | `DIMSTYLE SET <name>` | make the row the session's current style (no table write) |
//! | `DIMSTYLE NEW <name> [<base>]` | create a row from `<base>` or the stored `Standard` |
//! | `DIMSTYLE RENAME <old> <new>` | rename an unreferenced row |
//! | `DIMSTYLE DELETE <name>` | delete an unreferenced non-current row (`Standard`, the session's current style, then in-use are protected in that order) |
//! | `DIMSTYLE MODIFY <name> <var> <value> …` | write stored `DimStyle` fields |
//!
//! `-DIMSTYLE` is an alias in
//! [`cad_ui_core::session::COMMAND_ALIASES`](https://docs.rs/cad-ui-core), not a
//! second `CommandId`: it normalizes onto the same selector and therefore the
//! same path. Bare `DIMSTYLE` (no argument) is a named
//! `dimstyle.needs_option` refusal, never a defaulted `LIST`.
//!
//! `LIST`/`CURRENT` write nothing (no revision bump, no history step), so Viewer
//! mode admits them. The write forms go through
//! [`cad_db::DrawingDatabase::apply_style_table_changes`] and are exactly one
//! revision / one undo step each; a refusal writes nothing. `SET` writes only
//! [`crate::SessionState::current_dim_style`] — it touches neither the drawing
//! nor history, and only dimensions created afterwards resolve it.
//!
//! Every style edit is **non-retroactive** (ADR 0017): a stored dimension keeps
//! its resolved `DimensionStyleValues` snapshot, so `MODIFY` changes what new
//! dimensions use, never an existing dimension's geometry. `DELETE` refuses
//! `Standard` first (`dimstyle.standard_undeletable`), then the session's
//! current row (`dimstyle.current_undeletable`), then a row still named by a
//! dimension (`dimstyle.in_use`); `RENAME`/`MODIFY NAME` also refuse a
//! referenced row (`dimstyle.in_use`) rather than leaving a dangling snapshot
//! name, and every refusal writes nothing (revision, undo and current style
//! stay unchanged). A variable
//! the stored [`cad_db::DimStyle`] does not carry is refused by name
//! (`dimstyle.unknown_field`) instead of being silently dropped.
//!
//! # `DIMTEDIT`
//!
//! Payload is [`crate::DimensionBatchPayload::TextEdit`], applied to **exactly
//! one** directly addressable selected `DIMENSION` (model or paper space; the
//! one-entity selection is the input). The documented AutoCAD 2026 option set is
//! `Left`, `Right`, `Center`, `Home`, `Angle` plus the free text location;
//! **there is no `Rotate` option** (that is `DIMEDIT`'s Rotate).
//!
//! * `DIMTEDIT MOVE <x> <y>` sets group 11 (`DimensionDefinition::text_middle`)
//!   to the typed drawing-plane X/Y. The Z is the dimension's own definition
//!   plane Z, never typed, so the text stays in plane.
//! * `DIMTEDIT LEFT|RIGHT|CENTER` justifies the text **along the subtype's own
//!   dimension line**, for every kind. The domain stores a text anchor (group 11)
//!   and no per-entity justification field, so this build's declared rule is: the
//!   anchor moves to the start, end or midpoint of that line, and the matching
//!   glyph alignment ([`cad_domain::DimensionGeometry::text_h_align`]) is stored
//!   with it.
//!   - linear/aligned: the two extension-line feet on the dimension line;
//!   - radius/diameter: the centre-side and arc-side ends of the radial leader;
//!   - angular (two-line and three-point): the drawn dimension **arc** — the
//!     start angle, the end angle and the mid angle, read from the stored
//!     display so the anchor is exactly on the arc AutoCAD justifies along;
//!   - ordinate: the leader, i.e. the feature end and the leader end, with the
//!     midpoint between them.
//!
//!   The one refusal is `dimtedit.justify_unsupported`: an angular dimension
//!   whose stored display is an imported **picture** has no arc to justify along.
//! * `DIMTEDIT ANGLE <degrees>` sets group 53
//!   (`DimensionDefinition::text_rotation`) to the typed angle in radians about
//!   the UCS X axis; the text centre does not move and `0` restores the derived
//!   orientation (group 53's `0` is the derive sentinel).
//! * `DIMTEDIT HOME` restores group 11 to the derive sentinel; the rotation is
//!   untouched.
//! * `DIMTEDIT OBLIQUE <degrees>` is parsed and refused by name
//!   (`dimtedit.oblique_unsupported`): it needs a **glyph-level** oblique (slant)
//!   angle, and this build's text model stores none for any text (no field on
//!   [`cad_domain::SemanticGeometry::Text`]), so nothing is written.
//!
//! Each real change rebuilds the dimension through the shared
//! [`cad_domain::DimensionGeometry::synthesized`] from the mutated definition,
//! the stored style snapshot and the stored text override, and is written with
//! one `update_entity` in **one transaction / one undo step**. A command that
//! changes nothing opens no transaction and reports `dimtedit.unchanged`.
//!
//! Refusals (nothing written): `dimtedit.payload`, `dimtedit.selection` (not
//! exactly one), `dimtedit.duplicate`, `dimtedit.not_addressable` (block member
//! or sub-element), `dimtedit.target_missing`, `dimtedit.not_dimension`,
//! `dimtedit.bad_position`, `dimtedit.bad_rotation`, `dimtedit.degenerate`,
//! `dimtedit.justify_unsupported` (picture-branch angular only),
//! `dimtedit.oblique_unsupported`.
//!
//! **NOT IMPLEMENTED**: glyph-level justification (the stored anchor plus the
//! glyph `h_align` is the whole alignment model), the glyph oblique (build-wide:
//! no text in this build carries an oblique angle) and a `RESET` spelling (use
//! `HOME` for position and `ANGLE 0` for orientation).
//!
//! ## Declared display-source consequence
//!
//! `cad-domain` keeps the display provenance private and no constructor rebuilds
//! the imported anonymous-block picture branch from a mutated definition
//! (the same declared limitation as the dimension grip drag). Rebuilding a
//! dimension here therefore re-synthesizes its display; an imported picture
//! dimension becomes a synthesized one after a successful edit. No measurement
//! is invented: the stored definition still drives the synthesis.
//!
//! # `DIMEDIT`
//!
//! Payload is [`crate::DimensionBatchPayload::Edit`], applied to every selected
//! directly addressable dimension:
//!
//! * `DIMEDIT TEXT <override>` stores the override string verbatim (group 1,
//!   [`cad_domain::DimensionGeometry::text_override`]); `<>` is the measurement
//!   placeholder. The string must be non-empty and at most
//!   [`crate::MAX_TOOL_TEXT_CHARS`] characters (the TEXT channel's bound).
//! * `DIMEDIT RESET` drops the override, so the formatted measurement renders
//!   again.
//!
//! The same rebuild/one-transaction discipline as `DIMTEDIT` applies; no change
//! is `dimedit.unchanged`. Refusals: `dimedit.payload`, `dimedit.selection`,
//! `dimedit.duplicate`, `dimedit.not_addressable`, `dimedit.target_missing`,
//! `dimedit.not_dimension`, `dimedit.bad_text`, `dimedit.bad_rotation`,
//! `dimedit.oblique_unsupported`, `dimedit.degenerate`.
//!
//! `DIMEDIT HOME` restores the group-11 derive sentinel (the derived text
//! position) and leaves the rotation and the override alone; `DIMEDIT ROTATE
//! <degrees>` writes group 53 in radians about the UCS X axis with the text
//! centre fixed (`0` = derive).
//!
//! **NOT IMPLEMENTED**: `DIMEDIT OBLIQUE <degrees>`, the extension-line oblique
//! (DIMSTYLE group 52). The command is parsed and refused by name:
//! `cad_domain::DimensionGeometry` stores no oblique angle and the synthesis
//! draws every extension line perpendicular to the dimension line, so writing one
//! would invent geometry the entity cannot carry (`dimedit.oblique_unsupported`).
//!
//! # `DIMOVERRIDE`
//!
//! Payload is [`crate::DimensionBatchPayload::Override`] (`variable`, `value`),
//! applied to every selected dimension's **entity style snapshot**
//! ([`cad_domain::DimensionStyleValues`], including the nested
//! [`cad_domain::DimensionTextFormat`]) — never to the DIMSTYLE table. The
//! closed set is exactly the snapshot fields the synthesis consumes:
//!
//! `DIMTXT`, `DIMASZ`, `DIMEXO`, `DIMEXE`, `DIMGAP`, `DIMCEN`, `DIMDLI`,
//! `DIMTAD`, `DIMTVP`, `DIMLFAC`, `DIMDEC`, `DIMRND`, `DIMPOST`, `DIMZIN`,
//! `DIMSE1`, `DIMSE2`, `DIMSD1`, `DIMSD2`, `DIMDSEP`, `DIMLUNIT`, `DIMTXSTY`,
//! and the text-format variables the `DimensionTextFormat` snapshot carries:
//! `DIMTFAC`, `DIMTOL`, `DIMLIM`, `DIMTP`, `DIMTM`, `DIMTDEC`, `DIMTZIN`,
//! `DIMTOLJ`, `DIMFRAC`, `DIMALT`, `DIMALTF`, `DIMALTD`, `DIMALTRND`,
//! `DIMALTU`, `DIMALTZ`, `DIMAPOST`, `DIMALTTD`, `DIMALTTZ`, `DIMAUNIT`,
//! `DIMADEC`, `DIMAZIN`.
//!
//! `DIMTXSTY <name>` resolves a **TEXTSTYLE row of this drawing** and stores its
//! name/identity/font in the snapshot, so the next synthesis rebuilds the
//! measurement text with that style (an unknown name is `dimoverride.bad_value`,
//! never a silent fallback to `Standard`).
//!
//! Values are validated, never clamped, in each variable's official domain:
//! `DIMLUNIT` `1..=5` (scientific, decimal, engineering, architectural,
//! fractional — the formats the synthesis renders; `6` is a declared
//! degradation and is refused), `DIMALTU` `1..=7`, `DIMZIN`/`DIMALTZ`/
//! `DIMTZIN`/`DIMALTTZ` `0..=15` (both the decimal bits 4/8 and the feet/inch
//! low bits 0..=3 are consumed by the synthesis), `DIMFRAC` `0..=4`, `DIMTOLJ`
//! `0..=2`, `DIMAUNIT` `0..=3`, `DIMADEC` `-1..=8`, `DIMAZIN` `0..=3`, the
//! precisions `0..=8`, `DIMTP`/`DIMTM` finite, factors/rounding per the table
//! grammar. `DIMTOL ON` turns `DIMLIM` off and `DIMLIM ON` turns `DIMTOL` off
//! (the official mutual exclusion), stored in the snapshot only.
//! Variables the `DimStyle` table has but the entity snapshot cannot carry
//! (`DIMCLRD`/`DIMCLRE`/`DIMCLRT` — the dimension display has no per-primitive
//! colour; `DIMJUST`, `DIMATFIT`, `DIMTIX`, `DIMTOFL`, `DIMTIH`, `DIMTOH` — no
//! text-fit/justification model; `DIMDLE`, `DIMSCALE` — no snapshot slot;
//! `DIMLTYPE`/`DIMLWD`/`DIMLWE`/`DIMLTEX1`/`DIMLTEX2` — no lineweight/linetype
//! snapshot; arrow blocks, fills, `DIMANNO`, sub-unit fields and the other
//! stored-only table fields) are `dimoverride.unsupported_variable`; an
//! unrecognised name is `dimoverride.unknown_variable`; a malformed or
//! out-of-domain value is `dimoverride.bad_value`. All refusals happen before
//! any write.
//!
//! Every changed dimension is rebuilt with the same definition/text override and
//! the mutated snapshot, so the override reaches the synthesized display text;
//! changes are written in **one transaction / one undo step**. An all-no-op run
//! reports `dimoverride.unchanged` and opens none.
//!
//! **NOT IMPLEMENTED**: a DIMSTYLE **table** override, per-dimension override
//! records (`ACAD_DIMASSOC` does not exist here) and the variables listed above.
//!
//! # `DIMREGEN`
//!
//! Payload-free (Work-only). R59: rebuilds **every** dimension in the current
//! document that carries a bounded association record from its current source
//! CIRCLE/ARC through the domain `rebound_to_source` (R58 anchor semantics),
//! in one transaction / one undo step. Diagnostics: per-dimension `dim.rebuilt`
//! and the summary `dim.regen` with the rebuilt/lost/unchanged counts. A
//! missing or invalid source clears only the record and keeps the stored
//! geometry/text verbatim (`dim.association_lost`). No associated dimensions →
//! `dimregen.none`; all already current → `dimregen.unchanged`; neither opens a
//! transaction, bumps a revision or records history. A supplied payload is
//! `dimregen.payload`.
//!
//! # `DIMDISASSOCIATE`
//!
//! Payload-free (Work-only); the current selection is the input. Every selected
//! dimension that carries an association record has only that record cleared
//! (geometry, text, style, layer and display stay exactly as stored) in one
//! transaction / one undo step; a selected non-associative dimension is skipped
//! and reported as `dimdisassociate.not_associative`. No selection is the named
//! `dimdisassociate.selection` refusal; nothing to clear is the named
//! `dimdisassociate.unchanged` no-op (no transaction/revision/history). A
//! supplied payload is `dimdisassociate.payload`.
//!
//! # `QDIM`
//!
//! Payload is [`crate::DimensionBatchPayload::QDim`]
//! ([`crate::QDimCommand`]); the current selection is the rest of the input. A
//! bare `QDIM` defaults to **Continuous**. The nine documented AutoCAD 2026 modes
//! map onto the payload as follows:
//!
//! | documented mode | payload |
//! | --- | --- |
//! | Continuous (default) | [`crate::QDimMode::Continuous`] |
//! | Staggered | [`crate::QDimMode::Staggered`] |
//! | Baseline | [`crate::QDimMode::Baseline`] |
//! | Ordinate | [`crate::QDimMode::Ordinate`] |
//! | Radius | [`crate::QDimMode::Radius`] |
//! | Diameter | [`crate::QDimMode::Diameter`] |
//! | Datum Point | `QDimCommand::datum` (common baseline origin / ordinate datum) |
//! | Edit | `QDimCommand::remove` (0-based origin/target indices) |
//! | Settings | `QDimCommand::snap` (`Endpoints`/`Intersections`) |
//!
//! Angular is deliberately absent: AutoCAD 2026 does not document an angular
//! QDIM mode. Existing dimensions may be selected; a linear/aligned dimension
//! contributes its two extension origins, an ordinate dimension its feature
//! point and a radius/diameter dimension its arc point. Radial modes consume
//! selected `CIRCLE`s and `ARC`s instead.
//!
//! Linear modes order the origins by projection on a chain direction (the first
//! selected LINE's direction, else the first linear dimension's rotation, else
//! the extreme origin pair): **Continuous** puts consecutive origins on one
//! dimension line at `+DIMDLI`; **Staggered** steps `i · increment` (the
//! increment is `DIMDLI` unless `INCREMENT` supplies one — a declared reading,
//! since AutoCAD 2026 does not document the source); **Baseline** measures from
//! the datum (or the first origin) with rows stacked by `DIMDLI` (an origin with
//! the datum's own projection measures zero and is skipped); **Ordinate**
//! measures the dominant axis of `origin − datum` with the leader on the chain
//! normal. The default ordinate datum is the drawing origin `(0, 0, 0)`.
//!
//! **Per-item skip** is the declared policy for unsupported selected entities:
//! each one produces the stable `qdim.skipped` diagnostic (object + reason) and
//! the rest of the selection is still dimensioned. A selection with no usable
//! target is the named `qdim.no_targets` refusal. Whole-run refusals (nothing
//! written): `qdim.payload`, `qdim.selection`, `qdim.duplicate`,
//! `qdim.not_addressable`, `qdim.target_missing`, `qdim.space`, `qdim.no_style`,
//! `qdim.bad_spacing`, `qdim.bad_increment`, `qdim.off_plane`, `qdim.degenerate`,
//! `qdim.no_intersections`, `qdim.edit_range`, `qdim.no_targets`.
//!
//! All created dimensions land in **one transaction / one undo step** on the
//! active layer in model space. They are ordinary non-associative dimensions
//! synthesized by the shared builder, so the measurement is the true projected
//! distance and no second geometry path exists.
//!
//! **NOT IMPLEMENTED**: AutoCAD's interactive location pick and option loop
//! (the location is style-driven), a persistent QDIM session state (Datum/Edit/
//! Settings are per-invocation payload fields), angular QDIM and point-only
//! input.
//!
//! # `DIMJOGLINE`
//!
//! Payload is [`crate::DimensionBatchPayload::JogLine`] (`ADD <x> <y>` or
//! `REMOVE`), applied to **exactly one** selected linear or aligned dimension
//! (Work-only; R60 bounded real write). `ADD` projects the typed drawing-plane
//! point onto the dimension line (a point outside the drawn span is
//! `dimjogline.outside`) and stores one `cad:Dimension.jog` record
//! (`DimensionJog`: position + height = the style snapshot's arrow size, with a
//! declared fallback of `1.0` when that value is not positive); the display
//! gains a raised rectangular jog symbol while the measurement and text are
//! unchanged. A repeated `ADD` overwrites the single jog record (an identical
//! `ADD` is `dimjogline.unchanged` with no transaction); `REMOVE` clears it (no
//! jog to remove is also `dimjogline.unchanged`). One transaction / one undo
//! step (`dimjogline.applied`).
//!
//! Refusals (nothing written): `dimjogline.payload`, `dimjogline.needs_option`,
//! `dimjogline.selection` (not exactly one), `dimjogline.duplicate`,
//! `dimjogline.not_addressable`, `dimjogline.target_missing`,
//! `dimjogline.not_dimension`, `dimjogline.unsupported_kind` (angular, radial,
//! ordinate, arc-length or large-radial dimensions have no linear dimension
//! line), `dimjogline.picture` (an imported picture-display dimension has no
//! synthesized line), `dimjogline.bad_position` (non-finite), and
//! `dimjogline.degenerate` (a suppressed/too-short dimension line that cannot
//! carry the symbol). The record persists as the sparse payload key `jog`
//! (`.ymodel` minor 127); DXF/DWG export names the dropped record
//! (`export.dimension.jog_dropped`) while the generated content block keeps the
//! drawn jog segments. The record is static: moving other objects does not
//! change it; a MOVE/ROTATE/SCALE of the dimension transforms it with the
//! geometry, and a text/style/override edit keeps it; a direct STRETCH of the definition points clears it (declared rule).
//!
//! # `DIMBREAK`
//!
//! Payload-free (the selection is the input; Work-only; R60 bounded real
//! write). The selection is exactly one **linear or aligned** dimension plus
//! zero or more crossing `LINE`/`POLYLINE`/`ARC`/`CIRCLE` entities in the same
//! space. The command intersects the drawn dimension line and extension lines
//! with those crossings (XY projection of the dimension plane) and records a
//! fixed-width gap ([`cad_domain::DIMBREAK_GAP_WIDTH`] = `1.0` drawing unit,
//! centred on each crossing and clamped to the drawn segment) as
//! `cad:Dimension.breaks` (target = `dimension_line` / `extension_line_1` /
//! `extension_line_2` plus the world-space gap endpoints); the display line
//! children are literally split at the gaps. One transaction / one undo step
//! (`dimbreak.applied`). A new gap that overlaps an existing gap on the same
//! target line replaces it; disjoint existing gaps are kept. With only the
//! dimension selected every break record is removed (`dimbreak.removed`; none
//! to remove is `dimbreak.unchanged`, no transaction).
//!
//! Refusals (nothing written): `dimbreak.payload`, `dimbreak.selection` (no
//! dimension, more than one dimension, or a duplicate reference),
//! `dimbreak.duplicate`, `dimbreak.not_addressable`, `dimbreak.target_missing`,
//! `dimbreak.unsupported_kind` (only linear/aligned has dimension/extension
//! lines), `dimbreak.picture`, `dimbreak.unsupported_object` (any crossing that
//! is not LINE/POLYLINE/ARC/CIRCLE), `dimbreak.space` (a crossing in another
//! space than the dimension) and `dimbreak.no_intersection`. The command never
//! deletes, trims or shortens the dimension entity and never modifies a
//! crossing entity. Since R62 each gap records the crossing entities it was
//! computed from (`sources`, `.ymodel` minor 131); the shared drawing write
//! path recomputes an associative gap in the same transaction when a crossing
//! source is moved/edited/erased (`dimbreak.rebuilt`/`source_lost`/
//! `source_no_intersection`/`source_unsupported`), while a gap without sources
//! (every pre-R62 record) stays static. The records persist as the sparse
//! payload key `breaks` (`.ymodel` minor 127; 131 with sources), and DXF/DWG
//! export names the drop (`export.dimension.break_dropped`, no sources and no
//! `ACAD_DIMASSOC`) while the content block keeps the split display lines.
