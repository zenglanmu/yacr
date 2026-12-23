// Versioned, chrome-local persistence for the concept tray workspace state.
//
// The single `localStorage` entry `yacr.concept.trayLayout` remembers the
// default tray's hidden panels, order, dock side and floating position,
// floating panels and their positions, and the named custom trays. It never
// touches the document and never crosses
// the host boundary. The stored JSON is untrusted input: `parseConceptTrayStorage`
// revalidates every field against the current `CONCEPT_TRAY` panel ids, drops
// unknown/duplicate/out-of-range entries, repairs ownership overlaps, appends
// panels added since the save, and falls back to the defaults for unreadable
// data. A blocked or throwing storage is a silent no-op.
import type {
  ConceptDefaultTrayDock,
  ConceptTray,
  ConceptTrayDock,
  ConceptTrayFloatingPosition,
  ConceptTrayLayoutSnapshot,
} from './tray-layout.ts';

/** The one storage key used by the tray workspace state. */
export const CONCEPT_TRAY_LAYOUT_STORAGE_KEY = 'yacr.concept.trayLayout';

/** Bump when the stored shape changes incompatibly. */
export const CONCEPT_TRAY_LAYOUT_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 262_144;
const MAX_CUSTOM_TRAYS = 64;
const MAX_TRAY_ID_LENGTH = 64;
const MAX_TRAY_NAME_LENGTH = 64;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface ConceptTrayStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** A current panel, as either its bare id or a `{ id }` object (`CONCEPT_TRAY`). */
export type ConceptTrayPanelReference = string | { readonly id: string };

const TRAY_ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/;
const RESERVED_TRAY_IDS = new Set(['default', '__proto__', 'constructor', 'prototype']);
// Control characters can never be part of a tray name shown in the UI.
const CONTROL_CHARACTERS = /[\u0000-\u001f\u007f]/g;

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let injectedStorage: ConceptTrayStorage | null | undefined;

/** Test hook: replace the storage with a fake (or `null` to disable it). */
export function setConceptTrayStorageForTests(storage: ConceptTrayStorage | null): void {
  injectedStorage = storage;
}

/** Test hook: go back to resolving the host `localStorage`. */
export function resetConceptTrayStorageForTests(): void {
  injectedStorage = undefined;
}

