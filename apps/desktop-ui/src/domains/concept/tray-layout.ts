// The concept Default Tray's chrome-local workspace state.
//
// One frozen snapshot drives panel visibility (`hidden`), order, temporary
// floating panel windows (`floating` + `positions`), the Default Tray's own dock
// side (`defaultDock`: left, right or floating, plus its remembered floating
// `defaultPosition`) and the named custom trays (`trays`, `trayStack`).
//
// Floating a panel is presentation, not visibility: it keeps its order slot and
// menu check. Hiding a panel closes its floating window and removes it from any
// named tray; showing it returns it to Default Tray. The tray-hiding flag lives
// in `domains/store.ts` (`trayHidden`) and hides either the docked column or the
// floating Default Tray window without changing `defaultDock`; the Window menu's
// Show/Hide row restores it.
//
// Every known panel is hidden, owned by Default Tray, or owned by exactly one
// named tray. The state is mirrored into one versioned `localStorage` entry
// (`tray-storage.ts`), restores at load, persists on change and resets from
// Reset Workspace. Blocked storage degrades to an in-memory session; a missing
// field in older data falls back to its default. External `useSyncExternalStore`
// subscribers read the immutable snapshot; transitions are pure frozen values.
import { CONCEPT_TRAY } from './tray.ts';
import type { TrayPanel } from '../ui/slots.ts';
import {
  clearConceptTrayLayoutStorage,
  loadConceptTrayLayoutSnapshot,
  saveConceptTrayLayoutSnapshot,
} from './tray-storage.ts';

/** The Default Tray's stable id inside the tray store. */
export const CONCEPT_DEFAULT_TRAY_ID = 'default';

/** Where a floating panel window sits, in viewport pixels. */
export interface ConceptTrayFloatingPosition {
  readonly x: number;
  readonly y: number;
}

/** Where a named tray is docked: the left/right workspace edge, or floating. */
export type ConceptTrayDock = 'left' | 'right' | null;

/** Where the Default Tray sits: docked to either edge, or its own floating window. */
export type ConceptDefaultTrayDock = 'left' | 'right' | 'floating';

/** One named, user-created tray. Its window position is optional until moved. */
export interface ConceptTray {
  readonly id: string;
  readonly name: string;
  readonly panelIds: readonly string[];
  readonly position: ConceptTrayFloatingPosition | null;
  /** Whether the tray's window is shown (closing its window keeps the tray). */
  readonly visible: boolean;
  /** Docked side in the workspace, or `null` for a floating window. */
  readonly dock: ConceptTrayDock;
}

/** Which side of the target panel a dragged header will land on. */
export type ConceptTrayDropPosition = 'before' | 'after';

/** The observable value: tray state, frozen until something changes. */
export interface ConceptTrayLayoutSnapshot {
  /** Panel ids hidden from the tray, in hide order. */
  readonly hidden: readonly string[];
  /** All known panel ids, in the current default-tray order. */
  readonly order: readonly string[];
  /** Panel ids shown in their own floating window, bottom to top. */
  readonly floating: readonly string[];
  /** Remembered floating-window positions by panel id. */
  readonly positions: Readonly<Record<string, ConceptTrayFloatingPosition>>;
  /** Named custom trays, in creation order. */
  readonly trays: readonly ConceptTray[];
  /** Named-tray ids bottom to top (window stacking order). */
  readonly trayStack: readonly string[];
  /** The Default Tray's dock side (`right` unless the user moves it). */
  readonly defaultDock: ConceptDefaultTrayDock;
  /** Remembered floating-window position for the Default Tray, or `null`. */
  readonly defaultPosition: ConceptTrayFloatingPosition | null;
}

const DEFAULT_ORDER: readonly string[] = Object.freeze(
  CONCEPT_TRAY.map(panel => panel.id),
) as readonly string[];

const INITIAL: ConceptTrayLayoutSnapshot = Object.freeze({
  hidden: Object.freeze([]) as readonly string[],
  order: DEFAULT_ORDER,
  floating: Object.freeze([]) as readonly string[],
  positions: Object.freeze({}) as Readonly<Record<string, ConceptTrayFloatingPosition>>,
  trays: Object.freeze([]) as readonly ConceptTray[],
  trayStack: Object.freeze([]) as readonly string[],
  defaultDock: 'right',
  defaultPosition: null,
});

