// Whether the compact Quick Properties palette is open.
//
// The flag is a module-level store (like the Parameters Manager panel): the
// typed `QUICKPROPERTIES` selector, the palette's own close control and the
// Workspace subscriber all read one owner. The compact layout keeps the full
// Properties sheet, so this desktop-only surface is never mounted there.
const LISTENERS = new Set<() => void>();
let open = false;

export function quickPropertiesPanelSnapshot(): boolean {
  return open;
}

export function subscribeQuickPropertiesPanel(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

function publish(next: boolean): void {
  if (open === next) return;
  open = next;
  for (const listener of [...LISTENERS]) listener();
}

export function openQuickPropertiesPanel(): void {
  publish(true);
}

export function closeQuickPropertiesPanel(): void {
  publish(false);
}

export function resetQuickPropertiesPanel(): void {
  publish(false);
}