function resolveStorage(): ConceptTrayStorage | null {
  if (injectedStorage !== undefined) return injectedStorage;
  try {
    if (typeof localStorage === 'undefined') return null;
    return localStorage;
  } catch {
    // A host that blocks storage access simply has no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function uniquePanelIds(value: unknown, known: ReadonlySet<string>): string[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<string>();
  const result: string[] = [];
  for (const entry of value) {
    if (typeof entry !== 'string' || !known.has(entry) || seen.has(entry)) continue;
    seen.add(entry);
    result.push(entry);
  }
  return result;
}

/** A finite viewport position; negatives clamp to zero and non-numbers drop. */
function parsePosition(value: unknown): ConceptTrayFloatingPosition | null {
  if (!isRecord(value)) return null;
  const { x, y } = value;
  if (typeof x !== 'number' || typeof y !== 'number') return null;
  if (!Number.isFinite(x) || !Number.isFinite(y)) return null;
  return { x: Math.max(0, x), y: Math.max(0, y) };
}

/** A stored dock side; a missing or unknown value falls back to floating. */
function parseDock(value: unknown): ConceptTrayDock {
  return value === 'left' || value === 'right' ? value : null;
}

/** A stored Default Tray dock side; a missing or unknown value docks right. */
function parseDefaultDock(value: unknown): ConceptDefaultTrayDock {
  return value === 'left' || value === 'right' || value === 'floating' ? value : 'right';
}

function normalizedName(name: string): string {
  return name.trim().toLowerCase();
}

function parseTray(
  candidate: unknown,
  known: ReadonlySet<string>,
  hidden: ReadonlySet<string>,
  owned: ReadonlySet<string>,
  trayIds: ReadonlySet<string>,
  trayNames: ReadonlySet<string>,
): ConceptTray | null {
  if (!isRecord(candidate)) return null;
  const { id, name, panelIds, position, visible } = candidate;
  if (typeof id !== 'string' || id.length > MAX_TRAY_ID_LENGTH) return null;
  if (!TRAY_ID_PATTERN.test(id) || RESERVED_TRAY_IDS.has(id) || trayIds.has(id)) return null;
  if (typeof name !== 'string') return null;
  const trimmed = name
    .replace(CONTROL_CHARACTERS, '')
    .trim()
    .slice(0, MAX_TRAY_NAME_LENGTH)
    .trim();
  if (trimmed === '') return null;
  const key = normalizedName(trimmed);
  if (trayNames.has(key)) return null;
  if (!Array.isArray(panelIds)) return null;
  const members: string[] = [];
  for (const entry of panelIds) {
    if (typeof entry !== 'string' || !known.has(entry)) continue;
    if (hidden.has(entry) || owned.has(entry) || members.includes(entry)) continue;
    members.push(entry);
  }
  return {
    id,
    name: trimmed,
    panelIds: members,
    position: parsePosition(position),
    visible: typeof visible === 'boolean' ? visible : true,
    dock: parseDock(candidate.dock),
  };
}

function freezeSnapshot(state: {
  readonly hidden: readonly string[];
  readonly order: readonly string[];
  readonly floating: readonly string[];
  readonly positions: Readonly<Record<string, ConceptTrayFloatingPosition>>;
  readonly trays: readonly ConceptTray[];
  readonly trayStack: readonly string[];
  readonly defaultDock: ConceptDefaultTrayDock;
  readonly defaultPosition: ConceptTrayFloatingPosition | null;
}): ConceptTrayLayoutSnapshot {
  const trays = state.trays.map(tray => Object.freeze({
    id: tray.id,
    name: tray.name,
    panelIds: Object.freeze([...tray.panelIds]) as readonly string[],
    position: tray.position === null
      ? null
      : Object.freeze({ x: tray.position.x, y: tray.position.y }),
    visible: tray.visible,
    dock: parseDock(tray.dock),
  }));
  const positions: Record<string, ConceptTrayFloatingPosition> = {};
  for (const [id, position] of Object.entries(state.positions)) {
    positions[id] = Object.freeze({ x: position.x, y: position.y });
  }
  return Object.freeze({
    hidden: Object.freeze([...state.hidden]) as readonly string[],
    order: Object.freeze([...state.order]) as readonly string[],
    floating: Object.freeze([...state.floating]) as readonly string[],
    positions: Object.freeze(positions),
    trays: Object.freeze(trays) as readonly ConceptTray[],
    trayStack: Object.freeze([...state.trayStack]) as readonly string[],
    defaultDock: parseDefaultDock(state.defaultDock),
    defaultPosition: state.defaultPosition === null
      ? null
      : Object.freeze({ x: state.defaultPosition.x, y: state.defaultPosition.y }),
  });
}

/**
 * Serialize the live snapshot into the versioned storage payload.
 *
 * Only the workspace fields are written; extra runtime fields can never
 * leak into the entry.
 */
export function serializeConceptTrayStorage(snapshot: ConceptTrayLayoutSnapshot): string {
  const positions: Record<string, { x: number; y: number }> = {};
  for (const [id, position] of Object.entries(snapshot.positions)) {
    positions[id] = { x: position.x, y: position.y };
  }
  return JSON.stringify({
    version: CONCEPT_TRAY_LAYOUT_STORAGE_VERSION,
    hidden: [...snapshot.hidden],
    order: [...snapshot.order],
    floating: [...snapshot.floating],
    positions,
    trays: snapshot.trays.map(tray => ({
      id: tray.id,
      name: tray.name,
      panelIds: [...tray.panelIds],
      position: tray.position === null
        ? null
        : { x: tray.position.x, y: tray.position.y },
      visible: tray.visible,
      dock: parseDock(tray.dock),
    })),
    trayStack: [...snapshot.trayStack],
    defaultDock: snapshot.defaultDock,
    defaultPosition: snapshot.defaultPosition === null
      ? null
      : { x: snapshot.defaultPosition.x, y: snapshot.defaultPosition.y },
  });
}

/**
 * Parse and validate a stored payload against the current panel ids.
 *
 * `panelIds` is the current default-tray panel set (the default order); a
 * stored order that misses a newer panel gets that panel appended at its
 * default slot, and a stored id that is no longer a known panel is dropped.
 * Ownership is repaired in one deterministic direction: hidden panels are
 * removed from custom trays, custom trays own their panels before floating
 * windows, and floating/positions keep only visible default-tray panels.
 * Anything unreadable, oversized, of another version, or not an object is the
 * caller's `defaults`.
 */
export function parseConceptTrayStorage(
  raw: unknown,
  panelIds: readonly ConceptTrayPanelReference[],
  defaults: ConceptTrayLayoutSnapshot,
): ConceptTrayLayoutSnapshot {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return defaults;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return defaults;
  }
  if (!isRecord(parsed) || parsed.version !== CONCEPT_TRAY_LAYOUT_STORAGE_VERSION) return defaults;

  if (!Array.isArray(panelIds)) return defaults;
  const baseOrder: string[] = [];
  const baseSeen = new Set<string>();
  for (const entry of panelIds) {
    const id = typeof entry === 'string'
      ? entry
      : (isRecord(entry) && typeof entry.id === 'string' ? entry.id : null);
    if (id === null || id === '' || baseSeen.has(id)) continue;
    baseSeen.add(id);
    baseOrder.push(id);
  }
  if (baseOrder.length === 0) return defaults;
  const known = new Set(baseOrder);

  const storedOrder = uniquePanelIds(parsed.order, known);
  const order = [...storedOrder];
  for (const id of baseOrder) {
    if (!order.includes(id)) order.push(id);
  }

  const hidden = uniquePanelIds(parsed.hidden, known);
  const hiddenSet = new Set(hidden);

  const trays: ConceptTray[] = [];
  const trayIds = new Set<string>();
  const trayNames = new Set<string>();
  const owned = new Set<string>();
  if (Array.isArray(parsed.trays)) {
    for (const candidate of parsed.trays) {
      if (trays.length >= MAX_CUSTOM_TRAYS) break;
      const tray = parseTray(candidate, known, hiddenSet, owned, trayIds, trayNames);
      if (tray === null) continue;
      trays.push(tray);
      trayIds.add(tray.id);
      trayNames.add(normalizedName(tray.name));
      for (const id of tray.panelIds) owned.add(id);
    }
  }

  const floating = uniquePanelIds(parsed.floating, known)
    .filter(id => !hiddenSet.has(id) && !owned.has(id));

  const positions: Record<string, ConceptTrayFloatingPosition> = {};
  const storedPositions = parsed.positions;
  if (isRecord(storedPositions)) {
    for (const id of floating) {
      if (!Object.prototype.hasOwnProperty.call(storedPositions, id)) continue;
      const position = parsePosition(storedPositions[id]);
      if (position !== null) positions[id] = position;
    }
  }

  const trayStack = uniquePanelIds(parsed.trayStack, trayIds);
  for (const tray of trays) {
    if (!trayStack.includes(tray.id)) trayStack.push(tray.id);
  }

  return freezeSnapshot({
    hidden,
    order,
    floating,
    positions,
    trays,
    trayStack,
    defaultDock: parseDefaultDock(parsed.defaultDock),
    defaultPosition: parsePosition(parsed.defaultPosition),
  });
}

