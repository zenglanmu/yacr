// Layer Settings dialog model (pure data, no React/DOM).
//
// The dialog reads seven modelled system variables from
// `cad_status.systemVariables[]` and writes only the rows the user changed via
// `SETVAR <name> <value>`. A missing, absent or malformed row stays missing:
// no default value is invented for it. The draft keeps the last enabled
// values (`lastEval`, `lastNotifyMask`) so unchecking and re-checking a group
// restores the previous choice.
import { systemVariablesOf } from '../cad/cad-status.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import type { CadSystemVariableStatus } from '../cad/cad-status.ts';

/** The seven modelled sysvar names, in command order. */
export const LAYER_SETTINGS_SYSVARS = {
  evalCtl: 'LAYEREVALCTL',
  eval: 'LAYEREVAL',
  notify: 'LAYERNOTIFY',
  retain: 'VISRETAIN',
  visRetainMode: 'VISRETAINMODE',
  xrefOverride: 'XREFOVERRIDE',
  showUsage: 'SHOWLAYERUSAGE',
} as const;

export type LayerSettingsValueKey = keyof typeof LAYER_SETTINGS_SYSVARS;
export type LayerSettingsSysVarName =
  (typeof LAYER_SETTINGS_SYSVARS)[LayerSettingsValueKey];

/** The fixed `SETVAR` emission order for the dialog's OK button. */
export const LAYER_SETTINGS_COMMAND_ORDER: readonly LayerSettingsValueKey[] = [
  'evalCtl',
  'eval',
  'notify',
  'retain',
  'visRetainMode',
  'xrefOverride',
  'showUsage',
];

/** `LAYERNOTIFY` event bit weights. */
export const LAYER_NOTIFY_BITS = {
  plot: 1,
  open: 2,
  attachReloadXrefs: 4,
  restoreLayerState: 8,
  save: 16,
  insert: 32,
} as const;

export type LayerNotifyBit = (typeof LAYER_NOTIFY_BITS)[keyof typeof LAYER_NOTIFY_BITS];

/** `LAYEREVAL` modes: 0 off, 1 new xref layers only, 2 all new layers. */
export type LayerEvalMode = 0 | 1 | 2;

/**
 * `VISRETAINMODE` bitcode: a set bit reloads that one xref layer property
 * from the referenced drawing when `VISRETAIN` is 1; `0` keeps every host
 * override. Bit 1024 (Description) is accepted in the mask but this build has
 * no layer description field, so that checkbox stays disabled.
 */
export const VISRETAIN_MODE_BITS = {
  onOff: 1,
  freezeThaw: 2,
  lockUnlock: 4,
  plotNoPlot: 8,
  color: 16,
  linetype: 32,
  lineweight: 64,
  transparency: 128,
  plotStyle: 256,
  newVpFreeze: 512,
  description: 1024,
} as const;

export type VisRetainModeBit =
  (typeof VISRETAIN_MODE_BITS)[keyof typeof VISRETAIN_MODE_BITS];

/** The greatest accepted `VISRETAINMODE` bitcode (`0..=2047`). */
export const VISRETAIN_MODE_MAX = 2047;
/** Every bit with a model field (all except Description). */
export const VISRETAIN_MODE_SUPPORTED_MASK = 1023;

/** Complete live values for the seven modelled rows. */
export interface LayerSettingsValues {
  readonly evalCtl: boolean;
  readonly eval: LayerEvalMode;
  readonly notify: number;
  readonly retain: boolean;
  readonly visRetainMode: number;
  readonly xrefOverride: boolean;
  readonly showUsage: boolean;
}

/** Live values parsed field by field; `null` means that row is unusable. */
export type LayerSettingsLive = {
  readonly [K in LayerSettingsValueKey]: LayerSettingsValues[K] | null;
};

/** What the status snapshot yielded: live fields, missing rows and a complete view. */
export interface LayerSettingsParsed {
  readonly live: LayerSettingsLive;
  /** Sysvar names whose row is missing, absent or malformed, in sysvar order. */
  readonly missing: readonly LayerSettingsSysVarName[];
  /** Complete live values; `null` while any row is missing. */
  readonly values: LayerSettingsValues | null;
}

/** The editable draft: live fields plus the last enabled eval mode and notify mask. */
export type LayerSettingsDraft = LayerSettingsLive & {
  readonly lastEval: 1 | 2;
  readonly lastNotifyMask: number;
};

const INTEGER_PATTERN = /^(?:0|[1-9][0-9]*)$/;

function usableRow(
  rows: readonly CadSystemVariableStatus[],
  name: string,
): CadSystemVariableStatus | null {
  const row = rows.find(item => item.name === name);
  if (!row) return null;
  if (row.absent !== null) return null;
  if (row.kind !== 'integer') return null;
  if (typeof row.value !== 'string') return null;
  return row;
}

