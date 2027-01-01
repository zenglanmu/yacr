// Selection preconditions (one row per selection-based command).

export interface SelectionRequirement {
  /** Minimum selected objects that can still produce a real result. */
  readonly count: number;
  /**
   * The catalog sentence that words the requirement. It is the desktop's own
   * copy of the host rule (`matchprop.needs_two`), so the disabled ribbon hint
   * and the command line's refusal say the same thing — and it is the *only*
   * place the source→targets rule is spelled out for the reader.
   */
  readonly reasonKey: string;
}

/**
 * Commands whose bare name acts on the **current selection**, with the smallest
 * selection that is not a guaranteed refusal.
 *
 * `MATCHPROP` is the selection-based property painter: the first selected entity
 * is the **source**, every other selected entity is a **target**, so one object
 * or none is never a partial success — the host refuses it outright
 * (`matchprop.needs_two`). Offering a live button in that state would be an
 * affordance that can only fail, so the same table disables it with a sentence
 * that says what is missing (`draw.kind.matchprop.hint`) *and* stops the command
 * line from sending a line that cannot succeed.
 *
 * Only *count* preconditions belong here. A command that merely needs "something"
 * selected (ERASE, MOVE, COPY) keeps the neighbours' contract: it stays enabled
 * and the host answers with an explicit refusal, because its own copy
 * (`draw.error.selection_required`) already says so at run time.
 *
 * `JOIN` (2026-10-26) is the second real count precondition: it welds the
 * selection into a single entity (one LINE or one ARC), so one object or none can
 * never be a partial success and the host refuses it outright. Its sentence is the
 * catalog's own `draw.kind.join.hint`, which is also what the disabled ribbon
 * button shows, so the button and the refusal word the same rule once.
 *
 * `LAYISO` needs at least one object — isolating "nothing" would leave every
 * layer hidden and no way back from the canvas — and it reuses the catalog's
 * existing "Select objects first" line (`draw.error.selection_required`): that is
 * already the sentence the host refuses a bare isolate with, so no second copy of
 * the same fact is invented. `LAYUNISO` takes **no** selection (`count: 0`): its
 * entry exists for the "no drawing is open" answer only — the requirement can
 * never be unmet, because nothing is what it restores.
 *
 * `LAYOFF`/`LAYON` (2026-10-26) follow the isolate pair exactly. `LAYOFF` turns
 * **off** every layer the current selection sits on (the current layer excepted),
 * so with nothing selected there is no layer to turn off — the same one-object
 * minimum as `LAYISO`, worded with the same catalog sentence the host refuses a
 * bare `LAYOFF` with (`draw.error.selection_required`). `LAYON` turns every layer
 * back on and takes **no** selection (`count: 0`), so its entry is the
 * "no drawing is open" answer only, exactly like `LAYUNISO`'s.
 */
