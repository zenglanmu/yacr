// Which application domain may run a command.
//
// The host vocabulary is one AutoCAD-centric command table, so most names are
// the **shared base** every profile can run (file/edit/view/selection/units and
// the drafting/modeling primitives). The three reference-style profiles add
// their own commands on top of that base: BIM has the building/datum tools,
// concept has the SketchUp tools, mechanical has the part/assembly/drawing tools.
// The shared drawing sheet/title commands (`NEWSHEET`, `SHEETFORMAT`,
// `DRAWTITLE`, `DRAWDIM`) are part of that base: the mechanical Drawing tab and
// the BIM dock render the same `SheetList`/`DrawingFields` bodies, so both
// profiles admit them on the command line.
//
// The tables below list exactly those **additions**. A command named here is
// refused in every other domain by `admitCommandText`; a command absent from all
// three tables is the shared base and runs everywhere. `DATUMPLANE` appears in
// both BIM and mechanical because both reference profiles use reference planes;
// `REPLACECOMPONENT` appears in both concept and mechanical because both
// profiles replace a selected component instance with a named block definition;
// `SCENE` appears in both concept and mechanical because the concept Scenes
// panel and the mechanical DisplayManager's Scenes page both dispatch the same
// real scene commands; `SHADOWS` and `FOG` appear in both concept and mechanical
// because the mechanical DisplayManager reuses the concept Shadows/Fog panels
// and their real commands. Each overlap is one command, not a copy.
//
// This is the frontend's admission table (the user-directed scope for now); the
// host still accepts the names it always accepted. The one funnel
// (`queueCadCommand`) and the shared `canCommand` both read this rule, so the
// command line, the ribbon, accelerators and the completion list cannot disagree.
// `PAINT` is part of the shared base: the concept Materials panel and the BIM
// Materials tray both dispatch `PAINT <name>` for the current selection.

import type { DomainId } from '../domains/domains.ts';
import { aliasTarget } from './command-aliases.ts';
import { normalizeCommandText, splitCommandText } from './command-text.ts';

/** The catalog key naming a cross-domain refusal. */
export const COMMAND_DOMAIN_REFUSAL_KEY = 'command.domain';

const set = (names: readonly string[]): ReadonlySet<string> => new Set(names);

/**
 * Commands owned by BIM (Revit-style building elements and datums).
 *
 * `DATUMPLANE` is shared with mechanical: both profiles expose reference
 * planes. Everything else here is a building command with no AutoCAD meaning.
 */
