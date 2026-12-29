// The Hatch Edit dialog model (pure data, no React/DOM).
//
// The dialog itself is chrome-local (`HATCHEDIT` with no argument is a surface,
// see `commands/local-selectors.ts`); the *authority* stays the host: the fields
// are seeded from the additive `cad_status.hatchEdit` block — the stored state of
// the one selected hatch — and every change is sent back as the typed
// `HATCHEDIT <option>` line the host already implements.
//
// Real vs pending is decided here, in one table:
//
//   * `HATCH_EDIT_FIELDS` are the fields this build can really write. Each one
//     names the option it assembles, so a field cannot exist without a command.
//   * `HATCH_EDIT_ACTIONS` are the two result actions the dialog runs as
//     immediate commands (`RECREATEBOUNDARY`, `SEPARATE`), and
//     `HATCH_EDIT_FILL_SWITCH` the two fill-variant commands (`SOLID`,
//     `GRADIENT`) the Gradient page drafts.
//   * `HATCH_EDIT_ASSOCIATION` carries the two typed association commands the
//     dialog's real association row uses (`HATCHEDIT DISASSOCIATE`, and the
//     hint pointing at the pre-selection `HATCHEDIT ASSOCIATE` form).
//   * `HATCH_EDIT_PENDING` are the reference controls this build has no model
//     for. Every row carries one short neutral reason (`hatch_edit.unavailable`),
//     so the dialog shows a disabled control instead of a fake edit.
//
// Units are the **command's** units, so a projected value can be sent straight
// back: `angle` is degrees (`HATCHEDIT ANGLE`), `transparency.percent` is percent
// transparent (`HATCHEDIT TRANSPARENCY`), `color.aci` is the ACI index
// (`HATCHEDIT COLOR <aci>`).
import type { CadStatus } from './cad-status.ts';
import { HATCH_EDIT_ACTIONS, HATCH_EDIT_ASSOCIATION, HATCH_EDIT_FIELDS, HATCH_EDIT_FILL_SWITCH, HATCH_EDIT_PATTERN_ONLY_KEY, HATCH_EDIT_PENDING, HATCH_EDIT_UNAVAILABLE_KEY, PENDING_LABEL_KEYS, decimal, finiteNumber, hatchEditAssociationState, hatchEditCanRecreate, hatchEditCanSeparate, hatchEditDraftFrom, hatchEditFieldState, hatchEditOriginAvailable, hatchEditStatusOf, isHatchEditDialogCommand, oneOf, parseColor, parseHatchEdit, parseTransparency, text } from "./fill-pattern.ts";
import type { CadHatchEditColorStatus, CadHatchEditGradientStatus, CadHatchEditStatus, CadHatchEditTransparencyStatus, HatchEditAssociationState, HatchEditColorDraft, HatchEditDraft, HatchEditDrawOrderDraft, HatchEditField, HatchEditFieldSpec, HatchEditFill, HatchEditFillDraft, HatchEditOriginMode, HatchEditPatternType, HatchEditPendingRow, HatchEditProblem, HatchEditStyle, HatchEditTransparencyDraft } from "./fill-pattern.ts";

/** The assembled command lines plus any local refusals that blocked them. */
export interface HatchEditPlan {
  /** The `HATCHEDIT <option>` lines, in the order they must travel. */
  readonly lines: readonly string[];
  /** Local refusals; when non-empty nothing is submitted. */
  readonly problems: readonly HatchEditProblem[];
}

/**
 * The command lines that turn `current` into `draft`.
 *
 * Only changed fields produce a line, and only in the order the host's options
 * depend on each other: a fill switch (`SOLID`/`GRADIENT`) first, then `PATTERN`
 * replaces the fill (keeping the stored angle and scale), `PATTERNTYPE` records
 * the chosen classification, the pattern properties and `ORIGIN` follow, then
 * the style, display and draw-order fields, and the layer. Pattern-only lines
 * are skipped when the target fill is not a pattern (the host refuses them by
 * name). A draft the grammar cannot express yields a problem and **no** lines,
 * so a partly-applied edit is impossible.
 */
