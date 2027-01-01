// The status snapshot and the tolerant readers the chrome calls.
import type { CadImportProgress, CadOpenProgress, CadOpenSummary } from './open-progress.ts';
import type { CadSceneLoad } from './scene-load.ts';
import type { CadMake2DProgress } from './make2d-progress.ts';
import type { CadPointCloudAttachProgress } from './pointcloud-progress.ts';
import type { CadRecoveryProgress } from './recovery-progress.ts';
import type { FontsAnswer } from '../fonts/fonts.ts';
import type { CadNavigationSettings } from './navigation.ts';
import { parseCadUnits } from './units-format.ts';
import type {
  CadCamera,
  CadCommandLogEntry,
  CadCurrentProperties,
  CadFindOptions,
  CadLayerStateStatus,
  CadPendingPrompt,
  CadPopup,
  CadSelection,
  CadSelectionCycleCandidate,
  CadTool,
  CadNamedUcs,
  CadRuntimeAlias,
  CadSelectionCycling,
  CadUcs,
  CadViewExtent,
  CadViewOrientation,
  CadViewRange,
  CadWeldProfileStatus,
  WorldPoint,
} from './cad-status-types.ts';
import {
  MAX_SELECTION_CYCLE_CANDIDATES,
  SELECTION_CYCLING_MAX,
  SELECTION_CYCLING_MIN,
  parseSelectionCyclingBlock,
} from './cad-status-parse-selection-cycling.ts';
export {
  MAX_SELECTION_CYCLE_CANDIDATES,
  SELECTION_CYCLING_MAX,
  SELECTION_CYCLING_MIN,
} from './cad-status-parse-selection-cycling.ts';
import type {
  CadActiveSpace,
  CadDrawingBom,
  CadRevisionStatus,
  CadLayoutTab,
  CadStatusViewport,
} from './drawing-status.ts';
import type {
  CadBimFamilyStatus,
  CadBlockAttributes,
  CadBlockStatus,
  CadDimStyleStatus,
  CadGroupStatus,
  CadActiveScaleStatus,
  CadMLeaderStyleStatus,
  CadMultilineStyleStatus,
  CadSystemVariableStatus,
  CadTableCellStatus,
  CadTableStyleRowStatus,
  CadTableStyleStatus,
  CadLevelStatus,
  CadSourceSurfaceStatus,
  CadTextStyleStatus,
  CadViewStatus,
  CadHostProfile,
  CadImageStatus,
  CadPerformance,
  CadReferenceStatus,
  CadScaleStatus,
} from './cad-status-drawing.ts';
import type { CadUiConfig } from './quick-properties-config.ts';
import type { CadCustomDocumentProperty, CadDocumentProperties, CadDynDelta, CadDynFieldKind, CadDynLock, CadDynamicInput, CadPolarSettings, CadPolarTracking } from "./polar-settings.ts";
import { activeSpaceOf, blockAttributesOf, blocksOf, groupsOf, layoutTabsOf, levelsOf, referencesOf, sourceSurfacesOf, viewsOf, weldProfilesOf } from "./layout-tabs.ts";
import type { CadStatus } from "./layout-tabs.ts";

/** The imported BIM family definitions; an omission is an empty list. */
export function bimFamiliesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadBimFamilyStatus[] {
  return status?.bimFamilies ?? [];
}

/** The drawing's raster IMAGE entities; an omission is an empty list. */
export function imagesOf(status: Partial<CadStatus> | null | undefined): readonly CadImageStatus[] {
  return status?.images ?? [];
}

/** The drawing's stored DIMSTYLE rows; an omission is an empty list. */
export function dimStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadDimStyleStatus[] {
  return status?.dimStyles ?? [];
}

/** The drawing's stored MLEADERSTYLE rows; an omission is an empty list. */
export function mleaderStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMLeaderStyleStatus[] {
  return status?.mleaderStyles ?? [];
}

/** The drawing's stored text-style rows; an omission is an empty list. */
export function textStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadTextStyleStatus[] {
  return status?.textStyles ?? [];
}

/** The host font report, or `null` when absent (older host / no report). */
export function fontsOf(
  status: Partial<CadStatus> | null | undefined,
): FontsAnswer | null {
  return status?.fonts ?? null;
}

/**
 * The pending plugin prompt, or `null` when none is open.
 *
 * The one reader for the block: the `native-below` and `dom-canvas` carriers
 * both report it on `cad_status`, and an older host without the field means "no
 * prompt" — never a guessed one. The parser has already validated it.
 */
export function pendingPromptOf(
  status: Partial<CadStatus> | null | undefined,
): CadPendingPrompt | null {
  return status?.pendingPrompt ?? null;
}

