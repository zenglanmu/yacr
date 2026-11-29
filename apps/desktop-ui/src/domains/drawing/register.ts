// Register the drawing profile: sheet creation ribbon and the sheet/view tray.
import { registerDomainUi } from '../ui/registry.ts';
import { DRAWING_RIBBON_TABS } from './ribbon.ts';
import { DRAWING_TRAY } from './tray.ts';

registerDomainUi('drawing', {
  ribbon: DRAWING_RIBBON_TABS,
  tray: DRAWING_TRAY,
});
