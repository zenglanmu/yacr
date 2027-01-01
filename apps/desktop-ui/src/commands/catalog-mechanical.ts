// Catalog slice: the mechanical drawing, analysis and bill-of-materials rows
// (part of the display table; see `catalog.ts` for the composed list).
//
// The mechanical drawing commands (`MAKEDRAWING`, `NEWSHEET`, the view and
// annotation writers, the read-only checks and the BOM row edits) are real
// router commands. Appended last so no shipped row moves.
import type { CommandCatalogEntry } from './catalog-entry.ts';

export const MECHANICAL_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // Drawing setup and sheet management.
  { id: 'MAKEDRAWING', labelKey: 'draw.kind.makedrawing', icon: 'drawing', group: 'file' },
  { id: 'NEWSHEET', labelKey: 'draw.kind.newsheet', icon: 'plus', group: 'file' },
  { id: 'DRAWTITLE', labelKey: 'draw.kind.drawtitle', icon: 'pencil', group: 'annotate' },
  // Drawing views.
  { id: 'DRAWVIEW', labelKey: 'draw.kind.drawview', icon: 'view', group: 'annotate' },
  { id: 'SECTIONVIEW', labelKey: 'draw.kind.sectionview', icon: 'cut', group: 'annotate' },
  { id: 'DETAILVIEW', labelKey: 'draw.kind.detailview', icon: 'zoomIn', group: 'annotate' },
  // Drawing annotations and the bill of materials.
  { id: 'DRAWDIM', labelKey: 'draw.kind.drawdim', icon: 'dimlinear', group: 'annotate' },
  { id: 'DRAWSMARTDIM', labelKey: 'draw.kind.drawsmartdim', icon: 'dimlinear', group: 'annotate' },
  { id: 'DRAWMODELITEMS', labelKey: 'draw.kind.drawmodelitems', icon: 'list', group: 'annotate' },
  { id: 'DRAWBOM', labelKey: 'draw.kind.drawbom', icon: 'table', group: 'annotate' },
  { id: 'DRAWNOTE', labelKey: 'draw.kind.drawnote', icon: 'pencil', group: 'annotate' },
  // Reference geometry and the read-only part/assembly checks.
  { id: 'DATUMAXIS', labelKey: 'draw.kind.datumaxis', icon: 'axes', group: 'draw' },
  { id: 'DRAFTCHECK', labelKey: 'draw.kind.draftcheck', icon: 'check', group: 'properties' },
  { id: 'INTERFERENCECHECK', labelKey: 'draw.kind.interferencecheck', icon: 'alert', group: 'properties' },
  { id: 'SECTIONPROPS', labelKey: 'draw.kind.sectionprops', icon: 'massprop', group: 'measure' },
  // BOM row edits; the drawing bill of materials is mechanical-only.
  { id: 'BOMINSERT', labelKey: 'draw.kind.bominsert', icon: 'plus', group: 'modify' },
  { id: 'BOMCOPY', labelKey: 'draw.kind.bomcopy', icon: 'copy', group: 'modify' },
  { id: 'BOMMOVEUP', labelKey: 'draw.kind.bommoveup', icon: 'chevronUp', group: 'modify' },
  { id: 'BOMMOVEDOWN', labelKey: 'draw.kind.bommovedown', icon: 'chevronDown', group: 'modify' },
  { id: 'BOMSORT', labelKey: 'draw.kind.bomsort', icon: 'list', group: 'modify' },
  { id: 'BOMCLEAR', labelKey: 'draw.kind.bomclear', icon: 'erase', group: 'modify' },
  { id: 'BOMRENUMBER', labelKey: 'draw.kind.bomrenumber', icon: 'list', group: 'modify' },
  // BOM row/column edits, rollup and named templates.
  { id: 'BOMSET', labelKey: 'draw.kind.bomset', icon: 'table', group: 'modify' },
  { id: 'BOMDELETE', labelKey: 'draw.kind.bomdelete', icon: 'erase', group: 'modify' },
  { id: 'BOMTEMPLATE', labelKey: 'draw.kind.bomtemplate', icon: 'settings', group: 'properties' },
  { id: 'BOMCOLUMN', labelKey: 'draw.kind.bomcolumn', icon: 'list', group: 'modify' },
  { id: 'BOMROLLUP', labelKey: 'draw.kind.bomrollup', icon: 'table', group: 'annotate' },
  { id: 'BOMDERIVED', labelKey: 'draw.kind.bomderived', icon: 'list', group: 'modify' },
  { id: 'BOMTEMPLATESAVE', labelKey: 'draw.kind.bomtemplatesave', icon: 'table', group: 'file' },
  { id: 'BOMTEMPLATEAPPLY', labelKey: 'draw.kind.bomtemplateapply', icon: 'table', group: 'file' },
  { id: 'BOMTEMPLATEDELETE', labelKey: 'draw.kind.bomtemplatedelete', icon: 'erase', group: 'file' },
  // Feature history edits, suppression and the rollback bar.
  { id: 'FEATUREEDIT', labelKey: 'draw.kind.featureedit', icon: 'pencil', group: 'modify' },
  { id: 'FEATURESUPPRESS', labelKey: 'draw.kind.featuresuppress', icon: 'eyeOff', group: 'modify' },
  { id: 'FEATUREUNSUPPRESS', labelKey: 'draw.kind.featureunsuppress', icon: 'eye', group: 'modify' },
  { id: 'ROLLBACK', labelKey: 'draw.kind.rollback', icon: 'undo', group: 'modify' },
  { id: 'ROLLFORWARD', labelKey: 'draw.kind.rollforward', icon: 'redo', group: 'modify' },
  // Weldment members, end treatments and the weld symbol.
  { id: 'STRUCTURALMEMBER', labelKey: 'draw.kind.structuralmember', icon: 'line', group: 'modify' },
  { id: 'ENDCAP', labelKey: 'draw.kind.endcap', icon: 'rectang', group: 'modify' },
  { id: 'GUSSET', labelKey: 'draw.kind.gusset', icon: 'polygon', group: 'modify' },
  { id: 'WELDBEAD', labelKey: 'draw.kind.weldbead', icon: 'fillet', group: 'modify' },
  { id: 'WELDPROFILE', labelKey: 'draw.kind.weldprofile', icon: 'settings', group: 'modify' },
  { id: 'ENDTRIM', labelKey: 'draw.kind.endtrim', icon: 'cut', group: 'modify' },
  { id: 'WELDSYMBOL', labelKey: 'draw.kind.weldsymbol', icon: 'pencil', group: 'annotate' },
  // The material-list, sheet-list and revision-table CSV exports (the same
  // paper-table rows through the host file channel), dispatched by the
  // Drawing Tables panel.
  { id: 'MATLISTEXPORT', labelKey: 'draw.kind.matlistexport', icon: 'table', group: 'annotate' },
  { id: 'SHEETLISTEXPORT', labelKey: 'draw.kind.sheetlistexport', icon: 'table', group: 'annotate' },
  { id: 'REVISIONTABLEEXPORT', labelKey: 'draw.kind.revisiontableexport', icon: 'table', group: 'annotate' },
  // Round 58: INTERFERE is a real pairwise interference report/create command
  // (no longer a named refusal); the row stays appended so no shipped row moves.
  { id: 'INTERFERE', labelKey: 'draw.kind.interfere', icon: 'alert', group: 'properties' },
  // Round 63: the model-document view family (VIEWBASE/VIEWPROJ/VIEWUPDATE/
  // VIEWDETAIL/VIEWSECTION) is real in the router and reachable from the
  // Model Views panel; appended last so no shipped row moves.
  { id: 'VIEWBASE', labelKey: 'draw.kind.viewbase', icon: 'view', group: 'annotate' },
  { id: 'VIEWPROJ', labelKey: 'draw.kind.viewproj', icon: 'viewFront', group: 'annotate' },
  { id: 'VIEWUPDATE', labelKey: 'draw.kind.viewupdate', icon: 'refresh', group: 'annotate' },
  { id: 'VIEWDETAIL', labelKey: 'draw.kind.viewdetail', icon: 'zoomIn', group: 'annotate' },
  { id: 'VIEWSECTION', labelKey: 'draw.kind.viewsection', icon: 'cut', group: 'annotate' },
]);
