// The CAD shortcut menu: a pure model plus the two pure geometry/navigation
// helpers its overlay needs.
//
// Right-click inside the CAD partition is the most-used AutoCAD surface, so the
// menu is built from the same facts the rest of the chrome already holds
// (`selection`, the active `tool`, the command line's own history, the host's
// `canFit`/`documentLabel`) and every item dispatches through the one command
// funnel — no second router, no second history, no hidden state.
//
// Two rules shape the model:
//
//   * **Nothing is hidden.** Every section and every item is always present in
//     a fixed order with a stable id; an item that cannot run right now is
//     `enabled: false` and renders disabled (`aria-disabled`). A missing item
//     would read as "this CAD build has no cut", which is a different — and
//     false — claim.
//   * **A capturing tool is never overridden.** While a draw/measure tool owns
//     the picks (`tool != null`), the clipboard and destructive items are shown
//     but disabled: a right-click must not silently cut, copy, paste or erase
//     while the tool is collecting points. The capture menu gains one contextual
//     leading section with a **Confirm** row that dispatches the very same
//     `CONFIRM` command Enter sends through the shared command funnel. The
//     trailing Cancel row dispatches the same `CANCEL` selector Escape sends and
//     is only enabled while a tool, grip session or pending prompt owns input.
//
// Everything here is DOM-free and deterministic (no clock, no randomness), so
// the menu contract is testable with plain Node.
import { selectionCount } from '../cad/selection-wire.ts';
import { gripMenuRows } from '../cad/grip-session.ts';
import { BUSY_KEY, NO_DOCUMENT_KEY } from './command-support.ts';
import type { IconName } from '../icons.tsx';

// The count rule lives in `selection-wire.ts` beside the selection block it reads,
// and the command-admission rules (`commands.ts`) ask it the same question. It is
// re-exported here so the menu's callers keep a single import surface.
export { selectionCount };

/** The selection slice the shortcut menu reads (`cad_status.selection`). */
export interface ContextMenuSelection {
  readonly count?: unknown;
}

/** One actionable row of the shortcut menu. Always present, enabled or not. */
export interface ContextMenuItem {
  readonly id: string;
  readonly key: string;
  /**
   * Optional literal display text; wins over `key` when present.
   *
   * User-named rows (mechanical CommandManager custom tabs) have no catalog
   * key, so they hand over finished text; their `key` stays a stable synthetic
   * identifier that is never shown.
   */
  readonly label?: string;
  readonly command: string | null;
  readonly enabled: boolean;
  /** Present on checkable rows (status-bar customization); absent elsewhere. */
  readonly checked?: boolean;
  /**
   * Optional leading glyph from the shared inline icon set. Absent on rows
   * that have no established icon: the overlay renders those rows as plain
   * text, exactly as before, so a missing icon is never a placeholder box.
   *
   * Type-only import on purpose — this module stays pure data and never pulls
   * the React icon component into the model.
   */
  readonly icon?: IconName;
  /**
   * Present on an item this build cannot execute: a catalog key naming the
   * refusal sentence the overlay shows as the disabled item's title. The item
   * stays visible and disabled — it never runs and never claims success.
   */
  readonly pendingKey?: string;
}

export interface ContextMenuSection {
  readonly id: string;
  readonly items: ContextMenuItem[];
}

export interface ContextMenuModel {
  readonly sections: ContextMenuSection[];
  /**
   * Optional accessible name key for the menu root. The drawing-area shortcut
   * menu names itself with the catalog's existing "shortcut menus in drawing
   * area" label; menus that omit the field render no `aria-label` (unchanged).
   */
  readonly ariaLabelKey?: string;
}

/**
 * The open shortcut menu's shell state: the press in viewport CSS px, the CAD
 * partition rect it was reported against (for the overlay's own conversion), and
 * the model. Lives here beside the model it wraps so `App.tsx` stays under the
 * file-size ceiling.
 */
