// The ribbon's pressed-state contract: which `cad_status` flag a toggle reads.
//
// Kept in a sibling module (not a barrel) so `ribbon-model.ts` stays under the
// code-size gate. The model re-exports nothing from here: importers name this
// file directly.
import type { CadStatus } from '../cad/cad-status.ts';

/** The `cad_status` keys whose value is a real on/off flag. */
export type CadStatusFlagKey = {
  [K in keyof CadStatus]-?:
    undefined extends CadStatus[K] ? never
      : CadStatus[K] extends boolean ? K
        : never;
}[keyof CadStatus];

/** The view facts a non-boolean toggle can read (the 2D/3D and Projection toggles). */
export type RibbonActiveView = '3d' | 'perspective';

/** The status flag `item` is a toggle for, or `null` for a one-shot button. */
export interface RibbonToggleItem {
  readonly activeKey?: CadStatusFlagKey;
  /**
   * A live view fact for a toggle whose state is not a `cad_status` boolean:
   * `3d` is "the observation is three-dimensional", `perspective` is "the 3D
   * lens is perspective". Both read the host's own `cad_status.view`, so the
   * View tab's 2D/3D and Projection buttons show the real state instead of a
   * remembered one.
   */
  readonly activeView?: RibbonActiveView;
}

/**
 * The key `item` is a toggle for, or `null` for a one-shot button.
 *
 * `activeView` toggles carry a stable non-status key (`activeView`) so the
 * renderer can still tell a toggle from a one-shot command; the value itself is
 * read in [`ribbonItemActive`].
 */
export function ribbonItemActiveKey(item: RibbonToggleItem): string | null {
  if (item.activeKey !== undefined) return item.activeKey;
  if (item.activeView !== undefined) return 'activeView';
  return null;
}

/**
 * Whether `item` reads as checked/pressed against the host's status.
 *
 * Only the host's own state can make a toggle look on: no status (before the
 * first `cad_status`), an omitted field, or a missing `view` block is `false`,
 * never a guessed checked state. An item without `activeKey`/`activeView` is
 * never active here.
 */
export function ribbonItemActive(
  status: Partial<CadStatus> | null | undefined,
  item: RibbonToggleItem,
): boolean {
  if (item.activeView === '3d') return status?.view?.mode === '3d';
  if (item.activeView === 'perspective') {
    return status?.view?.projection === 'perspective';
  }
  const key = item.activeKey;
  return key !== undefined && status?.[key] === true;
}
