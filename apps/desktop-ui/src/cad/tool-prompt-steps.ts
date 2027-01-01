// The ordered per-step capture prompts of the tools whose picks have names.
import {
  BLOCK_PICK_PROMPT_KEY,
  INSERT_BLOCK_PICK_PROMPT_KEY,
  MTEXT_STEP_PROMPT_KEYS,
  TEXT_PICK_PROMPT_KEY,
} from '../tools/text.ts';

/**
 * The catalog key for ID's single pick.
 *
 * ID reports the coordinates of the point the user picks, so its one step is a
 * plain "specify a point" prompt — `tool.prompt.point`, the catalog's own point
 * sentence. It borrowed the dimension feature-location copy only while that key
 * did not exist yet; a dimension prompt would name the wrong operation.
 */
const ID_POINT_PROMPT_KEY = 'tool.prompt.point';

/**
 * Per-step capture prompts for tools whose picks have names (ADR 0017 P5c–P5e).
 *
 * The dimension commands capture named picks — the linear/aligned pair three
 * (two extension-line origins, then the dimension-line location), the radial
 * pair two (an arc/circle entity pick, then the dimension-line location),
 * DIMCENTER one (an arc/circle entity pick), DIMANGULAR four (a mixed first
 * capture — a line pick **or** a vertex — then the remaining picks of whichever
 * form that chooses) and DIMORDINATE two (a feature point, then the leader
 * endpoint) — and a bare point count ("1 point") does not tell the user
 * *what* to pick next. This table names each pick; the step is derived from the
 * host's real `tool.key` and `tool.points` (the captured count), never inferred
 * from the pointer stream. Every other tool has no entry, so it renders no prompt
 * at all and its chip is unchanged.
 *
 * `location_linear` vs `location_aligned` differ on purpose: for DIMLINEAR the
 * location pick also decides horizontal vs vertical, which the user must know
 * before clicking.
 *
 * The radial pair's second pick is deliberately **not** described as positioning
 * the text: the location pick only sets the leader's direction from the centre,
 * and the synthesis derives the text placement itself. Its prompt asks only for
 * the "dimension location" so it never claims the user places the text.
 *
 * DIMANGULAR is the **mixed** capture: its first step accepts a line pick (the
 * two-line form — a second line pick, then the arc location), an arc or circle
 * pick (the host derives the three-point form's points from the curve: an arc
 * supplies centre/start/end and needs only the location, a circle supplies
 * centre/first endpoint and needs the second endpoint, then the location), or a
 * vertex point (the three-point form — the two side points, then the same arc
 * location). `cad_app::DrawTool::pending_step` is `PickOrPoint` there, and a
 * capture of the wrong kind is refused by name (`dimangular.capture.mixed`)
 * rather than reinterpreted as the other form.
 *
 * The wire projects only `tool.points`/`tool.ready`, and a line pick counts as a
 * point too, so the captured count cannot say which form is in force: 1 is
 * "second line" **or** "first side point", 2 is "arc location" **or** "second
 * side point". A form-dependent prompt source has nothing to branch on, so the
 * list has four entries and the two middle ones name **both** branches — the
 * only wording that is true in either form. The last entry is the three-point
 * form's arc location, the only step that can still be pending at three
 * captures. The arc-location copy asks for the location and makes no
 * quadrant-picker claim, because no such picker exists.
 *
 * DIMORDINATE's two steps are free points (no entity pick) and the interactive
 * tool never forces an axis: the backend derives it from the documented auto rule
 * (a greater Y difference measures the X ordinate; the unstated equal case is our
 * declared choice of Y). The prompts name the two points only, so they promise no
 * axis control the tool does not offer.
 *
 * MLEADER's free-point capture is open-ended (R61): the arrowhead position,
 * then any number of further leader points (the points between the ends are
 * bends) whose last is the landing point, and then the terminal text step TEXT
 * uses. Only the first two named picks live in the positional list — past the
 * two-point minimum the host reports `awaiting_text`, and the MLEADER text-step
 * copy (`tool.prompt.mleader.next_or_text`) names both "another leader point"
 * and "type the text" so the field never hides that more points are accepted.
 * The command still has **no `Options` sub-prompt** (leader type, content type,
 * max points, angular constraint; the path type follows the resolved style), so
 * no step copy or control may imply one.
 *
 * Only the **named picks** live here, as an ordered list (a step is chosen by the
 * captured count). A completed capture's ready prompt is not positional, so it is
 * resolved from [`TOOL_READY_PROMPTS`] below.
 */