export interface ContextMenuState {
  readonly point: { readonly x: number; readonly y: number };
  readonly rect: { readonly x: number; readonly y: number; readonly width: number; readonly height: number } | null;
  readonly menu: ContextMenuModel;
}

export interface BuildContextMenuInput {
  readonly selection?: ContextMenuSelection | null;
  readonly tool?: object | null;
  readonly lastCommand?: string | null;
  /**
   * The command line's command-only history, oldest first (the one log).
   *
   * The Recent Input rows are the newest-first, normalized-deduped sublist of
   * this history, capped at `CONTEXT_MENU_RECENT_LIMIT` — the same rule the
   * command-line menu applies. The repeat row falls back to the newest history
   * entry when `lastCommand` is absent.
   */
  readonly history?: readonly string[];
  readonly canFit?: boolean;
  readonly hasDocument?: boolean;
  /**
   * Whether Escape has something to cancel right now: an active tool, an armed
   * grip drag, a hot grip session or a pending prompt. The model also treats a
   * live `tool`/`gripSession` as proof on its own, so direct callers that only
   * have those two facts still get an enabled Cancel row during a command.
   */
  readonly cancelAvailable?: boolean;
  /**
   * The host's application clipboard fact when the carrier publishes it.
   * `false` disables the three paste rows with the catalog's clipboard-empty
   * sentence; `true` enables them; `undefined` (an older host or a carrier with
   * no session, which omits `cad_status.clipboard`) keeps them enabled for the
   * host to accept or refuse, never inventing a gate.
   */
  readonly clipboardHasContent?: boolean;
  /**
   * `cad_status.gripSession` — the live grip session, or `null`/absent when no
   * handle is hot.
   *
   * Present ⇒ the menu gains its leading `grip` section (the mode cycle plus the
   * five modes and the two options, with the modes this build cannot commit
   * disabled by name). Absent ⇒ the menu is exactly the documented idle menu.
   */
  readonly gripSession?: unknown;
}

/** A viewport/anchor point in CSS px. */
export interface MenuPoint {
  readonly x: number;
  readonly y: number;
}

/** A box in CSS px. */
export interface MenuSize {
  readonly width: number;
  readonly height: number;
}

export interface PlaceContextMenuInput {
  readonly anchor?: Partial<MenuPoint> | null;
  readonly size?: Partial<MenuSize> | null;
  readonly viewport?: Partial<MenuSize> | null;
  readonly margin?: number;
}

export interface MenuPlacement {
  readonly left: number;
  readonly top: number;
}

/**
 * Section ids, in rendering order. Stable: tests and CSS may key on them.
 *
 * `grip` and `capture` are contextual: `grip` appears only while a handle is hot
 * (a clicked grip owns the mode cycle), and `capture` only while a
 * draw/measurement tool holds picks (right-clicking during a command is exactly
 * where a Confirm row belongs). Neither widens the idle menu.
 */
export const CONTEXT_MENU_SECTIONS: readonly string[] = Object.freeze([
  'grip',
  'capture',
  'repeat',
  'recent',
  'clipboard',
  'selection',
  'visibility',
  'view',
  'history',
  'cancel',
]);

/** Gap kept between the menu and every window edge, in CSS px. */
export const CONTEXT_MENU_MARGIN = 8;

/** Normalize a command name the way the host does (trim + upper-case). */
function normalizeCommand(value: unknown): string {
  return String(value ?? '').trim().toUpperCase();
}

/** How many Recent Input rows the shortcut menu lists (newest first). */
export const CONTEXT_MENU_RECENT_LIMIT = 10;

/** The catalog sentence for "select objects first", shared with the router. */
export const NO_SELECTION_KEY = 'draw.error.selection_required';
/** The catalog sentence for "no recent command to repeat". */
export const NO_RECENT_KEY = 'command.menu.recent_empty';
/** The disabled reason for Cancel while nothing owns input. */
export const NO_ACTIVE_COMMAND_KEY = 'options.pending.selection.field.when_no_command_active';
/** A generic "currently unavailable" reason (no invented wording). */
export const UNAVAILABLE_KEY = 'options.pending.unavailable';

