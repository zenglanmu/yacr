// The BIM profile's tray panel list (Revit-derived panel order).
//
// Revit docks Properties and the Project Browser on the left; this profile
// declares `traySide: 'left'`, and `DomainTray` renders the two live palettes as
// the BIM dock. The panel **order and meaning** follow the reference.
//
// Only panels with a real body are live:
//
//   * Properties (`bimProperties`) reads the host's `cad_status.selection` rows
//     and shows the Type Selector / Type Properties as explicit pending rows
//     (this build has no family type system);
//   * Project Browser (`bimBrowser`) builds its tree from the host's own
//     `layouts`, `blocks`, `groups` and `references` blocks; the schedule leaf
//     only launches the existing BIM browse panel;
//   * Visibility/Graphics opens the existing Layers palette, which owns the real
//     visibility state;
//   * BIM Browse opens the read-only component panel over `cad_bim_query`;
//   * Schedules are still an explicit `pending` panel: there is no Revit
//     schedule model in this build;
//   * Instructor names the active tool and its real next step.
import type { TrayPanel } from '../ui/slots.ts';

const pending = (id: string, titleKey: string, pendingKey: string): TrayPanel => ({
  id,
  titleKey,
  kind: 'pending',
  pendingKey,
});

export const BIM_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'bim.properties', titleKey: 'bim.panel.properties', kind: 'bimProperties' },
  { id: 'bim.project_browser', titleKey: 'bim.panel.project_browser', kind: 'bimBrowser' },
  { id: 'bim.visibility', titleKey: 'bim.panel.visibility', kind: 'tags' },
  { id: 'bim.browse', titleKey: 'bim.panel.browse', kind: 'bimQuery' },
  pending('bim.schedule_view', 'bim.panel.schedules', 'bim.pending.schedules'),
  { id: 'bim.instructor', titleKey: 'bim.panel.instructor', kind: 'instructor' },
]);