const BIM_COMMANDS = set([
  'WALL', 'DOOR', 'WINDOW', 'OPENING', 'FLOOR', 'ROOF', 'ROOM',
  'CEILING', 'STAIR', 'RAMP', 'FOOTING', 'BIMAREA', 'BIMSPACE',
  'DUCT', 'PIPE', 'CABLETRAY', 'CONDUIT',
  'LEVEL', 'LEVELEDIT', 'GRIDLINE', 'ELEVATION',
  'BEAM', 'BRACE', 'COLUMN', 'DATUMPLANE',
  // Round-1 BIM elements: railing/truss, foundations, rebar, equipment,
  // fittings, tag and symbol.
  'RAILING', 'TRUSS', 'WALLFOUNDATION', 'PILEFOUNDATION', 'REBAR', 'REBARSET',
  'MECHANICALEQUIPMENT', 'PLUMBINGFIXTURE', 'ELECTRICALEQUIPMENT', 'LIGHTINGFIXTURE',
  'DUCTFITTING', 'PIPEFITTING', 'TAG', 'SYMBOL',
  // Round-2 BIM elements: callout, duplicate view, toposurface, building pad,
  // zones, in-place mass, material tag and color-fill legend.
  'CALLOUT', 'DUPLICATEVIEW', 'TOPOSURFACE', 'BUILDINGPAD', 'BIMZONE',
  'HVACZONE', 'MASSINSITU', 'MATERIALTAG', 'COLORFILLLEGEND',
  // Round-3 BIM elements: steel plate, bolts, weld bead and the read-only
  // system browser/check reports.
  'PLATE', 'BOLTS', 'WELDS', 'CHECKSYSTEMS', 'SYSTEMBROWSER', 'MATERIALTAKEOFF',
  // Round-5 BIM elements: precast concrete and the site surface split.
  'PRECASTELEMENT', 'PRECASTREBAR', 'PRECASTCONNECTION', 'PRECASTSEGMENT', 'SITESPLIT',
  // Round-6 BIM elements: cover settings, face-based elements and work planes.
  'COVER', 'WALLBYFACE', 'ROOFBYFACE', 'WORKPLANESET', 'WORKPLANESHOW',
  // Round-7 BIM elements: phasing, curtain systems by face and steel end
  // modifiers.
  'PHASING', 'CURTAINBYFACE', 'SHORTEN', 'MITER',
  // Round-8 BIM elements: the area color scheme, steel/structural connections,
  // steel automation, steel end cuts, copy/monitor and coordination review.
  'COLORSCHEME', 'CONNECTION', 'MODIFYCONNECTION', 'STRUCTURALCONNECTION',
  'STEELAUTOMATION', 'CORNERCUT', 'COPE', 'COPYMONITOR', 'COORDINATIONREVIEW',
  // The BIM plan view's cut plane (view state, not a CAD geometry command).
  'VIEWRANGE',
  // Revit-style walkthrough; the concept profile exposes the same selector.
  'WALK',
  // The BIM schedule CSV export (document-wide component rows).
  'BIMEXPORT',
  // The static paper BIM schedule written on the active drawing sheet.
  'BIMTABLE',
  // The Revit family loader (PartAtom metadata into the BIM definition table).
  'LOADFAMILY', 'LOADFAMILYTYPE',
  // The Revit family/model real-geometry loader (local block definition).
  'LOADFAMILYGEOM',
  // The link-model commands (IFC/Revit models from a user-named file).
  'LINKIFC', 'LINKIFCMODEL', 'LINKREVIT', 'LINKREVITMODEL',
  // The worksharing commands (worksets, local sync and reload latest).
  'WORKSETS', 'SYNC', 'RELOADLATEST',
  // The round-10 BIM openings (non-rectangular wall profiles and freestanding
  // boxes) and the loaded family type parameter edit.
  'OPENINGPROFILE', 'OPENINGFREE', 'FAMILYTYPEEDIT',
  // The round-11 BIM slab profile openings, the static schedule and the
  // static legend.
  'OPENINGPROFILESLAB', 'SCHEDULE', 'LEGEND',
  // The round-13 BIM named view templates.
  'VIEWTEMPLATE',
  // The round-14 BIM design options, datum points and scope boxes.
  'DESIGNOPTIONS', 'PROJECTBASEPOINT', 'SURVEYPOINT', 'SCOPEBOX',
  // The round-15 BIM view filters, reference boundary lines and keynote.
  'VIEWFILTER', 'ROOMSEPARATOR', 'AREABOUNDARY', 'PROPERTYLINE', 'KEYNOTE',
  // The round-16 BIM global parameters, section box, scope-box view crop and
  // room tag.
  'GLOBALPARAM', 'SECTIONBOX', 'SCOPECROP', 'ROOMTAG',
  // The round-17 BIM leadered keynote and spot elevation.
  'KEYNOTELEADER', 'SPOTELEVATION',
  // The round-18 BIM keynote library, type selector and spot coordinate.
  'KEYNOTEKEY', 'SETTYPE', 'SPOTCOORDINATE',
  // The round-20 BIM area-tag and space-tag annotations.
  'AREATAG', 'SPACETAG',
  // The round-21 BIM in-place schedule refresh.
  'SCHEDULEREFRESH',
  // The round-22 BIM in-place legend refresh.
  'LEGENDREFRESH',
  // The round-23 BIM family type row lifecycle (rename/delete).
  'FAMILYTYPE',
  // The round-25 BIM document project information.
  'PROJECTINFO',
  // The round-26 BIM assembly grouping marker.
  'ASSEMBLY',
  // The round-27 BIM assembly delete and list management commands.
  'ASSEMBLYDELETE', 'ASSEMBLYLIST',
  // The round-28 BIM assembly rename command.
  'ASSEMBLYRENAME',
  // The round-31 BIM vertical mullion command.
  'MULLION',
  // The round-36 BIM horizontal mullion command.
  'MULLIONH',
  // The round-45 BIM curtain grid command.
  'CURTAINGRID',
  // The round-52 BIM assembly view command.
  'ASSEMBLYVIEW',
]);

