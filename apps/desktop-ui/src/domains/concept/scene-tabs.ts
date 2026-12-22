// The concept profile's Scene Tabs helpers: visibility, the real `SCENE`
// command lines, the automatic name and the command/status transition.
//
// The host grammar (`cad-ui-core`'s `parse_scene_argument`) takes the trimmed
// remainder after `SAVE`/`RESTORE`/`DELETE` as the name, spaces included; there
// is no quoting layer there, so those builders append the trimmed name
// verbatim. `RENAME` takes two quote-aware tokens (quoted names escape `\"` and
// `\\`), so its builder quotes only when a name contains whitespace, a quote or
// a backslash. The host resolves names case-insensitively (ASCII) and replaces
// a save with the same folded name, so the automatic name avoids collisions
// with the same folding.
//
// Nothing here writes or invents rows: the component reads `cad_scenes` and
// sends `SCENE SAVE/RESTORE` through the one shell command funnel. A result
// that is only queue admission is never treated as completion; the host's next
// fresh `cad_status` (a new error or a new frame) is what settles the action,
// and a save additionally waits for its row in a fresh `cad_scenes` read.

import type { CadCommandResult } from '../../cad/cad-command.ts';
import type { Translator } from '../../i18n.ts';
import { commandMessageFor } from '../../commands/command-message.ts';

/** Whether the strip renders at all for this shell snapshot. */
export interface SceneTabsVisibility {
  /** The rendered application domain (the fallback already applied). */
  readonly domain: string;
  readonly mobile: boolean;
  readonly cleanScreen: boolean;
  /** The shared drawing-tab visibility flag (`FILETAB`/`FILETABCLOSE`). */
  readonly fileTabs: boolean;
  /** The read-only browser viewer (no editing chrome). */
  readonly viewer: boolean;
  readonly hasDocument: boolean;
}

/** Desktop concept + a drawing + visible file tabs, and never the viewer. */
export function sceneTabsVisible(input: SceneTabsVisibility): boolean {
  return input.domain === 'concept'
    && !input.mobile
    && !input.cleanScreen
    && input.fileTabs
    && !input.viewer
    && input.hasDocument;
}

/** Control characters cannot be part of one command line. */
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/** The host's trimmed command name, or `null` when it cannot be sent. */
export function sceneNameForCommand(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '' || CONTROL_CHARACTER.test(trimmed)) return null;
  return trimmed;
}

/** `SCENE SAVE <name>` matching the host's trimmed-remainder grammar. */
export function sceneSaveCommand(name: string): string | null {
  const valid = sceneNameForCommand(name);
  return valid === null ? null : `SCENE SAVE ${valid}`;
}

/** `SCENE RESTORE <name>` matching the host's trimmed-remainder grammar. */
export function sceneRestoreCommand(name: string): string | null {
  const valid = sceneNameForCommand(name);
  return valid === null ? null : `SCENE RESTORE ${valid}`;
}

