// The concept Default Tray's panel visibility, session order and floating
// panels (chrome-local).
//
// The reference lets the user hide a panel from its header "x" or by unchecking
// it in the panel-list menu opened from a tray/panel title bar, restore it from
// the same menu, drag a panel header to reorder the tray, and drag a panel
// header out of the tray to open it as a separate floating window. This store
// is the one source for all four behaviours:
//
//   * `hidden`  — panel ids hidden from the tray, in hide order;
//   * `order`   — the session-only panel order (the default is `CONCEPT_TRAY`);
//   * `floating`— panel ids currently rendered in their own floating window, in
//                 stacking order (the last one paints on top);
//   * `positions` — remembered viewport positions for floating windows.
//
// Floating is a presentation state, not a visibility state: a floating panel
// still counts as visible in the panel-list menu and Manage Trays, and sits in
// its original `order` slot while away. Hiding a panel (from the floating
// window's close control, the panel menu or Manage Trays) closes its floating
// window and drops its remembered position; showing it again returns it to its
// order slot in the default tray. Docking a floating panel removes it from
// `floating` and leaves it visible in the default tray.
//
// Everything here is session-only chrome state: it never touches the document,
// never persists, and a reload/Reset Workspace restores the default order with
// no floating windows. A small external store (`subscribe` + an immutable
// snapshot) lets `ConceptTray`, `ConceptFloatingTrays` and `ManageTraysDialog`
// read it through `useSyncExternalStore`. Every transition is a pure state
// transition over frozen values, which is what the Node tests
// exercise without a DOM.
import { CONCEPT_TRAY } from './tray.ts';
import type { TrayPanel } from '../ui/slots.ts';

/** Where a floating panel window sits, in viewport pixels. */
export interface ConceptTrayFloatingPosition {
  readonly x: number;
  readonly y: number;
}

/** Which side of the target panel a dragged header will land on. */
export type ConceptTrayDropPosition = 'before' | 'after';

/** The observable value: session tray state, frozen until something changes. */
export interface ConceptTrayLayoutSnapshot {
  /** Panel ids hidden from the tray, in hide order. */
  readonly hidden: readonly string[];
  /** All known panel ids, in the current default-tray order. */
  readonly order: readonly string[];
  /** Panel ids shown in their own floating window, bottom to top. */
  readonly floating: readonly string[];
  /** Remembered floating-window positions by panel id. */
  readonly positions: Readonly<Record<string, ConceptTrayFloatingPosition>>;
}

const DEFAULT_ORDER: readonly string[] = Object.freeze(
  CONCEPT_TRAY.map(panel => panel.id),
) as readonly string[];

const INITIAL: ConceptTrayLayoutSnapshot = Object.freeze({
  hidden: Object.freeze([]) as readonly string[],
  order: DEFAULT_ORDER,
  floating: Object.freeze([]) as readonly string[],
  positions: Object.freeze({}) as Readonly<Record<string, ConceptTrayFloatingPosition>>,
});

let snapshot: ConceptTrayLayoutSnapshot = INITIAL;
const LISTENERS = new Set<() => void>();

function freezePositions(
  positions: Readonly<Record<string, ConceptTrayFloatingPosition>>,
): Readonly<Record<string, ConceptTrayFloatingPosition>> {
  const next: Record<string, ConceptTrayFloatingPosition> = {};
  for (const [id, position] of Object.entries(positions)) {
    next[id] = Object.freeze({ x: position.x, y: position.y });
  }
  return Object.freeze(next);
}

function publish(next: Partial<ConceptTrayLayoutSnapshot>): void {
  snapshot = Object.freeze({
    hidden: Object.freeze([...(next.hidden ?? snapshot.hidden)]) as readonly string[],
    order: Object.freeze([...(next.order ?? snapshot.order)]) as readonly string[],
    floating: Object.freeze([...(next.floating ?? snapshot.floating)]) as readonly string[],
    positions: freezePositions(next.positions ?? snapshot.positions),
  });
  for (const listener of [...LISTENERS]) listener();
}

function known(id: string): boolean {
  return typeof id === 'string' && snapshot.order.includes(id);
}

/** A finite, non-negative viewport position; invalid input is dropped. */
function sanitizePosition(
  position: ConceptTrayFloatingPosition | null | undefined,
): ConceptTrayFloatingPosition | null {
  if (position === undefined || position === null || typeof position !== 'object') return null;
  const { x, y } = position;
  if (typeof x !== 'number' || typeof y !== 'number' || !Number.isFinite(x) || !Number.isFinite(y)) {
    return null;
  }
  return Object.freeze({ x: Math.max(0, x), y: Math.max(0, y) });
}

