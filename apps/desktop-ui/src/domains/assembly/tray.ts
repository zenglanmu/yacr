// The assembly profile's left tray: the shared FeatureManager tree plus the
// mate list/property panel.
import type { TrayPanel } from '../ui/slots.ts';

export const ASSEMBLY_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'assembly.tree', titleKey: 'mechanical.panel.tree', kind: 'mechanicalTree' },
  { id: 'assembly.mates', titleKey: 'assembly.panel.mates', kind: 'assemblyMates' },
  { id: 'assembly.properties', titleKey: 'mechanical.panel.properties', kind: 'entityInfo' },
]);
