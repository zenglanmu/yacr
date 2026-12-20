// The Grip Session model: the additive `cad_status.gripSession` block, its
// strict parse, and the two pure readers the chrome needs — the status-bar badge
// and the shortcut menu's grip section.
//
// The host owns the session (`cad_app::grips::GripSession` held by
// `cad_host::HostCore`): a click makes a handle hot, `Space`/`Enter` cycle the
// mode, the first `Esc` ends it. This module only *reads* that state, so the
// chrome can say which mode is active and which modes this build can really
// commit (`availableModes`, the host's own `grip_mode_is_wired` answer). It
// never invents a mode, never opens a session, and never claims a commit for a
// mode the host would refuse.
//
// Three rules shape the readers:
//
//   * **Nothing is hidden.** The shortcut menu lists all five documented modes
//     plus the two options with stable ids; a row that cannot run right now is
//     `enabled: false` (and, when the build genuinely cannot commit it, carries
//     the pending sentence naming why). An absent row would read as "this build
//     has no such mode", which is a different — and false — claim.
//   * **Capability comes from the host.** `availableModes` is the only authority
//     for "can this mode be committed"; a mode missing from it is rendered
//     disabled with `grip.mode.pending`, never offered as if it worked.
//   * **The block is optional.** An older host (and the read-only Web viewer)
//     omits it, and so does every idle moment: the readers then answer `null` /
//     an empty section rather than a fabricated `stretch` on nothing.
//
// Everything here is DOM-free and deterministic, so the model is testable with
// plain Node.

/** The five documented modes, in the cycle order the host uses. */
export const GRIP_MODE_TOKENS = Object.freeze([
  'stretch',
  'move',
  'rotate',
  'scale',
  'mirror',
] as const);

/** One of the five grip modes (the wire token, not a translated label). */
export type GripModeToken = (typeof GRIP_MODE_TOKENS)[number];

/** The catalog key of a mode's label (`grip.mode.*`). */
export function gripModeLabelKey(mode: GripModeToken): string {
  return `grip.mode.${mode}`;
}

/** The catalog key of a mode's pending sentence. */
export const GRIP_MODE_PENDING_KEY = 'grip.mode.pending';

/** The catalog key of a mode's multi-hot pending sentence. */
export const GRIP_MODE_MULTI_PENDING_KEY = 'grip.multi_mode_pending';

/** The catalog key of the shortcut-menu row reporting multiple hot grips. */
export const GRIP_HOT_COUNT_KEY = 'grip.hot_count';

/**
 * The modes the host commits with **more than one** hot handle.
 *
 * `Stretch` moves every hot handle by the index-addressed drag displacement and
 * `Move` translates the whole selection; `Rotate`/`Scale`/`Mirror` are
 * single-hot only and the host refuses them by name
 * (`grip.multi_mode_pending`). Kept beside `GRIP_MODE_TOKENS` so the badge, the
 * menu and the host's own capability answer name the same set.
 */
export const GRIP_MULTI_MODE_TOKENS = Object.freeze(['stretch', 'move'] as const);

/** Whether `mode` commits when more than one handle is hot. */
export function gripModeSupportsMulti(mode: GripModeToken): boolean {
  return (GRIP_MULTI_MODE_TOKENS as readonly string[]).includes(mode);
}

/** The catalog keys of the two options that live *inside* a mode. */
export const GRIP_OPTION_KEYS = Object.freeze({
  copy: 'grip.option.copy',
  basePoint: 'grip.option.base_point',
  basePointPick: 'grip.option.base_point_pick',
});