function boolFromRow(row: CadSystemVariableStatus | null): boolean | null {
  if (row === null) return null;
  if (row.value === '0') return false;
  if (row.value === '1') return true;
  return null;
}

function evalFromRow(row: CadSystemVariableStatus | null): LayerEvalMode | null {
  if (row === null) return null;
  if (row.value === '0') return 0;
  if (row.value === '1') return 1;
  if (row.value === '2') return 2;
  return null;
}

function notifyFromRow(row: CadSystemVariableStatus | null): number | null {
  if (row === null) return null;
  const text = row.value;
  if (typeof text !== 'string' || !INTEGER_PATTERN.test(text)) return null;
  const value = Number(text);
  if (!Number.isSafeInteger(value) || value < 0 || value > 63) return null;
  return value;
}

function visRetainModeFromRow(row: CadSystemVariableStatus | null): number | null {
  if (row === null) return null;
  const text = row.value;
  if (typeof text !== 'string' || !INTEGER_PATTERN.test(text)) return null;
  const value = Number(text);
  if (!Number.isSafeInteger(value) || value < 0 || value > VISRETAIN_MODE_MAX) return null;
  return value;
}

/** Whether any supported (modelled) `VISRETAINMODE` bit is set. */
export function visRetainReloadEnabled(mode: number | null): boolean {
  return mode !== null && (mode & VISRETAIN_MODE_SUPPORTED_MASK) !== 0;
}

/**
 * Parse the seven layer-settings rows from a status snapshot.
 *
 * Missing rows, rows carrying an `absent` reason and illegal values (wrong
 * kind, non-canonical integers, out-of-range numbers) are reported in
 * `missing` and yield `null` for that field — never a fabricated default.
 * `null` is returned when none of the seven rows is usable.
 */
export function layerSettingsFromStatus(
  status: Partial<CadStatus> | null | undefined,
): LayerSettingsParsed | null {
  const rows = systemVariablesOf(status);
  const rowOf = (key: LayerSettingsValueKey) =>
    usableRow(rows, LAYER_SETTINGS_SYSVARS[key]);
  const evalCtl = boolFromRow(rowOf('evalCtl'));
  const evalMode = evalFromRow(rowOf('eval'));
  const notify = notifyFromRow(rowOf('notify'));
  const retain = boolFromRow(rowOf('retain'));
  const visRetainMode = visRetainModeFromRow(rowOf('visRetainMode'));
  const xrefOverride = boolFromRow(rowOf('xrefOverride'));
  const showUsage = boolFromRow(rowOf('showUsage'));
  const live: LayerSettingsLive = {
    evalCtl,
    eval: evalMode,
    notify,
    retain,
    visRetainMode,
    xrefOverride,
    showUsage,
  };
  const missing = LAYER_SETTINGS_COMMAND_ORDER
    .filter(key => live[key] === null)
    .map(key => LAYER_SETTINGS_SYSVARS[key]);
  if (missing.length === LAYER_SETTINGS_COMMAND_ORDER.length) return null;
  const values: LayerSettingsValues | null = evalCtl !== null && evalMode !== null
    && notify !== null && retain !== null && visRetainMode !== null
    && xrefOverride !== null && showUsage !== null
    ? { evalCtl, eval: evalMode, notify, retain, visRetainMode, xrefOverride, showUsage }
    : null;
  return { live, missing, values };
}

/** Build an editable draft from parsed live rows. */
export function layerSettingsDraft(parsed: LayerSettingsParsed): LayerSettingsDraft {
  return {
    ...parsed.live,
    lastEval: parsed.live.eval === 1 || parsed.live.eval === 2 ? parsed.live.eval : 1,
    lastNotifyMask: parsed.live.notify !== null && parsed.live.notify > 0
      ? parsed.live.notify
      : 63,
  };
}

/** Toggle the `LAYEREVALCTL` group checkbox. */
export function setEvalCtl(
  draft: LayerSettingsDraft,
  enabled: boolean,
): LayerSettingsDraft {
  if (draft.evalCtl === null) return draft;
  return { ...draft, evalCtl: enabled };
}

/** Toggle `Evaluate new layers added to drawing`; enabling restores `lastEval`. */
export function setEvalEnabled(
  draft: LayerSettingsDraft,
  enabled: boolean,
): LayerSettingsDraft {
  if (draft.eval === null) return draft;
  return { ...draft, eval: enabled ? draft.lastEval : 0 };
}

/** Pick mode 1 (xref only) or 2 (all); only while evaluation is enabled. */
export function setEvalMode(
  draft: LayerSettingsDraft,
  mode: 1 | 2,
): LayerSettingsDraft {
  if (draft.eval === null || draft.eval === 0) return draft;
  return { ...draft, eval: mode, lastEval: mode };
}

/** Toggle `Notify when new layers are present`; enabling restores `lastNotifyMask`. */
export function setNotifyEnabled(
  draft: LayerSettingsDraft,
  enabled: boolean,
): LayerSettingsDraft {
  if (draft.notify === null) return draft;
  return { ...draft, notify: enabled ? draft.lastNotifyMask : 0 };
}