// Floating-window and named-tray position drags fire on every pointer move.
// Those position-only writes are coalesced into one trailing save; every other
// state change (order, hidden, floating, tray membership, visibility) writes
// immediately and cancels any waiting position save.
const POSITION_PERSIST_DELAY_MS = 150;
let persistTimer: ReturnType<typeof setTimeout> | null = null;
let persistWaiting = false;

function cancelPendingPersist(): void {
  if (persistTimer !== null) {
    clearTimeout(persistTimer);
    persistTimer = null;
  }
  persistWaiting = false;
}

function persistLatestSnapshot(): void {
  cancelPendingPersist();
  saveConceptTrayLayoutSnapshot(snapshot);
}

function schedulePositionPersist(): void {
  persistWaiting = true;
  if (persistTimer !== null) clearTimeout(persistTimer);
  const handle: unknown = setTimeout(() => {
    persistTimer = null;
    if (!persistWaiting) return;
    persistWaiting = false;
    saveConceptTrayLayoutSnapshot(snapshot);
  }, POSITION_PERSIST_DELAY_MS);
  if (typeof handle === 'object' && handle !== null) {
    (handle as { unref?: () => void }).unref?.();
  }
  persistTimer = handle as ReturnType<typeof setTimeout>;
}

let snapshot: ConceptTrayLayoutSnapshot = loadConceptTrayLayoutSnapshot(DEFAULT_ORDER, INITIAL);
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

function freezeTray(tray: ConceptTray): ConceptTray {
  const position = freezePosition(tray.position);
  return Object.freeze({
    id: tray.id,
    name: tray.name,
    panelIds: Object.freeze([...tray.panelIds]) as readonly string[],
    position,
    visible: tray.visible,
    dock: tray.dock === 'left' || tray.dock === 'right' ? tray.dock : null,
  });
}

function freezePosition(
  position: ConceptTrayFloatingPosition | null,
): ConceptTrayFloatingPosition | null {
  return position === null ? null : Object.freeze({ x: position.x, y: position.y });
}

function freezeTrays(trays: readonly ConceptTray[]): readonly ConceptTray[] {
  return Object.freeze(trays.map(freezeTray));
}

function publish(
  next: Partial<ConceptTrayLayoutSnapshot>,
  options: { readonly deferPersist?: boolean } = {},
): void {
  snapshot = Object.freeze({
    hidden: Object.freeze([...(next.hidden ?? snapshot.hidden)]) as readonly string[],
    order: Object.freeze([...(next.order ?? snapshot.order)]) as readonly string[],
    floating: Object.freeze([...(next.floating ?? snapshot.floating)]) as readonly string[],
    positions: freezePositions(next.positions ?? snapshot.positions),
    trays: freezeTrays(next.trays ?? snapshot.trays),
    trayStack: Object.freeze([...(next.trayStack ?? snapshot.trayStack)]) as readonly string[],
    defaultDock: next.defaultDock ?? snapshot.defaultDock,
    defaultPosition: next.defaultPosition === undefined
      ? snapshot.defaultPosition
      : freezePosition(next.defaultPosition),
  });
  if (options.deferPersist === true) schedulePositionPersist();
  else persistLatestSnapshot();
  for (const listener of [...LISTENERS]) listener();
}

function known(id: string): boolean {
  return typeof id === 'string' && snapshot.order.includes(id);
}

function customTray(id: string): ConceptTray | undefined {
  if (typeof id !== 'string') return undefined;
  return snapshot.trays.find(tray => tray.id === id);
}

function normalizedName(name: string): string {
  return name.trim().toLowerCase();
}

function trayNameTaken(name: string, exceptId?: string): boolean {
  const target = normalizedName(name);
  return snapshot.trays.some(tray => tray.id !== exceptId && normalizedName(tray.name) === target);
}

