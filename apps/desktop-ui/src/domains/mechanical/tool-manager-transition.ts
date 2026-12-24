// The mechanical manager transition that follows the active tool.
//
// While a tool is running the left manager shows the PropertyManager. The real
// host tool (`cad_status.tool`) is the only trigger: when a tool starts, the
// current manager is remembered and the manager strip moves to the
// PropertyManager; when it ends, the remembered manager comes back only if the
// user has not chosen another manager in the meantime and a live feature edit
// does not own the panel. Nothing here stores or sends anything; the manager
// store itself is the one writer, and this module only returns the id it should
// select (or `null` when the selection is already right).
import type { CadTool } from '../../cad/cad-status.ts';

/** The manager id the active tool owns. */
export const TOOL_MANAGER_ID = 'mechanical.properties';

/** One remembered automatic-switch state. */
export interface ToolManagerState {
  /** The tool key observed on the previous transition, or `null` when idle. */
  readonly toolKey: string | null;
  /** The manager to restore after the tool ends, or `null` when idle. */
  readonly savedManager: string | null;
  /** Whether the user picked a manager while the tool was running. */
  readonly overridden: boolean;
}

/** The idle state: no tool, no remembered manager. */
export const IDLE_TOOL_MANAGER_STATE: ToolManagerState = Object.freeze({
  toolKey: null,
  savedManager: null,
  overridden: false,
});

/** What the running application currently reports. */
export interface ToolManagerObservation {
  readonly domain: string;
  readonly side: 'left' | 'right';
  /** The real active tool key, or `null` when no tool is running. */
  readonly toolKey: string | null;
  /** The manager currently selected in the mechanical strip. */
  readonly manager: string;
  /** Whether a live feature edit owns the PropertyManager right now. */
  readonly featureEditActive: boolean;
}

/** What the effect should do after one observation. */
export interface ToolManagerTransition {
  readonly state: ToolManagerState;
  /** The manager to select, or `null` when nothing should be written. */
  readonly selectManager: string | null;
}

/**
 * The real active tool for the PropertyManager, or `null`.
 *
 * A missing block, a non-string key and a blank key are all "no tool": the
 * panel never invents a tool name from a malformed payload.
 */
export function activeToolForPropertyManager(
  tool: CadTool | null | undefined,
): CadTool | null {
  if (tool === null || tool === undefined || typeof tool !== 'object') return null;
  if (typeof tool.key !== 'string' || tool.key.trim() === '') return null;
  return tool;
}

/** The trimmed tool key of the active tool, or `null` when there is none. */
export function activeToolKey(tool: CadTool | null | undefined): string | null {
  const active = activeToolForPropertyManager(tool);
  return active === null ? null : active.key.trim();
}

/**
 * Advance the automatic manager switch by one real observation.
 *
 * The returned state is always fresh and the caller stores it in a ref; the
 * same observation then never asks for the same selection twice. Only the
 * mechanical left tray participates: every other domain/side returns "do
 * nothing" and drops any remembered switch.
 */
export function nextToolManagerTransition(
  state: ToolManagerState,
  observation: ToolManagerObservation,
): ToolManagerTransition {
  if (observation.domain !== 'mechanical' || observation.side !== 'left') {
    const idle = state.toolKey === null && state.savedManager === null && !state.overridden;
    return { state: idle ? state : IDLE_TOOL_MANAGER_STATE, selectManager: null };
  }

  const toolKey = observation.toolKey === null || observation.toolKey.trim() === ''
    ? null
    : observation.toolKey.trim();
  const manager = observation.manager;

  if (toolKey === null) {
    if (state.toolKey === null) {
      const idle = state.savedManager === null && !state.overridden;
      return { state: idle ? state : IDLE_TOOL_MANAGER_STATE, selectManager: null };
    }
    // The tool just ended. The saved manager is restored only when the user
    // has not moved the strip and no feature edit needs the PropertyManager.
    const restore = state.savedManager;
    const canRestore = !state.overridden
      && !observation.featureEditActive
      && manager === TOOL_MANAGER_ID
      && restore !== null
      && restore !== manager;
    return {
      state: IDLE_TOOL_MANAGER_STATE,
      selectManager: canRestore ? restore : null,
    };
  }

  if (state.toolKey === null) {
    // The tool just started: remember where the user was, then show the
    // PropertyManager (unless it already is the active manager).
    return {
      state: { toolKey, savedManager: manager, overridden: false },
      selectManager: manager === TOOL_MANAGER_ID ? null : TOOL_MANAGER_ID,
    };
  }

  // A running tool keeps the saved manager. Any manager change away from the
  // PropertyManager during the capture is the user's choice and prevents an
  // automatic restore at the end.
  const overridden = state.overridden || manager !== TOOL_MANAGER_ID;
  if (state.toolKey === toolKey && overridden === state.overridden) {
    return { state, selectManager: null };
  }
  return {
    state: { toolKey, savedManager: state.savedManager, overridden },
    selectManager: null,
  };
}