/**
 * Commands owned by concept (SketchUp-style modelling, scenes and presentation).
 *
 * `CAMERA` itself stays in the shared base (AutoCAD has a camera command); only
 * its concept-specific modes are owned here. `DIST GUIDE`/`PROTRACTOR GUIDE`
 * are listed by their whole selector because their base names are shared AutoCAD
 * commands.
 */
const CONCEPT_COMMANDS = set([
  'FOLLOWME', 'OUTERSHELL', 'TRIMSOLID', 'SPLITSOLID',
  'SOFTENEDGES', 'SHADOWS', 'FOG', 'SCENE', 'TEXT3D',
  'FLIP', 'GUIDE', 'WALK', 'LOOKAROUND', 'MATCHPHOTO', 'OVERLAYS',
  'MAKE2D', 'PIE', 'PROTRACTOR', 'ARC2POINT',
  // Shared with mechanical: replace the selected component instance(s) with a
  // named block definition (the concept Components panel's Replace selected).
  'REPLACECOMPONENT',
  'CAMERA TWO-POINT', 'CAMERA WALK', 'DIST GUIDE', 'PROTRACTOR GUIDE',
]);

/**
 * Commands owned by mechanical (part features, assembly, drawing and weldment).
 *
 * Drafting/modeling names (`LINE`, `EXTRUDE`, `SWEEP`, `CHAMFEREDGE`, …) stay in
 * the shared base even though the mechanical ribbon exposes them: they are real
 * AutoCAD commands too.
 */
const MECHANICAL_COMMANDS = set([
  'INSERTCOMPONENT', 'REPLACECOMPONENT', 'MATE', 'DELMATE', 'MATEFLIP', 'EXPLODEASSEMBLY',
  'COMPONENTPATTERN', 'MIRRORCOMPONENT',
  'DATUMPLANE', 'DATUMAXIS',
  // The DisplayManager's Scenes page reuses the concept scene panel and its
  // real `SCENE SAVE/RESTORE/LIST/...` commands; concept keeps its ownership.
  'SCENE',
  // The DisplayManager's Shadows/Fog pages reuse the concept display bodies and
  // their real `SHADOWS ...` / `FOG ...` commands; concept keeps ownership.
  'SHADOWS', 'FOG',
  'EXTRUDECUT', 'HOLE', 'SHELLBOX', 'DRAFTCHECK', 'INTERFERENCECHECK', 'SECTIONPROPS',
  'SLOT',
  'SKETCHFILLET',
  'SKETCHCHAMFER',
  // `NEWSHEET`/`SHEETFORMAT`/`DRAWTITLE`/`DRAWDIM` are shared base commands:
  // they drive the shared sheet/title panels both mechanical and BIM expose.
  'MAKEDRAWING',
  'DRAWMODELITEMS', 'DRAWSMARTDIM', 'DRAWBOM',
  'DRAWVIEW', 'SECTIONVIEW', 'DETAILVIEW', 'DRAWNOTE',
  // Round 63: the model-document view family (recorded base/projected views,
  // manual rebuild, recorded detail/section views) stays a shared base command
  // set: its catalog rows and Model Views panel are placed in the mechanical
  // drawing ribbon, but the plugin ownership mirror keeps the selectors shared.
  'REVISION', 'REVISIONTABLE',
  // The Sketch tab's construction-geometry toggle (mechanical-only).
  'CONSTRUCTION',
  'BALLOON', 'BALLOONSTACK', 'DATUMFEATURE', 'GEOMTOL', 'SURFACEFINISH', 'HOLECALLOUT',
  'BOMSET', 'BOMDELETE', 'BOMTEMPLATE', 'BOMCOLUMN', 'BOMROLLUP', 'BOMDERIVED',
  'BOMTEMPLATESAVE', 'BOMTEMPLATEAPPLY', 'BOMTEMPLATEDELETE',
  'FEATUREEDIT', 'FEATURESUPPRESS', 'FEATUREUNSUPPRESS',
  'FEATUREDELETE', 'FEATUREREORDER',
  'WELDCUTLIST', 'SHEETLIST', 'MATLIST', 'BOMEXPORT', 'WELDCUTLISTEXPORT',
  'DESIGNTABLEEXPORT',
  'DESIGNTABLEIMPORT',
  'ROLLBACK', 'ROLLFORWARD',
  'STRUCTURALMEMBER', 'ENDCAP', 'GUSSET', 'WELDBEAD', 'WELDPROFILE',
  'ENDTRIM', 'WELDSYMBOL',
  // The drawing-BOM row edits (`BOMINSERT`/`BOMCOPY`/`BOMMOVEUP`/`BOMMOVEDOWN`/
  // `BOMSORT`/`BOMCLEAR`/`BOMRENUMBER`) and `THICKEN` (the part feature family
  // that offsets a planar sheet body into a closed solid) are mechanical-only.
  'BOMINSERT', 'BOMCOPY', 'BOMMOVEUP', 'BOMMOVEDOWN', 'BOMSORT', 'BOMCLEAR', 'BOMRENUMBER',
  'THICKEN',
  // The drawing-table CSV exports (`MATLISTEXPORT` / `SHEETLISTEXPORT` /
  // `REVISIONTABLEEXPORT`) read the paper tables' rows and are mechanical-only.
  'MATLISTEXPORT', 'SHEETLISTEXPORT', 'REVISIONTABLEEXPORT',
]);

