/** One entry of the chrome's display catalog (defined in `catalog-entry.ts`). */
export type { CommandCatalogEntry } from './catalog-entry.ts';

import type { CommandCatalogEntry } from './catalog-entry.ts';
import { DRAW_ANNOTATE_COMMAND_CATALOG } from './catalog-draw-annotate.ts';
import { EXTENDED_COMMAND_CATALOG } from './catalog-extended.ts';
import { FILE_COMMAND_CATALOG } from './catalog-file.ts';
import { INTERFACE_COMMAND_CATALOG } from './catalog-interface.ts';
import { REFUSAL_COMMAND_CATALOG } from './catalog-refusals.ts';
import { ACTION_RECORDER_COMMAND_CATALOG } from './catalog-recorder.ts';
import { TABLE_COMMAND_CATALOG } from './catalog-tables.ts';
import { VIEW_FILE_COMMAND_CATALOG } from './catalog-view-file.ts';
import { VIEW_LAYOUT_COMMAND_CATALOG } from './catalog-view-layout.ts';
import { MATERIALS_DIALOG_COMMAND_CATALOG } from './catalog-materials.ts';
import { MECHANICAL_COMMAND_CATALOG } from './catalog-mechanical.ts';
/**
 * Every command name the app exposes in the chrome, in AutoCAD-style listing
 * order (file, draw, modify, view, measure, annotate, classify). `labelKey` is a
 * catalog key; `icon` names an entry in the icon set.
 *
 * This is a **display** table only: whether an entry is enabled comes from the
 * loaded host vocabulary ([`isSupportedCommand`]), so a command missing here can
 * still be typed and admitted when the router knows it.
 */
