// The non-positional ready prompt of each tool.
import {
  BLOCK_TEXT_PROMPT_KEY,
  INSERT_BLOCK_TEXT_PROMPT_KEY,
  MLEADER_NEXT_OR_TEXT_PROMPT_KEY,
  MTEXT_STEP_PROMPT_KEY,
  TEXT_STEP_PROMPT_KEY,
} from '../tools/text.ts';

/**
 * Per-tool "ready" prompt override, keyed by the active tool key (ADR 0017 P5d).
 *
 * The named-pick table above must stay an **ordered list** (a step is chosen by
 * the captured count), so the ready prompt — which is not positional — lives in
 * this parallel table. Once the exact complement is captured the tool is ready
 * and waits for Enter; the shared default `tool.prompt.dim.ready` says a
 * **dimension** is defined, which is correct for the real dimension commands.
 * DIMCENTER is the one exception: it emits plain line geometry (a centre mark or
 * centrelines), not a dimension entity, so it must not claim a dimension was
 * defined and gets `tool.prompt.dim.center_ready` instead. DIMANGULAR and
 * DIMORDINATE both commit real `DIMENSION` entities, so they deliberately have no
 * entry here and fall through to the shared dimension ready copy; reusing the
 * centre-mark copy for them would be false. A tool not listed here falls back to
 * the shared dimension ready prompt.
 */