export function hatchEditPlan(
  current: CadHatchEditStatus,
  draft: HatchEditDraft,
): HatchEditPlan {
  const lines: string[] = [];
  const problems: HatchEditProblem[] = [];
  // The fill switch travels first so the pattern/pattern-origin lines that
  // follow can only be sent while the target fill is still a pattern.
  if (draft.fill === 'solid' && current.fill !== 'solid') {
    lines.push(HATCH_EDIT_FILL_SWITCH.solid);
  } else if (draft.fill === 'gradient' && current.fill !== 'gradient') {
    lines.push(HATCH_EDIT_FILL_SWITCH.gradient);
  }
  // Switching away from a pattern (to solid or gradient) makes the pattern-only
  // options invalid for the host, so they are skipped with the old fill instead
  // of producing a line the host refuses by name. There is no option to switch
  // a solid/gradient fill back to a pattern, so `patternOnly` stays true for
  // those fills.
  const patternOnly = !(current.fill === 'pattern' && draft.fill === 'keep');

  const wantPattern = draft.pattern.trim();
  if (!patternOnly) {
    if (wantPattern === '') {
      if ((current.pattern ?? '') !== '') {
        problems.push({ field: 'pattern', key: 'hatch_edit.error.pattern_name' });
      }
    } else if (/\s/.test(wantPattern)) {
      problems.push({ field: 'pattern', key: 'hatch_edit.error.pattern_name' });
    } else if (wantPattern.toUpperCase() !== (current.pattern ?? '').toUpperCase()) {
      lines.push(`HATCHEDIT PATTERN ${wantPattern}`);
    }
  }
  if (draft.patternType !== current.patternType) {
    lines.push(`HATCHEDIT PATTERNTYPE ${draft.patternType}`);
  }
  if (!patternOnly) {
    const angle = draft.angle.trim() === '' ? null : Number(draft.angle);
    if (draft.angle.trim() !== '' && (angle === null || !Number.isFinite(angle))) {
      problems.push({ field: 'angle', key: 'hatch_edit.error.angle' });
    } else if (angle !== null) {
      const rounded = Math.round(angle * 1e9) / 1e9;
      if (current.angle === null || rounded !== current.angle) {
        const spelled = decimal(angle, 9);
        if (spelled === '') problems.push({ field: 'angle', key: 'hatch_edit.error.angle' });
        else lines.push(`HATCHEDIT ANGLE ${spelled}`);
      }
    }
    const scale = draft.scale.trim() === '' ? null : Number(draft.scale);
    if (draft.scale.trim() !== '' && (scale === null || !Number.isFinite(scale))) {
      problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
    } else if (scale !== null) {
      if (!(scale > 0)) {
        problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
      } else if (current.scale === null || scale !== current.scale) {
        const spelled = decimal(scale, 12);
        if (spelled === '' || Number(spelled) <= 0) {
          problems.push({ field: 'scale', key: 'hatch_edit.error.scale' });
        } else {
          lines.push(`HATCHEDIT SCALE ${spelled}`);
        }
      }
    }
    // `ORIGIN` is only drafted when the host reported the stored origin: an old
    // host that omits the row keeps the controls disabled and writes nothing.
    if (current.patternOrigin !== null) {
      if (draft.originMode === 'current') {
        const currentX = decimal(current.patternOrigin[0], 12);
        const currentY = decimal(current.patternOrigin[1], 12);
        if (currentX !== '0' || currentY !== '0') {
          lines.push('HATCHEDIT ORIGIN 0 0');
        }
      } else {
        const x = draft.originX.trim() === '' ? null : Number(draft.originX);
        const y = draft.originY.trim() === '' ? null : Number(draft.originY);
        if (x === null || y === null || !Number.isFinite(x) || !Number.isFinite(y)) {
          problems.push({ field: 'origin', key: 'hatch_edit.error.origin' });
        } else {
          const spelledX = decimal(x, 12);
          const spelledY = decimal(y, 12);
          if (spelledX === '' || spelledY === '') {
            problems.push({ field: 'origin', key: 'hatch_edit.error.origin' });
          } else if (
            decimal(current.patternOrigin[0], 12) !== spelledX
            || decimal(current.patternOrigin[1], 12) !== spelledY
          ) {
            lines.push(`HATCHEDIT ORIGIN ${spelledX} ${spelledY}`);
          }
        }
      }
    }
  }
  if (draft.style !== current.style) {
    lines.push(`HATCHEDIT STYLE ${draft.style}`);
  }
  if (draft.color.kind === 'bylayer') {
    if (current.color.mode !== 'bylayer') lines.push('HATCHEDIT COLOR BYLAYER');
  } else if (draft.color.kind === 'aci') {
    const aci = draft.color.aci;
    if (!Number.isInteger(aci) || aci < 1 || aci > 255 || aci !== Math.floor(aci)) {
      problems.push({ field: 'color', key: 'hatch_edit.error.color' });
    } else if (current.color.mode !== 'explicit' || current.color.aci !== aci) {
      lines.push(`HATCHEDIT COLOR ${aci}`);
    }
  }
  if (draft.transparency.kind === 'bylayer') {
    if (current.transparency.mode !== 'bylayer') lines.push('HATCHEDIT TRANSPARENCY BYLAYER');
  } else if (draft.transparency.kind === 'percent') {
    const percent = draft.transparency.percent;
    if (!Number.isInteger(percent) || percent < 0 || percent > 90) {
      problems.push({ field: 'transparency', key: 'hatch_edit.error.transparency' });
    } else if (current.transparency.mode !== 'explicit' || current.transparency.percent !== percent) {
      lines.push(`HATCHEDIT TRANSPARENCY ${percent}`);
    }
  }
  const layer = draft.layer.trim();
  if (draft.drawOrder === 'front') {
    lines.push('HATCHEDIT DRAWORDER FRONT');
  } else if (draft.drawOrder === 'behind') {
    lines.push('HATCHEDIT DRAWORDER BEHIND');
  }
  if (layer === '') {
    problems.push({ field: 'layer', key: 'hatch_edit.error.layer' });
  } else if (layer.toUpperCase() !== current.layer.toUpperCase()) {
    lines.push(`HATCHEDIT LAYER ${layer}`);
  }
  return Object.freeze({
    lines: problems.length === 0 ? Object.freeze(lines) : Object.freeze([]),
    problems: Object.freeze(problems),
  });
}

