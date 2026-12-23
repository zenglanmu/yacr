// The Components panel's command and list helpers.
//
// The panel wires the block actions to the ordinary typed selectors:
// `INSERT <name>` starts the insertion capture with the block name supplied up
// front (one click then places it), `BLOCK <name>` starts the definition
// capture from the current selection, `MAKEUNIQUE` clones the selected
// component instance's definition, `REPLACECOMPONENT <name>` retargets the
// selected component instance(s) to that block definition (keeping their
// transform and attributes), and `EXPLODE` decomposes the selected component
// instance(s) one level into their member entities. The command layer owns
// every semantic refusal (unknown block, empty selection, non-component
// selection, duplicate name, …).
//
// The search box below only filters the chrome's list of the drawing's real
// block definitions; it never writes the drawing. The rendered list keeps the
// established 12-row cap while the counts report what the status really holds.
import type { CadBlockStatus } from '../../cad/cad-status-drawing.ts';

/** The most component rows the tray renders at once (the existing cap). */
export const COMPONENT_LIST_LIMIT = 12;

/** Trim a user/block name to the one-line form the typed grammar accepts. */
function commandName(name: unknown): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (trimmed === '' || trimmed.includes('\n') || trimmed.includes('\r')) return null;
  return trimmed;
}

/** `INSERT <block>` for a listed block definition, or `null` when unnamed. */
export function componentInsertCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `INSERT ${trimmed}`;
}

export interface ComponentRowInsertAvailability {
  /** Whether the shared admission gate currently admits `INSERT`. */
  readonly insertCommandAvailable: boolean;
  /** Whether the drawing is loading or importing; no row command is sent then. */
  readonly loading?: boolean;
}

/**
 * `INSERT <block>` for one rendered component row (the row double-click,
 * Enter/Space and the row's Insert button all use this one selector). An
 * unnamed row, a row whose `INSERT` command is not admitted, or any row while
 * the drawing is loading returns `null`, so the callers stay a no-op. The
 * command layer still owns every semantic refusal (unknown block, missing
 * document, …).
 */
export function componentRowInsertCommand(
  name: unknown,
  availability: ComponentRowInsertAvailability,
): string | null {
  if (
    availability?.insertCommandAvailable !== true ||
    availability?.loading === true
  ) {
    return null;
  }
  return componentInsertCommand(name);
}

/** `BLOCK <name>` for the "create from selection" action, or `null` when blank. */
export function componentDefineCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `BLOCK ${trimmed}`;
}

/**
 * `REPLACECOMPONENT <name>` for the "Replace selected" action, or `null` when
 * the name cannot be sent.
 *
 * The host replaces the selected component instance(s) with the named block
 * definition and keeps their transform and attributes. This is **not** the
 * full-drawing replace-every-reference-by-block-name command, has no external
 * file picker and no block gallery; empty selection, non-component selection
 * and unknown block names stay the host's named refusals. The name uses the
 * same one-line trim rule as `INSERT`/`BLOCK`.
 */
export function componentReplaceCommand(name: unknown): string | null {
  const trimmed = commandName(name);
  return trimmed === null ? null : `REPLACECOMPONENT ${trimmed}`;
}

/**
 * `MAKEUNIQUE` for the "make unique" action.
 *
 * The command reads the current selection: it clones the one selected INSERT's
 * block definition and retargets only that instance. Multi-selection and nested
 * (block-member) editing are not modelled, so the panel always dispatches the
 * bare selector and lets the command layer refuse by name.
 */
export function componentMakeUniqueCommand(): string {
  return 'MAKEUNIQUE';
}

/**
 * `EXPLODE` for the "explode" action.
 *
 * The command decomposes the current selection one level: a block reference
 * (INSERT) becomes its direct member entities with the placement baked in,
 * while nested references stay references. Multi-selection and non-decomposable
 * selections are the command layer's named refusals, so the panel dispatches
 * the bare selector and never invents a member list. `X` is only an alias of
 * this same selector; the panel sends the canonical name.
 */
export function componentExplodeCommand(): string {
  return 'EXPLODE';
}

/** Trim and case-fold the search box; `null` means the query is blank. */
function componentSearchNeedle(query: unknown): string | null {
  if (typeof query !== 'string') return null;
  const trimmed = query.trim();
  return trimmed === '' ? null : trimmed.toLowerCase();
}

/**
 * Whether a block name contains the search text. A blank query matches every
 * row (including an unnamed definition); a non-blank query never matches an
 * unnamed definition because it has no text to search.
 */
export function componentNameMatches(name: unknown, query: unknown): boolean {
  const needle = componentSearchNeedle(query);
  if (needle === null) return true;
  if (typeof name !== 'string') return false;
  return name.toLowerCase().includes(needle);
}

export interface ComponentPanelListing {
  /** The rows to render (at most `COMPONENT_LIST_LIMIT`). */
  readonly rows: readonly CadBlockStatus[];
  /** Every block definition the status reported. */
  readonly total: number;
  /** Every block definition matching the search text. */
  readonly matched: number;
  /** Whether `matched` exceeds the rendered rows. */
  readonly truncated: boolean;
}