/** The validated `cad_status.gripSession` block. */
export interface GripSession {
  /** The active mode token. */
  readonly mode: GripModeToken;
  /** The modes whose commit this host really implements, in cycle order. */
  readonly availableModes: readonly GripModeToken[];
  /** Whether the `Copy` option is on. */
  readonly copy: boolean;
  /** The picked base point, or `null` while it is the hot handle itself. */
  readonly base: readonly [number, number, number] | null;
  /** Whether the Base point option is waiting for a click to pick the point. */
  readonly basePicking: boolean;
  /** How many handles are hot (one after a click, more after Shift-click adds). */
  readonly hotCount: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

function isModeToken(value: unknown): value is GripModeToken {
  return typeof value === 'string' && (GRIP_MODE_TOKENS as readonly string[]).includes(value);
}

/**
 * Validate `cad_status.gripSession` in place.
 *
 * Absent (or `null`, the host's own "no hot handle") is tolerated: an older host
 * and every idle moment keep parsing. A present block must be an object with a
 * known `mode`, an `availableModes` array of known tokens, a boolean `copy`, a
 * `hotCount` of at least one and a `base` that is either `null` or three finite
 * numbers; anything else throws the chrome's `CAD_STATUS_INVALID` contract error
 * instead of being coerced (a coerced mode would paint the wrong label, and a
 * coerced capability list could offer a mode that only refuses).
 */
export function parseGripSessionBlock(status: Record<string, unknown>): void {
  if (status.gripSession === undefined || status.gripSession === null) return;
  const block = status.gripSession;
  if (!isRecord(block)) throw Error('CAD_STATUS_INVALID');
  if (!isModeToken(block.mode)) throw Error('CAD_STATUS_INVALID');
  const available = block.availableModes;
  if (!Array.isArray(available) || !available.every(isModeToken)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (typeof block.copy !== 'boolean') throw Error('CAD_STATUS_INVALID');
  const hotCount = block.hotCount;
  if (typeof hotCount !== 'number' || !Number.isInteger(hotCount) || hotCount < 1) {
    throw Error('CAD_STATUS_INVALID');
  }
  const base = block.base;
  if (base !== null && base !== undefined) {
    if (!Array.isArray(base) || base.length !== 3
      || !base.every(value => typeof value === 'number' && Number.isFinite(value))) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  if (block.basePicking !== undefined && typeof block.basePicking !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
}

/**
 * The block a reader was handed: either a whole `cad_status` payload (the usual
 * case — `{ gripSession }`) or the block itself (what a menu builder or a test
 * holds once the status has been unpacked).
 */
function blockOf(value: unknown): unknown {
  if (!isRecord(value)) return null;
  return 'gripSession' in value ? value.gripSession : value;
}

/**
 * The session, or `null` when no handle is hot.
 *
 * Accepts a whole `cad_status` payload or the block itself (see [`blockOf`]), so
 * a caller that already holds the block does not have to wrap it. The payload has
 * been validated by [`parseGripSessionBlock`] by the time a reader runs; this is a
 * typed read that still refuses a half-built session (`null`) instead of inventing
 * one.
 */
export function gripSessionOf(status: unknown): GripSession | null {
  const block = blockOf(status);
  if (!isRecord(block) || !isModeToken(block.mode)) return null;
  const available = Array.isArray(block.availableModes)
    ? block.availableModes.filter(isModeToken)
    : [];
  const base = Array.isArray(block.base) && block.base.length === 3
    && block.base.every(value => typeof value === 'number' && Number.isFinite(value))
    ? (block.base as unknown as readonly [number, number, number])
    : null;
  return {
    mode: block.mode,
    availableModes: available,
    copy: block.copy === true,
    base,
    basePicking: block.basePicking === true,
    hotCount: typeof block.hotCount === 'number' && block.hotCount >= 1 ? block.hotCount : 1,
  };
}

/** Whether this session's mode can really be committed by the host. */
export function gripModeAvailable(session: GripSession, mode: GripModeToken): boolean {
  return session.availableModes.includes(mode);
}

/** The read-only badge the status bar shows for a live session. */
export interface GripSessionBadge {
  /** The catalog key of the mode label. */
  readonly labelKey: string;
  /** The mode token (also the badge's `data-grip-mode` hook). */
  readonly mode: GripModeToken;
  /** Whether the `Copy` option is on (the badge then says so). */
  readonly copy: boolean;
  /** The picked base point, or `null` while it is the selected grip. */
  readonly base: readonly [number, number, number] | null;
  /** Whether the Base point option is waiting for a click to pick the point. */
  readonly basePicking: boolean;
  /** How many handles are hot. */
  readonly hotCount: number;
  /**
   * The catalog key naming why the active mode cannot be committed yet, or
   * `null` when it can. A badge never hides a pending mode: it stays readable
   * and the pending sentence is its title. With more than one hot handle the
   * single-hot-only modes report `grip.multi_mode_pending` (the host would
   * refuse them by name) while `Stretch`/`Move` stay clear.
   */
  readonly pendingKey: string | null;
}

/**
 * The badge for a live session, or `null` when none is open.
 *
 * Read-only: the badge is not a control, and the mode is the host's — pressing
 * `Space`/`Enter` (which the shell already routes to `CONFIRM`) is what changes
 * it, never a click here.
 */
export function gripSessionBadge(status: unknown): GripSessionBadge | null {
  const session = gripSessionOf(status);
  if (session === null) return null;
  const wired = gripModeAvailable(session, session.mode);
  const multiBlocked = session.hotCount > 1 && !gripModeSupportsMulti(session.mode);
  return {
    labelKey: gripModeLabelKey(session.mode),
    mode: session.mode,
    copy: session.copy,
    base: session.base,
    basePicking: session.basePicking,
    hotCount: session.hotCount,
    pendingKey: !wired
      ? GRIP_MODE_PENDING_KEY
      : multiBlocked
        ? GRIP_MODE_MULTI_PENDING_KEY
        : null,
  };
}

/** One row of the shortcut menu's grip section. */
export interface GripMenuRow {
  readonly id: string;
  /** The catalog key of the row's label. */
  readonly key: string;
  /** The command the row dispatches, or `null` for a row that cannot run. */
  readonly command: string | null;
  readonly enabled: boolean;
  /** Present on the active mode's row (a check mark, not an action). */
  readonly checked?: boolean;
  /** Present on a row this build cannot execute: why, as a catalog key. */
  readonly pendingKey?: string;
}

/**
 * The shortcut menu's grip section rows (empty while no handle is hot).
 *
 * The section is built from the host's own block, so a menu can never show a
 * stale mode or claim a capability the host does not have:
 *
 * * `grip.cycle` is the one **real** action — it dispatches the very same
 *   `CONFIRM` that `Space`/`Enter` send (one funnel, one mode step).
 * * With more than one hot handle (`hotCount > 1`) one non-action
 *   `grip.hotCount` row says the set is multi-hot, and the single-hot-only
 *   modes (`Rotate`/`Scale`/`Mirror`) carry `grip.multi_mode_pending`.
 * * Each of the five modes is a row with a stable id. The active one is checked
 *   and cannot be re-committed by clicking; a mode the host does not list in
 *   `availableModes` is disabled with the pending sentence; a mode that *is*
 *   available but not active stays disabled too, because this build has no
 *   "set mode directly" command — only the documented cycle — and inventing one
 *   would be a second key path.
 * * The two options (`Copy`, `Base point`) are real rows: `Copy` toggles the
 *   session's copy flag (`GRIPCOPY`, the same action key `C` dispatches) and is
 *   checked while on; `Base point` applies the option (`GRIPBASE`, key `B`):
 *   while the base is the selected grip it arms a point pick, while a point is
 *   picked it is checked and activating it restores the selected grip. A pending
 *   pick is shown as `Pick base point` instead of pretending a point was stored.
 */
export function gripMenuRows(status: unknown): GripMenuRow[] {
  const session = gripSessionOf(status);
  if (session === null) return [];
  const rows: GripMenuRow[] = [
    {
      id: 'grip.cycle',
      key: 'grip.option.next',
      command: 'CONFIRM',
      enabled: true,
    },
  ];
  if (session.hotCount > 1) {
    rows.push({
      id: 'grip.hotCount',
      key: GRIP_HOT_COUNT_KEY,
      command: null,
      enabled: false,
    });
  }
  for (const mode of GRIP_MODE_TOKENS) {
    const active = mode === session.mode;
    const available = gripModeAvailable(session, mode);
    const multiBlocked = session.hotCount > 1 && !gripModeSupportsMulti(mode);
    rows.push({
      id: `grip.mode.${mode}`,
      key: gripModeLabelKey(mode),
      // A mode row never dispatches a command: the cycle is the only key path.
      command: null,
      enabled: false,
      ...(active ? { checked: true } : {}),
      ...(available
        ? (multiBlocked ? { pendingKey: GRIP_MODE_MULTI_PENDING_KEY } : {})
        : { pendingKey: GRIP_MODE_PENDING_KEY }),
    });
  }
  rows.push(
    {
      id: 'grip.copy',
      key: GRIP_OPTION_KEYS.copy,
      command: 'GRIPCOPY',
      enabled: true,
      checked: session.copy,
    },
    {
      id: 'grip.basePoint',
      key: session.basePicking ? GRIP_OPTION_KEYS.basePointPick : GRIP_OPTION_KEYS.basePoint,
      command: 'GRIPBASE',
      enabled: true,
      checked: session.base !== null,
    },
  );
  return rows;
}