/** The drawing's stored annotation scales; an omission is an empty list. */
export function scalesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadScaleStatus[] {
  return status?.scales ?? [];
}

/** The drawing's active annotation scale, or `null` when unset. */
export function activeScaleOf(
  status: Partial<CadStatus> | null | undefined,
): CadActiveScaleStatus | null {
  return status?.activeScale ?? null;
}

/**
 * The active 2D viewport's visible extent (`currentProperties.viewExtent`), or
 * `null` when the host reported none (a 3D view, no document, or an older
 * host). Never derived from a UI-side default.
 */
export function viewExtentOf(
  status: Partial<CadStatus> | null | undefined,
): CadViewExtent | null {
  return status?.currentProperties?.viewExtent ?? null;
}

/** The selected TABLE style snapshot, or `null` when none is reported. */
export function tableStyleOf(
  status: Partial<CadStatus> | null | undefined,
): CadTableStyleStatus | null {
  return status?.tableStyle ?? null;
}

/**
 * The table cell the user is pointing at, or `null` when none is reported.
 *
 * An older host omits the block entirely and a host with no cell picked omits it
 * too: both mean "no current cell", never a fabricated address.
 */
export function tableCellOf(
  status: Partial<CadStatus> | null | undefined,
): CadTableCellStatus | null {
  return status?.tableCell ?? null;
}

/** The modelled system variable rows; an omission is an empty list. */
export function systemVariablesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadSystemVariableStatus[] {
  return status?.systemVariables ?? [];
}

/** The `OSMODE` bit for one modelled snap mode. */
export const OSNAP_MODE_BITS = Object.freeze({
  endpoint: 1,
  midpoint: 2,
  center: 4,
  quadrant: 16,
  intersection: 32,
  perpendicular: 128,
} as const);

/** The six modelled `OSMODE` bits (`1 | 2 | 4 | 16 | 32 | 128 = 183`). */
export const OSNAP_MODE_MODELLED_BITS = 183;

/** The largest valid `OSMODE` bitcode (a 15-bit value). */
export const OSNAP_MODE_MAX = 32767;

/**
 * The status's real `OSMODE`, or `null` when the host did not report a valid
 * one. Absence is an explicit "cannot report" (disables the mode controls),
 * never a guessed default.
 */
export function statusOsnapMode(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const mode = status?.osnapMode;
  return typeof mode === 'number' && Number.isInteger(mode) && mode >= 0 && mode <= OSNAP_MODE_MAX
    ? mode
    : null;
}

/** The smallest valid `QPMODE` value (signed 16-bit minimum). */
export const QP_MODE_MIN = -32768;
/** The largest valid `QPMODE` value (signed 16-bit maximum). */
export const QP_MODE_MAX = 32767;
/** `QPLOCATION` value: display relative to the cursor. */
export const QP_LOCATION_CURSOR = 0;
/** `QPLOCATION` value: fixed display position. */
export const QP_LOCATION_STATIC = 1;
/** `QPMODE` value: automatic display on for all objects. */
export const QP_MODE_ALL = 1;
/** `QPMODE` value: only objects with CUI-supported quick properties. */
export const QP_MODE_CUI_SUPPORTED = 2;

/**
 * The status's real `QPMODE`, or `null` when the host did not report a valid
 * one. Absence is an explicit "cannot report" (disables the Quick Properties
 * controls), never a guessed default.
 */
export function statusQpMode(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const mode = status?.qpMode;
  return typeof mode === 'number' && Number.isInteger(mode)
    && mode >= QP_MODE_MIN && mode <= QP_MODE_MAX
    ? mode
    : null;
}

/**
 * The status's real `QPLOCATION`, or `null` when the host did not report a
 * valid one. Only `0` (cursor-dependent) and `1` (static) are valid.
 */
export function statusQpLocation(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const location = status?.qpLocation;
  return location === QP_LOCATION_CURSOR || location === QP_LOCATION_STATIC
    ? location
    : null;
}

/**
 * Whether `QPMODE` turns automatic Quick Properties display on: only `1` (all
 * objects). `2` (only the object types enabled in the local Quick Properties
 * customization) is eligible too, but its runtime gate additionally needs the
 * host customization projection and a single enabled type with a property key
 * (`quick-properties-auto.ts` decides that); without the projection (an older
 * host) `2` still never auto-shows. `0`, negative and other positive values are
 * off.
 */
export function qpModeAutoEnabled(mode: number): boolean {
  return mode === QP_MODE_ALL || mode === 2;
}