/**
 * The newest-first Recent Input list for the shortcut menu.
 *
 * Mirrors the command line's `recentCommands` rule: walk the command-only
 * history backwards, skip blank rows, compare by normalized command name so
 * `line` and `LINE` count once (keeping the newest spelling), and stop at the
 * limit. The array is never mutated.
 */
export function recentMenuCommands(
  history: readonly string[] | null | undefined,
  limit: number = CONTEXT_MENU_RECENT_LIMIT,
): string[] {
  if (!Array.isArray(history)) return [];
  const cap = Number.isFinite(limit) ? Math.max(0, Math.trunc(limit)) : CONTEXT_MENU_RECENT_LIMIT;
  if (cap === 0) return [];
  const seen = new Set<string>();
  const commands: string[] = [];
  for (let index = history.length - 1; index >= 0 && commands.length < cap; index -= 1) {
    const text = String(history[index] ?? '').trim();
    if (text === '') continue;
    const key = normalizeCommand(text);
    if (seen.has(key)) continue;
    seen.add(key);
    commands.push(text);
  }
  return commands;
}

/**
 * Build the shortcut menu model.
 *
 * `hasSelection` goes through the shared `selectionCount` rule (imported above),
 * so the menu and the command-admission rules agree on what "a selection" is.
 *
 * @param {object|null} selection    `cad_status.selection` (`{count, ...}`)
 * @param {object|null} tool         `cad_status.tool`; non-null while a tool
 *                                   captures picks
 * @param {string|null} lastCommand  the command line's newest history entry
 * @param {boolean} canFit           `cad_status.canFit`
 * @param {boolean} hasDocument      the host holds a drawing
 * @returns {{sections: Array<{id: string, items: Array<{id: string, key: string, command: string|null, enabled: boolean}>}>}}
 */
