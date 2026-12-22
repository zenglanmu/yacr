// Pure data helpers for the Model Info Units page.
//
// The page edits only the fields the document's real `cad_status.units` block
// carries, through the same draft and typed `UNITS` command plan the Drawing
// Units dialog uses (`cad/units-dialog.ts`). Area, Volume, snapping and the
// display-format switches have no document value or command behind them, so
// they have no option list here and stay disabled in the component.
import {
  ANGLE_FORMAT_TOKENS,
  DIRECTION_PRESETS,
  LENGTH_FORMAT_TOKENS,
  LENGTH_UNIT_TOKENS,
  PRECISION_OPTIONS,
  unitsDialogPlan,
  unitsDraft,
} from '../../cad/units-dialog.ts';
import type { UnitsDialogPlan, UnitsDraft } from '../../cad/units-dialog.ts';
import type { CadUnits } from '../../cad/units-format.ts';

export interface ModelInfoUnitsOption {
  readonly token: string;
  readonly labelKey: string;
}

/** Length units the host really accepts, mapped to the shared token catalog. */
export const MODEL_INFO_LENGTH_UNIT_OPTIONS: readonly ModelInfoUnitsOption[] = Object.freeze(
  LENGTH_UNIT_TOKENS.map(token => Object.freeze({
    token,
    labelKey: `concept.model_info.token.length_unit.${token}`,
  })),
);

/** Length formats the host really accepts. */
export const MODEL_INFO_LENGTH_FORMAT_OPTIONS: readonly ModelInfoUnitsOption[] = Object.freeze(
  LENGTH_FORMAT_TOKENS.map(token => Object.freeze({
    token,
    labelKey: `concept.model_info.token.length_format.${token}`,
  })),
);

/** Angle formats the host really accepts. */
export const MODEL_INFO_ANGLE_FORMAT_OPTIONS: readonly ModelInfoUnitsOption[] = Object.freeze(
  ANGLE_FORMAT_TOKENS.map(token => Object.freeze({
    token,
    labelKey: `concept.model_info.token.angle_format.${token}`,
  })),
);

/** Precision choices the host really accepts (0..8). */
export const MODEL_INFO_PRECISION_OPTIONS: readonly number[] = PRECISION_OPTIONS;

/** Base-direction presets the host's `UNITS ANGLE DIRECTION` really accepts. */
export const MODEL_INFO_DIRECTION_OPTIONS: readonly ModelInfoUnitsOption[] = Object.freeze(
  DIRECTION_PRESETS.map(preset => Object.freeze({
    token: preset,
    labelKey: `units_dialog.direction.${preset}`,
  })),
);

/** Seed the page draft from the real units block; absent units stay absent. */
export function modelInfoUnitsDraft(units: CadUnits | null | undefined): UnitsDraft | null {
  return units ? unitsDraft(units) : null;
}

/**
 * The real command plan for the current draft. Missing units or a missing draft
 * yields `null` so the page cannot claim edits when no document value exists.
 */
export function modelInfoUnitsPlan(
  units: CadUnits | null | undefined,
  draft: UnitsDraft | null | undefined,
): UnitsDialogPlan | null {
  if (!units || !draft) return null;
  return unitsDialogPlan(units, draft);
}

/** Whether the page may edit: a loaded document with a real units block. */
export function modelInfoUnitsEditable(
  hasDocument: boolean,
  units: CadUnits | null | undefined,
): boolean {
  return hasDocument && Boolean(units);
}

/**
 * Whether Apply is unavailable: a busy submit, an uneditable page, no plan, a
 * local validation error or an unchanged draft all keep it disabled.
 */
export function modelInfoUnitsApplyDisabled(
  editable: boolean,
  plan: UnitsDialogPlan | null,
  busy: boolean,
): boolean {
  return busy || !editable || plan === null || plan.errorKey !== null || !plan.changed;
}