/**
 * The status's selection-cycling block, or `null` when the host did not report a
 * valid one.
 *
 * Absence is an explicit "cannot report" (the chip renders nothing and the
 * Drafting Settings page disables), never a guessed `SELECTIONCYCLING 0`: a
 * host without the block must not look like a host with the feature switched
 * off.
 */
export function statusSelectionCycling(
  status: Partial<CadStatus> | null | undefined,
): CadSelectionCycling | null {
  const block = status?.selectionCycling;
  if (!block) return null;
  return parseSelectionCyclingBlock(block);
}

/** Whether the reported value turns selection cycling's display options on. */
export function selectionCyclingEnabled(value: number): boolean {
  return value > 0;
}

/**
 * The `SETVAR` line that writes the Drafting Settings "Allow selection cycling"
 * checkbox, or `null` when the requested state already holds.
 *
 * Turning it off writes the documented `0` (the display options off) rather than
 * a negative value: the negative form is Ctrl+W's "off, but the stored level is
 * remembered", and the checkbox does not claim to write it. Turning it back on
 * restores a stored level from a negative value (`-1 -> 1`, `-2 -> 2`) so the
 * checkbox cannot silently downgrade a remembered `2`; from `0` there is no level
 * to restore, so it enables the badge (`1`).
 */
export function selectionCyclingAllowCommand(value: number, allow: boolean): string | null {
  if (!allow) return value === 0 ? null : 'SETVAR SELECTIONCYCLING 0';
  if (value > 0) return null;
  const next = value < 0 ? -value : 1;
  return `SETVAR SELECTIONCYCLING ${next}`;
}

/**
 * `Ctrl+W`'s documented toggle as the one `SETVAR` write, or `null` when the
 * reported value is missing.
 *
 * AutoCAD: "Press Ctrl+W to toggle the current setting on and off" and "When
 * SELECTIONCYCLING is set to a negative value, selection cycling is turned off,
 * but the setting is stored." So a positive value becomes its negative
 * (`1 -> -1`, `2 -> -2`), a negative value restores its stored level
 * (`-1 -> 1`, `-2 -> 2`), and `0` — which stores no level — turns the badge on
 * (`0 -> 1`). The status-bar chip uses this same helper, so the key and the
 * chip can never disagree; the host setter still validates the value.
 */
export function selectionCyclingToggleCommand(
  status: Partial<CadStatus> | null | undefined,
): string | null {
  const block = statusSelectionCycling(status);
  if (block === null) return null;
  const value = block.value;
  const next = value === 0 ? 1 : -value;
  return `SETVAR SELECTIONCYCLING ${next}`;
}

/**
 * The status bar's `SC i/n` selection-cycling badge: the host's live overlap
 * stack, or `null` when there is nothing real to read.
 *
 * Both conditions are the host's own: the display options are on (`enabled`, a
 * positive `SELECTIONCYCLING` value) and the overlap stack at the live cursor
 * holds more than one object (`candidates > 1`). A single object, an empty
 * stack or an off switch renders no badge at all — and the values are never a
 * local tally.
 */
export interface SelectionCyclingBadge {
  /**
   * The zero-based candidate `Shift+Space` last selected, or `null` before the
   * first cycling step. The host does not project the candidates' names, so
   * the badge never shows one.
   */
  readonly index: number | null;
  /** The real overlap-stack size (`> 1`). */
  readonly count: number;
}

/**
 * The `SC i/n` badge for a reported status block, or `null` when the badge
 * must not render: no block (an older host or a host with no session), the
 * display options off, or fewer than two real candidates under the cursor.
 */
export function selectionCyclingBadge(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingBadge | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.candidates < 2) return null;
  return { index: block.index, count: block.candidates };
}

/** The selection-cycling list box model: the real rows plus the live index. */
export interface SelectionCyclingList {
  /** The zero-based candidate `Shift+Space` last selected, or `null` before a step. */
  readonly index: number | null;
  /** The real labels in pick order, exactly one row per real candidate. */
  readonly rows: readonly CadSelectionCycleCandidate[];
}

/**
 * The candidate list for the reported status, or `null` when the list box must
 * not render: no block, the display options off, fewer than two real
 * candidates, or a host that reports only a count (no real labels to show).
 *
 * Every row is a real candidate projected by the host; the UI never invents a
 * row, a label or a direct-select target.
 */
export function selectionCyclingList(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingList | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.candidates < 2) return null;
  const rows = block.candidateRows;
  if (!rows || rows.length !== block.candidates || rows.length < 2) return null;
  return { index: block.index, rows };
}

