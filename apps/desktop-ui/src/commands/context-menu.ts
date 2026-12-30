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
//     `CONFIRM` command Enter sends through the shared command funnel. Cancel is
//     still owned by Escape; no second cancel path is mirrored here.
//
// Everything here is DOM-free and deterministic (no clock, no randomness), so
// the menu contract is testable with plain Node.
import { selectionCount } from '../cad/selection-wire.ts';
import { gripMenuRows } from '../cad/grip-session.ts';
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
  readonly canFit?: boolean;
  readonly hasDocument?: boolean;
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
  'clipboard',
  'selection',
  'view',
  'history',
]);

/** Gap kept between the menu and every window edge, in CSS px. */
export const CONTEXT_MENU_MARGIN = 8;

/** Normalize a command name the way the host does (trim + upper-case). */
function normalizeCommand(value: unknown): string {
  return String(value ?? '').trim().toUpperCase();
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
  canFit = false,
  hasDocument = false,
  gripSession = null,
}: BuildContextMenuInput = {}): ContextMenuModel {
  const hasSelection = selectionCount(selection) > 0;
  // `tool != null` is the capture fact: a tool object exists exactly while the
  // host is collecting picks for it.
  const capturing = tool != null;
  // Clipboard + destructive actions are blocked by a capture; they stay visible.
  const editable = hasSelection && !capturing;
  const repeat = normalizeCommand(lastCommand);
  // Fit needs both facts, exactly like the command-line admission rule.
  const canFitNow = hasDocument === true && canFit === true;

  const sections: ContextMenuSection[] = [];
  // A hot grip leads the menu: its mode cycle is the gesture the user is in the
  // middle of. The rows come from `cad/grip-session.ts`, which reads only the
  // host's own block, so a mode this build cannot commit is a disabled row with
  // the pending sentence instead of a fake action.
  const gripRows = gripMenuRows(gripSession);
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
          },
        ],
      },
      {
        id: 'clipboard',
        items: [
          { id: 'clipboard.cut', key: 'menu.clipboard.cut', command: 'CUTCLIP', enabled: editable },
          // The base-point variants sit directly beside their plain sibling: same
          // selection requirement, but the extra base-point pick is what makes the
          // following paste land relative to that point. The menu only states the
          // choice — `COPYBASE` is a read-only capture, `CUTBASE` deletes after the
          // pick, and whether either is admitted in the current mode is the
          // router's decision, never a local gate invented here.
          { id: 'clipboard.cutbase', key: 'menu.clipboard.cutbase', command: 'CUTBASE', enabled: editable },
          { id: 'clipboard.copy', key: 'menu.clipboard.copy', command: 'COPYCLIP', enabled: editable },
          { id: 'clipboard.copybase', key: 'menu.clipboard.copybase', command: 'COPYBASE', enabled: editable },
          // `PASTECLIP` asks for an insertion point; `PASTEORIG` is the explicit
          // "put it back where it came from" path and takes no pick. `PASTEBLOCK`
          // is the third paste: one insertion point, and the host makes a new
          // auto-named block plus a reference there (the clipboard is kept, so it
          // can be pasted again). None is gated on the clipboard's length — the
          // chrome has no such fact, and a locally invented gate would hide a
          // paste the host can run.
          { id: 'clipboard.paste', key: 'menu.clipboard.paste', command: 'PASTECLIP', enabled: !capturing },
          { id: 'clipboard.pasteorig', key: 'menu.clipboard.pasteorig', command: 'PASTEORIG', enabled: !capturing },
          { id: 'clipboard.pasteblock', key: 'menu.clipboard.pasteblock', command: 'PASTEBLOCK', enabled: !capturing },
        ],
      },
      {
        id: 'selection',
        items: [
          { id: 'selection.all', key: 'menu.selection.all', command: 'SELECTALL', enabled: true },
          // SELECTSIMILAR (AutoCAD 2026) grows the current selection by geometry
          // type. It needs at least one selected object to be the source, and a
          // capturing tool must never be overridden (`editable` covers both).
          { id: 'selection.similar', key: 'menu.selection.similar', command: 'SELECTSIMILAR', enabled: editable },
          // Quick Select is the chrome-local dialog selector: a bare QSELECT opens
          // the dialog, never a structured host query.
          { id: 'selection.quickselect', key: 'menu.selection.quickselect', command: 'QSELECT', enabled: true },
          // Selection-driven modify tools: the host starts its draw tool from the
          // current selection (the same commands the Modify ribbon panel runs).
          { id: 'selection.move', key: 'draw.kind.move', command: 'MOVE', enabled: editable },
          { id: 'selection.copy', key: 'draw.kind.copy', command: 'COPY', enabled: editable },
          { id: 'selection.rotate', key: 'draw.kind.rotate', command: 'ROTATE', enabled: editable },
          { id: 'selection.scale', key: 'draw.kind.scale', command: 'SCALE', enabled: editable },
          { id: 'selection.erase', key: 'menu.selection.erase', command: 'ERASE', enabled: editable },
          // A chrome-local selector, like the command line's own intercept: the
          // run path resolves it to the floating palette, never to the router.
          { id: 'selection.properties', key: 'menu.selection.properties', command: 'PROPERTIES', enabled: true },
        ],
      },
      {
        id: 'view',
        items: [
          { id: 'view.fit', key: 'menu.view.fit', command: 'FIT', enabled: canFitNow },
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
  );
  return { sections };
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