export const COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // The file group lives in `catalog-file.ts` (size gate).
  ...FILE_COMMAND_CATALOG,
  // The shipped drafting/modify/annotate rows and the two following view runs
  // live in sibling slices (size gate); they are appended in their original order.
  ...DRAW_ANNOTATE_COMMAND_CATALOG,
  ...VIEW_LAYOUT_COMMAND_CATALOG,
  ...VIEW_FILE_COMMAND_CATALOG,
  // The 2026-11-09 extended batches (Waves 7–12) live in a sibling module so
  // neither file approaches the 1000-line code gate. They are appended here in
  // their original order.
  ...EXTENDED_COMMAND_CATALOG,
  ...REFUSAL_COMMAND_CATALOG,
  ...ACTION_RECORDER_COMMAND_CATALOG,
  // The 2026-11-09 Wave 13 batch: page-setup/conversion reports, table/field
  // surfaces and named refusals. `TABLEEXPORT` is a real read-only export — the
  // host writes the CSV through its file channel, like `SAVE`/`PLOT` — so the
  // table rows are not a "no file I/O" group. Appended last so no shipped row
  // moves.
  { id: 'PAGESETUP', labelKey: 'draw.kind.pagesetup', icon: 'printer', group: 'file' },
  { id: '-PAGESETUP', labelKey: 'draw.kind.dashpagesetup', icon: 'printer', group: 'file' },
  { id: 'PSETUPIN', labelKey: 'draw.kind.psetupin', icon: 'printer', group: 'file' },
  { id: '-PSETUPIN', labelKey: 'draw.kind.dashpsetupin', icon: 'printer', group: 'file' },
  { id: 'PLOTSTYLE', labelKey: 'draw.kind.plotstyle', icon: 'printer', group: 'file' },
  { id: '-PLOTSTYLE', labelKey: 'draw.kind.dashplotstyle', icon: 'printer', group: 'file' },
  { id: 'CONVERTPSTYLES', labelKey: 'draw.kind.convertpstyles', icon: 'printer', group: 'file' },
  { id: 'CONVERTCTB', labelKey: 'draw.kind.convertctb', icon: 'printer', group: 'file' },
  { id: 'CONVERTPOLY', labelKey: 'draw.kind.convertpoly', icon: 'polyline', group: 'modify' },
  { id: 'CONVERT', labelKey: 'draw.kind.convert', icon: 'settings', group: 'modify' },
  ...TABLE_COMMAND_CATALOG,
  { id: 'FIELD', labelKey: 'draw.kind.field', icon: 'text', group: 'annotate' },
  { id: 'RTEXT', labelKey: 'draw.kind.rtext', icon: 'text', group: 'annotate' },
  { id: 'RTEDIT', labelKey: 'draw.kind.rtedit', icon: 'text', group: 'annotate' },
  { id: 'SPELL', labelKey: 'draw.kind.spell', icon: 'text', group: 'annotate' },
  { id: 'SUPERHATCH', labelKey: 'draw.kind.superhatch', icon: 'hatch', group: 'draw' },
  { id: 'ALIGNSPACE', labelKey: 'draw.kind.alignspace', icon: 'view', group: 'view' },
  { id: 'VPSYNC', labelKey: 'draw.kind.vpsync', icon: 'view', group: 'view' },
  { id: 'LAYTRANS', labelKey: 'draw.kind.laytrans', icon: 'layers', group: 'properties' },

  // The 2026-11-09 Wave 14 batch: seven primitives create exact bodies (C1),
  // UNION/SUBTRACT/INTERSECT run a background boolean over >=2 bodies (C2);
  // the rest are named refusals.
  { id: 'BOX', labelKey: 'draw.kind.box', icon: 'rectang', group: 'draw' },
  { id: 'CONE', labelKey: 'draw.kind.cone', icon: 'dot', group: 'draw' },
  { id: 'CYLINDER', labelKey: 'draw.kind.cylinder', icon: 'dot', group: 'draw' },
  { id: 'SPHERE', labelKey: 'draw.kind.sphere', icon: 'circle', group: 'draw' },
  { id: 'TORUS', labelKey: 'draw.kind.torus', icon: 'circle', group: 'draw' },
  { id: 'WEDGE', labelKey: 'draw.kind.wedge', icon: 'dot', group: 'draw' },
  { id: 'PYRAMID', labelKey: 'draw.kind.pyramid', icon: 'dot', group: 'draw' },
  { id: 'POLYSOLID', labelKey: 'draw.kind.polysolid', icon: 'polyline', group: 'draw' },
  { id: 'EXTRUDE', labelKey: 'draw.kind.extrude', icon: 'pushPull', group: 'modify' },
  { id: 'FOLLOWME', labelKey: 'draw.kind.followme', icon: 'spline', group: 'modify' },
  { id: 'PAINT', labelKey: 'draw.kind.paint', icon: 'palette', group: 'modify' },
  { id: 'SOFTENEDGES', labelKey: 'draw.kind.softenedges', icon: 'dot', group: 'modify' },
  { id: 'SHADOWS', labelKey: 'draw.kind.shadows', icon: 'sun', group: 'view' },
  { id: 'FOG', labelKey: 'draw.kind.fog', icon: 'view', group: 'view' },
  { id: 'SECTIONPLANE', labelKey: 'concept.tool.section_plane', icon: 'view', group: 'view' },
  { id: 'MAKE2D', labelKey: 'concept.tool.make2d', icon: 'viewTop', group: 'view' },
  { id: 'MATERIALS', labelKey: 'draw.kind.materials', icon: 'palette', group: 'modify' },
  { id: 'REVOLVE', labelKey: 'draw.kind.revolve', icon: 'dot', group: 'modify' },
  { id: 'SWEEP', labelKey: 'draw.kind.sweep', icon: 'dot', group: 'modify' },
  { id: 'LOFT', labelKey: 'draw.kind.loft', icon: 'dot', group: 'modify' },
  { id: 'INTERSECT', labelKey: 'draw.kind.intersect', icon: 'dot', group: 'modify' },
  { id: 'UNION', labelKey: 'draw.kind.union', icon: 'dot', group: 'modify' },
  { id: 'OUTERSHELL', labelKey: 'draw.kind.outershell', icon: 'dot', group: 'modify' },
  { id: 'TRIMSOLID', labelKey: 'draw.kind.trimsolid', icon: 'trim', group: 'modify' },
  { id: 'SPLITSOLID', labelKey: 'draw.kind.splitsolid', icon: 'explode', group: 'modify' },
  { id: 'CAMERA', labelKey: 'draw.kind.camera', icon: 'view', group: 'view' },
  { id: 'WALK', labelKey: 'draw.kind.walk', icon: 'pan', group: 'view' },
  { id: 'LOOKAROUND', labelKey: 'draw.kind.lookaround', icon: 'eye', group: 'view' },
  { id: 'MATCHPHOTO', labelKey: 'draw.kind.matchphoto', icon: 'reference', group: 'view' },
  { id: 'OVERLAYS', labelKey: 'draw.kind.overlays', icon: 'layers', group: 'view' },
  { id: 'SUBTRACT', labelKey: 'draw.kind.subtract', icon: 'dot', group: 'modify' },
  { id: 'SLICE', labelKey: 'draw.kind.slice', icon: 'dot', group: 'modify' },
  { id: 'THICKEN', labelKey: 'draw.kind.thicken', icon: 'dot', group: 'modify' },
  // CONVTOMESH (Round 62): selected whole model-space 3D bodies become
  // AcDbSubDMesh rows (source rows replaced; one transaction / one undo).
  { id: 'CONVTOMESH', labelKey: 'draw.kind.convtomesh', icon: 'dot', group: 'modify' },
  { id: 'PRESSPULL', labelKey: 'draw.kind.presspull', icon: 'pushPull', group: 'modify' },
  { id: 'IMPRINT', labelKey: 'draw.kind.imprint', icon: 'dot', group: 'modify' },
  { id: 'OFFSETEDGE', labelKey: 'draw.kind.offsetedge', icon: 'offset', group: 'modify' },
  { id: 'CHAMFEREDGE', labelKey: 'draw.kind.chamferedge', icon: 'chamfer', group: 'modify' },
  { id: 'SHELLBOX', labelKey: 'draw.kind.shell', icon: 'offset', group: 'modify' },
  { id: 'EXTRUDECUT', labelKey: 'draw.kind.extrudecut', icon: 'trim', group: 'modify' },
  { id: 'FILLETEDGE', labelKey: 'draw.kind.filletedge', icon: 'fillet', group: 'modify' },
  { id: 'EXPLODEASSEMBLY', labelKey: 'mechanical.item.explode', icon: 'explode', group: 'modify' },
  { id: 'EDGE', labelKey: 'draw.kind.edge', icon: 'dot', group: 'modify' },
  { id: 'MIRROR3D', labelKey: 'draw.kind.mirror3d', icon: 'mirror', group: 'modify' },
  { id: 'ROTATE3D', labelKey: 'draw.kind.rotate3d', icon: 'rotate', group: 'modify' },

  // The 2026-11-09 Wave 15 batch: surface and mesh named refusals.
  { id: 'SURFBLEND', labelKey: 'draw.kind.surfblend', icon: 'spline', group: 'modify' },
  { id: 'SURFEXTEND', labelKey: 'draw.kind.surfextend', icon: 'spline', group: 'modify' },
  { id: 'SURFEXTRACTCURVE', labelKey: 'draw.kind.surfextractcurve', icon: 'spline', group: 'modify' },
  { id: 'SURFFILLET', labelKey: 'draw.kind.surffillet', icon: 'spline', group: 'modify' },
  { id: 'SURFNETWORK', labelKey: 'draw.kind.surfnetwork', icon: 'spline', group: 'draw' },
  { id: 'SURFOFFSET', labelKey: 'draw.kind.surfoffset', icon: 'offset', group: 'modify' },
  { id: 'SURFPATCH', labelKey: 'draw.kind.surfpatch', icon: 'spline', group: 'modify' },
  { id: 'SURFSCULPT', labelKey: 'draw.kind.surfsculpt', icon: 'spline', group: 'modify' },
  { id: 'SURFTRIM', labelKey: 'draw.kind.surftrim', icon: 'trim', group: 'modify' },
  { id: 'SURFUNTRIM', labelKey: 'draw.kind.surfuntrim', icon: 'trim', group: 'modify' },
  { id: 'MESH', labelKey: 'draw.kind.mesh', icon: 'dot', group: 'draw' },
  { id: 'MESHCAP', labelKey: 'draw.kind.meshcap', icon: 'dot', group: 'modify' },
  { id: 'MESHCOLLAPSE', labelKey: 'draw.kind.meshcollapse', icon: 'dot', group: 'modify' },
  { id: 'MESHCREASE', labelKey: 'draw.kind.meshcrease', icon: 'dot', group: 'modify' },
  { id: 'MESHEXTRUDE', labelKey: 'draw.kind.meshextrude', icon: 'dot', group: 'modify' },
  { id: 'MESHMERGE', labelKey: 'draw.kind.meshmerge', icon: 'dot', group: 'modify' },
  { id: 'MESHOPTIONS', labelKey: 'draw.kind.meshoptions', icon: 'settings', group: 'properties' },
  { id: 'MESHPRIMITIVEOPTIONS', labelKey: 'draw.kind.meshprimitiveoptions', icon: 'settings', group: 'properties' },
  { id: 'MESHREFINE', labelKey: 'draw.kind.meshrefine', icon: 'dot', group: 'modify' },
  { id: 'MESHSMOOTH', labelKey: 'draw.kind.meshsmooth', icon: 'dot', group: 'modify' },
  { id: 'MESHSMOOTHLESS', labelKey: 'draw.kind.meshsmoothless', icon: 'dot', group: 'modify' },
  { id: 'MESHSMOOTHMORE', labelKey: 'draw.kind.meshsmoothmore', icon: 'dot', group: 'modify' },
  { id: 'MESHSPIN', labelKey: 'draw.kind.meshspin', icon: 'dot', group: 'modify' },
  { id: 'MESHSPLIT', labelKey: 'draw.kind.meshsplit', icon: 'dot', group: 'modify' },
  { id: 'MESHUNCREASE', labelKey: 'draw.kind.meshuncrease', icon: 'dot', group: 'modify' },

  // The 2026-11-09 Wave 16 batch: image/PDF/DGN underlay named refusals.
  { id: 'IMAGE', labelKey: 'draw.kind.image', icon: 'reference', group: 'file' },
  { id: '-IMAGE', labelKey: 'draw.kind.dashimage', icon: 'reference', group: 'file' },
  { id: 'IMAGEATTACH', labelKey: 'draw.kind.imageattach', icon: 'reference', group: 'file' },
  { id: 'IMAGECLIP', labelKey: 'draw.kind.imageclip', icon: 'trim', group: 'modify' },
  // XCLIP (2026-11-12): a display-only block-reference clip, stored in block-local space (Work-only).
  { id: 'XCLIP', labelKey: 'draw.kind.xclip', icon: 'trim', group: 'modify' },
  { id: 'IMAGEADJUST', labelKey: 'draw.kind.imageadjust', icon: 'settings', group: 'properties' },
  { id: '-IMAGEADJUST', labelKey: 'draw.kind.dashimageadjust', icon: 'settings', group: 'properties' },
  { id: 'IMAGEQUALITY', labelKey: 'draw.kind.imagequality', icon: 'settings', group: 'properties' },
  { id: 'IMAGEAPP', labelKey: 'draw.kind.imageapp', icon: 'settings', group: 'properties' },
  { id: 'IMAGEASYNCWAIT', labelKey: 'draw.kind.imageasyncwait', icon: 'settings', group: 'properties' },
  { id: 'IMAGEEDIT', labelKey: 'draw.kind.imageedit', icon: 'settings', group: 'properties' },
  { id: 'CLASSICIMAGE', labelKey: 'draw.kind.classicimage', icon: 'reference', group: 'file' },
  { id: 'PDFATTACH', labelKey: 'draw.kind.pdfattach', icon: 'reference', group: 'file' },
  { id: '-PDFATTACH', labelKey: 'draw.kind.dashpdfattach', icon: 'reference', group: 'file' },
  { id: 'PDFCLIP', labelKey: 'draw.kind.pdfclip', icon: 'trim', group: 'modify' },
  { id: 'PDFLAYERS', labelKey: 'draw.kind.pdflayers', icon: 'layers', group: 'properties' },
  { id: 'PDFADJUST', labelKey: 'draw.kind.pdfadjust', icon: 'settings', group: 'properties' },
  { id: 'PDFIMPORT', labelKey: 'draw.kind.pdfimport', icon: 'open', group: 'file' },
  { id: '-PDFIMPORT', labelKey: 'draw.kind.dashpdfimport', icon: 'open', group: 'file' },
  { id: 'PDFSHXTEXT', labelKey: 'draw.kind.pdfshxtext', icon: 'text', group: 'annotate' },
  { id: '-PDFSHXTEXT', labelKey: 'draw.kind.dashpdfshxtext', icon: 'text', group: 'annotate' },
  { id: 'DGNATTACH', labelKey: 'draw.kind.dgnattach', icon: 'reference', group: 'file' },
  { id: '-DGNATTACH', labelKey: 'draw.kind.dashdgnattach', icon: 'reference', group: 'file' },
  { id: 'DGNCLIP', labelKey: 'draw.kind.dgnclip', icon: 'trim', group: 'modify' },
  { id: 'DGNLAYERS', labelKey: 'draw.kind.dgnlayers', icon: 'layers', group: 'properties' },
  { id: 'DGNADJUST', labelKey: 'draw.kind.dgnadjust', icon: 'settings', group: 'properties' },
  // The 2026-11-12 interface wave (chrome-owned UI selectors).
  ...INTERFACE_COMMAND_CATALOG,
  { id: 'IBL', labelKey: 'ribbon.command.ibl', icon: 'sun', group: 'view' },
  // SLOT (2026-12-14): the two-centreline sketch slot. The typed
  // `SLOT <x1> <y1> <x2> <y2> <width>` line is dispatched by the mechanical
  // Sketch Slot tray panel.
  { id: 'SLOT', labelKey: 'draw.kind.slot', icon: 'rectang', group: 'draw' },
  // The feature-history writes (2026-12-14): `FEATUREDELETE <order>` and
  // `FEATUREREORDER <order> <new_order>`, dispatched by the mechanical Feature
  // Ops tray panel. Appended last so no shipped row moves.
  { id: 'FEATUREDELETE', labelKey: 'draw.kind.featuredelete', icon: 'erase', group: 'modify' },
  { id: 'FEATUREREORDER', labelKey: 'draw.kind.featurereorder', icon: 'move', group: 'modify' },
  // The three paper-table placements (2026-12-14): `WELDCUTLIST <x> <y>`,
  // `SHEETLIST <x> <y>` and `MATLIST <x> <y>`, dispatched by the Drawing Tables
  // tray panel. Appended last so no shipped row moves.
  { id: 'WELDCUTLIST', labelKey: 'draw.kind.weldcutlist', icon: 'table', group: 'annotate' },
  { id: 'SHEETLIST', labelKey: 'draw.kind.sheetlist', icon: 'table', group: 'annotate' },
  { id: 'MATLIST', labelKey: 'draw.kind.matlist', icon: 'table', group: 'annotate' },
  { id: 'BOMEXPORT', labelKey: 'draw.kind.bomexport', icon: 'table', group: 'annotate' },
  // The weldment cut-list CSV export: the same derived rows the paper
  // `WELDCUTLIST` table prints, written through the host file channel
  // (`WELDCUTLISTEXPORT <path.csv>`), dispatched by the Drawing Tables tray
  // panel. Appended last so no shipped row moves.
  { id: 'WELDCUTLISTEXPORT', labelKey: 'draw.kind.weldcutlistexport', icon: 'table', group: 'annotate' },
  // The BIM schedule CSV export: a real read-only export through the host file
  // channel (`BIMEXPORT <path.csv>`), dispatched by the Schedules tray panel.
  { id: 'BIMEXPORT', labelKey: 'draw.kind.bimexport', icon: 'table', group: 'annotate' },
  // The block-attribute wide-table CSV export: a real read-only export through
  // the host file channel (`DATAEXTRACTION <path.csv>`), opened by the bare
  // command's minimal dialog. Appended last so no shipped row moves.
  { id: 'DATAEXTRACTION', labelKey: 'draw.kind.dataextraction', icon: 'table', group: 'annotate' },
  // The Materials Browser/Editor entry words graduated from the named-refusal
  // catalogue to chrome-local dialog selectors; appended last so no shipped row
  // moves.
  ...MATERIALS_DIALOG_COMMAND_CATALOG,
  // The static paper BIM schedule (`BIMTABLE <x> <y>`): a real paper write
  // dispatched by the BIM Schedules tray panel. Appended last so no shipped row
  // moves.
  { id: 'BIMTABLE', labelKey: 'draw.kind.bimtable', icon: 'table', group: 'annotate' },
  // The mechanical Assembly linear component pattern (`COMPONENTPATTERN LINEAR
  // <count> <dx> <dy> <dz>`), dispatched by the Component Pattern tray panel.
  // Appended last so no shipped row moves.
  { id: 'COMPONENTPATTERN', labelKey: 'draw.kind.componentpattern', icon: 'arrayrect', group: 'modify' },
  // The mechanical Assembly mirror components (`MIRRORCOMPONENT <X|Y|Z>
  // [<offset>]`), dispatched by the Mirror Components tray panel. Appended
  // last so no shipped row moves.
  { id: 'MIRRORCOMPONENT', labelKey: 'draw.kind.mirrorcomponent', icon: 'mirror', group: 'modify' },
  // HOLE: the simple vertical hole cut dispatched by the mechanical Hole tray
  // panel (`HOLE <x> <y> <diameter> <depth|THROUGH>`). Appended last so no
  // shipped row moves.
  { id: 'HOLE', labelKey: 'draw.kind.hole', icon: 'circle', group: 'modify' },
  // The drawing revision rows (`REVISION ADD|DELETE|CLEAR`) and their static
  // paper table (`REVISIONTABLE <x> <y>`), dispatched by the Drawing Tables
  // tray panel. Appended last so no shipped row moves.
  { id: 'REVISION', labelKey: 'draw.kind.revision', icon: 'table', group: 'annotate' },
  { id: 'REVISIONTABLE', labelKey: 'draw.kind.revisiontable', icon: 'table', group: 'annotate' },
  // CONSTRUCTION: toggle sketch construction geometry on the selected 2D curves/
  // points (mechanical Sketch tab). Appended last so no shipped row moves.
  { id: 'CONSTRUCTION', labelKey: 'draw.kind.construction', icon: 'line', group: 'modify' },
  // SKETCHFILLET: round one corner of two connected sketch lines, dispatched by
  // the mechanical Sketch Fillet tray panel. Appended last so no shipped row moves.
  { id: 'SKETCHFILLET', labelKey: 'draw.kind.sketchfillet', icon: 'fillet', group: 'modify' },
  // SKETCHCHAMFER: cut one corner of two connected sketch lines, dispatched by
  // the mechanical Sketch Chamfer tray panel. Appended last so no shipped row moves.
  { id: 'SKETCHCHAMFER', labelKey: 'draw.kind.sketchchamfer', icon: 'chamfer', group: 'modify' },
  // SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]:
  // change the active drawing sheet's paper format (relocates the border,
  // title block and the anchored title texts); trailing ALL migrates every
  // drawing layout in one step.
  // Appended last so no shipped row moves.
  { id: 'SHEETFORMAT', labelKey: 'draw.kind.sheetformat', icon: 'table', group: 'annotate' },
  // DESIGNTABLEEXPORT: the parameter × configuration design-table CSV
  // (`DESIGNTABLEEXPORT <path.csv>`), dispatched by the mechanical
  // ConfigurationManager's Design Table panel. Appended last so no shipped row
  // moves.
  { id: 'DESIGNTABLEEXPORT', labelKey: 'draw.kind.designtableexport', icon: 'table', group: 'annotate' },
  // DESIGNTABLEIMPORT: import a design-table CSV
  // (`DESIGNTABLEIMPORT <path.csv>`), dispatched by the mechanical
  // ConfigurationManager's Design Table panel. Appended last so no shipped row
  // moves.
  { id: 'DESIGNTABLEIMPORT', labelKey: 'draw.kind.designtableimport', icon: 'table', group: 'modify' },
  // The 2026-12-28 mechanical drawing/BOM/check batch lives in a sibling module
  // (`catalog-mechanical.ts`); appended last so no shipped row moves.
  ...MECHANICAL_COMMAND_CATALOG,
]);