export const TOOL_STEP_PROMPTS: Readonly<Record<string, readonly string[]>> = Object.freeze({
  // 3DALIGN (Round 62) always captures three source/destination point pairs in
  // AutoCAD's interleaved order (six picks, no parameter). The copy reuses
  // ALIGN's six named prompts, so the pick names stay identical in both tools.
  'draw.align3d': [
    'tool.prompt.align.source_1',
    'tool.prompt.align.dest_1',
    'tool.prompt.align.source_2',
    'tool.prompt.align.dest_2',
    'tool.prompt.align.source_3',
    'tool.prompt.align.dest_3',
  ],
  // LINE, CIRCLE, ARC, PLINE and RECTANG name their picks in order. LINE and
  // PLINE are open-ended and their repeat/ready prompts live in
  // `OPEN_ENDED_PROMPTS`; the other three are exact captures.
  'draw.circle': [
    'tool.prompt.circle.center',
    'tool.prompt.circle.radius',
  ],
  'draw.circlettr': [
    'tool.prompt.circlettr.first',
    'tool.prompt.circlettr.second',
  ],
  'draw.arc': [
    'tool.prompt.arc.start',
    'tool.prompt.arc.second',
    'tool.prompt.arc.end',
  ],
  'draw.rectang': [
    'tool.prompt.rectang.first',
    'tool.prompt.rectang.other',
  ],
  // The trim/extend/fillet/chamfer picks are named without inventing a
  // sub-prompt the tool does not have; the option values live in the tool
  // controls, so the copy names the control instead.
  'draw.point': ['tool.prompt.point'],
  'draw.trim': ['tool.prompt.trim.select'],
  'draw.extend': ['tool.prompt.extend.select'],
  'draw.fillet': ['tool.prompt.fillet.select'],
  'draw.chamfer': ['tool.prompt.chamfer.select'],
  // POLYGON has one named pick (the center); the side count and the
  // inscribed/circumscribed method are tool parameters, so the single sentence
  // names all three facts.
  'draw.polygon': ['tool.prompt.polygon.start'],
  // ELLIPSE names its two axis picks; the third pick is the other semi-axis
  // length, named by the second sentence.
  'draw.ellipse': [
    'tool.prompt.ellipse.axis',
    'tool.prompt.ellipse.other',
  ],
  // XLINE and RAY (2026-11-01) are **two-point** captures: a base point and a
  // through point. Both are finite captures that commit **one bounded segment**
  // clipped to the model bounds (the entity keeps its construction type key,
  // `AcDbXline` / `AcDbRay`), so the two sentences ask for the two picks and name
  // nothing else — no `Options` sub-prompt exists, there is no parameter, and
  // neither is a pre-selection tool (the picks are the input), so neither may
  // appear in [`PRESELECT_PROMPTS`]. The wording differs per command because the
  // first pick means different things: a point *on* the construction line for
  // XLINE, the ray's origin for RAY.
  'draw.xline': [
    'tool.prompt.xline.base',
    'tool.prompt.xline.through',
  ],
  // CHAMFEREDGE (ADR-0036 P2.0, Round 61 multi-edge) is a **one-or-more pick**
  // capture over the selected exact solid: the first click names one edge seed,
  // every further click adds another seed, and Enter applies the whole ordered
  // list as one transaction. Only the first pick has its own positional step;
  // after it the ready copy names "pick another edge or press Enter". The
  // sentence names the two distance controls and must not promise an edge
  // highlight or a preview (neither exists).
  'draw.chamferedge': ['tool.prompt.chamferedge.pick_edge'],
  // FILLETEDGE (ADR-0036 P2.1c-2) is the same one-or-more pick shape; the radius
  // is the shared `filletRadius` control (0 is refused by the command) and each
  // picked edge is rounded at that same radius in pick order.
  'draw.filletedge': ['tool.prompt.filletedge.pick_edge'],
  // PRESSPULL is the same one-pick shape over a selected exact solid; the
  // sentence names the face pick and must not promise a highlight or preview.
  'draw.presspull': ['tool.prompt.presspull.pick_face'],
  // EXTRUDE is zero-point and pre-selection based: the sentence names the
  // profile and the typed distance, never a pick.
  'draw.extrude': ['tool.prompt.extrude.profile'],
  'draw.revolve': ['tool.prompt.revolve.profile'],
  // FOLLOWME is the same zero-point pre-selection shape over a profile **and** a
  // path; the sentence names both and no parameter.
  'draw.followme': ['tool.prompt.followme.select'],
  'draw.weldsymbol': ['tool.prompt.weldsymbol.bead'],
  'draw.datumplane': ['tool.prompt.datumplane.plane'],
  'draw.datumaxis': ['tool.prompt.datumaxis.axis'],
  'draw.draftcheck': ['tool.prompt.draftcheck.body'],
  'draw.thicken': ['tool.prompt.thicken.sheet'],
  // SLICE (Round 58) is the three-point cutting-plane capture over the one
  // selected exact closed solid: after the solid is selected the host captures
  // exactly three free points (`PointArity::Exact(3)`) and `tool.points` counts
  // only those picks. The select-one-solid precondition is the command's
  // selection gate (`SELECTION_REQUIREMENTS.SLICE`) and, for a capture the host
  // started with nothing selected, the selection-phase sentence
  // (`tool.prompt.slice.select_solid`) chosen by [`toolStepPromptKey`]. It must
  // **not** be a fourth positional entry here: `tool.points` stays 0 in both
  // phases, so a four-entry list would misnumber every point pick as soon as
  // the solid is already selected.
  'draw.slice': [
    'tool.prompt.slice.first_point',
    'tool.prompt.slice.second_point',
    'tool.prompt.slice.third_point',
  ],
  'draw.sweep': ['tool.prompt.sweep.profile'],
  'draw.loft': ['tool.prompt.loft.profiles'],
  // RECTANGROTATED and PIE take three named free points each.
  'draw.rectangrotated': [
    'tool.prompt.rectangrotated.corner',
    'tool.prompt.rectangrotated.edge',
    'tool.prompt.rectangrotated.width',
  ],
  'draw.pie': [
    'tool.prompt.pie.center',
    'tool.prompt.pie.start',
    'tool.prompt.pie.end',
  ],
  'draw.ray': [
    'tool.prompt.ray.base',
    'tool.prompt.ray.through',
  ],
  'draw.textedit': ['tool.prompt.textedit.select_entity'],
  'draw.dimlinear': [
    'tool.prompt.dim.origin_first',
    'tool.prompt.dim.origin_second',
    'tool.prompt.dim.location_linear',
  ],
  // DIMROTATED (AutoCAD 2026) takes the **same three picks** as DIMLINEAR, but
  // its direction is the `dimRotation` session parameter, not a horizontal/
  // vertical decision: the location sentence asks only for the position, so it
  // never claims the click chooses the angle.
  'draw.dimrotated': [
    'tool.prompt.dim.origin_first',
    'tool.prompt.dim.origin_second',
    'tool.prompt.dim.location_rotated',
  ],
  'draw.dimaligned': [
    'tool.prompt.dim.origin_first',
    'tool.prompt.dim.origin_second',
    'tool.prompt.dim.location_aligned',
  ],
  'draw.dimradius': [
    'tool.prompt.dim.select_arc',
    'tool.prompt.dim.location_radius',
  ],
  'draw.dimdiameter': [
    'tool.prompt.dim.select_arc',
    'tool.prompt.dim.location_diameter',
  ],
  'draw.dimcenter': [
    'tool.prompt.dim.select_arc',
  ],
  // DIMANGULAR (ADR 0017 P5e) is the **mixed** capture: the first step takes a
  // line pick (two-line form), an arc/circle pick (curve-derived three-point
  // form), or a vertex point (three-point form), and the host refuses a capture
  // of the wrong kind by name. The step list is chosen by the captured point
  // count, which cannot tell the forms apart (a line pick and a circle's two
  // derived points all count), so entries 1 and 2 name both branches. See the
  // block comment above.
  'draw.dimangular': [
    'tool.prompt.dim.select_line_or_vertex',
    'tool.prompt.dim.select_second_line_or_first_endpoint',
    'tool.prompt.dim.second_endpoint_or_location',
    'tool.prompt.dim.location_angular',
  ],
  'draw.dimordinate': [
    'tool.prompt.dim.feature',
    'tool.prompt.dim.leader_endpoint',
  ],
  // TEXT captures one point (its insertion point) and then takes its text. Only
  // the point is a **named pick** here; the text step is not positional (it has
  // no captured count of its own) and is named from the host's `awaiting_text`
  // flag by [`toolStepPromptKey`] — never by counting points.
  'draw.text': [
    TEXT_PICK_PROMPT_KEY,
  ],
  // MTEXT (2026-10-26) captures two named corners: the first is the insertion
  // point, the opposite one only defines the wrap width. Its terminal text step
  // is named from `awaiting_text` by [`textStepPromptKey`], never by a count.
  'draw.mtext': MTEXT_STEP_PROMPT_KEYS,
  // MLEADER (ADR 0019 decision F.2; open-ended multi-vertex capture R61): the
  // arrowhead position first, then the remaining free points — the last is the
  // landing point and the ones in between are bends — and then the **same**
  // terminal text step TEXT uses. The two named picks stay first (the arrow and
  // the landing default); past the minimum the text step is named from the
  // host's `awaiting_text` flag by [`toolStepPromptKey`] using MLEADER's own
  // "next leader point or type the text" copy, so this positional list need not
  // grow for extra points. The names are MLEADER-specific because a leader's
  // first pick is its arrowhead, not a generic "point", and the second is the
  // landing the text hangs from.
  'draw.mleader': [
    'tool.prompt.mleader.arrow',
    'tool.prompt.mleader.landing',
  ],
  // INSERT (2026-11-01) is a **point-then-name** capture: the single pick is the
  // insertion point of a reference to a block that already exists in the drawing,
  // and the block name is the terminal text step (named from the host's
  // `awaiting_text` flag by [`textStepPromptKey`], never by a count).
  //
  // Only the point belongs here, so this list must stay at one entry. It is not
  // a pre-selection tool — the pick is the input — so it deliberately has **no**
  // entry in [`PRESELECT_PROMPTS`]. The command has no block picker, no scale,
  // no rotation and no attribute controls in v1: nothing in this step list may
  // imply one.
  'draw.insertblock': [
    INSERT_BLOCK_PICK_PROMPT_KEY,
  ],
  // BLOCK (2026-11-01) starts from an existing selection — the host begins it
  // only with a non-empty selection, exactly like COPYBASE — and captures **one
  // point**: the base point of the new block definition. The new block's name is
  // the terminal text step, named from the host's `awaiting_text` flag by
  // [`textStepPromptKey`], never by a count.
  //
  // Only the point belongs here, so this list must stay at one entry. It is not a
  // pre-selection tool — the pick is the input — so it deliberately has **no**
  // entry in [`PRESELECT_PROMPTS`]. No attributes, no dynamic-block options and
  // no retain/delete choice exist in v1, and the selected objects move into the
  // new block: nothing in this step list may imply otherwise.
  'draw.blockdefine': [
    BLOCK_PICK_PROMPT_KEY,
  ],
  // HATCHPOINT is a **one-point** capture like ID: the user picks the internal
  // point, the host finds the containing closed boundary (with its nested islands)
  // and hatches with the same fill parameters HATCH uses. Exactly one pick is
  // named here — the list must stay at one entry — and the point is not an entity
  // pick, so no preselection entry exists for it (see [`PRESELECT_PROMPTS`]).
  'draw.hatchpoint': [
    'tool.prompt.hatchpoint.pick_internal',
  ],
  // HATCHPICK is what the bare HATCH selector starts: the official *Pick points*
  // form captures **one or more** internal points (`AtLeast(1)`) and Enter applies
  // the fill. Only the first pick is a positional step — after it the capture is
  // already confirmable and every further pick stays accepted, so the chip shows
  // the tool's ready copy (which names Enter, Esc and the option to keep picking)
  // instead of inventing a step list long enough to cover an open-ended run.
  'draw.hatchpick': [
    'tool.prompt.hatchpick.pick_internal',
  ],
  // BOUNDARY shares HATCHPOINT's one-internal-point shape but its own copy: the
  // result is one closed polyline per discovered loop, never a hatch. Only the
  // point belongs here (the discovery happens at commit).
  'draw.boundary': [
    'tool.prompt.boundary.pick_internal',
  ],
  // BREAK (2026-11-01) captures **two points** and the first one is also the
  // entity pick: the host selects the curve under the first click and treats that
  // click as the first end of the span to remove, so the tool reports one point
  // per click from the very start. That is why the list is exactly two entries
  // and why the first sentence says the pick is both the curve and the break
  // point — a plain "select the curve" would hide that the click already placed a
  // break point. It can never inherit a preselection entry: no selection exists
  // when the capture starts.
  'draw.break': [
    'tool.prompt.break.select_entity',
    'tool.prompt.break.second_point',
  ],
  // BREAKATPOINT is a **two-step** capture with a different first step from
  // BREAK: the first click only picks the object (it is not a break point), and
  // the second click is the break point, projected onto the object. Two named
  // steps, never a preselection entry.
  'draw.breakatpoint': [
    'tool.prompt.breakatpoint.select_entity',
    'tool.prompt.breakatpoint.point',
  ],
  // ID (2026-10-26) is a **single-point** capture that commits itself: one pick,
  // then the host reports the coordinates. It therefore has exactly one step and
  // never reaches the ready state in practice (the capture is complete the moment
  // the pick lands), so the list must stay at one entry. The wording is the
  // catalog's own point-pick sentence (`tool.prompt.point`).
  'measure.id': [
    ID_POINT_PROMPT_KEY,
  ],
  // COPYBASE (2026-10-27) is the clipboard copy **with a base point**: the
  // selection already exists when the capture starts (the host only begins it
  // with a non-empty selection, exactly like OFFSET), so its one pick is the base
  // the next paste is measured from. It is deliberately **not** in
  // [`PRESELECT_PROMPTS`]: that table is for zero-pick captures (HATCH) whose only
  // states are "select" and "ready"; this tool does take a pick, and a
  // pre-selection entry would hide it.
  'draw.copybase': [
    'tool.prompt.copybase.base',
  ],
  // PASTECLIP's one pick is the **insertion point**: the host translates the
  // clipboard by `insertion − base`, where the base is the COPYBASE/CUTBASE pick
  // (the origin for a plain COPYCLIP/CUTCLIP). PASTEORIG is the explicit "paste at
  // the original coordinates" path and takes no pick, so it has no entry here and
  // no prompt to name.
  'draw.pasteclip': [
    'tool.prompt.pasteclip.insertion',
  ],
  // PASTEBLOCK (2026-11-01) is the clipboard's "paste as block" shape: the same
  // one **insertion point** as PASTECLIP, but the host creates a new auto-named
  // block (`PasteBlock1`, `PasteBlock2`, …) plus one reference at that point
  // instead of pasting loose geometry. There is no text step (the name is
  // generated, not typed) and no parameter, so this list must stay at one entry
  // and the tool must not be added to [`PRESELECT_PROMPTS`]: the pick is the
  // input. The clipboard is deliberately **not** cleared by the host.
  'draw.pasteblock': [
    'tool.prompt.pasteblock.insertion',
  ],
  // CUTBASE is the same one-base-point capture as COPYBASE, reported by the host
  // under its **own** machine key (`cutbase`, the cutting variant), so it needs its
  // own row: without it the chip would name no pick at all. The sentence is
  // shared, because the pick means the same thing — `tool.prompt.copybase.base`
  // says "the next paste is placed relative to this point", which is equally true
  // of the cutting form.
  'draw.cutbase': [
    'tool.prompt.copybase.base',
  ],
  // The three circle definition modes (2026-11-01) are plain **point** captures
  // under their own machine keys, so each lists its picks in order and nothing
  // else: `CIRCLE 2P` two diameter endpoints, `CIRCLE 3P` three points on the
  // circumference, `CIRCLE D` the centre and then a point whose distance from
  // that centre is the **diameter**.
  //
  // The last one is the only place the halving is visible while a pick is live, so
  // its second sentence states it outright ("the picked distance is the diameter,
  // so the radius is half"): a reader must never expect a radius pick there. None
  // of the three takes a parameter or starts from a selection — the picks are the
  // whole input — so none may appear in [`PRESELECT_PROMPTS`].
  'draw.circle2p': [
    'tool.prompt.circle2p.first',
    'tool.prompt.circle2p.second',
  ],
  'draw.circle3p': [
    'tool.prompt.circle3p.first',
    'tool.prompt.circle3p.second',
    'tool.prompt.circle3p.third',
  ],
  'draw.circlediameter': [
    'tool.prompt.circlediameter.center',
    'tool.prompt.circlediameter.diameter',
  ],
  // POLYGON CIRCUMSCRIBED (2026-11-07) is a two-point capture like POLYGON, but
  // the second pick is not a vertex: it lies on the **inscribed (tangent) circle**
  // and becomes the midpoint of the first edge. The second sentence states that
  // outright, so no reader can expect a vertex there. The side count is the
  // session `POLYSIDES` sysvar, never a prompt step, and the command has no
  // `Edge`/numeric-radius option to name.
  'draw.polygoncircumscribed': [
    'tool.prompt.polygon_circumscribed.center',
    'tool.prompt.polygon_circumscribed.tangent',
  ],
});
