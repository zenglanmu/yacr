import type { CadStatus } from './cad-status.ts';
import {
  AUTOSNAP_POLAR_TRACKING,
  polarTrackingCommand,
  statusPolarTrackingOn,
} from './polar-tracking.ts';

/** A status-flag chip: whether it is on, and whether its command is admitted. */
export interface StatusToggleView {
  readonly on: boolean;
  readonly disabled: boolean;
}

/** The grid-snap chip: its switch plus the real spacing the host reports. */
export interface GridSnapToggleView extends StatusToggleView {
  readonly spacing: number | null;
}

/** The single router command that flips idle hover preview. */
export const HOVER_PREVIEW_COMMAND = 'HOVERPREVIEW';

/**
 * Status-bar view for the idle hover-preview toggle.
 *
 * The server's `hoverPreview` flag is the single source of truth. A payload
 * without the field (older host) yields `null`, so the caller renders no chip at
 * all instead of guessing `false`. `admitted` is the shell's normal command
 * admission (`canCommand`), which already accounts for a pending command and a
 * loading/unavailable host.
 */
export function hoverPreviewToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): StatusToggleView | null {
  const on = status?.hoverPreview;
  if (typeof on !== 'boolean') return null;
  return { on, disabled: admitted !== true };
}

/** Dispatch the toggle as the one command the router accepts. */
export function dispatchHoverPreview(runCommand: (command: string) => void): void {
  runCommand(HOVER_PREVIEW_COMMAND);
}

/** The single router command that flips the object-snap master switch (F3). */
export const OBJECT_SNAP_COMMAND = 'OSNAP';

/**
 * Status-bar view for the object-snap master switch (ADR 0014 A.4).
 *
 * The server's `snapEnabled` flag is the single source of truth: it is the
 * session's live switch, not a local mirror and not the persisted
 * `view.overlays.snapHints` preference. A payload without the field (older host)
 * yields `null`, so the caller renders no chip at all instead of guessing
 * `false`. `admitted` is the shell's normal command admission (`canCommand`),
 * which already accounts for a pending command and a loading/unavailable host.
 */
export function objectSnapToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): StatusToggleView | null {
  const on = status?.snapEnabled;
  if (typeof on !== 'boolean') return null;
  return { on, disabled: admitted !== true };
}

/** Dispatch the toggle as the one command the router accepts. */
export function dispatchObjectSnap(runCommand: (command: string) => void): void {
  runCommand(OBJECT_SNAP_COMMAND);
}

/** The single router command that flips the display grid (`GRID`, F7). */
export const GRID_COMMAND = 'GRID';

/**
 * Status-bar view for the display-grid switch (`GRID`, F7).
 *
 * The server's `gridEnabled` flag is the single source of truth: it is the
 * session's live switch. An on chip does **not** by itself mean the grid is
 * drawn — the host also requires the persisted `view.overlays.grid` preference,
 * so the two gates compose with AND. This is the display grid only; grid snap
 * (`SNAP`/F9) is the separate [`gridSnapToggle`]. A payload without the field
 * yields `null`, so the caller renders no chip at all instead of guessing
 * `false`. `admitted` is the shell's normal command admission (`canCommand`).
 */
export function gridToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): StatusToggleView | null {
  const on = status?.gridEnabled;
  if (typeof on !== 'boolean') return null;
  return { on, disabled: admitted !== true };
}

/** Dispatch the toggle as the one command the router accepts. */
export function dispatchGrid(runCommand: (command: string) => void): void {
  runCommand(GRID_COMMAND);
}

/** The single router command that flips grid snap (`SNAP`, F9). */
export const GRID_SNAP_COMMAND = 'SNAP';

/**
 * Status-bar view for the grid-snap switch (`SNAP`, F9).
 *
 * The server's `snapGridEnabled` flag is the single source of truth: it is the
 * session's live switch, not a local mirror and not the display grid. While on,
 * the host quantises a captured point to the nearest multiple of the session
 * `snapSpacing` in X and Y (never Z) before the `ORTHO` constraint; `spacing` is
 * that real projected value, present only when it is a usable number (> 0), so
 * the chip never advertises a spacing the host did not report. A payload without
 * the field (older host) yields `null`, so the caller renders no chip at all
 * instead of guessing `false`. `admitted` is the shell's normal command
 * admission (`canCommand`).
 */
