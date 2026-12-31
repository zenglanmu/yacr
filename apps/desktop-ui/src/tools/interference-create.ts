// INTERFERE's "Create interference solids?" session switch (Round 58; host
// status echo Round 60).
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
// It does publish it in `cad_status.toolParameters` (`interfereCreate` is one
// of the session's retained Flag parameters), and that projection is the
// authoritative shown value: a status refresh shows the real session value,
// including the reset a NEW/CLOSE causes. Only when a host does not publish
// the block/key (an older host or a no-session status) does the switch fall
// back to the last value the parameter IPC accepted, starting from the host's
// documented default (off). A refused or failed write never changes that
// fallback: the shell leaves the previous value and shows the banner.
import { TOOL_PARAMETER_SPECS } from './tool-parameter-specs.ts';
import { SESSION_TOOL_PARAMETERS } from './tool-parameter-owners.ts';
import type { ToolParameterFlagView } from './tool-parameter-views.ts';
import type { CadStatus } from '../cad/cad-status.ts';

/** The host's machine key for the INTERFERE create flag (`ToolParameter::from_key`). */
export const INTERFERE_CREATE_PARAMETER = 'interfereCreate';

/** The owning command of [`INTERFERE_CREATE_PARAMETER`] in `SESSION_TOOL_PARAMETERS`. */
export const INTERFERE_CREATE_OWNER = 'INTERFERE';

/** The host's documented default for the flag: off (report only). */
const DEFAULT_ENABLED = false;

/** The status slice the switch reads: the session Flag projection. */
export type InterfereCreateStatus = Pick<CadStatus, 'toolParameters'>;

/** The local fallback (the last accepted write); off before any write. */
let acceptedFallback = DEFAULT_ENABLED;
const LISTENERS = new Set<() => void>();

/**
 * Whether the current session's create switch is on.
 *
 * The host's published projection (`cad_status.toolParameters.interfereCreate`,
 * one of the session's retained Flag parameters) is authoritative whenever it
 * is present: `status` is the latest real `cad_status`, so a refresh shows the
 * true session value. When the block/key is absent (an older host or a
 * no-session status) this falls back to the last value the parameter IPC
 * accepted, starting from the documented default (off). A non-boolean
 * projection is not evidence of "on" and is ignored (the parser already refuses
 * one).
 */
export function interfereCreateEnabled(status?: InterfereCreateStatus | null): boolean {
  const projected = status?.toolParameters?.interfereCreate;
  if (typeof projected === 'boolean') return projected;
  return acceptedFallback;
}

/** Subscribe to a recorded fallback write; returns the unsubscribe function. */
export function subscribeInterfereCreate(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Record the value the host accepted on the parameter IPC (queue admission) for
 * the unpublished-status fallback.
 *
 * Only the shell's `toggleToolParameter` calls this, and only for an accepted
 * write of `interfereCreate`; a refused or failed write changes nothing. While
 * the host publishes `cad_status.toolParameters`, the shown value still comes
 * from that projection — this fallback is only read when it is absent. A
 * non-boolean never changes the fallback.
 */
export function recordInterfereCreateWrite(next: boolean): void {
  if (typeof next !== 'boolean' || next === acceptedFallback) return;
  acceptedFallback = next;
  for (const listener of [...LISTENERS]) listener();
}

/** Reset the fallback echo to the host default (off). */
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
 * resolved switch state the caller read — `interfereCreateEnabled(status)` in
 * the bar, i.e. the host projection when published and the accepted-write
 * fallback otherwise.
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
