// Catalog slice: the view refresh and file/plot rows (part of the display table;
// see `catalog.ts` for the composed list).
import type { CommandCatalogEntry } from './catalog-entry.ts';

export const VIEW_FILE_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // The 2026-11-07 view batch. REDRAW/REGEN and their ALL forms are payload-free
  // refresh/regeneration stamps; VIEWBACK/VIEWFORWARD walk the per-viewport view
  // stack. VIEW/VIEWGO/VPOINT are typed-argument selectors: a button cannot
  // invent the name or the direction, so their command-line grammar lives in
  // `gating.ts` and the catalog row only makes them discoverable.
  { id: 'REDRAW', labelKey: 'draw.kind.redraw', icon: 'view', group: 'view' },
  { id: 'REDRAWALL', labelKey: 'draw.kind.redrawall', icon: 'view', group: 'view' },
  { id: 'REGEN', labelKey: 'draw.kind.regen', icon: 'view', group: 'view' },
  { id: 'REGENALL', labelKey: 'draw.kind.regenall', icon: 'view', group: 'view' },
  { id: 'VIEW', labelKey: 'draw.kind.view', icon: 'view', group: 'view' },
  { id: 'VIEWGO', labelKey: 'draw.kind.viewgo', icon: 'viewTop', group: 'view' },
  { id: 'VIEWBACK', labelKey: 'draw.kind.viewback', icon: 'zoomPrevious', group: 'view' },
  { id: 'VIEWFORWARD', labelKey: 'draw.kind.viewforward', icon: 'view', group: 'view' },
  { id: 'VPOINT', labelKey: 'draw.kind.vpoint', icon: 'axes', group: 'view' },

  { id: 'SKETCH', labelKey: 'draw.kind.sketch', icon: 'spline', group: 'draw' },
  { id: 'TEXT3D', labelKey: 'draw.kind.text3d', icon: 'pushPull', group: 'draw' },
  { id: 'TRACE', labelKey: 'draw.kind.trace', icon: 'line', group: 'draw' },
  { id: 'MOCORO', labelKey: 'draw.kind.mocoro', icon: 'copy', group: 'modify' },
  { id: 'MSTRETCH', labelKey: 'draw.kind.mstretch', icon: 'stretch', group: 'modify' },
  { id: 'VIEWRES', labelKey: 'draw.kind.viewres', icon: 'view', group: 'view' },
  { id: 'VSCURRENT', labelKey: 'draw.kind.vscurrent', icon: 'viewTop', group: 'view' },
  // Round-19 view detail level (`DETAIL <COARSE|MEDIUM|FINE>`): shared base
  // command; the label key is the existing BIM view-bar detail label.
  { id: 'DETAIL', labelKey: 'bim.viewbar.detail', icon: 'bimVisualStyle', group: 'view' },
  { id: 'LINETYPE', labelKey: 'draw.kind.linetype', icon: 'properties', group: 'properties' },

  // The 2026-11-09 pilot batch of payload-free command-line names. QTEXT/FILL/
  // TFRAMES/REGENAUTO/ISODRAFT are session-only tokens with no renderer effect:
  // the host records the word but this build applies no display change, so no row
  // here may promise one. BCOUNT/COUNT/EDITTIME/JULIAN/XLIST are read-only
  // reports over the open drawing. None takes a parameter or a capability gate;
  // all need a drawing open (`gating.ts`). Appended last so no shipped row moves,
  // and the report rows reuse the existing `properties`/`diagnostics` marks while
  // the display toggles reuse `eye`/`reference`/`view`/`axes`.
  { id: 'QTEXT', labelKey: 'draw.kind.qtext', icon: 'terminal', group: 'view' },
  { id: 'FILL', labelKey: 'draw.kind.fill', icon: 'eye', group: 'view' },
  { id: 'TFRAMES', labelKey: 'draw.kind.tframes', icon: 'reference', group: 'view' },
  { id: 'REGENAUTO', labelKey: 'draw.kind.regenauto', icon: 'view', group: 'view' },
  { id: 'ISODRAFT', labelKey: 'draw.kind.isodraft', icon: 'axes', group: 'view' },
  { id: 'BCOUNT', labelKey: 'draw.kind.bcount', icon: 'properties', group: 'annotate' },
  { id: 'COUNT', labelKey: 'draw.kind.count', icon: 'selectAll', group: 'modify' },
  { id: 'EDITTIME', labelKey: 'draw.kind.edittime', icon: 'diagnostics', group: 'view' },
  { id: 'JULIAN', labelKey: 'draw.kind.julian', icon: 'diagnostics', group: 'view' },
  { id: 'XLIST', labelKey: 'draw.kind.xlist', icon: 'properties', group: 'annotate' },

  // The 2026-11-09 Wave 2 batch: ten session tokens, eight read-only reports and
  // twelve named refusals. Tokens flip session state only and change no renderer
  // output; reports read data this build really has and name anything absent;
  // refusals answer with a stable `Unsupported` reason and must never be
  // presented as working features. Appended last so no shipped row moves.
  { id: 'DRAGMODE', labelKey: 'draw.kind.dragmode', icon: 'move', group: 'view' },
  { id: 'APERTURE', labelKey: 'draw.kind.aperture', icon: 'snap', group: 'view' },
  { id: 'ISOPLANE', labelKey: 'draw.kind.isoplane', icon: 'axes', group: 'view' },
  { id: 'HIGHLIGHTNEW', labelKey: 'draw.kind.highlightnew', icon: 'alert', group: 'view' },
  { id: 'TRAYSETTINGS', labelKey: 'draw.kind.traysettings', icon: 'settings', group: 'view' },
  { id: 'TEXTSCR', labelKey: 'draw.kind.textscr', icon: 'terminal', group: 'view' },
  { id: 'GRAPHSCR', labelKey: 'draw.kind.graphscr', icon: 'drawing', group: 'view' },
  { id: 'FINDINCLUDE', labelKey: 'draw.kind.findinclude', icon: 'search', group: 'modify' },
  { id: 'FINDMATCH', labelKey: 'draw.kind.findmatch', icon: 'search', group: 'modify' },
  { id: 'REVCLOUDPROPERTIES', labelKey: 'draw.kind.revcloudproperties', icon: 'properties', group: 'draw' },
  { id: 'SYSVARMONITOR', labelKey: 'draw.kind.sysvarmonitor', icon: 'settings', group: 'properties' },
  { id: 'SYSVDLG', labelKey: 'draw.kind.sysvdlg', icon: 'settings', group: 'properties' },
  { id: 'VTOPTIONS', labelKey: 'draw.kind.vtoptions', icon: 'view', group: 'view' },
  { id: 'ALIASEDIT', labelKey: 'draw.kind.aliasedit', icon: 'terminal', group: 'properties' },
  { id: 'WHOHAS', labelKey: 'draw.kind.whohas', icon: 'info', group: 'view' },
  { id: 'ACADINFO', labelKey: 'draw.kind.acadinfo', icon: 'info', group: 'view' },
  { id: 'PTYPE', labelKey: 'draw.kind.ptype', icon: 'point', group: 'properties' },
  // The reference spelling of the same Point Style dialog (`DDPTYPE` in the
  // Format menu; AutoCAD's command page for it was unavailable, the menu row is
  // the evidence). It opens the dialog the chrome already owns; the typed value
  // form stays `PTYPE <code> [<size>]`, which is where the write happens.
  { id: 'DDPTYPE', labelKey: 'draw.kind.ddptype', icon: 'point', group: 'properties' },
  { id: 'SCALELISTEDIT', labelKey: 'draw.kind.scalelistedit', icon: 'scale', group: 'properties' },
  { id: 'HYPERLINKOPTIONS', labelKey: 'draw.kind.hyperlinkoptions', icon: 'alert', group: 'view' },
  { id: 'INPUTSEARCHOPTIONS', labelKey: 'draw.kind.inputsearchoptions', icon: 'search', group: 'view' },
  { id: '-INPUTSEARCHOPTIONS', labelKey: 'draw.kind.dashinputsearchoptions', icon: 'search', group: 'view' },
  { id: 'SIGVALIDATE', labelKey: 'draw.kind.sigvalidate', icon: 'check', group: 'view' },
  { id: 'BASE', labelKey: 'draw.kind.base', icon: 'point', group: 'draw' },
  { id: 'LIMITS', labelKey: 'draw.kind.limits', icon: 'grid', group: 'view' },
  { id: 'VIEWPLOTDETAILS', labelKey: 'draw.kind.viewplotdetails', icon: 'printer', group: 'view' },
  { id: 'VPLAYER', labelKey: 'draw.kind.vplayer', icon: 'layers', group: 'view' },
  { id: 'MVIEW', labelKey: 'draw.kind.mview', icon: 'view', group: 'view' },
  { id: 'PSBSCALE', labelKey: 'draw.kind.psbscale', icon: 'scale', group: 'view' },
  { id: 'PSTSCALE', labelKey: 'draw.kind.pstscale', icon: 'scale', group: 'view' },
  { id: 'MVSETUP', labelKey: 'draw.kind.mvsetup', icon: 'drawing', group: 'view' },

  // The 2026-11-09 Wave 3 batch: eight reports/session commands and twenty-two
  // named refusals. MSPACE/PSPACE reuse the existing MODEL/SPACE session path;
  // STYLE/-STYLE, MLEADERSTYLE and BLOCK? are read-only table reports;
  // DIMREASSOC/DIMREASSOCIATE are non-associative no-ops. The rest answer with a
  // stable `Unsupported` reason and must never be presented as working features.
  // Appended last so no shipped row moves. BLOCK?'s label slug is
  // `block_list` because `?` is not a legal i18n key character.
  { id: 'MSPACE', labelKey: 'draw.kind.mspace', icon: 'view', group: 'view' },
  { id: 'PSPACE', labelKey: 'draw.kind.pspace', icon: 'drawing', group: 'view' },
  { id: 'STYLE', labelKey: 'draw.kind.style', icon: 'font', group: 'properties' },
  { id: '-STYLE', labelKey: 'draw.kind.dashstyle', icon: 'font', group: 'properties' },
  { id: 'MLEADERSTYLE', labelKey: 'draw.kind.mleaderstyle', icon: 'properties', group: 'annotate' },
  { id: 'BLOCK?', labelKey: 'draw.kind.block_list', icon: 'properties', group: 'properties' },
  { id: 'DIMREASSOC', labelKey: 'draw.kind.dimreassoc', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMREASSOCIATE', labelKey: 'draw.kind.dimreassociate', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMJOGGED', labelKey: 'draw.kind.dimjogged', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMINSPECT', labelKey: 'draw.kind.diminspect', icon: 'dimlinear', group: 'annotate' },
  { id: '-DIMINSPECT', labelKey: 'draw.kind.dashdiminspect', icon: 'dimlinear', group: 'annotate' },
  { id: 'ANNORESET', labelKey: 'draw.kind.annoreset', icon: 'font', group: 'annotate' },
  { id: 'ANNOUPDATE', labelKey: 'draw.kind.annoupdate', icon: 'font', group: 'annotate' },
  { id: 'OBJECTSCALE', labelKey: 'draw.kind.objectscale', icon: 'scale', group: 'properties' },
  { id: '-OBJECTSCALE', labelKey: 'draw.kind.dashobjectscale', icon: 'scale', group: 'properties' },
  { id: 'QLATTACH', labelKey: 'draw.kind.qlattach', icon: 'properties', group: 'annotate' },
  { id: 'QLATTACHSET', labelKey: 'draw.kind.qlattachset', icon: 'properties', group: 'annotate' },
  { id: 'QLDETACHSET', labelKey: 'draw.kind.qldetachset', icon: 'properties', group: 'annotate' },
  { id: 'ARRAYCLOSE', labelKey: 'draw.kind.arrayclose', icon: 'arrayrect', group: 'modify' },
  { id: 'ARRAYEDIT', labelKey: 'draw.kind.arrayedit', icon: 'arrayrect', group: 'modify' },
  { id: 'BEDIT', labelKey: 'draw.kind.bedit', icon: 'drawing', group: 'properties' },
  { id: '-BEDIT', labelKey: 'draw.kind.dashbedit', icon: 'drawing', group: 'properties' },
  { id: 'BCLOSE', labelKey: 'draw.kind.bclose', icon: 'drawing', group: 'properties' },
  { id: 'BCYCLEORDER', labelKey: 'draw.kind.bcycleorder', icon: 'drawing', group: 'properties' },
  { id: 'BGRIPSET', labelKey: 'draw.kind.bgripset', icon: 'drawing', group: 'properties' },
  { id: 'BESETTINGS', labelKey: 'draw.kind.besettings', icon: 'settings', group: 'properties' },
  { id: 'BTESTBLOCK', labelKey: 'draw.kind.btestblock', icon: 'drawing', group: 'properties' },
  { id: 'LAYERPALETTE', labelKey: 'draw.kind.layerpalette', icon: 'layers', group: 'view' },
  { id: 'CONSTRAINTBAR', labelKey: 'draw.kind.constraintbar', icon: 'alert', group: 'view' },
  { id: 'CONSTRAINTSETTINGS', labelKey: 'draw.kind.constraintsettings', icon: 'settings', group: 'view' },

  // The 2026-11-09 Wave 4 batch: the first extended batch with real entity
  // writes. The first twelve reuse the existing planners/write paths and are
  // Work-only; the last eighteen are stable named refusals and stay
  // Viewer-legal. Appended last so no shipped row moves.
  { id: 'CENTERMARK', labelKey: 'draw.kind.centermark', icon: 'circle', group: 'draw' },
  { id: 'CENTERLINE', labelKey: 'draw.kind.centerline', icon: 'line', group: 'draw' },
  { id: 'NCOPY', labelKey: 'draw.kind.ncopy', icon: 'copy', group: 'modify' },
  { id: 'COPYTOLAYER', labelKey: 'draw.kind.copytolayer', icon: 'layers', group: 'modify' },
  { id: '-COPYTOLAYER', labelKey: 'draw.kind.dashcopytolayer', icon: 'layers', group: 'modify' },
  { id: 'CDORDER', labelKey: 'draw.kind.cdorder', icon: 'arrayrect', group: 'modify' },
  { id: 'FLATTEN', labelKey: 'draw.kind.flatten', icon: 'move', group: 'modify' },
  { id: 'XPLODE', labelKey: 'draw.kind.xplode', icon: 'explode', group: 'modify' },
  { id: 'BTRIM', labelKey: 'draw.kind.btrim', icon: 'trim', group: 'modify' },
  { id: 'BEXTEND', labelKey: 'draw.kind.bextend', icon: 'extend', group: 'modify' },
  { id: 'CHANGE', labelKey: 'draw.kind.change', icon: 'properties', group: 'modify' },
  { id: 'CHPROP', labelKey: 'draw.kind.chprop', icon: 'properties', group: 'modify' },
  { id: 'BSCALE', labelKey: 'draw.kind.bscale', icon: 'scale', group: 'modify' },
  { id: 'MINSERT', labelKey: 'draw.kind.minsert', icon: 'arrayrect', group: 'modify' },
  { id: 'BLOCKREPLACE', labelKey: 'draw.kind.blockreplace', icon: 'copy', group: 'modify' },
  { id: 'BREPLACE', labelKey: 'draw.kind.breplace', icon: 'copy', group: 'modify' },
  { id: '-BREPLACE', labelKey: 'draw.kind.dashbreplace', icon: 'copy', group: 'modify' },
  { id: 'SPLINEDIT', labelKey: 'draw.kind.splinedit', icon: 'spline', group: 'modify' },
  { id: 'GEOGRAPHICLOCATION', labelKey: 'draw.kind.geographiclocation', icon: 'settings', group: 'modify' },
  { id: 'MLEDIT', labelKey: 'draw.kind.mledit', icon: 'line', group: 'modify' },
  { id: '-MLEDIT', labelKey: 'draw.kind.dashmledit', icon: 'line', group: 'modify' },
  { id: 'BURST', labelKey: 'draw.kind.burst', icon: 'explode', group: 'modify' },
  { id: 'CLIP', labelKey: 'draw.kind.clip', icon: 'reference', group: 'modify' },
  { id: 'CLIPIT', labelKey: 'draw.kind.clipit', icon: 'reference', group: 'modify' },
  { id: 'REGION', labelKey: 'draw.kind.region', icon: 'polygon', group: 'draw' },
  { id: 'ADDSELECTED', labelKey: 'draw.kind.addselected', icon: 'selectAll', group: 'modify' },
  { id: 'WBLOCK', labelKey: 'draw.kind.wblock', icon: 'save', group: 'file' },
  { id: '-WBLOCK', labelKey: 'draw.kind.dashwblock', icon: 'save', group: 'file' },
  { id: 'BSAVE', labelKey: 'draw.kind.bsave', icon: 'save', group: 'file' },
  { id: 'BSAVEAS', labelKey: 'draw.kind.bsaveas', icon: 'save', group: 'file' },
  { id: 'CHSPACE', labelKey: 'draw.kind.chspace', icon: 'layers', group: 'modify' },

  // The 2026-11-09 Wave 5 batch, updated by ADR-0055 M3: ATTDISP is the
  // session attribute-display setting; BATTMAN/BATTORDER report/rewrite
  // attributes and the XREF family stays read-only; the in-drawing attribute
  // commands are real writes, ATTOUT/ATTIN are the typed CSV file lanes
  // (read-only export and one-transaction import), and ATTEXT/-EATTEXT/EATTEXT
  // are the typed CDF/SDF extraction lanes (read-only; DXF refused by name).
  // -ATTEXT keeps its named refusal. Appended last so no shipped row moves.
  { id: 'ATTDISP', labelKey: 'draw.kind.attdisp', icon: 'properties', group: 'view' },
  { id: 'BATTMAN', labelKey: 'draw.kind.battman', icon: 'properties', group: 'properties' },
  { id: 'BATTORDER', labelKey: 'draw.kind.battorder', icon: 'properties', group: 'properties' },
  { id: 'XREF', labelKey: 'draw.kind.xref', icon: 'reference', group: 'file' },
  { id: '-XREF', labelKey: 'draw.kind.dashxref', icon: 'reference', group: 'file' },
  { id: 'EXTERNALREFERENCES', labelKey: 'draw.kind.externalreferences', icon: 'reference', group: 'file' },
  { id: 'EXTERNALREFERENCESCLOSE', labelKey: 'draw.kind.externalreferencesclose', icon: 'reference', group: 'file' },
  { id: 'ATTDEF', labelKey: 'draw.kind.attdef', icon: 'properties', group: 'draw' },
  { id: '-ATTDEF', labelKey: 'draw.kind.dashattdef', icon: 'properties', group: 'draw' },
  { id: 'ATTEDIT', labelKey: 'draw.kind.attedit', icon: 'properties', group: 'modify' },
  { id: '-ATTEDIT', labelKey: 'draw.kind.dashattedit', icon: 'properties', group: 'modify' },
  { id: 'ATTIPEDIT', labelKey: 'draw.kind.attipedit', icon: 'properties', group: 'modify' },
  { id: 'ATTIN', labelKey: 'draw.kind.attin', icon: 'open', group: 'file' },
  { id: 'ATTOUT', labelKey: 'draw.kind.attout', icon: 'save', group: 'file' },
  { id: 'ATTEXT', labelKey: 'draw.kind.attext', icon: 'save', group: 'file' },
  { id: '-ATTEXT', labelKey: 'draw.kind.dashattext', icon: 'save', group: 'file' },
  { id: 'EATTEDIT', labelKey: 'draw.kind.eattedit', icon: 'properties', group: 'modify' },
  { id: 'EATTEXT', labelKey: 'draw.kind.eattext', icon: 'save', group: 'file' },
  { id: '-EATTEXT', labelKey: 'draw.kind.dasheattext', icon: 'save', group: 'file' },
  { id: 'ATTREDEF', labelKey: 'draw.kind.attredef', icon: 'properties', group: 'modify' },
  { id: 'ATTSYNC', labelKey: 'draw.kind.attsync', icon: 'properties', group: 'modify' },
  { id: 'GATTE', labelKey: 'draw.kind.gatte', icon: 'properties', group: 'modify' },
  { id: 'XDATA', labelKey: 'draw.kind.xdata', icon: 'properties', group: 'modify' },
  { id: 'XBIND', labelKey: 'draw.kind.xbind', icon: 'reference', group: 'file' },
  { id: '-XBIND', labelKey: 'draw.kind.dashxbind', icon: 'reference', group: 'file' },
  { id: 'XATTACH', labelKey: 'draw.kind.xattach', icon: 'reference', group: 'file' },
  { id: 'ATTACH', labelKey: 'draw.kind.attach', icon: 'reference', group: 'file' },
  { id: '-ATTACH', labelKey: 'draw.kind.dashattach', icon: 'reference', group: 'file' },
  { id: 'XOPEN', labelKey: 'draw.kind.xopen', icon: 'open', group: 'file' },
  { id: 'CLASSICXREF', labelKey: 'draw.kind.classicxref', icon: 'reference', group: 'file' },

  // The 2026-11-09 Wave 6 batch: the file / plot / export surfaces. DWGLOG,
  // LOGFILEON and LOGFILEOFF are one session token (no log file is written);
  // DWGPROPS is a read-only document report, DWFFORMAT is a read-only capability
  // report, EXPORTPDF writes the multi-page layout PDF through the host file
  // channel (bare form opens the path prompt), and PUBLISH opens the Publish
  // Sheets dialog / publishes the selected layouts with `PUBLISH PDF ...`
  // (bare host PUBLISH and `-PUBLISH` stay refusals); the rest are stable named
  // refusals. Appended last so no shipped row moves.
  { id: 'DWGLOG', labelKey: 'draw.kind.dwglog', icon: 'save', group: 'file' },
  { id: 'LOGFILEON', labelKey: 'draw.kind.logfileon', icon: 'save', group: 'file' },
  { id: 'LOGFILEOFF', labelKey: 'draw.kind.logfileoff', icon: 'save', group: 'file' },
  { id: 'DWGPROPS', labelKey: 'draw.kind.dwgprops', icon: 'properties', group: 'properties' },
  { id: 'DWFFORMAT', labelKey: 'draw.kind.dwfformat', icon: 'printer', group: 'file' },
  { id: 'EXPORTPDF', labelKey: 'draw.kind.exportpdf', icon: 'printer', group: 'file' },
  { id: 'SAVEALL', labelKey: 'draw.kind.saveall', icon: 'save', group: 'file' },
  { id: 'QNEW', labelKey: 'draw.kind.qnew', icon: 'new', group: 'file' },
  { id: 'REVERT', labelKey: 'draw.kind.revert', icon: 'open', group: 'file' },
  { id: 'CLOSEALL', labelKey: 'draw.kind.closeall', icon: 'close', group: 'file' },
  { id: 'CLOSEALLOTHER', labelKey: 'draw.kind.closeallother', icon: 'close', group: 'file' },
  { id: 'QQUIT', labelKey: 'draw.kind.qquit', icon: 'close', group: 'file' },
  { id: 'QUIT', labelKey: 'draw.kind.quit', icon: 'close', group: 'file' },
  { id: 'PROPULATE', labelKey: 'draw.kind.propulate', icon: 'matchprop', group: 'modify' },
  { id: 'PLOTTERMANAGER', labelKey: 'draw.kind.plottermanager', icon: 'printer', group: 'file' },
  { id: 'STYLESMANAGER', labelKey: 'draw.kind.stylesmanager', icon: 'printer', group: 'file' },
  { id: 'EXPORTSETTINGS', labelKey: 'draw.kind.exportsettings', icon: 'settings', group: 'file' },
  { id: 'PREVIEW', labelKey: 'draw.kind.preview', icon: 'eye', group: 'file' },
  { id: 'EXPORTLAYOUT', labelKey: 'draw.kind.exportlayout', icon: 'printer', group: 'file' },
  { id: 'PLOTSTAMP', labelKey: 'draw.kind.plotstamp', icon: 'printer', group: 'file' },
  { id: '-PLOTSTAMP', labelKey: 'draw.kind.dashplotstamp', icon: 'printer', group: 'file' },
  { id: '-PLOT', labelKey: 'draw.kind.dashplot', icon: 'printer', group: 'file' },
  { id: '-EXPORT', labelKey: 'draw.kind.dashexport', icon: 'printer', group: 'file' },
  { id: 'ETRANSMIT', labelKey: 'draw.kind.etransmit', icon: 'save', group: 'file' },
  { id: '-ETRANSMIT', labelKey: 'draw.kind.dashetransmit', icon: 'save', group: 'file' },
  { id: 'ARCHIVE', labelKey: 'draw.kind.archive', icon: 'save', group: 'file' },
  { id: '-ARCHIVE', labelKey: 'draw.kind.dasharchive', icon: 'save', group: 'file' },
  { id: 'PUBLISH', labelKey: 'draw.kind.publish', icon: 'printer', group: 'file' },
  { id: '-PUBLISH', labelKey: 'draw.kind.dashpublish', icon: 'printer', group: 'file' },
  { id: 'AUTOPUBLISH', labelKey: 'draw.kind.autopublish', icon: 'printer', group: 'file' },
  // `SHEETSET` opens the read-only Sheet Set (DST) inspector (bare word); the
  // typed argument form and the rest of the sheet-set family stay named
  // refusals. Appended last so no shipped row moves.
  { id: 'SHEETSET', labelKey: 'draw.kind.sheetset', icon: 'drawing', group: 'file' },
]);