function nextTrayId(): string {
  let n = snapshot.trays.length + 1;
  while (snapshot.trays.some(tray => tray.id === `tray-${n}`)) n += 1;
  return `tray-${n}`;
}

function fallbackTrayName(): string {
  let n = 1;
  while (snapshot.trays.some(tray => normalizedName(tray.name) === normalizedName(`Tray ${n}`))) n += 1;
  return `Tray ${n}`;
}

function removePanelFromTrays(
  trays: readonly ConceptTray[],
  panelId: string,
): { readonly trays: readonly ConceptTray[]; readonly changed: boolean } {
  let changed = false;
  const next = trays.map(tray => {
    if (!tray.panelIds.includes(panelId)) return tray;
    changed = true;
    return { ...tray, panelIds: tray.panelIds.filter(entry => entry !== panelId) };
  });
  return { trays: changed ? next : trays, changed };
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

/**
 * Re-read and validate the stored layout, replacing the live snapshot and
 * notifying subscribers. The module already does this synchronously at import;
 * this entry point covers a later workspace load and tests.
 */
export function reloadConceptTrayLayoutFromStorage(): void {
  cancelPendingPersist();
  snapshot = loadConceptTrayLayoutSnapshot(DEFAULT_ORDER, INITIAL);
  for (const listener of [...LISTENERS]) listener();
}

/** Write a waiting coalesced position save right away. */
export function flushConceptTrayLayoutPersistence(): void {
  if (!persistWaiting) return;
  persistLatestSnapshot();
}

/** A browser event target that can hear the page-hide/unload events. */
export interface ConceptTrayPersistenceEventHost {
  addEventListener(
    type: string,
    listener: EventListenerOrEventListenerObject,
    options?: boolean | AddEventListenerOptions,
  ): void;
  removeEventListener(
    type: string,
    listener: EventListenerOrEventListenerObject,
    options?: boolean | EventListenerOptions,
  ): void;
}

const TRAY_PERSISTENCE_FLUSH_EVENTS = ['pagehide', 'beforeunload'] as const;

/**
 * Flush a waiting coalesced position save when the page hides or unloads, and
 * once more when the chrome unmounts. Returns an idempotent cleanup that
 * removes both listeners.
 *
 * `host` is injectable for Node tests; `null` disables registration, and with
 * no host the global `window` is used only when it exists.
 */
export function installConceptTrayPersistenceFlush(
  host?: ConceptTrayPersistenceEventHost | null,
): () => void {
  if (host === null) return () => {};
  let target: ConceptTrayPersistenceEventHost;
  if (host === undefined) {
    if (typeof window === 'undefined') return () => {};
    target = window as unknown as ConceptTrayPersistenceEventHost;
  } else {
    target = host;
  }
  const flush = (): void => { flushConceptTrayLayoutPersistence(); };
  for (const type of TRAY_PERSISTENCE_FLUSH_EVENTS) target.addEventListener(type, flush);
  let installed = true;
  return () => {
    if (!installed) return;
    installed = false;
    for (const type of TRAY_PERSISTENCE_FLUSH_EVENTS) target.removeEventListener(type, flush);
    flush();
  };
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
  // position, and removes it from any named tray; showing it again puts it
  // back in its default-tray order slot.
  const floating = snapshot.floating.filter(entry => entry !== id);
  const positions = { ...snapshot.positions };
  delete positions[id];
  const removed = removePanelFromTrays(snapshot.trays, id);
  publish({ hidden: [...snapshot.hidden, id], floating, positions, trays: removed.trays });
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
  cancelPendingPersist();
  clearConceptTrayLayoutStorage();
  const orderIsDefault = snapshot.order.length === DEFAULT_ORDER.length
    && snapshot.order.every((id, index) => id === DEFAULT_ORDER[index]);
  if (
    snapshot.hidden.length === 0
    && snapshot.floating.length === 0
    && orderIsDefault
    && Object.keys(snapshot.positions).length === 0
    && snapshot.trays.length === 0
    && snapshot.trayStack.length === 0
    && snapshot.defaultDock === 'right'
    && snapshot.defaultPosition === null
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

/**
 * Move one panel before/after another inside the same named tray.
 *
 * Only panels already owned by `trayId` are eligible; a different tray, the
 * Default Tray, unknown ids and a landing on the current slot keep the
 * snapshot identity and return `false`. Cross-tray membership is still changed
 * through `setConceptTrayPanel`.
 */
export function reorderConceptCustomTrayPanel(
  trayId: string,
  dragId: string,
  targetId: string,
  position: ConceptTrayDropPosition = 'before',
): boolean {
  if (typeof trayId !== 'string' || typeof dragId !== 'string' || typeof targetId !== 'string') {
    return false;
  }
  if (dragId === targetId) return false;
  const tray = customTray(trayId);
  if (tray === undefined) return false;
  if (!tray.panelIds.includes(dragId) || !tray.panelIds.includes(targetId)) return false;
  const without = tray.panelIds.filter(id => id !== dragId);
  const targetIndex = without.indexOf(targetId);
  if (targetIndex < 0) return false;
  const insertAt = position === 'after' ? targetIndex + 1 : targetIndex;
  const next = [...without.slice(0, insertAt), dragId, ...without.slice(insertAt)];
  if (next.every((id, index) => id === tray.panelIds[index])) return false;
  publish({
    trays: snapshot.trays.map(entry => entry.id === trayId ? { ...entry, panelIds: next } : entry),
  });
  return true;
}

/**
 * Move one named-tray panel up/down by `offset` slots (the keyboard reorder
 * path). Clamps at the ends; unknown trays/panels, panels owned by another
 * tray and no-op moves keep the snapshot identity.
 */
export function moveConceptCustomTrayPanel(
  trayId: string,
  panelId: string,
  offset: number,
): boolean {
  if (typeof trayId !== 'string' || typeof panelId !== 'string') return false;
  if (!Number.isInteger(offset) || offset === 0) return false;
  const tray = customTray(trayId);
  if (tray === undefined) return false;
  const index = tray.panelIds.indexOf(panelId);
  if (index < 0) return false;
  const nextIndex = Math.min(tray.panelIds.length - 1, Math.max(0, index + offset));
  if (nextIndex === index) return false;
  const next = [...tray.panelIds];
  next.splice(index, 1);
  next.splice(nextIndex, 0, panelId);
  publish({
    trays: snapshot.trays.map(entry => entry.id === trayId ? { ...entry, panelIds: next } : entry),
  });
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
    publish({ positions: { ...snapshot.positions, [id]: sanitized } }, { deferPersist: true });
    return;
  }
  const positions = { ...snapshot.positions };
  if (sanitized !== null) positions[id] = sanitized;
  // A floating panel is a temporary single-panel tray; it leaves any named tray.
  publish({
    floating: [...snapshot.floating, id],
    positions,
    trays: removePanelFromTrays(snapshot.trays, id).trays,
  });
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
  publish({ positions: { ...snapshot.positions, [id]: sanitized } }, { deferPersist: true });
  return true;
}

/** Bring one floating window to the top of the floating stack. */
export function raiseConceptTrayFloatingPanel(id: string): boolean {
  if (typeof id !== 'string' || !snapshot.floating.includes(id)) return false;
  if (snapshot.floating[snapshot.floating.length - 1] === id) return false;
  publish({ floating: [...snapshot.floating.filter(entry => entry !== id), id] });
  return true;
}

/** The Default Tray's current dock side. */
export function conceptDefaultTrayDock(): ConceptDefaultTrayDock {
  return snapshot.defaultDock;
}

/** The Default Tray's remembered floating position, or `null`. */
export function conceptDefaultTrayPosition(): ConceptTrayFloatingPosition | null {
  return snapshot.defaultPosition;
}

/**
 * Move the Default Tray to the left/right workspace edge or float it. Invalid
 * sides and a repeated value keep the snapshot identity and return `false`.
 */
export function setConceptDefaultTrayDock(dock: ConceptDefaultTrayDock): boolean {
  if (dock !== 'left' && dock !== 'right' && dock !== 'floating') return false;
  if (snapshot.defaultDock === dock) return false;
  publish({ defaultDock: dock });
  return true;
}

/**
 * Float the Default Tray in its own window, optionally remembering its position.
 * While already floating, a position write is coalesced; an omitted/invalid
 * position or an unchanged one is a no-op.
 */
export function floatConceptDefaultTray(position?: ConceptTrayFloatingPosition): boolean {
  const sanitized = sanitizePosition(position);
  if (snapshot.defaultDock === 'floating') {
    if (sanitized === null) return false;
    return setConceptDefaultTrayPosition(sanitized);
  }
  publish(sanitized === null
    ? { defaultDock: 'floating' }
    : { defaultDock: 'floating', defaultPosition: sanitized });
  return true;
}

/** Dock the floating Default Tray to the right (default) or left edge. */
export function dockConceptDefaultTray(side: 'left' | 'right' = 'right'): boolean {
  if (side !== 'left' && side !== 'right') return false;
  if (snapshot.defaultDock === side) return false;
  publish({ defaultDock: side });
  return true;
}

/** Remember the floating Default Tray's viewport position (floating only). */
export function setConceptDefaultTrayPosition(
  position: ConceptTrayFloatingPosition,
): boolean {
  if (snapshot.defaultDock !== 'floating') return false;
  const sanitized = sanitizePosition(position);
  if (sanitized === null) return false;
  const current = snapshot.defaultPosition;
  if (current && current.x === sanitized.x && current.y === sanitized.y) return false;
  publish({ defaultPosition: sanitized }, { deferPersist: true });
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
  const customOwned = new Set<string>();
  for (const tray of snapshot.trays) {
    for (const id of tray.panelIds) customOwned.add(id);
  }
  return orderPanels(panels).filter(panel =>
    !hiddenSet.has(panel.id) && !floatingSet.has(panel.id) && !customOwned.has(panel.id));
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

/** The named custom trays in creation order. Default Tray is not in this list. */
export function listConceptTrays(): readonly ConceptTray[] {
  return snapshot.trays;
}

/** Named-tray ids bottom to top, for rendering the window stacking order. */
export function conceptTrayStack(): readonly string[] {
  return snapshot.trayStack;
}

/** Whether a tray name is already used by another named tray (case-insensitive). */
export function conceptTrayNameTaken(name: string): boolean {
  if (typeof name !== 'string' || name.trim() === '') return false;
  return trayNameTaken(name);
}

/**
 * Which tray currently owns a panel: a named tray id, Default Tray, or `null`
 * for a hidden or unknown panel. A floating panel still belongs to Default Tray.
 */
export function conceptTrayForPanel(id: string): string | null {
  if (typeof id !== 'string' || id.trim() === '') return null;
  if (snapshot.hidden.includes(id)) return null;
  for (const tray of snapshot.trays) {
    if (tray.panelIds.includes(id)) return tray.id;
  }
  return snapshot.order.includes(id) ? CONCEPT_DEFAULT_TRAY_ID : null;
}

/**
 * Create an empty named tray. An omitted/blank name gets a unique fallback;
 * a duplicate or non-string explicit name is refused without publishing.
 */
export function createConceptTray(name?: string): string | null {
  const trimmed = typeof name === 'string' ? name.trim() : '';
  let chosen = trimmed;
  if (chosen === '') {
    chosen = fallbackTrayName();
  } else if (trayNameTaken(chosen)) {
    return null;
  }
  const id = nextTrayId();
  const tray: ConceptTray = {
    id,
    name: chosen,
    panelIds: [],
    position: null,
    visible: true,
    dock: null,
  };
  publish({
    trays: [...snapshot.trays, tray],
    trayStack: [...snapshot.trayStack, id],
  });
  return id;
}

/** Rename one named tray; Default Tray, unknown ids, blanks and duplicates fail. */
export function renameConceptTray(id: string, name: string): boolean {
  const tray = customTray(id);
  if (tray === undefined || typeof name !== 'string') return false;
  const trimmed = name.trim();
  if (trimmed === '' || trimmed === tray.name) return false;
  if (trayNameTaken(trimmed, id)) return false;
  publish({
    trays: snapshot.trays.map(entry => entry.id === id ? { ...entry, name: trimmed } : entry),
  });
  return true;
}

/**
 * Delete one named tray. Its panels return to Default Tray (visible, in the
 * session order); Default Tray and unknown ids are refused.
 */
export function deleteConceptTray(id: string): boolean {
  const tray = customTray(id);
  if (tray === undefined) return false;
  const trays = snapshot.trays.filter(entry => entry.id !== id);
  const trayStack = snapshot.trayStack.filter(entry => entry !== id);
  const own = new Set(tray.panelIds);
  const hidden = snapshot.hidden.filter(entry => !own.has(entry));
  publish({ trays, trayStack, hidden });
  return true;
}

/**
 * Check/uncheck one panel for a tray.
 *
 * * Default Tray checked: move the panel to Default Tray, unhide, dock.
 * * Default Tray unchecked: hide the panel (removing any named-tray ownership).
 * * Named tray checked: move the panel into that tray from Default Tray, hidden
 *   or another named tray.
 * * Named tray unchecked: remove it from that tray and return it to Default
 *   Tray visible.
 *
 * Unknown trays/panels, Default Tray rename/delete style requests and no-ops
 * keep the snapshot identity and return `false`.
 */
export function setConceptTrayPanel(
  trayId: string,
  panelId: string,
  included: boolean,
): boolean {
  if (typeof trayId !== 'string' || typeof panelId !== 'string') return false;
  if (!known(panelId)) return false;

  if (trayId === CONCEPT_DEFAULT_TRAY_ID) {
    if (!included) {
      if (snapshot.hidden.includes(panelId)) return false;
      const floating = snapshot.floating.filter(entry => entry !== panelId);
      const positions = { ...snapshot.positions };
      delete positions[panelId];
      const removed = removePanelFromTrays(snapshot.trays, panelId);
      publish({
        hidden: [...snapshot.hidden, panelId],
        floating,
        positions,
        trays: removed.trays,
      });
      return true;
    }
    const hidden = snapshot.hidden.filter(entry => entry !== panelId);
    const floating = snapshot.floating.filter(entry => entry !== panelId);
    const positions = { ...snapshot.positions };
    const hadPosition = Object.prototype.hasOwnProperty.call(positions, panelId);
    if (hadPosition) delete positions[panelId];
    const removed = removePanelFromTrays(snapshot.trays, panelId);
    if (
      hidden.length === snapshot.hidden.length
      && floating.length === snapshot.floating.length
      && !hadPosition
      && !removed.changed
    ) {
      return false;
    }
    publish({ hidden, floating, positions, trays: removed.trays });
    return true;
  }

  const tray = customTray(trayId);
  if (tray === undefined) return false;

  if (!included) {
    if (!tray.panelIds.includes(panelId)) return false;
    publish({
      trays: snapshot.trays.map(entry =>
        entry.id === trayId
          ? { ...entry, panelIds: entry.panelIds.filter(id => id !== panelId) }
          : entry),
      hidden: snapshot.hidden.filter(entry => entry !== panelId),
    });
    return true;
  }

  const alreadyOwned = tray.panelIds.includes(panelId) && !snapshot.hidden.includes(panelId);
  if (alreadyOwned) return false;
  const hidden = snapshot.hidden.filter(entry => entry !== panelId);
  const floating = snapshot.floating.filter(entry => entry !== panelId);
  const positions = { ...snapshot.positions };
  delete positions[panelId];
  const trays = snapshot.trays.map(entry => {
    if (entry.id === trayId) {
      return entry.panelIds.includes(panelId)
        ? entry
        : { ...entry, panelIds: [...entry.panelIds, panelId] };
    }
    if (!entry.panelIds.includes(panelId)) return entry;
    return { ...entry, panelIds: entry.panelIds.filter(id => id !== panelId) };
  });
  publish({ trays, hidden, floating, positions });
  return true;
}

/** Move a panel into any tray (the cross-tray drop shortcut). */
export function moveConceptPanelBetweenTrays(panelId: string, trayId: string): boolean {
  return setConceptTrayPanel(trayId, panelId, true);
}

/**
 * Turn a temporary floating panel window into a named tray holding that panel.
 * Only a floating, visible, known panel qualifies; a used name is refused.
 */
export function makeConceptTrayFromPanel(panelId: string, name?: string): string | null {
  if (!known(panelId) || !snapshot.floating.includes(panelId)) return null;
  if (snapshot.hidden.includes(panelId)) return null;
  const trimmed = typeof name === 'string' ? name.trim() : '';
  let chosen = trimmed;
  if (chosen === '') {
    chosen = fallbackTrayName();
  } else if (trayNameTaken(chosen)) {
    return null;
  }
  const id = nextTrayId();
  const position = snapshot.positions[panelId] ?? null;
  const tray: ConceptTray = {
    id,
    name: chosen,
    panelIds: [panelId],
    position,
    visible: true,
    dock: null,
  };
  const positions = { ...snapshot.positions };
  delete positions[panelId];
  publish({
    trays: [...snapshot.trays, tray],
    trayStack: [...snapshot.trayStack, id],
    floating: snapshot.floating.filter(entry => entry !== panelId),
    positions,
  });
  return id;
}

/** Show or hide one named tray's window; Default Tray/unknown ids are refused. */
export function setConceptTrayVisible(id: string, visible: boolean): boolean {
  const tray = customTray(id);
  if (tray === undefined || tray.visible === visible) return false;
  publish({
    trays: snapshot.trays.map(entry => entry.id === id ? { ...entry, visible } : entry),
  });
  return true;
}

/** Remember one named tray's viewport position; invalid input is refused. */
export function setConceptTrayPosition(
  id: string,
  position: ConceptTrayFloatingPosition,
): boolean {
  const tray = customTray(id);
  if (tray === undefined) return false;
  const sanitized = sanitizePosition(position);
  if (sanitized === null) return false;
  if (tray.position !== null && tray.position.x === sanitized.x && tray.position.y === sanitized.y) {
    return false;
  }
  publish({
    trays: snapshot.trays.map(entry => entry.id === id ? { ...entry, position: sanitized } : entry),
  }, { deferPersist: true });
  return true;
}

/**
 * Dock one named tray to the left/right workspace edge, or undock it back to a
 * floating window. Default Tray, unknown ids, invalid sides and a repeated
 * value keep the snapshot identity and return `false`. The remembered floating
 * position is kept so undocking returns the window where it was.
 */
export function setConceptTrayDock(id: string, dock: ConceptTrayDock): boolean {
  const tray = customTray(id);
  if (tray === undefined) return false;
  if (dock !== 'left' && dock !== 'right' && dock !== null) return false;
  if (tray.dock === dock) return false;
  publish({
    trays: snapshot.trays.map(entry => entry.id === id ? { ...entry, dock } : entry),
  });
  return true;
}

/** The visible named trays docked to one side, in creation order. */
export function dockedConceptTrays(side: 'left' | 'right'): readonly ConceptTray[] {
  return Object.freeze(snapshot.trays.filter(tray => tray.dock === side && tray.visible));
}

/** Bring one named tray window to the top of the named-tray stack. */
export function raiseConceptTray(id: string): boolean {
  if (customTray(id) === undefined) return false;
  if (snapshot.trayStack[snapshot.trayStack.length - 1] === id) return false;
  const stack = snapshot.trayStack.filter(entry => entry !== id);
  publish({ trayStack: [...stack, id] });
  return true;
}

// Short aliases for callers that use the model's plain names.
export const createTray = createConceptTray;
export const renameTray = renameConceptTray;
export const deleteTray = deleteConceptTray;
export const listTrays = listConceptTrays;
export const trayForPanel = conceptTrayForPanel;
export const setTrayPanel = setConceptTrayPanel;
export const movePanelBetweenTrays = moveConceptPanelBetweenTrays;
export const reorderCustomTrayPanel = reorderConceptCustomTrayPanel;
export const moveCustomTrayPanel = moveConceptCustomTrayPanel;