/**
 * The candidate dialog for `SELECTIONCYCLING = 2`, or `null` when it must not
 * render.
 *
 * Value `2` is the documented "display options on + Selection dialog" level.
 * The dialog reads the same real candidate rows as the value-1 list box; a host
 * that reports only a count (older host) has nothing real to list, so the
 * dialog stays absent rather than inventing rows. Values `0`, `1` and the
 * remembered-off negatives never open this dialog — value `1` keeps the
 * simplified list box.
 */
export function selectionCyclingModal(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingList | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.value !== 2 || block.candidates < 2) return null;
  const rows = block.candidateRows;
  if (!rows || rows.length !== block.candidates || rows.length < 2) return null;
  return { index: block.index, rows };
}

/**
 * How many real `cycle_selection` steps reach `target` from the host's reported
 * candidate state, or `null` when `target` is not a row of this real stack.
 *
 * The session exposes only the `Shift+Space` cycle input — there is no direct
 * candidate-select wire — so activating a row is modelled as the same input
 * sent the number of times the host's step semantics require
 * (`crates/cad-host/src/input/selection_cycle.rs`): a first step selects index
 * `1` (index `0` is what a click already selects), and every following step
 * advances `(index + 1) % count`. `0` means the host already has that candidate
 * selected (no input is needed).
 */
export function selectionCycleStepsTo(
  list: SelectionCyclingList,
  target: number,
): number | null {
  const count = list.rows.length;
  if (count < 2 || !Number.isInteger(target) || target < 0 || target >= count) return null;
  if (list.index === null) return target === 0 ? count : target;
  if (!Number.isInteger(list.index) || list.index < 0 || list.index >= count) return null;
  return (target - list.index + count) % count;
}

/** Whether `mode` enables the bit for one modelled snap mode. */
export function osnapModeAllows(mode: number, bit: number): boolean {
  return (mode & bit) !== 0;
}

/** Set or clear one modelled `OSMODE` bit, leaving every other bit untouched. */
export function osnapModeWithBit(mode: number, bit: number, checked: boolean): number {
  return checked ? mode | bit : mode & ~bit;
}

/**
 * Set or clear all six modelled `OSMODE` bits (Select All / Clear All).
 *
 * Unmodelled bits stored in `mode` are preserved verbatim: they take no part
 * in the snap filter, and this build never invents a value for them.
 */
export function osnapModeWithModelledBits(mode: number, checked: boolean): number {
  return checked
    ? mode | OSNAP_MODE_MODELLED_BITS
    : mode & ~OSNAP_MODE_MODELLED_BITS;
}
/** The session-only multiline style rows; an omission is an empty list. */
export function multilineStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMultilineStyleStatus[] {
  return status?.multilineStyles ?? [];
}

/** The durable runtime command aliases; an omission is an empty list. */
export function runtimeAliasesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadRuntimeAlias[] {
  return status?.runtimeAliases ?? [];
}

/**
 * Whether the host's published in-process clipboard holds at least one entry,
 * or `undefined` when the carrier did not publish the block.
 *
 * A live session always publishes `clipboard.length` (`0` when nothing was
 * copied), so `false` is a real empty clipboard and disables the menu's paste
 * rows. An absent block (older host / no session) stays `undefined`: the menu
 * then leaves paste to the host's accept/refuse answer instead of guessing.
 */
export function clipboardHasContentOf(
  status: Partial<CadStatus> | null | undefined,
): boolean | undefined {
  const block = status?.clipboard;
  if (!block) return undefined;
  return block.length > 0;
}

/**
 * The session's saved named layer states from the additive
 * `cad_status.layerStates` block; an omission is an empty list. Consumers that
 * must distinguish "not published" from a real empty store should read
 * `status.layerStates` directly.
 */
export function layerStatesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadLayerStateStatus[] {
  return status?.layerStates?.states ?? [];
}

/**
 * The published layer-state store capacity, or `undefined` when the carrier did
 * not publish the block (older host / no session). Never a guessed 32.
 */
export function layerStateCapacityOf(
  status: Partial<CadStatus> | null | undefined,
): number | undefined {
  return status?.layerStates?.capacity;
}

/** The session-scoped named UCS rows; an omission is an empty list. */
export function ucsNamedOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadNamedUcs[] {
  return status?.ucsNamed ?? [];
}
export type { CadCustomDocumentProperty, CadDocumentProperties, CadDynDelta, CadDynFieldKind, CadDynLock, CadDynamicInput, CadPolarSettings, CadPolarTracking } from "./polar-settings.ts";
export { activeSpaceOf, blockAttributesOf, blocksOf, groupsOf, layoutTabsOf, levelsOf, referencesOf, sourceSurfacesOf, viewsOf, weldProfilesOf } from "./layout-tabs.ts";
export type { CadStatus } from "./layout-tabs.ts";
