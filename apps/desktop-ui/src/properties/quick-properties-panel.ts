// Whether the compact Quick Properties palette is open.
//
// The state is a module-level store (like the Parameters Manager panel): the
// typed `QUICKPROPERTIES` selector, the palette's own close control, the
// Workspace subscriber and the status-driven automatic path all read one owner.
// Visibility is derived by the pure state machine in `quick-properties-auto.ts`
// (`manualOpen || auto`), so the automatic QPMODE path and the explicit toggle
// can never disagree. The compact layout keeps the full Properties sheet, so
// this desktop-only surface is never mounted there.
import { statusQpMode } from '../cad/cad-status-shape.ts';
import { statusQuickPropertiesCustomization } from '../cad/quick-properties-config.ts';
import type { CadStatus } from '../cad/cad-status-shape.ts';
import {
  initialQuickPropertiesAutoState,
  manualCloseQuickProperties,
  manualOpenQuickProperties,
  quickPropertiesSelectionKey,
  quickPropertiesSelectionType,
  quickPropertiesVisible,
  withQuickPropertiesStatus,
} from './quick-properties-auto.ts';
import type { QuickPropertiesAutoState } from './quick-properties-auto.ts';

const LISTENERS = new Set<() => void>();
let state: QuickPropertiesAutoState = initialQuickPropertiesAutoState();

export function quickPropertiesPanelSnapshot(): boolean {
  return quickPropertiesVisible(state);
}

export function subscribeQuickPropertiesPanel(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

function setState(next: QuickPropertiesAutoState): void {
  if (next === state) return;
  const wasVisible = quickPropertiesVisible(state);
  state = next;
  if (quickPropertiesVisible(state) === wasVisible) return;
  for (const listener of [...LISTENERS]) listener();
}

export function openQuickPropertiesPanel(): void {
  setState(manualOpenQuickProperties(state));
}

export function closeQuickPropertiesPanel(): void {
  setState(manualCloseQuickProperties(state));
}

export function resetQuickPropertiesPanel(): void {
  state = initialQuickPropertiesAutoState();
}

/**
 * Fold the host status into the palette state (called from the Workspace
 * status effect). Only `cad_status.qpMode` and the real selection block are
 * read; an older host without `qpMode` simply never auto-shows.
 */
export function syncQuickPropertiesStatus(
  status: Partial<CadStatus> | null | undefined,
): void {
  const selectionType = quickPropertiesSelectionType(status?.selection);
  setState(withQuickPropertiesStatus(
    state,
    statusQpMode(status),
    quickPropertiesSelectionKey(status?.selection, status?.selectionKey),
    {
      customization: statusQuickPropertiesCustomization(status),
      selectionType: selectionType.type,
      selectionTypeMixed: selectionType.mixed,
    },
  ));
}
