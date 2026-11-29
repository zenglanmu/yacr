// The drawing profile's CommandManager ribbon.
//
// `MAKEDRAWING` creates one sheet with a title block and one projected model
// view; `DRAWVIEW FRONT` and `DRAWBOM` are real commands, and manually placed
// dimensions/BOM editing/section/detail views and free-text notes live in the
// left tray panels. Leader annotations, symbols and weldment marks have no
// kernel or picker yet, so each is an explicit pending row with its own sentence
// instead of a button that silently does nothing.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}
function tab(id: string, labelKey: string, panels: readonly RibbonPanel[]): RibbonTab {
  return Object.freeze({ id, labelKey, panels: Object.freeze([...panels]) });
}
function pending(id: string, labelKey: string, icon: string, pendingKey: string): RibbonItem {
  return Object.freeze({ id, labelKey, icon, pendingKey });
}

export const DRAWING_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  tab('drawing.ribbon', 'drawing.ribbon', [
    panel('drawing.sheet', 'drawing.panel.sheet', [
      {
        id: 'drawing.make',
        labelKey: 'drawing.item.make',
        icon: 'file',
        command: 'MAKEDRAWING',
        large: true,
      },
      {
        id: 'drawing.new_sheet',
        labelKey: 'drawing.item.new_sheet',
        icon: 'file',
        command: 'NEWSHEET',
      },
      {
        id: 'drawing.projected_view',
        labelKey: 'drawing.item.projected_view',
        icon: 'viewFront',
        command: 'DRAWVIEW FRONT',
      },
      pending(
        'drawing.projected_more',
        'drawing.item.projected_more',
        'viewRight',
        'drawing.pending.projected_more',
      ),
    ]),
    panel('drawing.annotation', 'drawing.panel.annotation', [
      pending(
        'drawing.smart_dimension',
        'drawing.item.smart_dimension',
        'dimension',
        'drawing.pending.smart_dimension',
      ),
      pending(
        'drawing.model_items',
        'drawing.item.model_items',
        'insert',
        'drawing.pending.model_items',
      ),
      {
        id: 'drawing.bom',
        labelKey: 'drawing.item.bom',
        icon: 'table',
        command: 'DRAWBOM',
      },
      {
        id: 'drawing.bom_rollup',
        labelKey: 'drawing.item.bom_rollup',
        icon: 'table',
        command: 'BOMROLLUP',
      },
      pending(
        'drawing.weld_symbol',
        'drawing.item.weld_symbol',
        'hatch',
        'drawing.pending.weld_symbol',
      ),
    ]),
  ]),
]);
