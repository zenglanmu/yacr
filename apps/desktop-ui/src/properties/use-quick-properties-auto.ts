// Keep the Quick Properties automatic display state in step with cad_status.
//
// The hook lives in Workspace and does all its work through the existing
// module store (`quick-properties-panel.ts`): no new surface, selector or
// context field is introduced. `status` is the host's live cad_status object,
// so every poll/echo is folded into the pure transition and the next status
// echo remains the only authority for QPMODE and the selection.
import { useEffect } from 'react';
import type { CadStatus } from '../cad/cad-status-shape.ts';
import { syncQuickPropertiesStatus } from './quick-properties-panel.ts';

export function useQuickPropertiesAuto(
  status: Partial<CadStatus> | null | undefined,
): void {
  useEffect(() => {
    syncQuickPropertiesStatus(status);
  }, [status]);
}
