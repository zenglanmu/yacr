// The drawing profile's left tray: the real sheet list plus honest pending
// palettes for the view palette and drawing properties.
import type { TrayPanel } from '../ui/slots.ts';

export const DRAWING_TRAY: readonly TrayPanel[] = Object.freeze<TrayPanel[]>([
  { id: 'drawing.sheets', titleKey: 'drawing.panel.sheets', kind: 'drawingSheets' },
  { id: 'drawing.fields', titleKey: 'drawing.panel.fields', kind: 'drawingFields' },
  { id: 'drawing.section_panel', titleKey: 'drawing.panel.section', kind: 'drawingSection' },
  { id: 'drawing.detail_panel', titleKey: 'drawing.panel.detail', kind: 'drawingDetail' },
  { id: 'drawing.note_panel', titleKey: 'drawing.panel.note', kind: 'drawingNote' },
  { id: 'drawing.bom_panel', titleKey: 'drawing.panel.bom', kind: 'drawingBom' },
  {
    id: 'drawing.view_palette',
    titleKey: 'drawing.panel.view_palette',
    kind: 'pending',
    pendingKey: 'drawing.pending.view_palette',
  },
]);
