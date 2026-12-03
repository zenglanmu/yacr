// The BIM profile's contextual "Modify" tab (Revit's selection-time surface).
//
// Revit appends a "Modify" tab while something is selected and removes it when
// the selection clears. This module builds that tab from the **real** generic
// edit commands the kernel already has; a tool that has no operation stays out
// of it instead of shipping a disabled copy. Everything is data: the tab still
// passes the one shared admission (`runItem` → `cad_command`/`runAction`), so a
// command the carrier cannot service is disabled by the same rules as any other
// ribbon row.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

/** The minimum selection shape the tab reads (`cad_status.selection`). */
export interface ContextSelection {
  readonly count: number;
  readonly empty: boolean;
}

/** Revit's contextual tab id; stable so a band can track its appearance. */
export const BIM_CONTEXTUAL_TAB_ID = 'bim.modify_context';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

/**
 * The contextual Modify tab for a selection, or `null` when nothing is selected.
 *
 * `empty` is the host's own "no selection" answer; a count of zero is treated the
 * same way. The tab is never inferred from a local mirror.
 */
export function bimContextualTab(selection: ContextSelection | null | undefined): RibbonTab | null {
  if (!selection || selection.empty || selection.count <= 0) return null;
  const select = panel('bim.context.select', 'bim.panel.select', [
    { id: 'bim.context.properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties, large: true },
    { id: 'bim.context.selectsimilar', labelKey: 'draw.kind.selectsimilar', icon: 'selectAll', command: 'SELECTSIMILAR' },
    { id: 'bim.context.qselect', labelKey: 'draw.kind.qselect', icon: 'filter', command: 'QSELECT' },
    { id: 'bim.context.hide', labelKey: 'draw.kind.hideobjects', icon: 'eyeOff', command: 'HIDEOBJECTS' },
  ]);
  const modify = panel('bim.context.modify', 'bim.panel.modify', [
    { id: 'bim.context.move', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
    { id: 'bim.context.copy', labelKey: 'draw.kind.copy', icon: 'copy', command: 'COPY' },
    { id: 'bim.context.rotate', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
    { id: 'bim.context.mirror', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
    { id: 'bim.context.arrayrect', labelKey: 'draw.kind.arrayrect', icon: 'arrayrect', command: 'ARRAYRECT' },
    { id: 'bim.context.align', labelKey: 'draw.kind.align', icon: 'align', command: 'ALIGN' },
    { id: 'bim.context.trim', labelKey: 'draw.kind.trim', icon: 'trim', command: 'TRIM' },
    { id: 'bim.context.offset', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
    { id: 'bim.context.erase', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' },
    { id: 'bim.context.matchprop', labelKey: 'draw.kind.matchprop', icon: 'matchprop', command: 'MATCHPROP' },
  ]);
  const geometry = panel('bim.context.geometry', 'bim.panel.geometry', [
    { id: 'bim.context.union', labelKey: 'draw.kind.union', icon: 'dot', command: 'UNION' },
    { id: 'bim.context.subtract', labelKey: 'draw.kind.subtract', icon: 'dot', command: 'SUBTRACT' },
    { id: 'bim.context.intersect', labelKey: 'draw.kind.intersect', icon: 'dot', command: 'INTERSECT' },
    { id: 'bim.context.slice', labelKey: 'draw.kind.slice', icon: 'trim', command: 'SLICE' },
  ]);
  const clipboard = panel('bim.context.clipboard', 'bim.panel.clipboard', [
    { id: 'bim.context.cut', labelKey: 'bim.item.cut', icon: 'erase', command: 'CUTCLIP' },
    { id: 'bim.context.copyclip', labelKey: 'bim.item.copyclip', icon: 'copy', command: 'COPYCLIP' },
    { id: 'bim.context.paste', labelKey: 'bim.item.pasteclip', icon: 'clipboard', command: 'PASTECLIP' },
  ]);
  return Object.freeze({
    id: BIM_CONTEXTUAL_TAB_ID,
    labelKey: 'bim.tab.modify',
    contextual: true,
    panels: Object.freeze([select, modify, geometry, clipboard]),
  });
}

/** The permanent tabs plus the contextual tab, in Revit's append-at-end order. */
export function withBimContextualTab(
  tabs: readonly RibbonTab[],
  selection: ContextSelection | null | undefined,
): readonly RibbonTab[] {
  const contextual = bimContextualTab(selection);
  return contextual ? Object.freeze([...tabs, contextual]) : tabs;
}
