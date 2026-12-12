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
//   * Schedules are a live report over the same `cad_bim_query` answer the
//     browse panel reads: the host's facet summary is the group list and a
//     drill-down selects that component's geometry;
//   * Instructor names the active tool and its real next step.
import type { TrayPanel } from '../ui/slots.ts';

export const BIM_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'bim.properties', titleKey: 'bim.panel.properties', kind: 'bimProperties' },
  { id: 'bim.project_browser', titleKey: 'bim.panel.project_browser', kind: 'bimBrowser' },
  { id: 'bim.visibility', titleKey: 'bim.panel.visibility', kind: 'tags' },
  { id: 'bim.browse', titleKey: 'bim.panel.browse', kind: 'bimQuery' },
  { id: 'bim.schedule_view', titleKey: 'bim.panel.schedules', kind: 'bimSchedule' },
  { id: 'bim.view_range', titleKey: 'bim.viewrange.title', kind: 'bimViewRange' },
  { id: 'bim.levels', titleKey: 'bim.panel.levels', kind: 'bimLevels' },
  { id: 'bim.instructor', titleKey: 'bim.panel.instructor', kind: 'instructor' },
]);
