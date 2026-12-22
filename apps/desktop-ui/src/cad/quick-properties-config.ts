// Quick Properties palette preferences projected in `cad_status.uiConfig`.
//
// These are user-profile preferences persisted under
// `preference.json` `ui.quickProperties`:
//   quadrant     `top-right` (default) | `top-left` | `bottom-right` | `bottom-left`
//   distancePx   0..=400 (default 50)
//   autoCollapse boolean (default false)
//   minRows      1..=30 (default 3)
//
// An older host omits the whole `uiConfig` block; every reader here is strict
// about present values and returns `null` for a missing/malformed block so the
// chrome can fall back to defaults (palette behavior) or disable controls
// (Drafting Settings), never invent a mixed value.

import { parseQuickPropertiesCustomization } from '../properties/quick-properties-custom.ts';
import type { QuickPropertiesCustomizationProjection } from '../properties/quick-properties-custom.ts';

export type QuickPropertiesQuadrant =
  | 'top-right'
  | 'top-left'
  | 'bottom-right'
  | 'bottom-left';

export const QUICK_PROPERTIES_QUADRANTS: readonly QuickPropertiesQuadrant[] = Object.freeze([
  'top-right',
  'top-left',
  'bottom-right',
  'bottom-left',
]);

export const QUICK_PROPERTIES_DISTANCE_MIN = 0;
export const QUICK_PROPERTIES_DISTANCE_MAX = 400;
export const QUICK_PROPERTIES_DISTANCE_DEFAULT = 50;
export const QUICK_PROPERTIES_MIN_ROWS_MIN = 1;
export const QUICK_PROPERTIES_MIN_ROWS_MAX = 30;
export const QUICK_PROPERTIES_MIN_ROWS_DEFAULT = 3;

export interface QuickPropertiesConfig {
  readonly quadrant: QuickPropertiesQuadrant;
  readonly distancePx: number;
  readonly autoCollapse: boolean;
  readonly minRows: number;
}

export interface CadUiConfig {
  readonly quickProperties?: QuickPropertiesConfig;
  readonly quickPropertiesCustomization?: QuickPropertiesCustomizationProjection;
  /** The host's persisted `REFPATHTYPE` default (`full`/`relative`/`none`). */
  readonly refPathType?: 'full' | 'relative' | 'none';
}

export const DEFAULT_QUICK_PROPERTIES_CONFIG: QuickPropertiesConfig = Object.freeze({
  quadrant: 'top-right',
  distancePx: QUICK_PROPERTIES_DISTANCE_DEFAULT,
  autoCollapse: false,
  minRows: QUICK_PROPERTIES_MIN_ROWS_DEFAULT,
});

export function isQuickPropertiesQuadrant(value: unknown): value is QuickPropertiesQuadrant {
  return typeof value === 'string'
    && (QUICK_PROPERTIES_QUADRANTS as readonly string[]).includes(value);
}

export function isQuickPropertiesDistance(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value)
    && value >= QUICK_PROPERTIES_DISTANCE_MIN && value <= QUICK_PROPERTIES_DISTANCE_MAX;
}

export function isQuickPropertiesMinRows(value: unknown): value is number {
  return typeof value === 'number' && Number.isInteger(value)
    && value >= QUICK_PROPERTIES_MIN_ROWS_MIN && value <= QUICK_PROPERTIES_MIN_ROWS_MAX;
}

/** Parse an unsigned integer distance draft (`0..=400`); anything else -> null. */
export function parseQuickPropertiesDistanceText(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return isQuickPropertiesDistance(value) ? value : null;
}

/** Parse an unsigned integer min-rows draft (`1..=30`); anything else -> null. */
export function parseQuickPropertiesMinRowsText(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return isQuickPropertiesMinRows(value) ? value : null;
}

/** Parse one `uiConfig.quickProperties` block strictly; invalid -> null. */
export function parseQuickPropertiesConfig(raw: unknown): QuickPropertiesConfig | null {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const value = raw as Record<string, unknown>;
  if (!isQuickPropertiesQuadrant(value.quadrant)
    || !isQuickPropertiesDistance(value.distancePx)
    || typeof value.autoCollapse !== 'boolean'
    || !isQuickPropertiesMinRows(value.minRows)) {
    return null;
  }
  return {
    quadrant: value.quadrant,
    distancePx: value.distancePx,
    autoCollapse: value.autoCollapse,
    minRows: value.minRows,
  };
}

const INVALID = 'CAD_STATUS_INVALID';

/**
 * Validate a present `cad_status.uiConfig` block for `parseCadStatus`.
 * Absent is the older-host answer (tolerated); a present block must carry a
 * strictly valid `quickProperties` object.
 */
export function parseUiConfigBlock(status: Record<string, unknown>): void {
  const raw = status.uiConfig;
  if (raw === undefined) return;
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) throw Error(INVALID);
  const ui = raw as Record<string, unknown>;
  if (parseQuickPropertiesConfig(ui.quickProperties) === null) throw Error(INVALID);
  // The local customization block is additive: an older host that predates it
  // omits the field, but a present field must be strictly valid.
  if (ui.quickPropertiesCustomization !== undefined
    && parseQuickPropertiesCustomization(ui.quickPropertiesCustomization) === null) {
    throw Error(INVALID);
  }
  // The `REFPATHTYPE` default is additive: an older host omits it (the dialog
  // then uses `relative`), but a present value must be one of the three
  // tokens.
  if (ui.refPathType !== undefined
    && ui.refPathType !== 'full'
    && ui.refPathType !== 'relative'
    && ui.refPathType !== 'none') {
    throw Error(INVALID);
  }
}

/** The status's Quick Properties palette preferences, or `null` when absent/invalid. */
export function statusQuickPropertiesConfig(
  status: { readonly uiConfig?: unknown } | null | undefined,
): QuickPropertiesConfig | null {
  const raw = status?.uiConfig;
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const ui = raw as Record<string, unknown>;
  return parseQuickPropertiesConfig(ui.quickProperties);
}

/**
 * The status's local Quick Properties customization projection, or `null` when
 * an older host omits it or the block is malformed. `null` keeps the previous
 * static-subset palette and the QPMODE=2 "not auto-shown" boundary.
 */
export function statusQuickPropertiesCustomization(
  status: { readonly uiConfig?: unknown } | null | undefined,
): QuickPropertiesCustomizationProjection | null {
  const raw = status?.uiConfig;
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const ui = raw as Record<string, unknown>;
  return parseQuickPropertiesCustomization(ui.quickPropertiesCustomization);
}