/** The field's label key (from the one table, never a second spelling). */
export function hatchEditFieldKey(field: HatchEditField): string {
  return HATCH_EDIT_FIELDS.find(spec => spec.id === field)?.labelKey ?? '';
}

/** The pending row's reason key, or `null` for an unknown id. */
export function hatchEditPendingReasonKey(id: string): string | null {
  return HATCH_EDIT_PENDING.find(row => row.id === id)?.reasonKey ?? null;
}
export { HATCH_EDIT_ACTIONS, HATCH_EDIT_ASSOCIATION, HATCH_EDIT_FIELDS, HATCH_EDIT_FILL_SWITCH, HATCH_EDIT_PATTERN_ONLY_KEY, HATCH_EDIT_PENDING, HATCH_EDIT_UNAVAILABLE_KEY, decimal, hatchEditAssociationState, hatchEditCanRecreate, hatchEditCanSeparate, hatchEditDraftFrom, hatchEditFieldState, hatchEditOriginAvailable, hatchEditStatusOf, isHatchEditDialogCommand } from "./fill-pattern.ts";
export type { CadHatchEditColorStatus, CadHatchEditGradientStatus, CadHatchEditStatus, CadHatchEditTransparencyStatus, HatchEditAssociationState, HatchEditColorDraft, HatchEditDraft, HatchEditDrawOrderDraft, HatchEditField, HatchEditFieldSpec, HatchEditFill, HatchEditFillDraft, HatchEditOriginMode, HatchEditPatternType, HatchEditPendingRow, HatchEditProblem, HatchEditStyle, HatchEditTransparencyDraft } from "./fill-pattern.ts";
