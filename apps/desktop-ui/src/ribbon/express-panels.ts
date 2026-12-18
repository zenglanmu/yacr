// The AutoCAD 2024 Express Tools tab: this build's grouping of the Express
// commands it really implements.
//
// Official 2024 Help ("About AutoCAD Express Tools", "To Work With Express
// Tools" and "EXPRESSTOOLS") confirms that most Express Tools live on the
// ribbon's Express Tools tab, and the Express Tools Reference lists the
// commands. Those pages give **no** screenshot of the tab and no ribbon panel
// list, so the panel names and the grouping below are this build's own
// organisation by command family — never a transcription of a 2024 layout.
//
// Every clickable item dispatches a non-refusal router command the host
// vocabulary admits; the existing Annotate > Text and Home > Modify Express
// entries stay in place. Commands the 2024 reference lists but this build does
// not implement, implements only as a typed-argument/pick line, or answers with
// a named refusal are deliberately absent instead of being dead buttons:
// ARCTEXT, BREAKLINE, EXOFFSET, EXPRESSMENU, EXPRESSTOOLS, FS (command-line
// only), LAYOUTMERGE, MOCORO, MSTRETCH, TEXTFIT, TSCALE, TCOUNT, TCIRCLE and
// the remaining named refusals. The split buttons repeat the real argument
// forms the Modify panel already sends; no invented value is offered.
import type { RibbonCommandItem, RibbonItem, RibbonPanel } from './ribbon-model.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function command(
  id: string,
  labelKey: string,
  icon: string,
  token: string,
  hintKey?: string,
): RibbonCommandItem {
  return {
    id,
    labelKey,
    icon,
    command: token,
    ...(hintKey === undefined ? {} : { hintKey }),
  };
}

/** `TCASE` split button: the bare Title form plus the five typed modes. */
const TCASE_ITEM: RibbonCommandItem = Object.freeze({
  id: 'TCASE',
  labelKey: 'draw.kind.tcase',
  icon: 'pencil',
  command: 'TCASE',
  hintKey: 'draw.kind.tcase.hint',
  variants: Object.freeze([
    { id: 'TCASE TITLE', labelKey: 'draw.kind.tcase.title', icon: 'pencil', command: 'TCASE T' },
    { id: 'TCASE UPPER', labelKey: 'draw.kind.tcase.upper', icon: 'pencil', command: 'TCASE U' },
    { id: 'TCASE LOWER', labelKey: 'draw.kind.tcase.lower', icon: 'pencil', command: 'TCASE L' },
    { id: 'TCASE SENTENCE', labelKey: 'draw.kind.tcase.sentence', icon: 'pencil', command: 'TCASE S' },
    { id: 'TCASE TOGGLE', labelKey: 'draw.kind.tcase.toggle', icon: 'pencil', command: 'TCASE G' },
  ]),
});

/** `TREX` split button: the two operations over the current selection. */
const TREX_ITEM: RibbonCommandItem = Object.freeze({
  id: 'TREX',
  labelKey: 'draw.kind.trex',
  icon: 'trim',
  command: 'TREX',
  hintKey: 'draw.kind.trex.hint',
  variants: Object.freeze([
    { id: 'TREX TRIM', labelKey: 'draw.kind.trex.trim', icon: 'trim', command: 'TREX TRIM' },
    { id: 'TREX EXTEND', labelKey: 'draw.kind.trex.extend', icon: 'extend', command: 'TREX EXTEND' },
  ]),
});

/** `MPEDIT` split button: the three PEDIT options over the whole selection. */
const MPEDIT_ITEM: RibbonCommandItem = Object.freeze({
  id: 'MPEDIT',
  labelKey: 'draw.kind.mpedit',
  icon: 'polyline',
  command: 'MPEDIT',
  hintKey: 'draw.kind.mpedit.hint',
  variants: Object.freeze([
    { id: 'MPEDIT CLOSE', labelKey: 'draw.kind.mpedit.close', icon: 'polyline', command: 'MPEDIT CLOSE' },
    { id: 'MPEDIT OPEN', labelKey: 'draw.kind.mpedit.open', icon: 'polyline', command: 'MPEDIT OPEN' },
    { id: 'MPEDIT REVERSE', labelKey: 'draw.kind.mpedit.reverse', icon: 'mirror', command: 'MPEDIT REVERSE' },
  ]),
});