export const SELECTION_REQUIREMENTS: Readonly<Record<string, SelectionRequirement>> = Object.freeze({
  MATCHPROP: Object.freeze({ count: 2, reasonKey: 'draw.kind.matchprop.hint' }),
  JOIN: Object.freeze({ count: 2, reasonKey: 'draw.kind.join.hint' }),
  // SELECTSIMILAR (AutoCAD 2026) grows the selection from its **geometry kind**,
  // so there must already be one object to call the source. The host refuses an
  // empty selection by name (`selectsimilar.selection_required`); this row makes
  // the disabled button and the command line say the same thing, and it is also
  // the "no drawing is open" answer. Attribute matching is NOT implemented in
  // v1, so the hint must not promise one.
  SELECTSIMILAR: Object.freeze({ count: 1, reasonKey: 'draw.kind.selectsimilar.hint' }),
  // CHAMFER POLYLINE / FILLET POLYLINE (2026-10-27) are the Polyline modes of the
  // two corner commands: each rewrites **exactly one** preselected open polyline
  // in place (`CommandPayload::None`, so nothing is picked interactively). The
  // table states a *minimum* of one — the host is what refuses a selection of two
  // or a non-polyline, by name — and the sentence is this command's own hint, so
  // the disabled button and the refusal describe the same rule once. Zero
  // selected objects can never be a partial success, which is the whole reason
  // the row exists instead of leaving the host to answer at run time.
  'CHAMFER POLYLINE': Object.freeze({ count: 1, reasonKey: 'draw.kind.chamfer_polyline.hint' }),
  'FILLET POLYLINE': Object.freeze({ count: 1, reasonKey: 'draw.kind.fillet_polyline.hint' }),
  // REVCLOUD (AutoCAD 2026) Object mode v1 rewrites **exactly one** preselected
  // closed straight-segment polyline in place (`CommandPayload::None`, so nothing
  // is picked interactively). The table states a minimum of one — the host is
  // what refuses a selection of two or a non-polyline by name — and the sentence
  // is the command's own hint, so the disabled button and the refusal describe
  // the same rule once. The typed coordinate construction forms
  // (`RECT`/`POLY`/`FREEHAND` with points) build from those points and bypass
  // only this count check (`selectionRequirementApplies`); the bare button and
  // `OBJECT`/`ARC`/`MODIFY` keep it.
  REVCLOUD: Object.freeze({ count: 1, reasonKey: 'draw.kind.revcloud.hint' }),
  // REVERSE (AutoCAD 2026) reverses at least one selected object; the host
  // refuses an empty selection by name (`reverse.selection`). The table minimum
  // is one and the sentence is the command's own hint.
  REVERSE: Object.freeze({ count: 1, reasonKey: 'draw.kind.reverse.hint' }),
  // PEDIT (AutoCAD 2026) v1 edits **exactly one** preselected model-space
  // polyline (CLOSE / OPEN / REVERSE; no Select polyline prompt, no Multiple).
  // The table states a minimum of one — the host is what refuses a selection of
  // two or a non-polyline by name — and the sentence is the command's own hint,
  // so the disabled button/popover row and the refusal describe the same rule.
  PEDIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.pedit.hint' }),
  // OOPS (AutoCAD 2026) restores the last ERASE and never reads the selection,
  // so it has no selection precondition. The row exists for the "no drawing is
  // open" answer only, like LAYERP.
  OOPS: Object.freeze({ count: 0, reasonKey: 'draw.kind.oops.hint' }),
  // OVERKILL (AutoCAD 2026) can only remove a duplicate when there are at least
  // two objects to compare, so the local minimum is two. The host refuses an
  // empty/one-object selection by name (`overkill.selection`).
  OVERKILL: Object.freeze({ count: 2, reasonKey: 'draw.kind.overkill.hint' }),
  // HATCHGENERATEBOUNDARY (AutoCAD 2026) needs at least one selected hatch; the
  // host refuses an empty selection and any non-hatch by name
  // (`hatchgenerateboundary.selection` / `.not_hatch`). The table minimum is one
  // and the sentence is the command's own hint, so the disabled button and the
  // refusal describe the same rule once.
  HATCHGENERATEBOUNDARY: Object.freeze({ count: 1, reasonKey: 'draw.kind.hatchgenerateboundary.hint' }),
  // GRADIENT (AutoCAD 2026) fills the current selection, so at least one closed
  // boundary must be selected. The table is a *minimum*: the host refuses a
  // non-closed/non-+Z boundary by name. The sentence is the command's own hint.
  GRADIENT: Object.freeze({ count: 1, reasonKey: 'draw.kind.gradient.hint' }),
  // HATCHEDIT edits exactly one selected hatch; the host refuses other counts,
  // non-hatches and non-addressable refs by name. The table states the minimum
  // one and uses the command's own hint, so the disabled button and the refusal
  // describe the same rule.
  HATCHEDIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.hatchedit.hint' }),
  // BREAKATPOINT is an **interactive tool** (pick the object, then the break
  // point), not a pre-selection command, so it has no selection precondition.
  // The row exists for the "no drawing is open" answer only.
  BREAKATPOINT: Object.freeze({ count: 0, reasonKey: 'draw.kind.breakatpoint.hint' }),
  LAYISO: Object.freeze({ count: 1, reasonKey: 'draw.error.selection_required' }),
  LAYUNISO: Object.freeze({ count: 0, reasonKey: 'draw.error.selection_required' }),
  LAYOFF: Object.freeze({ count: 1, reasonKey: 'draw.error.selection_required' }),
  LAYON: Object.freeze({ count: 0, reasonKey: 'draw.error.selection_required' }),
  // AREA OBJECT (2026-10-27) measures **exactly one** closed object, so its rule is
  // a count of one: `SelectionRequirement.count` is a *minimum* here (the table's
  // shape does not express an upper bound), which means a selection of two is let
  // through locally and refused by the host **by name** — the same division of
  // labour every other selection rule uses. The sentence is this command's own
  // `measure.kind.area_object.hint`, which states the one-object rule and that the
  // command does not pick objects interactively, so the refusal and the catalogue
  // row cannot describe two different behaviours.
  'AREA OBJECT': Object.freeze({ count: 1, reasonKey: 'measure.kind.area_object.hint' }),
  // LAYERP restores the previous layer-override state, so no selection is ever the
  // reason it cannot run. Like LAYON/LAYUNISO its entry exists for the "no drawing
  // is open" answer only.
  LAYERP: Object.freeze({ count: 0, reasonKey: 'draw.error.selection_required' }),
  // LIST reports the current selection; zero objects is `list.selection`.
  LIST: Object.freeze({ count: 1, reasonKey: 'draw.kind.list.hint' }),
  // CLIP (2026-11-15) writes a new boundary on **exactly one** selected raster
  // image or block reference, so one object is the minimum that can produce a
  // real clip; the host refuses a second target, a non-clippable kind and every
  // boundary error by name (`clip.*`). The sentence is the command's own hint, so
  // the disabled row and the refusal describe the same rule once.
  CLIP: Object.freeze({ count: 1, reasonKey: 'draw.kind.clip.hint' }),
  // CLIPIT needs the target **plus** at least one boundary entity, so two
  // selected objects is the minimum that is not a guaranteed refusal. The table
  // states a minimum: the host decides which ref is the target, refuses a second
  // clippable object (`clipit.multiple_targets`) and every open/degenerate
  // boundary by name. The sentence is the command's own hint.
  CLIPIT: Object.freeze({ count: 2, reasonKey: 'draw.kind.clipit.hint' }),
  // MASSPROP (2026-11-07) measures the selected closed planar regions, so at
  // least one object is required. The table is a *minimum* (two objects are let
  // through locally and the host decides coplanarity/kind by name); the sentence
  // is the command's own hint, so the disabled button and the refusal agree.
  MASSPROP: Object.freeze({ count: 1, reasonKey: 'draw.kind.massprop.hint' }),
  // SECTIONPROPS measures the selected closed planar profiles, so at least one
  // profile must be selected before the entry is enabled.
  SECTIONPROPS: Object.freeze({ count: 1, reasonKey: 'mechanical.item.section_props.hint' }),
  // INTERFERENCECHECK screens 2..=8 selected bodies/meshes, or every top-level
  // model body/mesh when nothing is selected (the host enforces the 2..=8 limit).
  INTERFERENCECHECK: Object.freeze({ count: 0, reasonKey: 'mechanical.item.interference.hint' }),
  // INTERFERE (Round 58) reads the **current selection**: two to eight whole
  // bodies or meshes, checked pairwise (the create answer is the session
  // `interfereCreate` flag, never a selection). The table states the minimum
  // (two); the host refuses anything outside 2..=8 plus every duplicate,
  // non-body and block/sub-element reference by name
  // (`interference.selection` / `interference.same_entity` /
  // `interference.not_solid` / `interference.not_addressable`). Like the other
  // minimum-only rows, a selection of nine is let through locally and refused by
  // the host. The sentence is the command's own hint, so the disabled line and
  // the refusal describe the same rule once.
  INTERFERE: Object.freeze({ count: 2, reasonKey: 'draw.kind.interfere.hint' }),
  // SLICE (Round 58) splits **exactly one** selected exact closed solid by the
  // three picked plane points. As with AREA OBJECT, `count` is a minimum: a
  // selection of two or more is let through locally and the host refuses it by
  // name (`slice.selection`), while a non-body/non-closed/non-exact entity is
  // the host's `slice.not_body` / `slice.not_closed` / `slice.no_exact`. The
  // sentence is the command's own hint ("Selects one exact closed solid, then
  // picks three points…"), so the disabled line/button and the host's refusal
  // word the rule once.
  SLICE: Object.freeze({ count: 1, reasonKey: 'draw.kind.slice.hint' }),
  // DRAFTCHECK analyses exactly one selected exact body.
  DRAFTCHECK: Object.freeze({ count: 1, reasonKey: 'mechanical.item.draft_check.hint' }),
  // THICKEN converts exactly one selected sheet body into a solid.
  THICKEN: Object.freeze({ count: 1, reasonKey: 'draw.kind.thicken.hint' }),
  // CONVTOMESH (Round 62) converts the current selection of whole
  // model-space 3D bodies into mesh rows; at least one object is needed.
  // The table states a minimum (multi-selection is allowed; the host
  // converts every convertible body in one transaction and refuses a
  // non-body, block member, sub-element or paper-space row by name).
  CONVTOMESH: Object.freeze({ count: 1, reasonKey: 'draw.kind.convtomesh.hint' }),
  // VIEWBASE (Round 63) projects the selected top-model objects into one
  // recorded base view on the active sheet; the host refuses an empty
  // selection by name (`viewbase.selection`), so the local minimum is one and
  // the sentence is the command's own hint (which also carries the "no
  // drawing is open" answer). VIEWPROJ/VIEWDETAIL/VIEWSECTION may run with
  // nothing selected when the sheet has exactly one recorded view, and
  // VIEWUPDATE rebuilds every recorded view without a selection, so those
  // four are deliberately absent from this table.
  VIEWBASE: Object.freeze({ count: 1, reasonKey: 'draw.kind.viewbase.hint' }),
  // SWEEP needs one closed profile and one open straight path.
  SWEEP: Object.freeze({ count: 2, reasonKey: 'draw.kind.sweep.hint' }),
  // LOFT needs two closed planar profiles on parallel planes. This row is the
  // bare/open form; the `LOFT CLOSED` argument form needs three sections and is
  // listed in SELECTION_REQUIREMENTS_BY_TEXT below.
  LOFT: Object.freeze({ count: 2, reasonKey: 'draw.kind.loft.hint' }),
  // UNION / SUBTRACT / INTERSECT (ADR-0036 phase C2) replace at least two solid
  // bodies with one combined body, so two is the real minimum. The table states
  // the minimum; the host refuses a non-body, a curved operand, a layer/space
  // mismatch and every input-shape error by name (`boolean.*`), and the job only
  // commits when it settles. The sentence is the command's own hint, so the
  // disabled row and the refusal word the rule once.
  UNION: Object.freeze({ count: 2, reasonKey: 'draw.kind.union.hint' }),
  // OUTERSHELL unions the selected closed mesh bodies into one shell, so two is
  // the real minimum; the host refuses non-mesh/open/budget operands by name.
  OUTERSHELL: Object.freeze({ count: 2, reasonKey: 'draw.kind.outershell.hint' }),
  // TRIMSOLID subtracts the cutters from the first selected body and keeps the
  // cutters, so a target plus at least one cutter is the real minimum.
  TRIMSOLID: Object.freeze({ count: 2, reasonKey: 'draw.kind.trimsolid.hint' }),
  // SPLITSOLID cuts the first selected body by the others into two pieces, so a
  // target plus at least one cutter is the real minimum.
  SPLITSOLID: Object.freeze({ count: 2, reasonKey: 'draw.kind.splitsolid.hint' }),
  SUBTRACT: Object.freeze({ count: 2, reasonKey: 'draw.kind.subtract.hint' }),
  INTERSECT: Object.freeze({ count: 2, reasonKey: 'draw.kind.intersect.hint' }),
  // CHAMFEREDGE (ADR-0036 P2.0) cuts one edge of the **one** selected exact
  // solid body, so a selection is the real minimum. The table states one; the
  // host refuses an empty/multi-body selection, a non-body, a non-exact body, a
  // paper-space body and an instance path by name (`chamferedge.*`), and the
  // sentence is the command's own hint so the disabled row and the refusal word
  // the rule once.
  CHAMFEREDGE: Object.freeze({ count: 1, reasonKey: 'draw.kind.chamferedge.hint' }),
  REVOLVE: Object.freeze({ count: 1, reasonKey: 'draw.kind.revolve.hint' }),
  EXPLODEASSEMBLY: Object.freeze({ count: 1, reasonKey: 'mechanical.item.explode.hint' }),
  // FILLETEDGE (ADR-0036 P2.1c-2) is the same one-body shape as CHAMFEREDGE:
  // one selected exact solid whose picked edge is rounded. The host refuses an
  // empty/multi-body selection, a non-body, a non-exact body, a paper-space body
  // and an instance path by name (`filletedge.*`); the sentence is the command's
  // own hint so the disabled row and the refusal word the rule once.
  FILLETEDGE: Object.freeze({ count: 1, reasonKey: 'draw.kind.filletedge.hint' }),
  // PRESSPULL is the same one-body shape: one selected exact solid whose picked
  // face moves. The host refuses an empty/multi-body selection, a non-body, a
  // non-exact body, a paper-space body, an instance path (`presspull.*`), an
  // unset distance (`presspull.distance_invalid`) and a face the kernel cannot
  // resolve (`solid.face_not_found`); the hint words the requirement.
  PRESSPULL: Object.freeze({ count: 1, reasonKey: 'draw.kind.presspull.hint' }),
  // EXTRUDE reads the selected closed profile (one row or a chain), so a
  // selection is the real minimum; the hint words the profile rule.
  EXTRUDE: Object.freeze({ count: 1, reasonKey: 'draw.kind.extrude.hint' }),
  // FOLLOWME needs one closed profile **and** one open path, so two rows is the
  // real minimum; the host names the role-specific refusals.
  FOLLOWME: Object.freeze({ count: 2, reasonKey: 'draw.kind.followme.hint' }),
  // PAINT applies one material to the current selection.
  PAINT: Object.freeze({ count: 1, reasonKey: 'draw.kind.paint.hint' }),
  // MEASUREGEOM itself takes no selection up front: its tool options capture
  // their own points and only RADIUS reads the selection, so pre-gating the
  // command would disable the tool entries with an unrelated sentence. The host
  // answers the RADIUS case by name (`measuregeom.radius.selection_empty`).
  // MEASURE (2026-12-19) is the **drawing** command and marks exactly one
  // selected curve at a fixed interval, so a selection is the real minimum (the
  // table states a minimum: the host answers a plural selection, a
  // block-instance member, a non-curve and an interval that fits no mark by name
  // — `measure.needs_one` / `measure.not_addressable` / `measure.no_marks`). The
  // sentence is the command's own hint, which also says the length is typed.
  MEASURE: Object.freeze({ count: 1, reasonKey: 'draw.kind.measure.hint' }),
  // FS needs exactly one seed; two or more is refused by the host by name.
  FS: Object.freeze({ count: 1, reasonKey: 'draw.kind.fs.hint' }),
  // The layer-selection run is pre-selection based; LAYTHW needs no selection.
  LAYCUR: Object.freeze({ count: 1, reasonKey: 'draw.kind.laycur.hint' }),
  LAYMCUR: Object.freeze({ count: 1, reasonKey: 'draw.kind.laymcur.hint' }),
  LAYFRZ: Object.freeze({ count: 1, reasonKey: 'draw.kind.layfrz.hint' }),
  LAYTHW: Object.freeze({ count: 0, reasonKey: 'draw.kind.laythw.hint' }),
  LAYLCK: Object.freeze({ count: 1, reasonKey: 'draw.kind.laylck.hint' }),
  LAYULK: Object.freeze({ count: 1, reasonKey: 'draw.kind.layulk.hint' }),
  SETBYLAYER: Object.freeze({ count: 1, reasonKey: 'draw.kind.setbylayer.hint' }),
  // The 2026-11-07 merge/delete run is pre-selection based like the rest of the
  // layer run. LAYMCH needs a destination pick plus at least one object to move,
  // so its minimum is two; LAYMRG/LAYDEL need one object to name the source.
  LAYMCH: Object.freeze({ count: 2, reasonKey: 'draw.kind.laymch.hint' }),
  LAYMRG: Object.freeze({ count: 1, reasonKey: 'draw.kind.laymrg.hint' }),
  LAYDEL: Object.freeze({ count: 1, reasonKey: 'draw.kind.laydel.hint' }),
  // The text run is selection-based (one object minimum); DIMSPACE needs a base
  // dimension plus at least one target.
  TORIENT: Object.freeze({ count: 1, reasonKey: 'draw.kind.torient.hint' }),
  TCASE: Object.freeze({ count: 1, reasonKey: 'draw.kind.tcase.hint' }),
  TXT2MTXT: Object.freeze({ count: 1, reasonKey: 'draw.kind.txt2mtxt.hint' }),
  DIMSPACE: Object.freeze({ count: 2, reasonKey: 'draw.kind.dimspace.hint' }),
  // TEXTTOFRONT (AutoCAD 2026) reads the **current selection** (a declared
  // divergence from AutoCAD's Select objects prompt). With nothing selected the
  // host refuses it by name (`texttofront.selection`), so the table disables the
  // button/line with its own hint: one object is the minimum that can produce a
  // real result. The host independently skips non-text selections with
  // per-entity diagnostics, so the local rule is only a minimum.
  TEXTTOFRONT: Object.freeze({ count: 1, reasonKey: 'draw.kind.texttofront.hint' }),
  // The 2026-11-07 2D text batch. Every one reads the current selection; the
  // host independently refuses a non-text target (whole command or per-entity,
  // as documented) and the empty-selection case by name, so these rows are
  // minimums. TEXTALIGN needs **two** objects: aligning one to itself can never
  // produce a real result. TJUST shares JUSTIFYTEXT's rule (it is the same
  // `CommandId`).
  JUSTIFYTEXT: Object.freeze({ count: 1, reasonKey: 'draw.kind.justifytext.hint' }),
  TJUST: Object.freeze({ count: 1, reasonKey: 'draw.kind.justifytext.hint' }),
  TSCALE: Object.freeze({ count: 1, reasonKey: 'draw.kind.tscale.hint' }),
  TEXTALIGN: Object.freeze({ count: 2, reasonKey: 'draw.kind.textalign.hint' }),
  TCOUNT: Object.freeze({ count: 1, reasonKey: 'draw.kind.tcount.hint' }),
  TCIRCLE: Object.freeze({ count: 1, reasonKey: 'draw.kind.tcircle.hint' }),
  TEXTMASK: Object.freeze({ count: 1, reasonKey: 'draw.kind.textmask.hint' }),
  TEXTUNMASK: Object.freeze({ count: 1, reasonKey: 'draw.kind.textunmask.hint' }),
  // SSX reads the **first selected object** as the template and SELECTCOUNT does
  // the same, so both need one selected object; the host refuses the empty case
  // by name (`ssx.selection_required` / `selectcount.selection_required`).
  SSX: Object.freeze({ count: 1, reasonKey: 'draw.kind.ssx.hint' }),
  SELECTCOUNT: Object.freeze({ count: 1, reasonKey: 'draw.kind.selectcount.hint' }),
  // HIDEOBJECTS hides the selection; ISOLATEOBJECTS keeps it and hides the rest.
  // Both refuse an empty selection, so the row disables the button with its own
  // sentence. UNISOLATEOBJECTS takes no selection (it only clears the hidden
  // set), so its `count: 0` row exists for the no-drawing answer only.
  HIDEOBJECTS: Object.freeze({ count: 1, reasonKey: 'draw.kind.hideobjects.hint' }),
  ISOLATEOBJECTS: Object.freeze({ count: 1, reasonKey: 'draw.kind.isolateobjects.hint' }),
  UNISOLATEOBJECTS: Object.freeze({ count: 0, reasonKey: 'draw.kind.unisolateobjects.hint' }),
  // The 2026-11-07 selection batch. TREX needs a target **and** a boundary, so
  // two objects is the minimum; EXTRIM needs a boundary plus a target; MPEDIT
  // edits one or more polylines; DRAWORDER FRONT/BACK needs one, while
  // ABOVE/BELOW additionally require a reference object (the host refuses the
  // one-object form with `draworder.reference_required`, so the local minimum
  // stays one and the sentence names the rule).
  TREX: Object.freeze({ count: 2, reasonKey: 'draw.kind.trex.hint' }),
  EXTRIM: Object.freeze({ count: 2, reasonKey: 'draw.kind.extrim.hint' }),
  MPEDIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.mpedit.hint' }),
  DRAWORDER: Object.freeze({ count: 1, reasonKey: 'draw.kind.draworder.hint' }),
  // The 2026-11-07 dimension-editing batch. DIMTEDIT needs **exactly** one
  // dimension (the host refuses anything else); the rest need at least one.
  // DIMBREAK's declared input is one dimension plus crossing objects, so its
  // local minimum is two even though the host refuses the capability by name.
  DIMTEDIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.dimtedit.hint' }),
  DIMEDIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.dimedit.hint' }),
  DIMOVERRIDE: Object.freeze({ count: 1, reasonKey: 'draw.kind.dimoverride.hint' }),
  QDIM: Object.freeze({ count: 1, reasonKey: 'draw.kind.qdim.hint' }),
  DIMJOGLINE: Object.freeze({ count: 1, reasonKey: 'draw.kind.dimjogline.hint' }),
  DIMBREAK: Object.freeze({ count: 2, reasonKey: 'draw.kind.dimbreak.hint' }),
  // The 2026-11-07 annotation/group batch. GROUP's bare form is a read-only
  // list, so it has no selection row; UNGROUP/GROUPEDIT/QLEADER/LEADER take
  // names/points instead of a selection. The three selection-based commands are
  // minimums (the host refuses the exact counts by name).
  TEXTFIT: Object.freeze({ count: 1, reasonKey: 'draw.kind.textfit.hint' }),
  HATCHSETBOUNDARY: Object.freeze({ count: 2, reasonKey: 'draw.kind.hatchsetboundary.hint' }),
  HATCHSETORIGIN: Object.freeze({ count: 1, reasonKey: 'draw.kind.hatchsetorigin.hint' }),
  XDLIST: Object.freeze({ count: 1, reasonKey: 'draw.kind.xdlist.hint' }),
  // MOCORO transforms the current selection in every mode; the host refuses an
  // empty one by name (`mocoro.selection_required`), and this row reuses the
  // shared "Select objects first" sentence. LINETYPE's `LIST` needs no
  // selection, so it is deliberately absent (its `SET` half is host-refused).
  MOCORO: Object.freeze({ count: 1, reasonKey: 'draw.error.selection_required' }),
});