export function gridSnapToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): GridSnapToggleView | null {
  const on = status?.snapGridEnabled;
  if (typeof on !== 'boolean') return null;
  const spacing = status?.snapSpacing;
  return {
    on,
    spacing: typeof spacing === 'number' && Number.isFinite(spacing) && spacing > 0 ? spacing : null,
    disabled: admitted !== true,
  };
}

/** Dispatch the toggle as the one command the router accepts. */
export function dispatchGridSnap(runCommand: (command: string) => void): void {
  runCommand(GRID_SNAP_COMMAND);
}

/** The single router command that flips the ORTHO drafting constraint (F8). */
export const ORTHO_COMMAND = 'ORTHO';

/**
 * Status-bar view for the orthographic drafting constraint (`ORTHO`, F8).
 *
 * The server's `orthoEnabled` flag is the single source of truth: it is the
 * session's live switch, not a local mirror and not a persisted preference. While
 * on, the host constrains the next point entry (and the matching rubber band) to a
 * horizontal or vertical direction from the tool's previous point; it is not grid
 * snap (`SNAP`/F9) and it never moves a point in Z. A payload without the field
 * (older host) yields `null`, so the caller renders no chip at all instead of
 * guessing `false`. `admitted` is the shell's normal command admission
 * (`canCommand`).
 */
export function orthoToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): StatusToggleView | null {
  const on = status?.orthoEnabled;
  if (typeof on !== 'boolean') return null;
  return { on, disabled: admitted !== true };
}

/** Dispatch the toggle as the one command the router accepts. */
export function dispatchOrtho(runCommand: (command: string) => void): void {
  runCommand(ORTHO_COMMAND);
}

/**
 * Status-bar view for polar tracking (`POLAR`, F10).
 *
 * The host's `cad_status.polar.autosnap` bitcode is the single source of truth:
 * bit `8` is the live session switch, not a local mirror and not a persisted
 * preference. While it is on, the host constrains the next point entry (and the
 * matching rubber band) to an acquired tracked angle through the tool's previous
 * point, and `ORTHO` is off by the documented exclusion. A payload without the
 * block (older host) yields `null`, so the caller renders no chip at all instead
 * of guessing `false`. `admitted` is the shell's normal command admission.
 */
export function polarToggle(
  status: Partial<CadStatus> | null | undefined,
  admitted: boolean,
): StatusToggleView | null {
  const autosnap = status?.polar?.autosnap;
  if (typeof autosnap !== 'number' || !Number.isInteger(autosnap)) return null;
  return {
    on: (autosnap & AUTOSNAP_POLAR_TRACKING) !== 0,
    disabled: admitted !== true,
  };
}

/** Dispatch the F10 flip as the one `SETVAR AUTOSNAP <mask>` write. */
export function dispatchPolarTracking(
  status: Partial<CadStatus> | null | undefined,
  runCommand: (command: string) => void,
): void {
  runCommand(polarTrackingCommand(status, !statusPolarTrackingOn(status)));
}

/**
 * The global drafting-aid accelerators: function key -> router command.
 *
 * A **name** table, not a second key handler. The shell has exactly one global
 * `keydown` listener (`App.jsx`), and it is the only place a function key may be
 * claimed: it resolves the key through [`draftingAcceleratorCommand`] and
 * submits the returned command through the ordinary funnel (`submitCommand`) —
 * the same path every chip uses. `F7` is AutoCAD's own key for the display grid,
 * `F3` its object-snap key, `F8` its orthographic-constraint key and `F9` its
 * grid-snap key.
 */
export const DRAFTING_ACCELERATORS: Readonly<Record<string, string>> = Object.freeze({
  F3: 'OSNAP', F7: 'GRID', F8: 'ORTHO', F9: 'SNAP',
});

/** The router command a drafting-aid function key means, or `null`. */
export function draftingAcceleratorCommand(key: unknown): string | null {
  if (typeof key !== 'string') return null;
  return DRAFTING_ACCELERATORS[key] ?? null;
}
