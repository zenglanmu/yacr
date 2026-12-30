// The BIM profile's status bar: a Revit-style strip, not the drafting bar.
//
// Revit's status bar is not a row of AutoCAD drafting toggles. It is a quiet
// strip: a live hint on the left (the current tool step, or "Select"), the
// active view context, and a few text commands on the right. This spec is the
// **data** that the shared `DomainStatusBar` renders; every item is a real shell
// action or router command, and every readout is projected from `cad_status`.
//
// The bar is registered through the domain slot registry, which is also the path
// a plugin patch uses. A plugin may replace this spec wholesale (the later
// registration wins), which is what makes the bottom bar plugin-rewritable.
import type { StatusBarSpec } from '../ui/slots.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

export const BIM_STATUS_BAR: StatusBarSpec = Object.freeze({
  id: 'bim.statusbar',
  ariaLabelKey: 'bim.status.aria',
  readouts: ['toolStep', 'selection', 'viewMode', 'space', 'workset', 'designOption'] as const,
  items: Object.freeze([
    // Revit's status bar exposes view/chrome state rather than drafting aids.
    { id: 'bim.status.filter', labelKey: 'selection_filter.group.select', icon: 'filter', command: 'FILTER', hintKey: 'selection_filter.title' },
    { id: 'bim.status.clean', labelKey: 'status.clean_screen', icon: 'cleanScreen', action: SHELL_ACTIONS.cleanScreen },
    { id: 'bim.status.properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties },
    { id: 'bim.status.fileinfo', labelKey: 'fileinfo.title', icon: 'info', action: SHELL_ACTIONS.fileinfo },
    { id: 'bim.status.diagnostics', labelKey: 'diagnostics.title', icon: 'diagnostics', action: SHELL_ACTIONS.diagnostics },
    { id: 'bim.status.options', labelKey: 'dialog.options.title', icon: 'settings', action: SHELL_ACTIONS.options },
  ]),
});
