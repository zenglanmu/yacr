// Register the assembly profile: a component/mate ribbon and the shared
// FeatureManager tray (components and mates come from `cad_mechanical_tree`).
import { registerDomainUi } from '../ui/registry.ts';
import { ASSEMBLY_TRAY } from './tray.ts';
import { ASSEMBLY_RIBBON_TABS } from './ribbon.ts';

registerDomainUi('assembly', {
  ribbon: ASSEMBLY_RIBBON_TABS,
  tray: ASSEMBLY_TRAY,
});
