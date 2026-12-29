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
import { CONCEPT_DEFAULT_TRAY_ID, DEFAULT_ORDER, INITIAL, LISTENERS, POSITION_PERSIST_DELAY_MS, TRAY_PERSISTENCE_FLUSH_EVENTS, cancelPendingPersist, conceptTrayLayoutSnapshot, conceptTrayPanelIds, customTray, fallbackTrayName, floatingConceptTrayPanelIds, floatingConceptTrayPanelPosition, flushConceptTrayLayoutPersistence, freezePosition, freezePositions, freezeTray, freezeTrays, hideConceptTrayPanel, installConceptTrayPersistenceFlush, isConceptTrayPanelFloating, isConceptTrayPanelVisible, known, moveConceptCustomTrayPanel, moveConceptTrayPanel, nextTrayId, normalizedName, persistLatestSnapshot, persistTimer, persistWaiting, publish, reloadConceptTrayLayoutFromStorage, removePanelFromTrays, reorderConceptCustomTrayPanel, reorderConceptTrayPanel, resetConceptTrayPanels, sanitizePosition, schedulePositionPersist, setConceptTrayPanelVisible, snapshot, subscribeConceptTrayLayout, toggleConceptTrayPanel, trayNameTaken } from "./concept-id.ts";
import type { ConceptDefaultTrayDock, ConceptTray, ConceptTrayDock, ConceptTrayDropPosition, ConceptTrayFloatingPosition, ConceptTrayLayoutSnapshot, ConceptTrayPersistenceEventHost } from "./concept-id.ts";
import { closeConceptTrayFloatingPanel, conceptDefaultTrayDock, conceptDefaultTrayPosition, conceptTrayForPanel, conceptTrayMenuRows, conceptTrayNameTaken, conceptTrayStack, createConceptTray, createTray, deleteConceptTray, deleteTray, dockConceptDefaultTray, dockConceptTrayPanel, dockedConceptTrays, floatConceptDefaultTray, floatConceptTrayPanel, listConceptTrays, listTrays, makeConceptTrayFromPanel, moveConceptPanelBetweenTrays, orderPanels, raiseConceptTray, raiseConceptTrayFloatingPanel, renameConceptTray, renameTray, setConceptDefaultTrayDock, setConceptDefaultTrayPosition, setConceptTrayDock, setConceptTrayFloatingPanelPosition, setConceptTrayPanel, setConceptTrayPosition, setConceptTrayVisible, trayForPanel, visibleConceptTrayPanels } from "./float-concept.ts";
import type { ConceptTrayMenuRow } from "./float-concept.ts";
export const setTrayPanel = setConceptTrayPanel;
export const movePanelBetweenTrays = moveConceptPanelBetweenTrays;
export const reorderCustomTrayPanel = reorderConceptCustomTrayPanel;
export const moveCustomTrayPanel = moveConceptCustomTrayPanel;
export { CONCEPT_DEFAULT_TRAY_ID, conceptTrayLayoutSnapshot, conceptTrayPanelIds, floatingConceptTrayPanelIds, floatingConceptTrayPanelPosition, flushConceptTrayLayoutPersistence, hideConceptTrayPanel, installConceptTrayPersistenceFlush, isConceptTrayPanelFloating, isConceptTrayPanelVisible, moveConceptCustomTrayPanel, moveConceptTrayPanel, reloadConceptTrayLayoutFromStorage, reorderConceptCustomTrayPanel, reorderConceptTrayPanel, resetConceptTrayPanels, setConceptTrayPanelVisible, subscribeConceptTrayLayout, toggleConceptTrayPanel } from "./concept-id.ts";
export type { ConceptDefaultTrayDock, ConceptTray, ConceptTrayDock, ConceptTrayDropPosition, ConceptTrayFloatingPosition, ConceptTrayLayoutSnapshot, ConceptTrayPersistenceEventHost } from "./concept-id.ts";
export { closeConceptTrayFloatingPanel, conceptDefaultTrayDock, conceptDefaultTrayPosition, conceptTrayForPanel, conceptTrayMenuRows, conceptTrayNameTaken, conceptTrayStack, createConceptTray, createTray, deleteConceptTray, deleteTray, dockConceptDefaultTray, dockConceptTrayPanel, dockedConceptTrays, floatConceptDefaultTray, floatConceptTrayPanel, listConceptTrays, listTrays, makeConceptTrayFromPanel, moveConceptPanelBetweenTrays, raiseConceptTray, raiseConceptTrayFloatingPanel, renameConceptTray, renameTray, setConceptDefaultTrayDock, setConceptDefaultTrayPosition, setConceptTrayDock, setConceptTrayFloatingPanelPosition, setConceptTrayPanel, setConceptTrayPosition, setConceptTrayVisible, trayForPanel, visibleConceptTrayPanels } from "./float-concept.ts";
export type { ConceptTrayMenuRow } from "./float-concept.ts";
