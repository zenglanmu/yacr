// First half of the document-scoped selector list (composed in `gating.ts`).

export const DOCUMENT_SCOPED_COMMANDS_HEAD: readonly string[] = Object.freeze([
  // CLOSE ends the open drawing; the start page has nothing to close.
  'CLOSE', 'SWITCH2D3D', 'PROJECTION', 'MODEL', 'PLAN', 'AUDIT', 'STATUS', 'LAYTHW', 'HATCHTOBACK',
  'LAYERSTATE', 'LTSCALE', 'LAYWALK',
  // The 2026-11-07 selection/filter/find/visibility batch queries or hides the
  // open drawing's entities, so the start page disables all ten with the
  // catalog's own "no drawing is open" sentence.
  'QSELECT', 'FILTER', 'GETSEL', 'SSX', 'SELECTCOUNT', '-FIND', 'FIND',
  'HIDEOBJECTS', 'ISOLATEOBJECTS', 'UNISOLATEOBJECTS',
  // The 2026-11-07 utility batch reports or edits the open document (or its
  // history), so the start page disables all eight with the catalog's own
  // "no drawing is open" sentence.
  'PURGE', 'RENAME', 'SETVAR', 'TIME', 'DBLIST', 'TREESTAT', 'MREDO', 'MULTIPLE',
  // The 2026-11-07 view batch refreshes, regenerates or restores a view of the
  // open drawing, so the start page disables all of it with the catalog's own
  // "no drawing is open" sentence.
  'REDRAW', 'REDRAWALL', 'REGEN', 'REGENALL', 'VIEW', 'VIEWGO', 'VIEWSOURCE', 'VIEWRANGE',
  'LEVELEDIT',
  'VIEWBACK',
  'VIEWFORWARD', 'VPOINT',
  // The 2026-11-07 layout/viewport batch reads or writes the open drawing's
  // layout table / session space, so the start page disables all nine.
  'LAYOUT', 'LAYOUTMERGE', 'LAYOUTWIZARD', 'VPORTS', 'VPMAX', 'VPMIN', 'VPCLIP',
  'VPSCALE', 'LAYVPI',

  // The 2026-11-07 dimension batch: the style reports and the two no-op reports
  // read the open drawing, so the start page disables them with the same
  // "no drawing is open" sentence. The edit commands are selection-gated and
  // answer the no-document case through their own hint row.
  'DIMSTYLE', '-DIMSTYLE', 'DIMREGEN', 'DIMDISASSOCIATE',

  // The 2026-11-07 annotation/group batch reads or writes the open drawing (the
  // group commands read its entity refs; the rest act on entities), so the start
  // page disables all of them with the same "no drawing is open" sentence.
  'GROUP', '-GROUP', 'UNGROUP', 'GROUPEDIT', 'QLEADER', 'LEADER', 'TEXTFIT',
  'HATCHSETBOUNDARY', 'HATCHSETORIGIN', 'XDLIST',
  // The 2026-11-07 extras batch reads or writes the open drawing / its session
  // view tokens. `REGEN3`, `-PAN` and `-LINETYPE` are alias spellings.
  'SKETCH', 'TRACE', 'MOCORO', 'MSTRETCH', 'VIEWRES', 'VSCURRENT', 'SECTIONPLANE', 'LINETYPE',
  '-LINETYPE', '-PAN', 'REGEN3',

  // The 2026-11-09 pilot batch: the five session-only display tokens
  // (QTEXT/FILL/TFRAMES/REGENAUTO/ISODRAFT) and the five read-only reports
  // (BCOUNT/COUNT/EDITTIME/JULIAN/XLIST) all read or depend on the open drawing,
  // so the start page disables them with the catalog's own "no drawing is open"
  // sentence. None takes a capability gate: no file I/O is involved.
  'QTEXT', 'FILL', 'TFRAMES', 'REGENAUTO', 'ISODRAFT',
  'BCOUNT', 'COUNT', 'EDITTIME', 'JULIAN', 'XLIST',

  // The 2026-11-09 Wave 2 batch: nine session tokens, eight read-only reports and
  // twelve named refusals. These need the open drawing (the tokens are
  // per-drawing session state; the reports read it; the refusals answer from the
  // build's model, which is only meaningful with a document open), so the start
  // page disables them with the catalog's own "no drawing is open" sentence.
  // None takes a capability gate: no file I/O is involved. TRAYSETTINGS is
  // deliberately **not** here: its typed word opens the chrome's Tray Settings
  // surface and its programmatic form toggles a status-bar visibility flag,
  // neither of which needs a drawing.
  'DRAGMODE', 'APERTURE', 'ISOPLANE', 'HIGHLIGHTNEW', 'TEXTSCR',
  'GRAPHSCR', 'FINDINCLUDE', 'FINDMATCH', 'REVCLOUDPROPERTIES',
  'SYSVARMONITOR', 'SYSVDLG', 'VTOPTIONS', 'ALIASEDIT', 'WHOHAS', 'ACADINFO',
  'PTYPE', 'SCALELISTEDIT', 'CANNOSCALE',
  'HYPERLINKOPTIONS', 'INPUTSEARCHOPTIONS', '-INPUTSEARCHOPTIONS', 'SIGVALIDATE',
  'BASE', 'LIMITS', 'VIEWPLOTDETAILS', 'VPLAYER', 'MVIEW', 'PSBSCALE', 'PSTSCALE',
  'MVSETUP',

  // The 2026-11-09 Wave 3 batch: eight reports/session commands and twenty-two
  // named refusals. All thirty need the open drawing (the space switches and
  // reports read its tables; the refusals answer from the build's model, which
  // is only meaningful with a document open), so the start page disables them
  // with the catalog's own "no drawing is open" sentence. None takes a
  // capability gate: no file I/O is involved.
  'MSPACE', 'PSPACE', 'STYLE', '-STYLE', 'MLEADERSTYLE', 'BLOCK?',
  'DIMREASSOC', 'DIMREASSOCIATE',
  'DIMJOGGED', 'DIMINSPECT', '-DIMINSPECT', 'ANNORESET', 'ANNOUPDATE',
  'OBJECTSCALE', '-OBJECTSCALE', 'QLATTACH', 'QLATTACHSET', 'QLDETACHSET',
  'ARRAYCLOSE', 'ARRAYEDIT', 'BEDIT', '-BEDIT', 'BCLOSE', 'BCYCLEORDER',
  'BGRIPSET', 'BESETTINGS', 'BTESTBLOCK', 'LAYERPALETTE', 'CONSTRAINTBAR',
  'CONSTRAINTSETTINGS',

  // The 2026-11-09 Wave 4 batch: the twelve real selection edits and the
  // named refusals all read the open drawing (the edits read its entities, the
  // refusals answer from the build's model), so the start page disables them
  // with the catalog's own "no drawing is open" sentence. None takes a
  // capability gate: no file I/O is involved. `CLIP`/`CLIPIT` are **not** here:
  // they became real selection-based clip writes (2026-11-15), so they answer the
  // no-document case through `SELECTION_REQUIREMENTS` like the other
  // selection-gated commands.
  'CENTERMARK', 'CENTERLINE', 'NCOPY', 'COPYTOLAYER', '-COPYTOLAYER',
  'CDORDER', 'FLATTEN', 'XPLODE', 'BTRIM', 'BEXTEND', 'CHANGE', 'CHPROP',
  'BSCALE', 'MINSERT', 'BLOCKREPLACE', 'BREPLACE', '-BREPLACE', 'SPLINEDIT',
  'MLEDIT', '-MLEDIT', 'BURST', 'REGION', 'ADDSELECTED',
  'WBLOCK', '-WBLOCK', 'BSAVE', 'BSAVEAS', 'CHSPACE',

  // The 2026-11-09 Wave 5 batch: the ATTDISP token, the remaining read-only
  // reports (BATTMAN/BATTORDER/-XREF) and the named refusals all read the open
  // drawing, so the start page disables them with the catalog's own "no drawing
  // is open" sentence. `XREF`, `EXTERNALREFERENCES` and
  // `EXTERNALREFERENCESCLOSE` moved to the chrome-local selectors that
  // open/close the References panel. None takes a capability gate: no file I/O
  // is performed (the xref report reads import provenance already in the
  // database).
  'ATTDISP', 'BATTMAN', 'BATTORDER', '-XREF', 'ATTDEF', '-ATTDEF', 'ATTEDIT', '-ATTEDIT',
  'ATTIPEDIT', 'ATTIN', 'ATTOUT', 'ATTEXT', '-ATTEXT', 'EATTEDIT', 'EATTEXT',
  '-EATTEXT', 'ATTREDEF', 'ATTSYNC', 'GATTE', 'XDATA', 'XBIND', '-XBIND',
  'XATTACH', 'ATTACH', '-ATTACH', 'XOPEN',

  // The 2026-11-09 Wave 6 batch: the drawing-log token, the three read-only
  // file/plot/export reports and the twenty-four named refusals all read the
  // open drawing, so the start page disables them with the catalog's own "no
  // drawing is open" sentence. None takes a capability gate: no file I/O is
  // performed in cad-app (plot/export remain host-owned).
  'DWGLOG', 'LOGFILEON', 'LOGFILEOFF', 'DWGPROPS', 'DWFFORMAT', 'EXPORTPDF',
  'SAVEALL', 'QNEW', 'REVERT', 'CLOSEALL', 'CLOSEALLOTHER', 'QQUIT', 'QUIT',
  'PROPULATE', 'PLOTTERMANAGER', 'STYLESMANAGER', 'EXPORTSETTINGS', 'PREVIEW',
  'EXPORTLAYOUT', 'PLOTSTAMP', '-PLOTSTAMP', '-PLOT', '-EXPORT', 'ETRANSMIT',
  '-ETRANSMIT', 'ARCHIVE', '-ARCHIVE', 'PUBLISH', '-PUBLISH', 'AUTOPUBLISH',

  // The 2026-11-09 Wave 7 batch: the two read-only visibility-state reports and
  // the twenty-eight dynamic-block/constraint refusals all read the open
  // drawing, so the start page disables them with the catalog's own "no drawing
  // is open" sentence. None takes a capability gate: the reports only read.
  'BVSTATE', '-BVSTATE', 'BACTION', 'BACTIONBAR', 'BACTIONSET', 'BACTIONTOOL',
  'BASSOCIATE', 'BAUTHORPALETTE', 'BAUTHORPALETTECLOSE', 'BCONSTRUCTION',
  'BCPARAMETER', '-BCPARAMETER', 'BPARAMETER', 'BLOOKUPTABLE', 'BTABLE',
  'BVHIDE', 'BVSHOW', 'RESETBLOCK', 'AUTOCONSTRAIN', 'DELCONSTRAINT',
  'DIMCONSTRAINT', 'GEOMCONSTRAINT', 'DCALIGNED', 'DCANGULAR', 'DCCONVERT',
  'DCDIAMETER', 'DCDISPLAY', 'DCFORM', 'DCHORIZONTAL', 'DCLINEAR',

  // The 2026-11-09 Wave 8 batch: ELEV/UCSICON are session tokens and UCS/UCSMAN
  // now drive the real active work plane and named-UCS table; TABLET through
  // MENU remain stable named refusals. The start page disables them with the
  // catalog's own "no drawing is open" sentence; none takes a capability gate.
  // RIBBON is deliberately absent: it is chrome-local now (`RIBBON` shows the
  // ribbon), so it is answered before the router and never document-scoped.
  'ELEV', 'UCSICON', 'UCS', 'UCSMAN', 'TABLET', 'TASKBAR', 'REINIT',
  'SYSWINDOWS', 'MENU',

  'ARRAY',
  '-ARRAY',
  'ARRAYCLASSIC',
  'ARCTEXT',
  'BLEND',
  'BREAKLINE',
  'MLEADERALIGN',
  'MLEADEREDIT',
  'MLEADERCOLLECT',
  'TOLERANCE',
  'DIM',
  'DIMARC',
  'CAL',
  '-BLOCK',
  '-BOUNDARY',
  '-INSERT',
  '-HATCH',
  '-HATCHEDIT',
  'EXOFFSET',
  'DIMEX',
  'DIMIM',
  'SPACETRANS',
  'TXTEXP',
  'UPDATEFIELD',
  'UNITS',
  '-UNITS',
  '-LAYER',
  'LAYERSTATESAVE',
  'NEWVIEW',
  '-SCALELISTEDIT',
  'LWEIGHT',
  '-LWEIGHT',
  'COLOR',
  '-COLOR',
  'HELP',
  'GOTOSTART',
  'COPYHIST',
  'TRANSPARENCY',
  '3DALIGN',
  '3DARRAY',
  '3DCLIP',
  '3DCORBIT',
  '3DDISTANCE',
  '3DDWF',
  '3DEDITBAR',
  '3DFACE',
  '3DFLY',
  '3DFORBIT',
  '3DMESH',
  '3DMOVE',
  '3DORBIT',
  '3DORBITCTR',
  '-3DOSNAP',
  '3DOSNAP',
  '3DPAN',
  '3DPOLY',
  '3DPRINT',
  '3DPRINTSERVICE',
  '3DROTATE',
  '3DSCALE',
  '3DSWIVEL',
  '3DWALK',
  '3DZOOM',
  '3DSIN',
  'ACISIN',
  'ACISOUT',
  'BMPOUT',
  'JPGOUT',
  'PNGOUT',
  'TIFOUT',
  'WMFIN',
  'WMFOUT',
  'IGESIMPORT',
  'IGESEXPORT',
  'STLOUT',
  'IMPORT',
  'EXPORTTOAUTOCAD',
  'DWGCONVERT',
  'PLT2DWG',
  'DXBIN',
  'APPLOAD',
  'ARX',
  'NETLOAD',
  'VBAIDE',
  'VBALOAD',
  'VBARUN',
  'VBAUNLOAD',
  'SCRIPT',
]);
