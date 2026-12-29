// Split out of `tray-layout.ts` (piece 2) to keep both files within the 500-line gate.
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
export { DEFAULT_ORDER, INITIAL, LISTENERS, POSITION_PERSIST_DELAY_MS, TRAY_PERSISTENCE_FLUSH_EVENTS, cancelPendingPersist, customTray, fallbackTrayName, freezePosition, freezePositions, freezeTray, freezeTrays, known, nextTrayId, normalizedName, persistLatestSnapshot, persistTimer, persistWaiting, publish, removePanelFromTrays, sanitizePosition, schedulePositionPersist, snapshot, trayNameTaken };