/** One RENAME token: bare when unambiguous, otherwise quoted with escapes. */
function sceneRenameToken(name: string): string {
  if (!/[\s"\\]/.test(name)) return name;
  return `"${name.replaceAll('\\', '\\\\').replaceAll('"', '\\"')}"`;
}

/** `SCENE RENAME <old> <new>` with the host's quote-aware two-token grammar. */
export function sceneRenameCommand(from: string, to: string): string | null {
  const oldName = sceneNameForCommand(from);
  const newName = sceneNameForCommand(to);
  if (oldName === null || newName === null) return null;
  return `SCENE RENAME ${sceneRenameToken(oldName)} ${sceneRenameToken(newName)}`;
}

/**
 * Confirm a rename from one fresh scene list and return the stored new name.
 *
 * The new name must be stored under the host's folded lookup. Unless the
 * change is case-only, the old name must also be gone; for a case-only change
 * the stored spelling must be the requested one, so a stale list that still
 * shows the old spelling never confirms the rename.
 */
export function sceneRenameStoredName(
  scenes: readonly { readonly name: string }[],
  from: string,
  to: string,
): string | null {
  const source = from.trim();
  const target = to.trim();
  if (target === '') return null;
  const stored = findSceneName(scenes, target);
  if (stored === null) return null;
  if (asciiFold(source) === asciiFold(target)) {
    return stored === target ? stored : null;
  }
  if (findSceneName(scenes, source) !== null) return null;
  return stored;
}

/** The host's `eq_ignore_ascii_case` folding, used for name collision checks. */
function asciiFold(name: string): string {
  return name.replace(/[A-Z]/g, letter => letter.toLowerCase());
}

/**
 * The first unused automatic name from `template` (`{n}` = the counter).
 *
 * Existing rows are compared the way the host resolves a name (trimmed,
 * ASCII-case-insensitive). A template without `{n}` gets the counter appended
 * so the loop can always terminate.
 */
export function nextSceneName(existing: readonly string[], template: string): string {
  const taken = new Set(existing.map(name => asciiFold(name.trim())));
  const pattern = template.includes('{n}') ? template : `${template} {n}`;
  for (let n = 1; ; n += 1) {
    const candidate = pattern.replaceAll('{n}', String(n)).trim();
    if (candidate !== '' && !taken.has(asciiFold(candidate))) return candidate;
  }
}

/** The stored row name for `name`, resolved the way the host resolves it. */
export function findSceneName(
  scenes: readonly { readonly name: string }[],
  name: string,
): string | null {
  const wanted = asciiFold(name.trim());
  const found = scenes.find(scene => asciiFold(scene.name.trim()) === wanted);
  return found ? found.name : null;
}

/** How long one mouse click waits before restoring, so a double-click never
 *  also restores the scene while opening the rename editor. */
export const SCENE_TAB_CLICK_DELAY_MS = 400;

/** What one click on a scene tab means from its click count. */
export type SceneTabClickIntent = 'restore' | 'defer' | 'ignore';

/**
 * Classify one tab click by its click count.
 *
 * A keyboard-activated click (detail 0) restores at once. A first mouse click
 * may still become a double-click (rename), so it is deferred by the
 * component; a second or later click never restores.
 */
export function sceneTabClickIntent(detail: number): SceneTabClickIntent {
  if (detail <= 0) return 'restore';
  if (detail === 1) return 'defer';
  return 'ignore';
}

/** What a refused dispatch reports: the host's words or the funnel's result. */
export type SceneTabsFailure =
  | { readonly kind: 'host'; readonly detail: string }
  | { readonly kind: 'result'; readonly result: CadCommandResult };

/** A failure a save can also have: the fresh read never showed the new row. */
export type SceneTabsActionFailure =
  | SceneTabsFailure
  | { readonly kind: 'unconfirmed' };

/** The host snapshot at dispatch time, for change comparison. */
export interface SceneTabsBaseline<S> {
  readonly status: S;
  readonly statusError: string;
  readonly commandResult: CadCommandResult | null;
}

/** The host's error sentence from one status snapshot, or `''`. */
export function sceneStatusError(status: unknown): string {
  if (status === null || typeof status !== 'object') return '';
  const error = (status as { readonly error?: unknown }).error;
  return typeof error === 'string' ? error : '';
}

/** Capture the pre-submit snapshot the transition compares against. */
export function sceneTabsBaseline<S>(
  status: S,
  commandResult: CadCommandResult | null,
): SceneTabsBaseline<S> {
  return { status, statusError: sceneStatusError(status), commandResult };
}

/** What one fresh host snapshot means for an in-flight scene action. */
export type SceneTabsTransition =
  | { readonly kind: 'wait' }
  | { readonly kind: 'accepted' }
  | { readonly kind: 'failed'; readonly failure: SceneTabsFailure };

/**
 * Settle one in-flight action from the next `commandResult`/`cad_status`.
 *
 * - A refused funnel result (`failed`/`unsupported`/`blocked`) settles as a
 *   failure with that result, so the component can translate its real sentence.
 * - Queue admission alone is not success: the next fresh status (different
 *   `cad_status` snapshot) must also show no new host error.
 * - A new host error on that fresh status settles as a failure with the host's
 *   own words; the restored/saved state is not touched.
 * - `accepted` is reported once (the component then restores the active tab or
 *   re-reads `cad_scenes` for a save); a later status update does not repeat it.
 */
export function sceneTabsTransition<S>(input: {
  readonly baseline: SceneTabsBaseline<S>;
  readonly accepted: boolean;
  readonly status: S;
  readonly commandResult: CadCommandResult | null;
}): SceneTabsTransition {
  const { baseline, accepted, status, commandResult } = input;
  const fresh = commandResult !== null && commandResult !== baseline.commandResult
    ? commandResult
    : null;
  if (fresh !== null) {
    if (fresh.kind === 'failed' || fresh.kind === 'unsupported' || fresh.kind === 'blocked') {
      return { kind: 'failed', failure: { kind: 'result', result: fresh } };
    }
  }
  const freshAccepted = fresh?.kind === 'accepted';
  const nowAccepted = accepted || freshAccepted;
  if (!nowAccepted) return { kind: 'wait' };
  if (status === baseline.status) return { kind: 'wait' };
  const error = sceneStatusError(status);
  if (error !== '' && (error !== baseline.statusError || freshAccepted || accepted)) {
    return { kind: 'failed', failure: { kind: 'host', detail: error } };
  }
  if (!accepted) return { kind: 'accepted' };
  return { kind: 'wait' };
}

/** The user-visible sentence for one failed scene action. */
export function sceneTabsFailureText(
  t: Translator,
  action: 'restore' | 'save' | 'rename',
  failure: SceneTabsActionFailure,
): string {
  if (failure.kind === 'unconfirmed') {
    if (action === 'rename') return t('concept.scene_tabs.rename_unconfirmed');
    return t('concept.scene_tabs.save_unconfirmed');
  }
  const reason = failure.kind === 'host'
    ? failure.detail
    : commandMessageFor(failure.result, t)?.text ?? '';
  if (action === 'rename') return t('concept.scene_tabs.rename_failed', { reason });
  return t(
    action === 'save' ? 'concept.scene_tabs.save_failed' : 'concept.scene_tabs.restore_failed',
    { reason },
  );
}