/**
 * Filter the real block list for the search box and cap the rendered rows at
 * 12. The search runs over the whole status list so a definition past the first
 * 12 rows is still reachable; `matched` and `truncated` say what is hidden.
 */
export function componentPanelRows(
  blocks: readonly CadBlockStatus[] | null | undefined,
  query: unknown,
): ComponentPanelListing {
  const list = blocks ?? [];
  const matchedRows = list.filter(block => componentNameMatches(block?.name, query));
  const rows = matchedRows.slice(0, COMPONENT_LIST_LIMIT);
  return {
    rows,
    total: list.length,
    matched: matchedRows.length,
    truncated: matchedRows.length > rows.length,
  };
}

/** One neutral preview letter for a named block; blank for an unnamed row. */
export function componentMonogram(name: unknown): string {
  if (typeof name !== 'string') return '';
  const trimmed = name.trim();
  if (trimmed === '') return '';
  const first = Array.from(trimmed)[0];
  return first === undefined ? '' : first.toUpperCase();
}

export interface ComponentActionAvailability {
  readonly insertCommandAvailable: boolean;
  readonly defineCommandAvailable: boolean;
  readonly makeUniqueCommandAvailable: boolean;
  readonly replaceCommandAvailable: boolean;
  readonly explodeCommandAvailable: boolean;
  readonly selected: number;
  readonly hasName: boolean;
}

export interface ComponentActionGates {
  readonly canInsert: boolean;
  readonly canCreate: boolean;
  readonly canMakeUnique: boolean;
  readonly canReplace: boolean;
  readonly canExplode: boolean;
}

/**
 * Local gating for the five component actions. Insert needs only the command;
 * Make unique, Replace selected and Explode act on the current selection;
 * Create from selection additionally needs a sendable name. The command layer
 * still owns every semantic refusal (a selected non-component, a
 * non-decomposable selection, a duplicate name, …).
 */
export function componentActionGates(input: ComponentActionAvailability): ComponentActionGates {
  const hasSelection = Number.isSafeInteger(input.selected) && input.selected > 0;
  return {
    canInsert: input.insertCommandAvailable === true,
    canCreate: input.defineCommandAvailable === true && input.hasName === true && hasSelection,
    canMakeUnique: input.makeUniqueCommandAvailable === true && hasSelection,
    canReplace: input.replaceCommandAvailable === true && hasSelection,
    canExplode: input.explodeCommandAvailable === true && hasSelection,
  };
}

/** The keys a focused component row uses to move focus between the painted rows. */
export const COMPONENT_ROW_NAVIGATION_KEYS = Object.freeze([
  'ArrowUp',
  'ArrowDown',
  'Home',
  'End',
] as const);

/** One handled component-row focus navigation key. */
export type ComponentRowNavigationKey = (typeof COMPONENT_ROW_NAVIGATION_KEYS)[number];

/** Whether a key moves focus between component rows (never activation). */
export function isComponentRowNavigationKey(key: string): key is ComponentRowNavigationKey {
  return (COMPONENT_ROW_NAVIGATION_KEYS as readonly string[]).includes(key);
}

/** The held modifiers on a component-row key event: any modifier keeps it inert. */
export interface ComponentRowKeyModifiers {
  readonly ctrl: boolean;
  readonly alt: boolean;
  readonly meta: boolean;
  readonly shift: boolean;
}

/** The outcome of one component-row focus key: handled and where focus goes. */
export interface ComponentRowNavigation {
  /** `false` for an unhandled key or an IME/modifier event. */
  readonly handled: boolean;
  /** The rendered row position to focus, or `null` when focus stays put. */
  readonly target: number | null;
}

/**
 * Move focus between the currently rendered component list rows.
 *
 * `rows` holds the render positions (`data-component-row`) of the currently
 * rendered focusable rows in list order; the caller reads them from the DOM at
 * key time, so search filtering and rows whose insert is unavailable are
 * already reflected. Arrow Up/Down move one focusable row and clamp at the
 * ends, Home/End go to the first/last focusable row; focus never wraps. An
 * unknown current row, an empty list, a single row or an edge already at the
 * target stays put (`target: null`). Enter and Space are not navigation keys,
 * so row activation stays on its existing path; IME composition and any
 * modifier leave the key to the browser (`handled: false`).
 */
export function componentsRowNavigation(
  rows: readonly number[],
  current: number,
  key: string,
  composing: boolean,
  modifiers: ComponentRowKeyModifiers,
): ComponentRowNavigation {
  if (!isComponentRowNavigationKey(key)) return { handled: false, target: null };
  if (composing) return { handled: false, target: null };
  if (modifiers.ctrl || modifiers.alt || modifiers.meta || modifiers.shift) {
    return { handled: false, target: null };
  }
  const count = rows.length;
  const index = rows.indexOf(current);
  if (count === 0 || index < 0) return { handled: true, target: null };
  let next = index;
  if (key === 'ArrowUp') {
    if (index > 0) next = index - 1;
  } else if (key === 'ArrowDown') {
    if (index + 1 < count) next = index + 1;
  } else if (key === 'Home') {
    next = 0;
  } else if (key === 'End') {
    next = count - 1;
  }
  return { handled: true, target: next === index ? null : rows[next] };
}