export function buildContextMenu({
  selection = null,
  tool = null,
  lastCommand = null,
  history = [],
  canFit = false,
  hasDocument = false,
  gripSession = null,
  cancelAvailable = false,
  clipboardHasContent,
}: BuildContextMenuInput = {}): ContextMenuModel {
  const hasSelection = selectionCount(selection) > 0;
  // `tool != null` is the capture fact: a tool object exists exactly while the
  // host is collecting picks for it.
  const capturing = tool != null;
  const docOpen = hasDocument === true;
  // Clipboard + destructive rows need a document, a selection and no capture;
  // the same three facts decide whether the row is enabled and which existing
  // catalog sentence its disabled title shows.
  const editable = docOpen && hasSelection && !capturing;
  const selectionPending = (hintKey: string = NO_SELECTION_KEY): string | undefined => {
    if (!docOpen) return NO_DOCUMENT_KEY;
    if (capturing) return BUSY_KEY;
    if (!hasSelection) return hintKey;
    return undefined;
  };
  // Recent Input is the command-only history's newest-first, normalized-deduped
  // sublist (same rule as the command-line menu); the repeat row falls back to
  // its first entry when a direct caller supplies no `lastCommand`.
  const recent = recentMenuCommands(history);
  const repeat = normalizeCommand(lastCommand) || normalizeCommand(recent[0] ?? '');
  const repeatPending = repeat.length > 0 ? undefined : NO_RECENT_KEY;
  // Fit needs both facts, exactly like the command-line admission rule.
  const canFitNow = docOpen && canFit === true;
  const fitPending = canFitNow ? undefined : (!docOpen ? NO_DOCUMENT_KEY : UNAVAILABLE_KEY);
  // Paste needs a document and no capture. A carrier that publishes the
  // clipboard fact also disables all three pastes with the catalog's
  // clipboard-empty sentence; an absent fact is never invented into a gate.
  const pasteEnabled = docOpen && !capturing && clipboardHasContent !== false;
  const pastePending = docOpen
    ? (capturing ? BUSY_KEY : (clipboardHasContent === false ? 'draw.error.clipboard_empty' : undefined))
    : NO_DOCUMENT_KEY;
  const isolatePending = selectionPending('draw.kind.isolateobjects.hint');
  const hidePending = selectionPending('draw.kind.hideobjects.hint');
  const unisolatePending = !docOpen ? NO_DOCUMENT_KEY : (capturing ? BUSY_KEY : undefined);
  // A hot grip leads the menu: its mode cycle is the gesture the user is in the
  // middle of. The rows come from `cad/grip-session.ts`, which reads only the
  // host's own block, so a mode this build cannot commit is a disabled row with
  // the pending sentence instead of a fake action.
  const gripRows = gripMenuRows(gripSession);
  const cancelReady = cancelAvailable === true || capturing || gripRows.length > 0;

  const sections: ContextMenuSection[] = [];
  if (gripRows.length > 0) {
    sections.push({ id: 'grip', items: gripRows.map(row => ({ ...row })) });
  }
  if (capturing) {
    // Right-click during a command: the same `CONFIRM` Enter dispatches. It is
    // only present while a capture owns the picks, so an idle menu is unchanged.
    sections.push({
      id: 'capture',
      items: [
        { id: 'capture.confirm', key: 'menu.capture.confirm', command: 'CONFIRM', enabled: true },
      ],
    });
  }
  const recentItems: ContextMenuItem[] = recent.length > 0
    ? recent.map((command, index) => ({
        id: `recent.${index}`,
        // A command token is machine text, not a catalog sentence; the label
        // carries it verbatim while the key stays resolvable in both catalogs.
        key: 'command.menu.recent_commands',
        label: command,
        command,
        enabled: true,
      }))
    : [{
        id: 'recent.empty',
        key: NO_RECENT_KEY,
        command: null,
        enabled: false,
        pendingKey: NO_RECENT_KEY,
      }];
  sections.push(
      {
        id: 'repeat',
        items: [
          {
            id: 'repeat.last',
            key: 'menu.repeat',
            // The command is carried even when disabled, so the overlay can show
            // *what* would repeat; a disabled item never dispatches it.
            command: repeat || null,
            enabled: repeat.length > 0,
            ...(repeatPending ? { pendingKey: repeatPending } : {}),
          },
        ],
      },
      {
        id: 'recent',
        items: recentItems,
      },
      {
        id: 'clipboard',
        items: [
          { id: 'clipboard.cut', key: 'menu.clipboard.cut', command: 'CUTCLIP', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          // The base-point variants sit directly beside their plain sibling: same
          // selection requirement, but the extra base-point pick is what makes the
          // following paste land relative to that point. The menu only states the
          // choice — `COPYBASE` is a read-only capture, `CUTBASE` deletes after the
          // pick, and whether either is admitted in the current mode is the
          // router's decision, never a local gate invented here.
          { id: 'clipboard.cutbase', key: 'menu.clipboard.cutbase', command: 'CUTBASE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'clipboard.copy', key: 'menu.clipboard.copy', command: 'COPYCLIP', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'clipboard.copybase', key: 'menu.clipboard.copybase', command: 'COPYBASE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          // `PASTECLIP` asks for an insertion point; `PASTEORIG` is the explicit
          // "put it back where it came from" path and takes no pick. `PASTEBLOCK`
          // is the third paste: one insertion point, and the host makes a new
          // auto-named block plus a reference there (the clipboard is kept, so it
          // can be pasted again). All three share the document/capture gate and,
          // when the carrier publishes it, the clipboard-empty gate.
          { id: 'clipboard.paste', key: 'menu.clipboard.paste', command: 'PASTECLIP', enabled: pasteEnabled, ...(pasteEnabled ? {} : { pendingKey: pastePending }) },
          { id: 'clipboard.pasteorig', key: 'menu.clipboard.pasteorig', command: 'PASTEORIG', enabled: pasteEnabled, ...(pasteEnabled ? {} : { pendingKey: pastePending }) },
          { id: 'clipboard.pasteblock', key: 'menu.clipboard.pasteblock', command: 'PASTEBLOCK', enabled: pasteEnabled, ...(pasteEnabled ? {} : { pendingKey: pastePending }) },
        ],
      },
      {
        id: 'selection',
        items: [
          { id: 'selection.all', key: 'menu.selection.all', command: 'SELECTALL', enabled: true },
          // SELECTSIMILAR (AutoCAD 2026) grows the current selection by geometry
          // type. It needs at least one selected object to be the source, and a
          // capturing tool must never be overridden (`editable` covers both).
          { id: 'selection.similar', key: 'menu.selection.similar', command: 'SELECTSIMILAR', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          // Quick Select is the chrome-local dialog selector: a bare QSELECT opens
          // the dialog, never a structured host query.
          { id: 'selection.quickselect', key: 'menu.selection.quickselect', command: 'QSELECT', enabled: true },
          // Selection-driven modify tools: the host starts its draw tool from the
          // current selection (the same commands the Modify ribbon panel runs).
          { id: 'selection.move', key: 'draw.kind.move', command: 'MOVE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'selection.copy', key: 'draw.kind.copy', command: 'COPY', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'selection.rotate', key: 'draw.kind.rotate', command: 'ROTATE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'selection.scale', key: 'draw.kind.scale', command: 'SCALE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          { id: 'selection.erase', key: 'menu.selection.erase', command: 'ERASE', enabled: editable, ...(editable ? {} : { pendingKey: selectionPending() }) },
          // Two chrome-local selectors, like the command line's own intercept:
          // the run path resolves PROPERTIES to the docked palette and
          // QUICKPROPERTIES to the compact Quick Properties palette, never to the
          // router.
          { id: 'selection.properties', key: 'menu.selection.properties', command: 'PROPERTIES', enabled: true },
          { id: 'selection.quickproperties', key: 'draw.kind.quickproperties', command: 'QUICKPROPERTIES', enabled: true },
        ],
      },
      {
        id: 'visibility',
        items: [
          // Session visibility edits: isolate/hide read the current selection
          // and are blocked while a capture owns the picks; Unhide All needs no
          // selection and is only refused without a document or during a capture.
          { id: 'visibility.isolate', key: 'draw.kind.isolateobjects', command: 'ISOLATEOBJECTS', enabled: isolatePending === undefined, ...(isolatePending ? { pendingKey: isolatePending } : {}) },
          { id: 'visibility.hide', key: 'draw.kind.hideobjects', command: 'HIDEOBJECTS', enabled: hidePending === undefined, ...(hidePending ? { pendingKey: hidePending } : {}) },
          { id: 'visibility.unisolate', key: 'draw.kind.unisolateobjects', command: 'UNISOLATEOBJECTS', enabled: unisolatePending === undefined, ...(unisolatePending ? { pendingKey: unisolatePending } : {}) },
        ],
      },
      {
        id: 'view',
        items: [
          { id: 'view.fit', key: 'menu.view.fit', command: 'FIT', enabled: canFitNow, ...(canFitNow ? {} : { pendingKey: fitPending }) },
          { id: 'view.pan', key: 'menu.view.pan', command: 'PAN', enabled: true },
        ],
      },
      {
        id: 'history',
        items: [
          { id: 'edit.undo', key: 'menu.edit.undo', command: 'UNDO', enabled: true },
          { id: 'edit.redo', key: 'menu.edit.redo', command: 'REDO', enabled: true },
        ],
      },
      {
        id: 'cancel',
        items: [
          // The same `CANCEL` selector Escape sends; enabled only while a tool,
          // an armed grip drag, a hot grip session or a pending prompt owns input.
          { id: 'cancel.command', key: 'tool.cancel', command: 'CANCEL', enabled: cancelReady, ...(cancelReady ? {} : { pendingKey: NO_ACTIVE_COMMAND_KEY }) },
        ],
      },
  );
  return { sections, ariaLabelKey: 'options.pending.user.field.shortcut_menus' };
}

/** Every item of the menu, section after section (the overlay's flat order). */
export function menuItems(menu: ContextMenuModel | null | undefined): ContextMenuItem[] {
  const sections = Array.isArray(menu?.sections) ? menu.sections : [];
  return sections.flatMap(section => (Array.isArray(section?.items) ? section.items : []));
}

/**
 * The one thing the navigation helpers read from a row.
 *
 * Declared structurally (not as `ContextMenuItem`) so every vertical menu in the
 * shell — the shortcut menu and the collapsed ribbon's menu bar — shares one
 * "move over enabled rows" rule instead of re-implementing it.
 */
export interface MenuNavigable {
  readonly enabled: boolean;
}

/**
 * The next **enabled** item in `direction` (+1/-1), wrapping at both ends.
 *
 * `from < 0` means "nothing active yet": Down starts at the first enabled item
 * and Up at the last. Disabled items are skipped, never focused, so the arrow
 * keys can only land on something the user can actually run. `-1` means no
 * enabled item exists at all.
 */
export function nextEnabledIndex(
  items: readonly MenuNavigable[] | null | undefined,
  from: number,
  direction: number,
): number {
  const list = Array.isArray(items) ? items : [];
  const count = list.length;
  if (!count || !direction) return -1;
  const step = direction > 0 ? 1 : -1;
  let index = Number.isInteger(from) ? from : -1;
  for (let attempt = 0; attempt < count; attempt += 1) {
    index = index < 0
      ? (step > 0 ? 0 : count - 1)
      : ((index + step) % count + count) % count;
    if (list[index]?.enabled === true) return index;
  }
  return -1;
}

/** Home/End: the first (`'first'`) or last (`'last'`) enabled item, or `-1`. */
export function edgeEnabledIndex(
  items: readonly MenuNavigable[] | null | undefined,
  edge: 'first' | 'last',
): number {
  return nextEnabledIndex(items, -1, edge === 'last' ? -1 : 1);
}

function clamp(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.min(Math.max(value, min), Math.max(min, max));
}

/**
 * Where to paint the menu for an anchor point, in viewport CSS px.
 *
 * The menu opens down-right of the press. If that would cross the window's
 * right/bottom edge it **flips** to the other side of the point (a menu that
 * would otherwise cover the cursor), and the result is clamped so it always
 * stays fully inside the window with `margin` to spare. A menu larger than the
 * window is pinned to the top/left margin and scrolls internally instead.
 */
export function placeContextMenu({
  anchor,
  size,
  viewport,
  margin = CONTEXT_MENU_MARGIN,
}: PlaceContextMenuInput = {}): MenuPlacement {
  const width = Math.max(0, Number(size?.width) || 0);
  const height = Math.max(0, Number(size?.height) || 0);
  const viewportWidth = Math.max(0, Number(viewport?.width) || 0);
  const viewportHeight = Math.max(0, Number(viewport?.height) || 0);
  const anchorX = Number(anchor?.x);
  const anchorY = Number(anchor?.y);
  const maxLeft = Math.max(margin, viewportWidth - margin - width);
  const maxTop = Math.max(margin, viewportHeight - margin - height);
  const preferredLeft = anchorX + width > viewportWidth - margin ? anchorX - width : anchorX;
  const preferredTop = anchorY + height > viewportHeight - margin ? anchorY - height : anchorY;
  return {
    left: Math.round(clamp(preferredLeft, margin, maxLeft)),
    top: Math.round(clamp(preferredTop, margin, maxTop)),
  };
}
