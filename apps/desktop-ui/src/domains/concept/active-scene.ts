// The one chrome-local active scene shared by the Scene Tabs strip and the
// Scenes tray panel (session memory only; nothing is written to the document
// or to storage).
//
// The host reports the saved rows (`cad_scenes`) but has no active-scene
// projection, so the active name is only ever set by a confirmed restore or a
// confirmed save from one of the two surfaces. With no confirmation the store
// stays empty: an initial load never guesses an active row from the list, a
// failed action never lights a row, and a fresh scene list that no longer
// contains the name clears it.
//
// The snapshot is immutable and only replaced when the document or the name
// actually changes, so `useSyncExternalStore` sees a stable value between
// transitions. A document switch is bound through `bindActiveSceneDocument`:
// switching to another document clears the previous name, while a remount of
// the same document keeps it (a collapsed tray panel must not forget the row
// the Scene Tabs strip activated).

/** The shared active-scene value for one document. */
export interface ActiveSceneSnapshot {
  /** The document label the name belongs to, or `null` when unbound. */
  readonly document: string | null;
  /** The confirmed active scene name for that document, or `null`. */
  readonly name: string | null;
}

const LISTENERS = new Set<() => void>();
let current: ActiveSceneSnapshot = Object.freeze({ document: null, name: null });

function publish(next: ActiveSceneSnapshot): void {
  if (current.document === next.document && current.name === next.name) return;
  current = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current immutable snapshot (for `useSyncExternalStore`). */
export function activeSceneSnapshot(): ActiveSceneSnapshot {
  return current;
}

/** Subscribe to active-scene changes; returns the unsubscribe function. */
export function subscribeActiveScene(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * The active scene name for `document`, or `null` when it is unknown.
 *
 * A snapshot that belongs to another document never leaks into this one, and
 * `null`/no document always reads as no active scene.
 */
export function activeSceneNameFor(
  document: string | null,
  snapshot: ActiveSceneSnapshot = current,
): string | null {
  if (document === null || snapshot.document !== document) return null;
  return snapshot.name;
}

/**
 * Bind the store to the shown document.
 *
 * A new document starts with no active scene; binding the document already
 * bound is a no-op so a remounted panel keeps the shared value.
 */
export function bindActiveSceneDocument(document: string | null): void {
  if (document === null) {
    publish({ document: null, name: null });
    return;
  }
  if (current.document !== document) publish({ document, name: null });
}

/**
 * Record one confirmed restore or save for the bound document.
 *
 * A `null`/blank name clears the active scene. A name for another document is
 * ignored: a late confirmation from the previous document never overwrites the
 * new document's state.
 */
export function setActiveScene(document: string | null, rawName: string | null): void {
  if (document === null || current.document !== document) return;
  const name = rawName === null || rawName.trim() === '' ? null : rawName;
  publish({ document, name });
}

/** Clear the active scene without changing which document is bound. */
export function clearActiveScene(document: string | null): void {
  if (document === null || current.document !== document) return;
  publish({ document, name: null });
}

/**
 * Re-key a confirmed rename for the bound document.
 *
 * Only the row that is currently active under `from` moves to `to`; another
 * active scene (or another document's late confirmation) is untouched, and a
 * blank target is ignored. The document binding and subscription stay intact.
 * Returns whether the shared snapshot changed.
 */
export function renameActiveScene(
  document: string | null,
  from: string,
  to: string,
): boolean {
  if (document === null || current.document !== document) return false;
  const target = to.trim();
  if (target === '' || current.name === null) return false;
  if (current.name !== from) return false;
  if (target === from) return false;
  publish({ document, name: target });
  return true;
}

/**
 * Apply a fresh scene list: an active name the list no longer contains is
 * cleared. A stale answer from another document is ignored.
 */
export function syncActiveSceneScenes(
  document: string | null,
  names: readonly string[],
): void {
  if (document === null || current.document !== document) return;
  const active = current.name;
  if (active === null) return;
  if (!names.includes(active)) publish({ document, name: null });
}

/** Return to the empty session state (tests and a full session reset). */
export function resetActiveSceneStore(): void {
  publish({ document: null, name: null });
}
