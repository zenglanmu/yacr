// The extended batches of the chrome's command catalog (Waves 7–12).
//
// Split out of `catalog.ts` to keep both files inside the 1000-line code gate.
// The rows keep their original append order; `COMMAND_CATALOG` spreads this
// table at the end, so no shipped row moves.

import type { CommandCatalogEntry } from './catalog.ts';

/** The Wave 7–12 catalog rows, in their original append order. */
export const EXTENDED_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // The 2026-11-09 Wave 7 batch: the dynamic-block / constraint surfaces.
  // BVSTATE and -BVSTATE are read-only reports of each selected INSERT's active
  // visibility state; the rest are stable named refusals. Appended last so no
  // shipped row moves.
  { id: 'BVSTATE', labelKey: 'draw.kind.bvstate', icon: 'properties', group: 'properties' },
  { id: '-BVSTATE', labelKey: 'draw.kind.dashbvstate', icon: 'properties', group: 'properties' },
  { id: 'BACTION', labelKey: 'draw.kind.baction', icon: 'app', group: 'modify' },
  { id: 'BACTIONBAR', labelKey: 'draw.kind.bactionbar', icon: 'app', group: 'modify' },
  { id: 'BACTIONSET', labelKey: 'draw.kind.bactionset', icon: 'app', group: 'modify' },
  { id: 'BACTIONTOOL', labelKey: 'draw.kind.bactiontool', icon: 'app', group: 'modify' },
  { id: 'BASSOCIATE', labelKey: 'draw.kind.bassociate', icon: 'app', group: 'modify' },
  { id: 'BAUTHORPALETTE', labelKey: 'draw.kind.bauthorpalette', icon: 'palette', group: 'modify' },
  { id: 'BAUTHORPALETTECLOSE', labelKey: 'draw.kind.bauthorpaletteclose', icon: 'palette', group: 'modify' },
  { id: 'BCONSTRUCTION', labelKey: 'draw.kind.bconstruction', icon: 'xline', group: 'modify' },
  { id: 'BCPARAMETER', labelKey: 'draw.kind.bcparameter', icon: 'settings', group: 'modify' },
  { id: '-BCPARAMETER', labelKey: 'draw.kind.dashbcparameter', icon: 'settings', group: 'modify' },
  { id: 'BPARAMETER', labelKey: 'draw.kind.bparameter', icon: 'settings', group: 'modify' },
  { id: 'BLOOKUPTABLE', labelKey: 'draw.kind.blookuptable', icon: 'properties', group: 'properties' },
  { id: 'BTABLE', labelKey: 'draw.kind.btable', icon: 'properties', group: 'properties' },
  { id: 'BVHIDE', labelKey: 'draw.kind.bvhide', icon: 'eyeOff', group: 'modify' },
  { id: 'BVSHOW', labelKey: 'draw.kind.bvshow', icon: 'eye', group: 'modify' },
  { id: 'RESETBLOCK', labelKey: 'draw.kind.resetblock', icon: 'settings', group: 'modify' },
  { id: 'AUTOCONSTRAIN', labelKey: 'draw.kind.autoconstrain', icon: 'settings', group: 'modify' },
  { id: 'DELCONSTRAINT', labelKey: 'draw.kind.delconstraint', icon: 'settings', group: 'modify' },
  { id: 'DIMCONSTRAINT', labelKey: 'draw.kind.dimconstraint', icon: 'dimlinear', group: 'annotate' },
  { id: 'GEOMCONSTRAINT', labelKey: 'draw.kind.geomconstraint', icon: 'settings', group: 'modify' },
  { id: 'DCALIGNED', labelKey: 'draw.kind.dcaligned', icon: 'dimaligned', group: 'annotate' },
  { id: 'DCANGULAR', labelKey: 'draw.kind.dcangular', icon: 'dimangular', group: 'annotate' },
  { id: 'DCCONVERT', labelKey: 'draw.kind.dcconvert', icon: 'dimlinear', group: 'annotate' },
  { id: 'DCDIAMETER', labelKey: 'draw.kind.dcdiameter', icon: 'dimdiameter', group: 'annotate' },
  { id: 'DCDISPLAY', labelKey: 'draw.kind.dcdisplay', icon: 'dimlinear', group: 'annotate' },
  { id: 'DCFORM', labelKey: 'draw.kind.dcform', icon: 'dimlinear', group: 'annotate' },
  { id: 'DCHORIZONTAL', labelKey: 'draw.kind.dchorizontal', icon: 'dimlinear', group: 'annotate' },
  { id: 'DCLINEAR', labelKey: 'draw.kind.dclinear', icon: 'dimlinear', group: 'annotate' },

  // The 2026-11-09 Wave 8 batch: ELEV/UCSICON session tokens and the real UCS/
  // UCSMAN commands, alongside the remaining stable named refusals (TABLET
  // through MENU; RIBBON moved to the interface wave because it is chrome-local
  // now). Appended last so no shipped row moves.
  { id: 'ELEV', labelKey: 'draw.kind.elev', icon: 'settings', group: 'view' },
  { id: 'UCSICON', labelKey: 'draw.kind.ucsicon', icon: 'axes', group: 'view' },
  { id: 'UCS', labelKey: 'draw.kind.ucs', icon: 'axes', group: 'view' },
  { id: 'UCSMAN', labelKey: 'draw.kind.ucsman', icon: 'axes', group: 'view' },
  { id: 'TABLET', labelKey: 'draw.kind.tablet', icon: 'pencil', group: 'view' },
  { id: 'TASKBAR', labelKey: 'draw.kind.taskbar', icon: 'app', group: 'view' },
  { id: 'REINIT', labelKey: 'draw.kind.reinit', icon: 'settings', group: 'view' },
  { id: 'SYSWINDOWS', labelKey: 'draw.kind.syswindows', icon: 'app', group: 'view' },
  { id: 'MENU', labelKey: 'draw.kind.menu', icon: 'menu', group: 'view' },

  // The 2026-11-09 Wave 9 batch: 2D draw/modify routes, real edits, aliases and
  // stable named refusals. Appended last so no shipped row moves.
  { id: 'ARRAY', labelKey: 'draw.kind.array', icon: 'arrayrect', group: 'modify' },
  { id: '-ARRAY', labelKey: 'draw.kind.dasharray', icon: 'arrayrect', group: 'modify' },
  { id: 'ARRAYCLASSIC', labelKey: 'draw.kind.arrayclassic', icon: 'arrayrect', group: 'modify' },
  { id: 'ARCTEXT', labelKey: 'draw.kind.arctext', icon: 'text', group: 'annotate' },
  { id: 'BLEND', labelKey: 'draw.kind.blend', icon: 'spline', group: 'modify' },
  { id: 'BREAKLINE', labelKey: 'draw.kind.breakline', icon: 'line', group: 'draw' },
  { id: 'MLEADERALIGN', labelKey: 'draw.kind.mleaderalign', icon: 'mleader', group: 'annotate' },
  { id: 'MLEADEREDIT', labelKey: 'draw.kind.mleaderedit', icon: 'mleader', group: 'annotate' },
  { id: 'MLEADERCOLLECT', labelKey: 'draw.kind.mleadercollect', icon: 'mleader', group: 'annotate' },
  { id: 'TOLERANCE', labelKey: 'draw.kind.tolerance', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIM', labelKey: 'draw.kind.dim', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMARC', labelKey: 'draw.kind.dimarc', icon: 'dimangular', group: 'annotate' },
  { id: 'CAL', labelKey: 'draw.kind.cal', icon: 'settings', group: 'properties' },
  { id: '-BLOCK', labelKey: 'draw.kind.dashblock', icon: 'copy', group: 'draw' },
  { id: '-BOUNDARY', labelKey: 'draw.kind.dashboundary', icon: 'hatch', group: 'draw' },
  { id: '-INSERT', labelKey: 'draw.kind.dashinsert', icon: 'copy', group: 'draw' },
  { id: '-HATCH', labelKey: 'draw.kind.dashhatch', icon: 'hatch', group: 'draw' },
  { id: '-HATCHEDIT', labelKey: 'draw.kind.dashhatchedit', icon: 'hatch', group: 'modify' },
  { id: 'EXOFFSET', labelKey: 'draw.kind.exoffset', icon: 'offset', group: 'modify' },
  { id: 'DIMEX', labelKey: 'draw.kind.dimex', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMIM', labelKey: 'draw.kind.dimim', icon: 'dimlinear', group: 'annotate' },
  { id: 'SPACETRANS', labelKey: 'draw.kind.spacetrans', icon: 'distance', group: 'measure' },
  { id: 'TXTEXP', labelKey: 'draw.kind.txtexp', icon: 'explode', group: 'modify' },
  { id: 'UPDATEFIELD', labelKey: 'draw.kind.updatefield', icon: 'text', group: 'annotate' },
  { id: 'UNITS', labelKey: 'draw.kind.units', icon: 'settings', group: 'properties' },

  // The 2026-11-09 Wave 10 batch: layer/view/session reports, named refusals
  // and five chrome-local selectors. Appended last so no shipped row moves.
  { id: '-UNITS', labelKey: 'draw.kind.dashunits', icon: 'settings', group: 'properties' },
  { id: '-LAYER', labelKey: 'draw.kind.dashlayer', icon: 'layers', group: 'properties' },
  { id: 'LAYERSTATESAVE', labelKey: 'draw.kind.layerstatesave', icon: 'layers', group: 'properties' },
  { id: 'NEWVIEW', labelKey: 'draw.kind.newview', icon: 'view', group: 'view' },
  { id: '-SCALELISTEDIT', labelKey: 'draw.kind.dashscalelistedit', icon: 'fit', group: 'view' },
  { id: 'LWEIGHT', labelKey: 'draw.kind.lweight', icon: 'settings', group: 'properties' },
  { id: '-LWEIGHT', labelKey: 'draw.kind.dashlweight', icon: 'settings', group: 'properties' },
  { id: 'COLOR', labelKey: 'draw.kind.color', icon: 'palette', group: 'properties' },
  { id: '-COLOR', labelKey: 'draw.kind.dashcolor', icon: 'palette', group: 'properties' },
  { id: 'HELP', labelKey: 'draw.kind.help', icon: 'info', group: 'view' },
  { id: 'CLASSICINSERT', labelKey: 'draw.kind.classicinsert', icon: 'copy', group: 'draw' },
  { id: 'CLASSICGROUP', labelKey: 'draw.kind.classicgroup', icon: 'selectAll', group: 'modify' },
  { id: 'GOTOSTART', labelKey: 'draw.kind.gotostart', icon: 'start', group: 'file' },
  { id: 'COPYHIST', labelKey: 'draw.kind.copyhist', icon: 'copy', group: 'properties' },
  { id: 'TRANSPARENCY', labelKey: 'draw.kind.transparency', icon: 'eye', group: 'properties' },
  { id: 'DSETTINGS', labelKey: 'draw.kind.dsettings', icon: 'settings', group: 'properties' },
  { id: 'QUICKPROPERTIES', labelKey: 'draw.kind.quickproperties', icon: 'properties', group: 'properties' },
  { id: 'CLASSICLAYER', labelKey: 'draw.kind.classiclayer', icon: 'layers', group: 'properties' },
  { id: 'COMMANDLINE', labelKey: 'draw.kind.commandline', icon: 'terminal', group: 'view' },
  { id: 'COMMANDLINEHIDE', labelKey: 'draw.kind.commandlinehide', icon: 'terminal', group: 'view' },

  // The 2026-11-09 Wave 11 batch: 3D is lower priority, so every name is a
  // stable named refusal. Appended last so no shipped row moves.
  { id: '3DALIGN', labelKey: 'draw.kind.3dalign', icon: 'align', group: 'modify' },
  { id: '3DARRAY', labelKey: 'draw.kind.3darray', icon: 'arrayrect', group: 'modify' },
  { id: '3DCLIP', labelKey: 'draw.kind.3dclip', icon: 'view', group: 'view' },
  { id: '3DCORBIT', labelKey: 'draw.kind.3dcorbit', icon: 'orbit', group: 'view' },
  { id: '3DDISTANCE', labelKey: 'draw.kind.3ddistance', icon: 'zoomOut', group: 'view' },
  { id: '3DDWF', labelKey: 'draw.kind.3ddwf', icon: 'save', group: 'file' },
  { id: '3DEDITBAR', labelKey: 'draw.kind.3deditbar', icon: 'spline', group: 'modify' },
  { id: '3DFACE', labelKey: 'draw.kind.3dface', icon: 'dot', group: 'draw' },
  { id: '3DFLY', labelKey: 'draw.kind.3dfly', icon: 'eye', group: 'view' },
  { id: '3DFORBIT', labelKey: 'draw.kind.3dforbit', icon: 'orbit', group: 'view' },
  { id: '3DMESH', labelKey: 'draw.kind.3dmesh', icon: 'dot', group: 'draw' },
  { id: '3DMOVE', labelKey: 'draw.kind.3dmove', icon: 'move', group: 'modify' },
  { id: '3DORBIT', labelKey: 'draw.kind.3dorbit', icon: 'orbit', group: 'view' },
  { id: '3DORBITCTR', labelKey: 'draw.kind.3dorbitctr', icon: 'orbit', group: 'view' },
  { id: '-3DOSNAP', labelKey: 'draw.kind.dash3dosnap', icon: 'snap', group: 'view' },
  { id: '3DOSNAP', labelKey: 'draw.kind.3dosnap', icon: 'snap', group: 'view' },
  { id: '3DPAN', labelKey: 'draw.kind.3dpan', icon: 'pan', group: 'view' },
  { id: '3DPOLY', labelKey: 'draw.kind.3dpoly', icon: 'polyline', group: 'draw' },
  { id: '3DPRINT', labelKey: 'draw.kind.3dprint', icon: 'printer', group: 'file' },
  { id: '3DPRINTSERVICE', labelKey: 'draw.kind.3dprintservice', icon: 'printer', group: 'file' },
  { id: '3DROTATE', labelKey: 'draw.kind.3drotate', icon: 'rotate', group: 'modify' },
  { id: '3DSCALE', labelKey: 'draw.kind.3dscale', icon: 'scale', group: 'modify' },
  { id: '3DSWIVEL', labelKey: 'draw.kind.3dswivel', icon: 'orbit', group: 'view' },
  { id: '3DWALK', labelKey: 'draw.kind.3dwalk', icon: 'eye', group: 'view' },
  { id: '3DZOOM', labelKey: 'draw.kind.3dzoom', icon: 'zoomIn', group: 'view' },

  // The 2026-11-09 Wave 12 batch: file/import/export/extension named refusals.
  // Appended last so no shipped row moves.
  { id: '3DSIN', labelKey: 'draw.kind.3dsin', icon: 'open', group: 'file' },
  { id: 'ACISIN', labelKey: 'draw.kind.acisin', icon: 'open', group: 'file' },
  { id: 'ACISOUT', labelKey: 'draw.kind.acisout', icon: 'save', group: 'file' },
  { id: 'BMPOUT', labelKey: 'draw.kind.bmpout', icon: 'save', group: 'file' },
  { id: 'JPGOUT', labelKey: 'draw.kind.jpgout', icon: 'save', group: 'file' },
  { id: 'PNGOUT', labelKey: 'draw.kind.pngout', icon: 'save', group: 'file' },
  { id: 'TIFOUT', labelKey: 'draw.kind.tifout', icon: 'save', group: 'file' },
  { id: 'WMFIN', labelKey: 'draw.kind.wmfin', icon: 'open', group: 'file' },
  { id: 'WMFOUT', labelKey: 'draw.kind.wmfout', icon: 'save', group: 'file' },
  { id: 'IGESIMPORT', labelKey: 'draw.kind.igesimport', icon: 'open', group: 'file' },
  { id: 'IGESEXPORT', labelKey: 'draw.kind.igesexport', icon: 'save', group: 'file' },
  { id: 'STLOUT', labelKey: 'draw.kind.stlout', icon: 'save', group: 'file' },
  { id: 'IMPORT', labelKey: 'draw.kind.import', icon: 'open', group: 'file' },
  { id: 'EXPORTTOAUTOCAD', labelKey: 'draw.kind.exporttoautocad', icon: 'save', group: 'file' },
  { id: 'DWGCONVERT', labelKey: 'draw.kind.dwgconvert', icon: 'save', group: 'file' },
  { id: 'PLT2DWG', labelKey: 'draw.kind.plt2dwg', icon: 'open', group: 'file' },
  { id: 'DXBIN', labelKey: 'draw.kind.dxbin', icon: 'open', group: 'file' },
  { id: 'APPLOAD', labelKey: 'draw.kind.appload', icon: 'app', group: 'properties' },
  { id: 'ARX', labelKey: 'draw.kind.arx', icon: 'app', group: 'properties' },
  { id: 'NETLOAD', labelKey: 'draw.kind.netload', icon: 'app', group: 'properties' },
  { id: 'VBAIDE', labelKey: 'draw.kind.vbaide', icon: 'terminal', group: 'properties' },
  { id: 'VBALOAD', labelKey: 'draw.kind.vbaload', icon: 'terminal', group: 'properties' },
  { id: 'VBARUN', labelKey: 'draw.kind.vbarun', icon: 'terminal', group: 'properties' },
  { id: 'VBAUNLOAD', labelKey: 'draw.kind.vbaunload', icon: 'terminal', group: 'properties' },
  { id: 'SCRIPT', labelKey: 'draw.kind.script', icon: 'terminal', group: 'properties' },

  // The 2026-11-12 file-report batch: three **real** read-only report selectors
  // (the Rust router answers each with what its pass found; nothing is repaired,
  // purged or written). They are listed in the File group, which is the tab that
  // owns recovery/purge utilities, and they are **not** refusals: the host
  // vocabulary alone decides whether they are advertised. Appended last so no
  // shipped row moves. The glyphs are the recovery/report family (`diagnostics`),
  // the batch-open mark (`open`) and the removal mark PURGE already uses
  // (`erase`).
  { id: 'RECOVER', labelKey: 'draw.kind.recover', icon: 'diagnostics', group: 'file' },
  { id: 'RECOVERALL', labelKey: 'draw.kind.recoverall', icon: 'open', group: 'file' },
  { id: 'PURGEAECDATA', labelKey: 'draw.kind.purgeaecdata', icon: 'erase', group: 'file' },

  // The BIM architecture/datum/view selectors: real commands whose typed forms
  // carry the exact dimensions, bounds or name (`WALL <x1> …`, `LEVEL <z>`,
  // `GRIDLINE <x1> …`, `ROOM <name>`, `ELEVATION <name> <DIR>`). Their labels are
  // the same catalog keys the BIM ribbon rows use, so the palette and the ribbon
  // cannot name them differently.
  { id: 'WALL', labelKey: 'bim.item.wall', icon: 'rectang', group: 'draw' },
  { id: 'LEVEL', labelKey: 'bim.item.level', icon: 'viewTop', group: 'draw' },
  { id: 'GRIDLINE', labelKey: 'bim.item.grid', icon: 'grid', group: 'draw' },
  { id: 'ROOM', labelKey: 'bim.item.room', icon: 'area', group: 'draw' },
  { id: 'ELEVATION', labelKey: 'bim.item.elevation', icon: 'viewFront', group: 'view' },
  { id: 'DOOR', labelKey: 'bim.item.door', icon: 'copy', group: 'draw' },
  { id: 'WINDOW', labelKey: 'bim.item.window', icon: 'rectang', group: 'draw' },
  // `OPENING` hosts a leaf-less rectangular opening in a wall (`<offset> <width>
  // <height> <sill>`) or floor/roof (`FLOOR|ROOF <x> <y> <width> <depth>`).
  { id: 'OPENING', labelKey: 'bim.item.opening', icon: 'rectang', group: 'draw' },
  { id: 'FLOOR', labelKey: 'bim.item.floor', icon: 'drawing', group: 'draw' },
  { id: 'ROOF', labelKey: 'bim.item.roof', icon: 'home', group: 'draw' },
  { id: 'BEAM', labelKey: 'bim.item.beam', icon: 'line', group: 'draw' },
  { id: 'BRACE', labelKey: 'bim.item.brace', icon: 'align', group: 'draw' },
  { id: 'COLUMN', labelKey: 'bim.item.column', icon: 'axes', group: 'draw' },
  { id: 'DATUMPLANE', labelKey: 'bim.item.reference_plane', icon: 'axes', group: 'draw' },
  // BIM expansion: circulation, slabs, foundations, MEP runs and named regions.
  { id: 'CEILING', labelKey: 'bim.item.ceiling', icon: 'grid', group: 'draw' },
  { id: 'STAIR', labelKey: 'bim.item.stair', icon: 'arrayrect', group: 'draw' },
  { id: 'RAMP', labelKey: 'bim.item.ramp', icon: 'align', group: 'draw' },
  { id: 'FOOTING', labelKey: 'bim.item.isolated_foundation', icon: 'rectang', group: 'draw' },
  { id: 'DUCT', labelKey: 'bim.item.duct', icon: 'polyline', group: 'draw' },
  { id: 'CABLETRAY', labelKey: 'bim.item.cable_tray', icon: 'polyline', group: 'draw' },
  { id: 'PIPE', labelKey: 'bim.item.pipe', icon: 'line', group: 'draw' },
  { id: 'CONDUIT', labelKey: 'bim.item.conduit', icon: 'line', group: 'draw' },
  { id: 'BIMAREA', labelKey: 'bim.item.area', icon: 'area', group: 'draw' },
  { id: 'BIMSPACE', labelKey: 'bim.item.space', icon: 'area', group: 'draw' },
  // Round-1 BIM elements: railing/truss, foundations, rebar, equipment,
  // fittings, tag and symbol.
  { id: 'RAILING', labelKey: 'bim.item.railing', icon: 'line', group: 'draw' },
  { id: 'TRUSS', labelKey: 'bim.item.truss', icon: 'polyline', group: 'draw' },
  { id: 'WALLFOUNDATION', labelKey: 'bim.item.wall_foundation', icon: 'polyline', group: 'draw' },
  { id: 'PILEFOUNDATION', labelKey: 'bim.item.pile_foundation', icon: 'dot', group: 'draw' },
  { id: 'REBAR', labelKey: 'bim.item.rebar', icon: 'line', group: 'draw' },
  { id: 'REBARSET', labelKey: 'bim.item.rebar_set', icon: 'arrayrect', group: 'draw' },
  { id: 'MECHANICALEQUIPMENT', labelKey: 'bim.item.mechanical_equipment', icon: 'rectang', group: 'draw' },
  { id: 'PLUMBINGFIXTURE', labelKey: 'bim.item.plumbing_fixture', icon: 'dot', group: 'draw' },
  { id: 'ELECTRICALEQUIPMENT', labelKey: 'bim.item.electrical_equipment', icon: 'rectang', group: 'draw' },
  { id: 'LIGHTINGFIXTURE', labelKey: 'bim.item.lighting_fixture', icon: 'sun', group: 'draw' },
  { id: 'DUCTFITTING', labelKey: 'bim.item.duct_fitting', icon: 'offset', group: 'draw' },
  { id: 'PIPEFITTING', labelKey: 'bim.item.pipe_fitting', icon: 'align', group: 'draw' },
  { id: 'TAG', labelKey: 'bim.item.tag', icon: 'filter', group: 'draw' },
  { id: 'SYMBOL', labelKey: 'bim.item.symbol', icon: 'filter', group: 'draw' },
  // Round-2 BIM elements: callout, duplicate view, toposurface, building pad,
  // zones, in-place mass, material tag and color-fill legend.
  { id: 'CALLOUT', labelKey: 'bim.item.callout', icon: 'rectang', group: 'draw' },
  { id: 'DUPLICATEVIEW', labelKey: 'bim.item.duplicate_view', icon: 'copy', group: 'draw' },
  { id: 'TOPOSURFACE', labelKey: 'bim.item.toposurface', icon: 'drawing', group: 'draw' },
  { id: 'BUILDINGPAD', labelKey: 'bim.item.building_pad', icon: 'rectang', group: 'draw' },
  { id: 'BIMZONE', labelKey: 'bim.item.zone', icon: 'filter', group: 'draw' },
  { id: 'HVACZONE', labelKey: 'bim.item.hvac_zone', icon: 'area', group: 'draw' },
  { id: 'MASSINSITU', labelKey: 'bim.item.mass_insitu', icon: 'bim', group: 'draw' },
  { id: 'MATERIALTAG', labelKey: 'bim.item.material_tag', icon: 'properties', group: 'draw' },
  { id: 'COLORFILLLEGEND', labelKey: 'bim.item.color_fill_legend', icon: 'palette', group: 'draw' },
  // Round-3 steel fabrication elements and the read-only MEP system reports.
  { id: 'PLATE', labelKey: 'bim.item.plate', icon: 'rectang', group: 'draw' },
  { id: 'BOLTS', labelKey: 'bim.item.bolts', icon: 'dot', group: 'draw' },
  { id: 'WELDS', labelKey: 'bim.item.welds', icon: 'line', group: 'draw' },
  { id: 'CHECKSYSTEMS', labelKey: 'bim.item.check_systems', icon: 'check', group: 'draw' },
  { id: 'SYSTEMBROWSER', labelKey: 'bim.item.system_browser', icon: 'filter', group: 'draw' },
  // Round-4 read-only material takeoff report.
  { id: 'MATERIALTAKEOFF', labelKey: 'bim.item.material_takeoff', icon: 'properties', group: 'draw' },
  // Round-5 BIM elements: precast concrete and the site surface split.
  { id: 'PRECASTELEMENT', labelKey: 'bim.item.precast_element', icon: 'rectang', group: 'draw' },
  { id: 'PRECASTREBAR', labelKey: 'bim.item.precast_rebar', icon: 'line', group: 'draw' },
  { id: 'PRECASTCONNECTION', labelKey: 'bim.item.connection', icon: 'dot', group: 'draw' },
  { id: 'PRECASTSEGMENT', labelKey: 'bim.item.segmentation', icon: 'grid', group: 'draw' },
  { id: 'SITESPLIT', labelKey: 'bim.item.site_split', icon: 'explode', group: 'draw' },
  // Round-6 BIM elements: cover settings, face-based elements and work planes.
  { id: 'COVER', labelKey: 'bim.item.cover', icon: 'bimCover', group: 'draw' },
  { id: 'WALLBYFACE', labelKey: 'bim.item.wall_by_face', icon: 'bimWall', group: 'draw' },
  { id: 'LOADFAMILY', labelKey: 'bim.item.load_family', icon: 'open', group: 'draw' },
  { id: 'LOADFAMILYTYPE', labelKey: 'bim.item.load_family_type', icon: 'copy', group: 'draw' },
  { id: 'LOADFAMILYGEOM', labelKey: 'bim.item.load_family', icon: 'bimLoadFamily', group: 'draw' },
  { id: 'ROOFBYFACE', labelKey: 'bim.item.roof_by_face', icon: 'bimRoof', group: 'draw' },
  { id: 'WORKPLANESET', labelKey: 'bim.item.work_plane_set', icon: 'axes', group: 'draw' },
  { id: 'WORKPLANESHOW', labelKey: 'bim.item.work_plane_show', icon: 'eye', group: 'draw' },
  // Round-7 BIM elements: phasing, curtain systems by face and steel end
  // modifiers.
  { id: 'PHASING', labelKey: 'bim.item.phasing', icon: 'filter', group: 'draw' },
  { id: 'CURTAINBYFACE', labelKey: 'bim.item.curtain_by_face', icon: 'grid', group: 'draw' },
  { id: 'SHORTEN', labelKey: 'bim.item.shorten', icon: 'stretch', group: 'draw' },
  { id: 'MITER', labelKey: 'bim.item.miter', icon: 'trim', group: 'draw' },
  // Round-8 BIM elements: the area color scheme, steel/structural connections,
  // steel automation, steel end cuts, copy/monitor and coordination review.
  { id: 'COLORSCHEME', labelKey: 'bim.item.color_scheme', icon: 'bimColorScheme', group: 'draw' },
  { id: 'CONNECTION', labelKey: 'bim.item.connection', icon: 'bimConnection', group: 'draw' },
  { id: 'MODIFYCONNECTION', labelKey: 'bim.item.modify_connection', icon: 'bimModifyConnection', group: 'draw' },
  { id: 'STRUCTURALCONNECTION', labelKey: 'bim.item.structural_connection', icon: 'bimStructuralConnection', group: 'draw' },
  { id: 'STEELAUTOMATION', labelKey: 'bim.item.steel_automation', icon: 'settings', group: 'draw' },
  { id: 'CORNERCUT', labelKey: 'bim.item.corner_cut', icon: 'trim', group: 'draw' },
  { id: 'COPE', labelKey: 'bim.item.cope', icon: 'offset', group: 'draw' },
  { id: 'COPYMONITOR', labelKey: 'bim.item.copy_monitor', icon: 'copy', group: 'draw' },
  { id: 'COORDINATIONREVIEW', labelKey: 'bim.item.coordination_review', icon: 'check', group: 'draw' },
  // The link-model commands: link one IFC or Revit model from a user-named
  // file. Appended last so no shipped row moves.
  { id: 'LINKIFC', labelKey: 'bim.item.link_ifc', icon: 'bim', group: 'draw' },
  { id: 'LINKIFCMODEL', labelKey: 'bim.item.link_ifc_model', icon: 'bim', group: 'draw' },
  { id: 'LINKREVIT', labelKey: 'bim.item.link_revit', icon: 'reference', group: 'draw' },
  { id: 'LINKREVITMODEL', labelKey: 'bim.item.link_revit_model', icon: 'reference', group: 'draw' },
  { id: 'WORKSETS', labelKey: 'bim.item.worksets', icon: 'layers', group: 'draw' },
  { id: 'SYNC', labelKey: 'bim.item.sync', icon: 'refresh', group: 'draw' },
  { id: 'RELOADLATEST', labelKey: 'bim.item.reload_latest', icon: 'open', group: 'draw' },
  // Round-10 BIM: non-rectangular wall openings, freestanding openings and
  // family type parameter editing. Appended last so no shipped row moves.
  { id: 'OPENINGPROFILE', labelKey: 'bim.item.opening', icon: 'bimOpening', group: 'draw' },
  { id: 'OPENINGFREE', labelKey: 'bim.item.opening', icon: 'bimOpening', group: 'draw' },
  { id: 'FAMILYTYPEEDIT', labelKey: 'bim.item.load_family_type', icon: 'bimLoadFamilyType', group: 'draw' },
  // Round-11 BIM: non-rectangular slab openings, the static schedule and the
  // static legend. Appended last so no shipped row moves.
  { id: 'OPENINGPROFILESLAB', labelKey: 'bim.item.opening', icon: 'bimOpening', group: 'draw' },
  { id: 'SCHEDULE', labelKey: 'bim.item.schedule', icon: 'bimSchedule', group: 'draw' },
  { id: 'LEGEND', labelKey: 'bim.item.color_fill_legend', icon: 'bimColorFillLegend', group: 'draw' },
  // Round-13 BIM: named view templates (persisted view state). Appended last so
  // no shipped row moves; the label reuses the existing BIM Views catalog key.
  { id: 'VIEWTEMPLATE', labelKey: 'bim.panel.views', icon: 'settings', group: 'draw' },
  // Round-14 BIM: design options, datum points and scope boxes. Appended last
  // so no shipped row moves.
  { id: 'DESIGNOPTIONS', labelKey: 'bim.designoptions.title', icon: 'bimDomainTray', group: 'draw' },
  { id: 'PROJECTBASEPOINT', labelKey: 'bim.item.project_base_point', icon: 'bimLevel', group: 'draw' },
  { id: 'SURVEYPOINT', labelKey: 'bim.item.survey_point', icon: 'bimGrid', group: 'draw' },
  { id: 'SCOPEBOX', labelKey: 'bim.item.scope_box', icon: 'bimSection', group: 'draw' },
  // Round-15 BIM: view filters, reference boundary lines and the keynote.
  // Appended last so no shipped row moves.
  { id: 'VIEWFILTER', labelKey: 'bim.viewfilters.title', icon: 'bimVisualStyle', group: 'draw' },
  { id: 'ROOMSEPARATOR', labelKey: 'bim.item.room_separator', icon: 'bimRoom', group: 'draw' },
  { id: 'AREABOUNDARY', labelKey: 'bim.item.area_boundary', icon: 'bimArea', group: 'draw' },
  { id: 'PROPERTYLINE', labelKey: 'bim.item.property_line', icon: 'bimSection', group: 'draw' },
  { id: 'KEYNOTE', labelKey: 'bim.item.keynote', icon: 'bimTag', group: 'draw' },
  // Round-16 BIM: global parameters, the section box, the scope-box view crop
  // and the room tag. Appended last so no shipped row moves.
  { id: 'GLOBALPARAM', labelKey: 'bim.globalparams.title', icon: 'bimParameters', group: 'draw' },
  { id: 'SECTIONBOX', labelKey: 'bim.item.section_box', icon: 'bimSection', group: 'draw' },
  { id: 'SCOPECROP', labelKey: 'bim.item.scope_crop', icon: 'bimViewports', group: 'draw' },
  { id: 'ROOMTAG', labelKey: 'bim.item.room_tag', icon: 'bimTag', group: 'draw' },
  // Round-17 BIM: the leadered keynote and the spot elevation. Appended last
  // so no shipped row moves.
  { id: 'KEYNOTELEADER', labelKey: 'bim.item.keynote_leader', icon: 'bimLeader', group: 'draw' },
  { id: 'SPOTELEVATION', labelKey: 'bim.item.spot_elevation', icon: 'bimElevation', group: 'draw' },
  // Round-18 BIM: the keynote library, the type selector and the
  // spot-coordinate annotation. Appended last so no shipped row moves.
  { id: 'KEYNOTEKEY', labelKey: 'bim.keynotelib.title', icon: 'bimTag', group: 'draw' },
  { id: 'SETTYPE', labelKey: 'bim.item.set_type', icon: 'bimBlock', group: 'draw' },
  { id: 'SPOTCOORDINATE', labelKey: 'bim.item.spot_coordinate', icon: 'bimMeasureDistance', group: 'draw' },
  // Round-20 BIM: the static area-tag and space-tag annotations. Appended last
  // so no shipped row moves.
  { id: 'AREATAG', labelKey: 'bim.item.area_tag', icon: 'bimArea', group: 'draw' },
  { id: 'SPACETAG', labelKey: 'bim.item.space_tag', icon: 'bimSpace', group: 'draw' },
  // Round-21 BIM: the in-place schedule refresh. Appended last so no shipped
  // row moves.
  { id: 'SCHEDULEREFRESH', labelKey: 'bim.placement.tables.refresh', icon: 'bimSchedule', group: 'draw' },
  // Round-22 BIM: the in-place legend refresh. Appended last so no shipped
  // row moves.
  { id: 'LEGENDREFRESH', labelKey: 'bim.dock.tabs.legends', icon: 'bimColorFillLegend', group: 'draw' },
  // Round-23 BIM: the family type row lifecycle. Appended last so no shipped
  // row moves; the label reuses the existing BIM Families tab copy and the
  // icon reuses the existing family-type glyph.
  { id: 'FAMILYTYPE', labelKey: 'bim.dock.tabs.families', icon: 'bimLoadFamilyType', group: 'draw' },
  // Round-25 BIM: the document project information. Appended last so no shipped
  // row moves; the label is the panel's own title and the icon reuses the
  // parameter glyph.
  { id: 'PROJECTINFO', labelKey: 'bim.projectinfo.title', icon: 'bimParameters', group: 'draw' },
  // Round-26 BIM: the static assembly grouping marker. Appended last so no
  // shipped row moves; the label is the panel's own title and the icon reuses
  // the block glyph.
  { id: 'ASSEMBLY', labelKey: 'bim.assembly.title', icon: 'bimBlock', group: 'draw' },
  // Round-27 BIM: the assembly delete and list management commands. Appended
  // last so no shipped row moves; the delete row uses the panel's delete
  // copy and the erase glyph, the list row reuses the panel title and block
  // glyph.
  { id: 'ASSEMBLYDELETE', labelKey: 'bim.assembly.delete', icon: 'bimErase', group: 'draw' },
  { id: 'ASSEMBLYLIST', labelKey: 'bim.assembly.title', icon: 'bimBlock', group: 'draw' },
  // Round-28 BIM: rename a stored assembly grouping marker. Appended last so
  // no shipped row moves; the label is the panel's rename copy and the icon
  // reuses the edit glyph.
  { id: 'ASSEMBLYRENAME', labelKey: 'bim.assembly.rename', icon: 'bimBedit', group: 'draw' },
  // Round-31 BIM: create one exact vertical mullion solid. Appended last so no
  // shipped row moves; the label is the panel's own title and the icon reuses
  // the curtain-wall grid glyph.
  { id: 'MULLION', labelKey: 'bim.mullion.title', icon: 'bimCurtainByFace', group: 'draw' },
  // Round-36 BIM: create one exact horizontal mullion solid. Appended last so
  // no shipped row moves; the label is the horizontal panel copy and the icon
  // reuses the curtain-wall grid glyph.
  { id: 'MULLIONH', labelKey: 'bim.mullion.horizontal_title', icon: 'bimCurtainByFace', group: 'draw' },
  // Round-45 BIM: create one exact curtain-wall grid of mullion solids.
  // Appended last so no shipped row moves; the label is the panel's own title
  // and the icon reuses the curtain-wall grid glyph.
  { id: 'CURTAINGRID', labelKey: 'bim.curtaingrid.title', icon: 'bimCurtainByFace', group: 'draw' },
  // Round-52 BIM: create one named view from a stored assembly marker.
  // Appended last so no shipped row moves; the label is the assembly panel's
  // view action and the icon reuses the front-view glyph.
  { id: 'ASSEMBLYVIEW', labelKey: 'bim.assembly.view', icon: 'bimViewFront', group: 'draw' },
  // Round 62/63: FLATSHOT is a real command that flattens the selected 3D
  // bodies/meshes into a 2D block along the live view direction (bare inserts,
  // `REPLACE` deletes the sources, `EXPORT <path.dxf>` writes a bounded ASCII
  // DXF); the typed options live in `ARGUMENT_COMMANDS.FLATSHOT`.
  { id: 'FLATSHOT', labelKey: 'draw.kind.flatshot', icon: 'settings', group: 'modify' },
]);