export const EXPRESS_TEXT_PANEL = panel('express_text', 'ribbon.panel.express_text', [
  command('TORIENT', 'draw.kind.torient', 'rotate', 'TORIENT', 'draw.kind.torient.hint'),
  TCASE_ITEM,
  command('TXT2MTXT', 'draw.kind.txt2mtxt', 'copy', 'TXT2MTXT', 'draw.kind.txt2mtxt.hint'),
  command('TEXTMASK', 'draw.kind.textmask', 'eyeOff', 'TEXTMASK', 'draw.kind.textmask.hint'),
  command('TEXTUNMASK', 'draw.kind.textunmask', 'eye', 'TEXTUNMASK', 'draw.kind.textunmask.hint'),
]);

export const EXPRESS_BLOCKS_PANEL = panel('express_blocks', 'ribbon.panel.express_blocks', [
  command('BCOUNT', 'draw.kind.bcount', 'properties', 'BCOUNT', 'draw.kind.bcount.hint'),
  command('BLOCK?', 'draw.kind.block_list', 'properties', 'BLOCK?', 'draw.kind.block_list.hint'),
  command('BURST', 'draw.kind.burst', 'explode', 'BURST', 'draw.kind.burst.hint'),
  command('BTRIM', 'draw.kind.btrim', 'trim', 'BTRIM', 'draw.kind.btrim.hint'),
  command('BEXTEND', 'draw.kind.bextend', 'extend', 'BEXTEND', 'draw.kind.bextend.hint'),
  command('CLIPIT', 'draw.kind.clipit', 'reference', 'CLIPIT', 'draw.kind.clipit.hint'),
]);

export const EXPRESS_MODIFY_PANEL = panel('express_modify', 'ribbon.panel.express_modify', [
  command('EXTRIM', 'draw.kind.extrim', 'trim', 'EXTRIM', 'draw.kind.extrim.hint'),
  TREX_ITEM,
  MPEDIT_ITEM,
  command('CDORDER', 'draw.kind.cdorder', 'arrayrect', 'CDORDER', 'draw.kind.cdorder.hint'),
  command('FLATTEN', 'draw.kind.flatten', 'move', 'FLATTEN', 'draw.kind.flatten.hint'),
]);

export const EXPRESS_DIMENSION_PANEL = panel('express_dimension', 'ribbon.panel.express_dimension', [
  command('DIMREASSOC', 'draw.kind.dimreassoc', 'dimlinear', 'DIMREASSOC', 'draw.kind.dimreassoc.hint'),
]);

export const EXPRESS_REPORTS_PANEL = panel('express_reports', 'ribbon.panel.express_reports', [
  command('XDLIST', 'draw.kind.xdlist', 'properties', 'XDLIST', 'draw.kind.xdlist.hint'),
  command('XLIST', 'draw.kind.xlist', 'properties', 'XLIST', 'draw.kind.xlist.hint'),
  command('ACADINFO', 'draw.kind.acadinfo', 'info', 'ACADINFO', 'draw.kind.acadinfo.hint'),
  command('EDITTIME', 'draw.kind.edittime', 'diagnostics', 'EDITTIME', 'draw.kind.edittime.hint'),
  command('JULIAN', 'draw.kind.julian', 'diagnostics', 'JULIAN', 'draw.kind.julian.hint'),
]);

export const EXPRESS_TOOLS_PANEL = panel('express_tools', 'ribbon.panel.express_tools', [
  command('SSX', 'draw.kind.ssx', 'selectAll', 'SSX', 'draw.kind.ssx.hint'),
  command('ALIASEDIT', 'draw.kind.aliasedit', 'terminal', 'ALIASEDIT', 'draw.kind.aliasedit.hint'),
  command('SYSVDLG', 'draw.kind.sysvdlg', 'settings', 'SYSVDLG', 'draw.kind.sysvdlg.hint'),
  command('TFRAMES', 'draw.kind.tframes', 'reference', 'TFRAMES', 'draw.kind.tframes.hint'),
  command('DWGLOG', 'draw.kind.dwglog', 'save', 'DWGLOG', 'draw.kind.dwglog.hint'),
]);