export const TOOL_READY_PROMPTS: Readonly<Record<string, string>> = Object.freeze({
  // LINE/PLINE are open-ended and complete at their minimum; the shared
  // dimension sentence would be false.
  'draw.line': 'tool.prompt.line.ready',
  'draw.polyline': 'tool.prompt.polyline.ready',
  'draw.circle': 'tool.prompt.circle.ready',
  'draw.circlettr': 'tool.prompt.circlettr.ready',
  'draw.arc': 'tool.prompt.arc.ready',
  'draw.rectang': 'tool.prompt.rectang.ready',
  // XLINE and RAY (2026-11-01) are complete once both picks land: the span is
  // captured and Enter commits it. The shared dimension copy ("Dimension
  // defined; press Enter to confirm") would be false — nothing is dimensioned —
  // so each names its own captured state. "Span captured" is deliberate: the two
  // points define a **finite bounded segment** clipped to the model bounds, and
  // no ready sentence may claim an unbounded construction line or ray exists.
  'draw.xline': 'tool.prompt.xline.ready',
  'draw.ray': 'tool.prompt.ray.ready',
  // CHAMFEREDGE accepts another edge pick after the first, so its ready copy
  // must say both "pick another edge" and "press Enter to chamfer all picked
  // edges" — the shared dimension copy ("Dimension defined") would be false.
  'draw.chamferedge': 'tool.prompt.chamferedge.ready',
  // FILLETEDGE's ready copy says the same for rounds: keep picking edges or
  // Enter to round the whole ordered set at the one session radius.
  'draw.filletedge': 'tool.prompt.filletedge.ready',
  // PRESSPULL is complete once its one face pick lands: Enter moves the face by
  // the typed distance, so the ready copy names that move.
  'draw.presspull': 'tool.prompt.presspull.ready',
  'draw.extrude': 'tool.prompt.extrude.ready',
  'draw.revolve': 'tool.prompt.revolve.ready',
  // FOLLOWME names the sweep Enter performs; nothing is dimensioned.
  'draw.followme': 'tool.prompt.followme.ready',
  'draw.weldsymbol': 'tool.prompt.weldsymbol.ready',
  'draw.datumplane': 'tool.prompt.datumplane.ready',
  'draw.datumaxis': 'tool.prompt.datumaxis.ready',
  'draw.draftcheck': 'tool.prompt.draftcheck.ready',
  'draw.thicken': 'tool.prompt.thicken.ready',
  // SLICE (Round 58) is complete once its three plane points are captured: Enter
  // cuts the selected exact solid into two exact halves. The shared dimension
  // ready copy ("Dimension defined; press Enter to confirm") would be false —
  // nothing is dimensioned — so the tool names its own captured construction.
  'draw.slice': 'tool.prompt.slice.ready',
  'draw.sweep': 'tool.prompt.sweep.ready',
  'draw.loft': 'tool.prompt.loft.ready',
  'draw.rectangrotated': 'tool.prompt.rectangrotated.ready',
  'draw.pie': 'tool.prompt.pie.ready',
  'draw.dimcenter': 'tool.prompt.dim.center_ready',
  // STRETCH's complement is four picks (rectangle) or a closed window ring plus
  // two displacement picks (polygon/lasso), so once the complement is captured
  // the shared dimension copy would be false — nothing is dimensioned. This names
  // the crossing window that is captured instead.
  'draw.stretch': 'tool.prompt.stretch.ready',
  // TEXT's complement is its point plus its text, so "ready" is only reached
  // between the two states: the shared dimension copy ("Dimension defined; press
  // Enter to confirm") would be false for a text command, and the next step is
  // always the text. This names that step; the **input mode** still comes from
  // the host's `awaiting_text` alone (see [`toolStepPromptKey`]), so a race where
  // the point is counted but the flag has not arrived yet never opens the text
  // field — it only names what comes next.
  'draw.text': TEXT_STEP_PROMPT_KEY,
  // MTEXT's complement is its two corners plus its text, so it has the same
  // "the next step is the text" override, with MTEXT's own multiline wording. The
  // input mode still comes from the host's `awaiting_text` alone.
  'draw.mtext': MTEXT_STEP_PROMPT_KEY,
  // MLEADER's free-point run is open-ended: the arrow first, further points as
  // bends, the last point as the landing, then the text. Once the two-point
  // minimum is captured further clicks are still accepted while the text step is
  // open, so the ready copy names both actions (another leader point, or the
  // annotation text) instead of claiming only the text remains. The **input
  // mode** still comes from the host flag alone (see [`toolStepPromptKey`]), so
  // the field never appears before the host says so.
  'draw.mleader': MLEADER_NEXT_OR_TEXT_PROMPT_KEY,
  // INSERT's complement is its single insertion point, so "ready" is the state
  // between the pick and the name. No block has been resolved at that point — the
  // user has not typed a name yet — so neither the shared dimension copy
  // ("Dimension defined") nor anything claiming a block is available may be
  // shown. This names the step that really comes next, the name of an existing
  // block; the **input mode** still comes from the host's `awaiting_text` alone
  // (see [`toolStepPromptKey`]), so the field never opens before the host says so.
  'draw.insertblock': INSERT_BLOCK_TEXT_PROMPT_KEY,
  // BLOCK's complement is its single base point, so "ready" is the state between
  // the pick and the name. No block definition exists at that point — the user
  // has not typed a name yet — so neither the shared dimension copy ("Dimension
  // defined") nor anything claiming a block was created may be shown. This names
  // the step that really comes next, the new block's name; the **input mode**
  // still comes from the host's `awaiting_text` alone (see
  // [`toolStepPromptKey`]), so the field never opens before the host says so.
  'draw.blockdefine': BLOCK_TEXT_PROMPT_KEY,
  // HATCHPOINT's complement is its single internal point. Once it is captured the
  // capture is complete, but the host has **not** searched for the boundary yet,
  // so no copy here may claim one was found: the shared dimension ready sentence
  // would also be false (nothing is dimensioned). This names the one honest state
  // — point captured, Enter hatches — and is not positional, so it lives here
  // rather than in the step list.
  'draw.hatchpoint': 'tool.prompt.hatchpoint.ready',
  // HATCHPICK's minimum is one internal point and the capture stays open after
  // it, so "ready" means "Enter applies, and more points are still accepted".
  // Neither the shared dimension copy nor anything claiming a boundary is
  // honest: the host has not searched for one yet. The offline copy (the capture
  // minimum not met) is the step table's pick sentence.
  'draw.hatchpick': 'tool.prompt.hatchpick.ready',
  // BOUNDARY's complement is its single internal point: the capture is complete,
  // but no boundary has been searched for yet, so the copy must not claim one was
  // found.
  'draw.boundary': 'tool.prompt.boundary.ready',
  // ID's capture is complete after its single pick, so it commits itself and the
  // shared dimension ready copy ("Dimension defined; press Enter to confirm")
  // would be false twice over — nothing is dimensioned and there is nothing left
  // to confirm. The generic "Enter to confirm" sentence is the honest override for
  // the one state a race can still expose (the point counted before the host
  // closed the tool).
  'measure.id': 'tool.prompt.confirm',
  // The clipboard captures (2026-10-27) commit on their single pick, so the
  // shared dimension ready copy ("Dimension defined; press Enter to confirm")
  // would be false twice over. The generic confirm sentence is the honest
  // override for the one state a race can still expose (the pick counted before
  // the host closed the tool) — the same override `measure.id` uses.
  'draw.copybase': 'tool.prompt.confirm',
  'draw.pasteclip': 'tool.prompt.confirm',
  // PASTEBLOCK commits on its single insertion pick exactly like PASTECLIP, so the
  // generic confirm sentence is the honest override for the one state a race can
  // still expose (the pick counted before the host closed the tool). No copy here
  // may claim a block was created yet — that is the host's report, not a prompt.
  'draw.pasteblock': 'tool.prompt.confirm',
  'draw.cutbase': 'tool.prompt.confirm',
  // BREAK's complement is its two points, so "ready" is the state between them:
  // the span is captured but nothing has been cut yet. The shared dimension copy
  // ("Dimension defined; press Enter to confirm") would be false twice over, so
  // this names the one honest state — both ends known, Enter breaks.
  'draw.break': 'tool.prompt.break.ready',
  // ALIGN's complement depends on the pair count; the shared dimension copy would
  // be false (nothing is dimensioned), so the shape branch in
  // [`toolStepPromptKey`] names the captured state instead.
  'draw.align': 'tool.prompt.align.ready',
  // 3DALIGN's complement is always three pairs (six picks); the ready copy is
  // the same honest "pairs captured, Enter to align" sentence.
  'draw.align3d': 'tool.prompt.align.ready',
  // LENGTHEN's `DY` shape is complete after two picks, but the static modes are
  // pre-selection tools. Only the dynamic shape reaches a count-derived ready
  // state; the pre-selection table keeps its own ready copy.
  'draw.lengthen': 'tool.prompt.lengthen.dynamic_ready',
  // BREAKATPOINT's complement is its two steps; once both are captured the object
  // is ready to split. The shared dimension copy would be false (nothing is
  // dimensioned), so this names the one honest state.
  'draw.breakatpoint': 'tool.prompt.breakatpoint.ready',
  // The circle modes (2026-11-01) are complete once their exact complement is
  // captured, and Enter creates the one circle. The shared dimension ready copy
  // ("Dimension defined; press Enter to confirm") would be false — nothing is
  // dimensioned — so each mode names its own captured definition instead. The
  // state is not positional, so these live here rather than in the step list.
  'draw.circle2p': 'tool.prompt.circle2p.ready',
  'draw.circle3p': 'tool.prompt.circle3p.ready',
  'draw.circlediameter': 'tool.prompt.circlediameter.ready',
  // WIPEOUT (2026-11-07) is open-ended: once the three-vertex minimum is captured
  // Enter creates the mask, and more vertices stay accepted. The shared dimension
  // ready copy ("Dimension defined") would be false — nothing is dimensioned — so
  // it names the captured boundary instead. The open-ended branch reads this table
  // first, so a ready WIPEOUT never falls through to the dimension sentence.
  'draw.wipeout': 'tool.prompt.wipeout.ready',
  // POLYGON CIRCUMSCRIBED is complete once both picks land, and Enter creates the
  // tangent ring. The shared dimension sentence would be false (nothing is
  // dimensioned), so the tool names its own captured construction.
  'draw.polygoncircumscribed': 'tool.prompt.polygon_circumscribed.ready',
});
