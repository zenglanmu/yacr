// The mechanical profile's left-hand tray (SolidWorks FeatureManager-derived
// panel list).
//
// SolidWorks docks the FeatureManager design tree, the PropertyManager and the
// ConfigurationManager on the **left**, which is why the profile's `traySide` is
// `left` (see `domains.ts`). Only panels with a real body are live:
//
//   * the FeatureManager design tree reads the host's `cad_mechanical_tree`
//     projection (features in evaluation order, then bodies);
//   * PropertyManager reuses the shared entity-info body over the real
//     `cad_status.selection` rows and points at the full Properties palette;
//   * Instructor names the active tool and its real next step.
//
// The ConfigurationManager lists the real named parameter configurations from
// the host's `cad_param_list` read and activates one through the same
// `-PARAMETERS CONFIG` write path as the command line. Creating/editing a
// configuration and the (runtime-only) active selection staying unsaved are said
// in the panel, not hidden behind buttons that cannot work.
import type { TrayPanel } from '../ui/slots.ts';

export const MECHANICAL_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'mechanical.tree', titleKey: 'mechanical.panel.tree', kind: 'mechanicalTree' },
  { id: 'mechanical.properties', titleKey: 'mechanical.panel.properties', kind: 'entityInfo' },
  {
    id: 'mechanical.configurations',
    titleKey: 'mechanical.panel.configurations',
    kind: 'configurations',
  },
  { id: 'mechanical.appearance', titleKey: 'mechanical.panel.appearance', kind: 'materials' },
  { id: 'mechanical.instructor', titleKey: 'mechanical.panel.instructor', kind: 'instructor' },
]);
