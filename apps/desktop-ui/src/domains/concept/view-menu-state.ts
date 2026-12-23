// The concept View menu's live checkable rows.
//
// Two rows in View > Interface are checkboxes whose state is a real host fact,
// never a local mirror:
//
//   * GRID reads `cad_status.gridEnabled` — the session's display-grid switch
//     the `GRID` command toggles. A payload that omits the field (or a status
//     object that has not arrived yet) stays `undefined`, so the row remains a
//     plain menuitem instead of displaying a guessed check or cross.
//   * UCSICON reads `cad_status.ucs.iconVisible` — the host's UCS-icon flag the
//     View > Interface row toggles with the bare `UCSICON` command (the same
//     flag the `UCSICON ON|OFF` forms and the UCS manager write). A missing
//     `ucs` block (no drawing open, older host) also stays `undefined`, exactly
//     like `ucsIconVisible` in `cad/ucs-manager.ts`.
//
// These are pure reads over the status value the caller passes in on each
// render; the menu bar re-renders from the shell context whenever the host
// publishes a new `cad_status`, so an open menu and the next reopened one both
// see the latest state. No store, no local state, no new command id or IPC; the
// row's click rides the existing menu funnel into the shared command router.
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { conceptTrayMenuChecked } from './tray-menu.ts';

/** The slice of the host status the View menu's checkable rows read. */
export interface ConceptViewMenuStatus {
  readonly gridEnabled?: unknown;
  readonly ucs?: unknown;
}

/** `cad_status.ucs.iconVisible`, or `undefined` when the status cannot report it. */
function ucsIconVisibleFlag(ucs: unknown): boolean | undefined {
  if (ucs === null || typeof ucs !== 'object') return undefined;
  const iconVisible = (ucs as { readonly iconVisible?: unknown }).iconVisible;
  return typeof iconVisible === 'boolean' ? iconVisible : undefined;
}

/**
 * The checked state of one concept View row, or `undefined` for every row that
 * is not a real host-backed View checkbox.
 *
 * GRID maps the host's `gridEnabled` boolean directly; UCSICON maps the host's
 * UCS-icon visibility, the same flag the row's `UCSICON` command toggles. A
 * known `false` is a real unchecked box; a missing or non-boolean fact is
 * `undefined` (plain menuitem), never a fabricated state.
 */
export function conceptViewMenuChecked(
  item: RibbonItem,
  status: ConceptViewMenuStatus | null | undefined,
): boolean | undefined {
  if (item.id === 'GRID') {
    const on = status?.gridEnabled;
    return typeof on === 'boolean' ? on : undefined;
  }
  if (item.id === 'UCSICON') return ucsIconVisibleFlag(status?.ucs);
  return undefined;
}

/**
 * The concept menubar's combined checked-state resolver.
 *
 * The Default Tray submenu keeps its chrome-local stores through
 * `conceptTrayMenuChecked`; the View menu's GRID and UCSICON rows read the
 * host status through `conceptViewMenuChecked`. Every other row returns
 * `undefined`, so the shared renderer keeps it a plain `menuitem`.
 */
export function conceptMenuChecked(
  item: RibbonItem,
  status: ConceptViewMenuStatus | null | undefined,
): boolean | undefined {
  return conceptTrayMenuChecked(item) ?? conceptViewMenuChecked(item, status);
}