/** Toggle one `LAYERNOTIFY` event bit; only while notifications are enabled. */
export function toggleNotifyBit(
  draft: LayerSettingsDraft,
  bit: number,
): LayerSettingsDraft {
  if (draft.notify === null || draft.notify === 0) return draft;
  const next = draft.notify ^ bit;
  return next === 0
    ? { ...draft, notify: 0 }
    : { ...draft, notify: next, lastNotifyMask: next };
}

/** Pick `VISRETAIN` (retain overrides on reload). */
export function setRetain(
  draft: LayerSettingsDraft,
  retain: boolean,
): LayerSettingsDraft {
  if (draft.retain === null) return draft;
  return { ...draft, retain };
}

/**
 * Toggle one modelled `VISRETAINMODE` property bit. Bit 1024 (Description) is
 * never wired to a control; a live bit from the host is preserved verbatim.
 */
export function toggleVisRetainModeBit(
  draft: LayerSettingsDraft,
  bit: number,
): LayerSettingsDraft {
  if (draft.visRetainMode === null) return draft;
  const next = draft.visRetainMode ^ bit;
  if (!Number.isSafeInteger(next) || next < 0 || next > VISRETAIN_MODE_MAX) return draft;
  return { ...draft, visRetainMode: next };
}

/**
 * Toggle the `Xref layer properties to reload (except overrides)` group
 * checkbox: enabling sets every modelled bit (preserving an unsupported
 * Description bit), disabling clears only the modelled bits.
 */
export function setVisRetainReloadEnabled(
  draft: LayerSettingsDraft,
  enabled: boolean,
): LayerSettingsDraft {
  if (draft.visRetainMode === null) return draft;
  const unsupported = (draft.visRetainMode & ~VISRETAIN_MODE_SUPPORTED_MASK)
    & VISRETAIN_MODE_MAX;
  const next = enabled
    ? unsupported | VISRETAIN_MODE_SUPPORTED_MASK
    : unsupported;
  return { ...draft, visRetainMode: next };
}

/** Toggle `XREFOVERRIDE` (treat xref object properties as ByLayer). */
export function setXrefOverride(
  draft: LayerSettingsDraft,
  xrefOverride: boolean,
): LayerSettingsDraft {
  if (draft.xrefOverride === null) return draft;
  return { ...draft, xrefOverride };
}

/** Toggle `SHOWLAYERUSAGE` (indicate layer usage / empty layers). */
export function setShowUsage(
  draft: LayerSettingsDraft,
  showUsage: boolean,
): LayerSettingsDraft {
  if (draft.showUsage === null) return draft;
  return { ...draft, showUsage };
}

function boolText(value: boolean): string {
  return value ? '1' : '0';
}

/**
 * The `SETVAR NAME VALUE` commands for the rows whose draft value differs from
 * the live one, in the fixed command order. Rows missing from the host (null on
 * either side) never produce a command.
 */
export function layerSettingsSetCommands(
  values: LayerSettingsLive,
  draft: LayerSettingsDraft,
): string[] {
  const commands: string[] = [];
  if (values.evalCtl !== null && draft.evalCtl !== null
    && values.evalCtl !== draft.evalCtl) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.evalCtl} ${boolText(draft.evalCtl)}`);
  }
  if (values.eval !== null && draft.eval !== null && values.eval !== draft.eval) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.eval} ${draft.eval}`);
  }
  if (values.notify !== null && draft.notify !== null && values.notify !== draft.notify) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.notify} ${draft.notify}`);
  }
  if (values.retain !== null && draft.retain !== null && values.retain !== draft.retain) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.retain} ${boolText(draft.retain)}`);
  }
  if (values.visRetainMode !== null && draft.visRetainMode !== null
    && values.visRetainMode !== draft.visRetainMode) {
    commands.push(
      `SETVAR ${LAYER_SETTINGS_SYSVARS.visRetainMode} ${draft.visRetainMode}`,
    );
  }
  if (values.xrefOverride !== null && draft.xrefOverride !== null
    && values.xrefOverride !== draft.xrefOverride) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.xrefOverride} ${boolText(draft.xrefOverride)}`);
  }
  if (values.showUsage !== null && draft.showUsage !== null
    && values.showUsage !== draft.showUsage) {
    commands.push(`SETVAR ${LAYER_SETTINGS_SYSVARS.showUsage} ${boolText(draft.showUsage)}`);
  }
  return commands;
}

/** True only for a live `SHOWLAYERUSAGE` value of `"1"`; absent rows are false. */
export function showLayerUsageEnabled(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  const rows = systemVariablesOf(status);
  const row = rows.find(item => item.name === LAYER_SETTINGS_SYSVARS.showUsage);
  if (!row) return false;
  if (row.absent !== null) return false;
  if (row.kind !== 'integer') return false;
  return row.value === '1';
}
