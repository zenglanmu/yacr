// INTERFERE's "Create interference solids?" session switch (Round 58).
//
// `interfereCreate` is the host's session tool parameter
// (`cad_app::ToolParameter::InterfereCreate`, a `Flag`, default `false`) that
// INTERFERE reads when it runs: on creates one exact intersection solid per
// overlapping pair, off only reports the interference. It is written through
// the one `cad_set_tool_parameter {parameter, flag}` channel, exactly like an
// active-tool toggle, under the host's own machine key `interfereCreate`.
//
// The command has **no interactive capture** — `INTERFERE` reads the current
// selection and finishes in one call — so the host has no `cad_status.tool`
// while it matters and never projects this flag in `cad_status.tool.params`.
// The control's shown value therefore comes from this module: the last value
// the parameter IPC accepted, starting from the host's documented default
// (off). A refused or failed write never reaches here: the shell leaves the
// previous value and shows the banner. The host's own next INTERFERE reads the
// session flag that accepted write set.
import { TOOL_PARAMETER_SPECS } from './tool-parameter-specs.ts';
import { SESSION_TOOL_PARAMETERS } from './tool-parameter-owners.ts';
import type { ToolParameterFlagView } from './tool-parameter-views.ts';

/** The host's machine key for the INTERFERE create flag (`ToolParameter::from_key`). */
export const INTERFERE_CREATE_PARAMETER = 'interfereCreate';

/** The owning command of [`INTERFERE_CREATE_PARAMETER`] in `SESSION_TOOL_PARAMETERS`. */
export const INTERFERE_CREATE_OWNER = 'INTERFERE';

/** The host's documented default for the flag: off (report only). */
const DEFAULT_ENABLED = false;

let enabled = DEFAULT_ENABLED;
const LISTENERS = new Set<() => void>();

/** Whether the current session's create switch is on (host default: off). */
export function interfereCreateEnabled(): boolean {
  return enabled;
}

/** Subscribe to a recorded write; returns the unsubscribe function. */
export function subscribeInterfereCreate(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Record the value the host accepted on the parameter IPC (queue admission).
 *
 * Only the shell's `toggleToolParameter` calls this, and only for an accepted
 * write of `interfereCreate`; a refused or failed write changes nothing. A
 * non-boolean never changes the switch.
 */
export function recordInterfereCreateWrite(next: boolean): void {
  if (typeof next !== 'boolean' || next === enabled) return;
  enabled = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Reset the session echo to the host default (off). */
export function resetInterfereCreate(): void {
  recordInterfereCreateWrite(DEFAULT_ENABLED);
}

/**
 * The `ParameterFlag` view for the switch, or `null` when the spec/owner pair
 * is missing (a programming error — never a fabricated control).
 *
 * `admitted` is the shell's normal command admission for the owning command
 * (`shell.canCommand('INTERFERE')`), the same gate an active-tool row uses; a
 * refused toggle is disabled and shows the hint as its title. `value` is the
 * real switch state the caller read (`interfereCreateEnabled()` in the bar).
 */
export function interferenceCreateView(
  admitted: boolean | ((command: string) => boolean),
  value: boolean,
): ToolParameterFlagView | null {
  const owner = SESSION_TOOL_PARAMETERS[INTERFERE_CREATE_OWNER];
  const spec = TOOL_PARAMETER_SPECS[INTERFERE_CREATE_PARAMETER];
  if (!owner || !spec || spec.kind !== 'flag') return null;
  const on = value === true;
  const disabled = !(typeof admitted === 'function' ? admitted(owner.command) : admitted === true);
  return Object.freeze({
    kind: 'flag' as const,
    key: INTERFERE_CREATE_PARAMETER,
    value: on,
    next: !on,
    labelKey: spec.labelKey,
    hintKey: spec.hintKey,
    inactive: false,
    disabled,
  });
}
