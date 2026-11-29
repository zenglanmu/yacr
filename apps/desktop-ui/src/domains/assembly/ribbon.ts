// The assembly domain's small CommandManager ribbon.
//
// SolidWorks' assembly document swaps the part tabs for component/mate tools.
// This build has no component-file model: a component is an INSERT block
// reference and the one mate is a coincident component-origin mate, so the
// ribbon exposes exactly those two commands plus the ordinary MOVE.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}
function tab(id: string, labelKey: string, panels: readonly RibbonPanel[], icon?: string): RibbonTab {
  return Object.freeze({ id, labelKey, ...(icon ? { icon } : {}), panels: Object.freeze([...panels]) });
}

const ASSEMBLY_ITEMS: readonly RibbonItem[] = Object.freeze([
  {
    id: 'assembly.insert_component',
    labelKey: 'assembly.item.insert_component',
    icon: 'copy',
    command: 'INSERTCOMPONENT',
    large: true,
  },
  {
    id: 'assembly.mate_coincident',
    labelKey: 'assembly.item.mate_coincident',
    icon: 'align',
    command: 'MATE COINCIDENT',
    large: true,
  },
  {
    id: 'assembly.mate_parallel',
    labelKey: 'assembly.item.mate_parallel',
    icon: 'align',
    command: 'MATE PARALLEL',
  },
  {
    id: 'assembly.more_mates',
    labelKey: 'assembly.item.more_mates',
    icon: 'align',
    pendingKey: 'assembly.pending.more_mates',
  },
  {
    id: 'assembly.move_component',
    labelKey: 'assembly.item.move_component',
    icon: 'move',
    command: 'MOVE',
  },
]);

export const ASSEMBLY_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  tab(
    'assembly.ribbon',
    'assembly.ribbon',
    [panel('assembly.components', 'assembly.panel.components', ASSEMBLY_ITEMS)],
    'assembly',
  ),
]);
