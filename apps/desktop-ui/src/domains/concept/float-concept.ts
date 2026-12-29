// Split out of `tray-layout.ts` (piece 3) to keep both files within the 500-line gate.
import { CONCEPT_TRAY } from './tray.ts';
import type { TrayPanel } from '../ui/slots.ts';
import {
  clearConceptTrayLayoutStorage,
  loadConceptTrayLayoutSnapshot,
  saveConceptTrayLayoutSnapshot,
} from './tray-storage.ts';

import { CONCEPT_DEFAULT_TRAY_ID, DEFAULT_ORDER, INITIAL, LISTENERS, POSITION_PERSIST_DELAY_MS, TRAY_PERSISTENCE_FLUSH_EVENTS, cancelPendingPersist, conceptTrayLayoutSnapshot, conceptTrayPanelIds, customTray, fallbackTrayName, floatingConceptTrayPanelIds, floatingConceptTrayPanelPosition, flushConceptTrayLayoutPersistence, freezePosition, freezePositions, freezeTray, freezeTrays, hideConceptTrayPanel, installConceptTrayPersistenceFlush, isConceptTrayPanelFloating, isConceptTrayPanelVisible, known, moveConceptCustomTrayPanel, moveConceptTrayPanel, nextTrayId, normalizedName, persistLatestSnapshot, persistTimer, persistWaiting, publish, reloadConceptTrayLayoutFromStorage, removePanelFromTrays, reorderConceptCustomTrayPanel, reorderConceptTrayPanel, resetConceptTrayPanels, sanitizePosition, schedulePositionPersist, setConceptTrayPanelVisible, snapshot, subscribeConceptTrayLayout, toggleConceptTrayPanel, trayNameTaken } from "./concept-id.ts";
import type { ConceptDefaultTrayDock, ConceptTray, ConceptTrayDock, ConceptTrayDropPosition, ConceptTrayFloatingPosition, ConceptTrayLayoutSnapshot, ConceptTrayPersistenceEventHost } from "./concept-id.ts";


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
export { orderPanels };