/** The current store value (referentially stable until something changes). */
export function conceptTrayLayoutSnapshot(): ConceptTrayLayoutSnapshot {
  return snapshot;
}

/** Subscribe to store changes; returns the unsubscribe function. */
export function subscribeConceptTrayLayout(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** The default tray's panel ids, in the current session order. */
export function conceptTrayPanelIds(): readonly string[] {
  return snapshot.order;
}

/** Whether a panel is currently shown (in the tray or floating). Default: visible. */
export function isConceptTrayPanelVisible(id: string): boolean {
  if (typeof id !== 'string' || id.trim() === '') return false;
  return !snapshot.hidden.includes(id);
}

/** Show or hide one panel; a repeated write keeps the snapshot stable. */
export function setConceptTrayPanelVisible(id: string, visible: boolean): void {
  if (typeof id !== 'string' || id.trim() === '') return;
  const hidden = snapshot.hidden.includes(id);
  if (visible) {
    if (!hidden) return;
    publish({ hidden: snapshot.hidden.filter(entry => entry !== id) });
    return;
  }
  if (hidden) return;
  // Hiding also closes a floating window for this panel and forgets its
  // position; showing it again puts it back in its default-tray order slot.
  const floating = snapshot.floating.filter(entry => entry !== id);
  const positions = { ...snapshot.positions };
  delete positions[id];
  publish({ hidden: [...snapshot.hidden, id], floating, positions });
}

/** The panel header's "x": hide the panel (restore it from the menu). */
export function hideConceptTrayPanel(id: string): void {
  setConceptTrayPanelVisible(id, false);
}

/** Flip one panel's visibility (the panel-list menu row). */
export function toggleConceptTrayPanel(id: string): void {
  setConceptTrayPanelVisible(id, !isConceptTrayPanelVisible(id));
}

/** Show every panel again, restore default order, close floating windows. */
export function resetConceptTrayPanels(): void {
  const orderIsDefault = snapshot.order.length === DEFAULT_ORDER.length
    && snapshot.order.every((id, index) => id === DEFAULT_ORDER[index]);
  if (
    snapshot.hidden.length === 0
    && snapshot.floating.length === 0
    && orderIsDefault
    && Object.keys(snapshot.positions).length === 0
  ) {
    return;
  }
  snapshot = INITIAL;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Move one panel before/after another in the session order.
 *
 * Unknown ids (anything not in the current order) and a no-op landing keep the
 * snapshot identity and return `false`.
 */
export function reorderConceptTrayPanel(
  dragId: string,
  targetId: string,
  position: ConceptTrayDropPosition = 'before',
): boolean {
  if (typeof dragId !== 'string' || typeof targetId !== 'string') return false;
  if (dragId === targetId) return false;
  if (!known(dragId) || !known(targetId)) return false;
  const without = snapshot.order.filter(id => id !== dragId);
  const targetIndex = without.indexOf(targetId);
  if (targetIndex < 0) return false;
  const insertAt = position === 'after' ? targetIndex + 1 : targetIndex;
  const next = [...without.slice(0, insertAt), dragId, ...without.slice(insertAt)];
  if (next.every((id, index) => id === snapshot.order[index])) return false;
  publish({ order: next });
  return true;
}

/**
 * Move one panel up/down by `offset` slots (the keyboard reorder path).
 * Clamps at the ends; unknown ids and no-op moves keep the snapshot identity.
 */
export function moveConceptTrayPanel(id: string, offset: number): boolean {
  if (typeof id !== 'string' || !Number.isInteger(offset) || offset === 0) return false;
  const index = snapshot.order.indexOf(id);
  if (index < 0) return false;
  const nextIndex = Math.min(snapshot.order.length - 1, Math.max(0, index + offset));
  if (nextIndex === index) return false;
  const next = [...snapshot.order];
  next.splice(index, 1);
  next.splice(nextIndex, 0, id);
  publish({ order: next });
  return true;
}

/** The ids currently rendered as floating windows, bottom to top. */
export function floatingConceptTrayPanelIds(): readonly string[] {
  return snapshot.floating;
}

/** Whether one panel currently has its own floating window. */
export function isConceptTrayPanelFloating(id: string): boolean {
  if (typeof id !== 'string' || id.trim() === '') return false;
  return snapshot.floating.includes(id);
}

/** A floating panel's remembered position, or `null` when none is stored. */
export function floatingConceptTrayPanelPosition(
  id: string,
): ConceptTrayFloatingPosition | null {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return null;
  return snapshot.positions[id] ?? null;
}

/**
 * Open a panel in its own floating window, keeping its default-tray order slot.
 * A hidden panel or an unknown id is ignored. An already-floating panel only
 * updates its position when one is supplied.
 */
export function floatConceptTrayPanel(
  id: string,
  position?: ConceptTrayFloatingPosition,
): void {
  if (!known(id)) return;
  if (snapshot.hidden.includes(id)) return;
  const sanitized = sanitizePosition(position);
  if (snapshot.floating.includes(id)) {
    if (sanitized === null) return;
    const current = snapshot.positions[id];
    if (current && current.x === sanitized.x && current.y === sanitized.y) return;
    publish({ positions: { ...snapshot.positions, [id]: sanitized } });
    return;
  }
  const positions = { ...snapshot.positions };
  if (sanitized !== null) positions[id] = sanitized;
  publish({ floating: [...snapshot.floating, id], positions });
}

/**
 * Close a floating window and return its panel to the default tray (keeping it
 * visible in its order slot). A panel that is not floating is a no-op.
 */
export function dockConceptTrayPanel(id: string): boolean {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return false;
  const positions = { ...snapshot.positions };
  delete positions[id];
  publish({
    floating: snapshot.floating.filter(entry => entry !== id),
    positions,
  });
  return true;
}

/**
 * The floating window's "x": hide the panel for real and close its window.
 * Restoring it from the panel menu / Manage Trays puts it back in the tray.
 */
export function closeConceptTrayFloatingPanel(id: string): void {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return;
  setConceptTrayPanelVisible(id, false);
}

/** Set a floating panel's viewport position; non-floating/invalid input is ignored. */
export function setConceptTrayFloatingPanelPosition(
  id: string,
  position: ConceptTrayFloatingPosition,
): boolean {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return false;
  const sanitized = sanitizePosition(position);
  if (sanitized === null) return false;
  const current = snapshot.positions[id];
  if (current && current.x === sanitized.x && current.y === sanitized.y) return false;
  publish({ positions: { ...snapshot.positions, [id]: sanitized } });
  return true;
}

/** Bring one floating window to the top of the floating stack. */
export function raiseConceptTrayFloatingPanel(id: string): boolean {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return false;
  if (snapshot.floating[snapshot.floating.length - 1] === id) return false;
  publish({ floating: [...snapshot.floating.filter(entry => entry !== id), id] });
  return true;
}

/** Put `panels` in the current session order; unknown panels follow in place. */
function orderPanels<T extends { readonly id: string }>(panels: readonly T[]): T[] {
  const rank = new Map<string, number>();
  snapshot.order.forEach((id, index) => { rank.set(id, index); });
  return panels
    .map((panel, index) => ({ panel, index }))
    .sort((a, b) => {
      const ra = rank.get(a.panel.id);
      const rb = rank.get(b.panel.id);
      if (ra === undefined && rb === undefined) return a.index - b.index;
      if (ra === undefined) return 1;
      if (rb === undefined) return -1;
      return ra - rb;
    })
    .map(entry => entry.panel);
}

/**
 * The panels a tray should render: the given list in session order, minus the
 * hidden ids and the panels currently open as floating windows. Keeps the
 * identity of each panel entry.
 */
export function visibleConceptTrayPanels<T extends { readonly id: string }>(
  panels: readonly T[],
  hidden: readonly string[] = snapshot.hidden,
): T[] {
  const hiddenSet = new Set(hidden);
  const floatingSet = new Set(snapshot.floating);
  return orderPanels(panels).filter(panel =>
    !hiddenSet.has(panel.id) && !floatingSet.has(panel.id));
}

/** One row of the panel-visibility menu (all panels, checked when visible). */
export interface ConceptTrayMenuRow {
  readonly id: string;
  readonly titleKey: string;
  /** A plugin's literal title, when the panel carries one. */
  readonly title?: string;
  /** A floating panel still counts as visible (its window is open). */
  readonly visible: boolean;
  /** Whether the panel is open as a floating window right now. */
  readonly floating: boolean;
}

/**
 * The panel-list menu rows for a tray's panels: every panel in the session
 * order, with its current visibility. A floating panel stays checked because it
 * is still shown; a hidden panel is never dropped from the menu, which is how
 * it is restored.
 */
export function conceptTrayMenuRows(
  panels: readonly Pick<TrayPanel, 'id' | 'titleKey' | 'title'>[],
  hidden: readonly string[] = snapshot.hidden,
): ConceptTrayMenuRow[] {
  const hiddenSet = new Set(hidden);
  const floatingSet = new Set(snapshot.floating);
  return orderPanels(panels).map(panel => {
    const visible = !hiddenSet.has(panel.id);
    const floating = floatingSet.has(panel.id);
    if (panel.title === undefined) {
      return { id: panel.id, titleKey: panel.titleKey, visible, floating };
    }
    return { id: panel.id, titleKey: panel.titleKey, title: panel.title, visible, floating };
  });
}