/**
 * Selection preconditions keyed by a **full command text** (selector plus typed
 * argument), for argument forms whose minimum differs from the bare name's row
 * in `SELECTION_REQUIREMENTS`.
 *
 * Keys are canonical command texts: `normalizeCommandText` (trim + upper-case)
 * with every internal whitespace run folded to one space, so `LOFT CLOSED`,
 * `loft closed`, `  LOFT   CLOSED  ` and `LOFT<TAB>CLOSED` resolve to the same
 * row. `selectionRequirement()` in `command-support.ts` tries this table before
 * the bare-name table; the bare-name table stays keyed by catalog command ids
 * only, so a text key here never has to be a command id.
 *
 * `LOFT CLOSED` (r124/r125) is the argument form of the shared-base `LOFT`
 * command: the host lofts **three or more** closed planar profiles into a closed
 * solid with no end caps (`loft.closed_sections`), while bare `LOFT` still
 * needs two. The hint is the same catalog sentence the host refusal names, so
 * the disabled ribbon row, the menu row and the typed line word one rule.
 */
export const SELECTION_REQUIREMENTS_BY_TEXT: Readonly<Record<string, SelectionRequirement>> =
  Object.freeze({
    'LOFT CLOSED': Object.freeze({ count: 3, reasonKey: 'draw.kind.loft.hint' }),
  });