/** Read the raw stored payload; a blocked/throwing storage is `null`. */
export function readConceptTrayLayoutStorage(): string | null {
  const storage = resolveStorage();
  if (storage === null) return null;
  try {
    const raw = storage.getItem(CONCEPT_TRAY_LAYOUT_STORAGE_KEY);
    return typeof raw === 'string' ? raw : null;
  } catch {
    return null;
  }
}

/** Write one raw payload; `false` when storage is unavailable or refused. */
export function writeConceptTrayLayoutStorage(raw: string): boolean {
  const storage = resolveStorage();
  if (storage === null) return false;
  try {
    storage.setItem(CONCEPT_TRAY_LAYOUT_STORAGE_KEY, raw);
    return true;
  } catch {
    return false;
  }
}

/** Remove the stored payload; `false` when storage is unavailable or refused. */
export function clearConceptTrayLayoutStorage(): boolean {
  const storage = resolveStorage();
  if (storage === null) return false;
  try {
    storage.removeItem(CONCEPT_TRAY_LAYOUT_STORAGE_KEY);
    return true;
  } catch {
    return false;
  }
}

/** Persist one snapshot; a refused write keeps the in-memory state untouched. */
export function saveConceptTrayLayoutSnapshot(
  snapshot: ConceptTrayLayoutSnapshot,
): boolean {
  return writeConceptTrayLayoutStorage(serializeConceptTrayStorage(snapshot));
}

/** Load and validate the persisted state, or `defaults` when absent/invalid. */
export function loadConceptTrayLayoutSnapshot(
  panelIds: readonly ConceptTrayPanelReference[],
  defaults: ConceptTrayLayoutSnapshot,
): ConceptTrayLayoutSnapshot {
  return parseConceptTrayStorage(readConceptTrayLayoutStorage(), panelIds, defaults);
}