/** Domain-owned additions, frozen by the three non-drafting profiles. */
export const DOMAIN_COMMANDS: Readonly<
  Record<Exclude<DomainId, 'cad2d'>, ReadonlySet<string>>
> = Object.freeze({
  bim: BIM_COMMANDS,
  concept: CONCEPT_COMMANDS,
  mechanical: MECHANICAL_COMMANDS,
});

const OWNED_DOMAINS: readonly Exclude<DomainId, 'cad2d'>[] = Object.freeze([
  'bim', 'concept', 'mechanical',
]);

/**
 * The canonical spelling as the ownership tables store it.
 *
 * Aliases resolve to their target first (`W` -> `WALL`), then the base name of a
 * selector form is kept as a fallback: `MATE COINCIDENT` is `MATE`, and
 * `DRAWVIEW FRONT` is `DRAWVIEW`. The exact selector is tested before the base,
 * so `CAMERA TWO-POINT` (concept) is not confused with the shared `CAMERA`.
 */
function canonicalKeys(id: unknown): { readonly exact: string; readonly base: string } {
  const normalized = normalizeCommandText(id);
  const target = normalizeCommandText(aliasTarget(normalized) ?? normalized);
  return { exact: target, base: splitCommandText(target).name };
}

/**
 * The domains that own `id`, in profile order.
 *
 * An empty answer means the command is part of the shared base and may run in
 * every profile. More than one owner is a real overlap (`DATUMPLANE` with BIM
 * and mechanical; `REPLACECOMPONENT` with concept and mechanical).
 */
export function commandOwnerDomains(id: unknown): readonly DomainId[] {
  const { exact, base } = canonicalKeys(id);
  const owners: DomainId[] = [];
  for (const domain of OWNED_DOMAINS) {
    const commands = DOMAIN_COMMANDS[domain];
    if (commands.has(exact) || commands.has(base)) owners.push(domain);
  }
  return owners;
}

/**
 * Whether `id` may run in `domain`.
 *
 * No domain (an unconfigured caller or a test) keeps the historical behaviour:
 * only the host vocabulary decides. A shared-base command is allowed in every
 * domain; a domain-owned command is allowed only in its owners.
 */
export function commandAllowedInDomain(id: unknown, domain: DomainId | null | undefined): boolean {
  if (!domain) return true;
  const owners = commandOwnerDomains(id);
  return owners.length === 0 || owners.includes(domain);
}
