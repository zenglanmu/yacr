// BIM-domain ribbon model (Revit-derived structure).
//
// This is the **structure** of the reference application's ribbon — the tab and
// panel order — transcribed into plain data. It is not a screenshot copy: every
// glyph is our own line icon, every label is our own catalog string, and the
// reference product's assets are never shipped.
//
// A tool is wired only when the kernel actually has it:
//
//   * the architecture elements this build really has are live: `WALL` (one
//     selected LINE + default or typed thickness/height, an exact solid body),
//     `DOOR`/`WINDOW` (a hosted opening cut into the selected wall + a tagged
//     leaf), `OPENING` (a leaf-less rectangular hosted opening cut into the
//     selected wall, floor or roof + a closed boundary marker), `FLOOR`/`ROOF` (the selected
//     profile extruded into a slab),
//     `LEVEL`/`GRIDLINE` (named datums), `ROOM` (selected closed boundary with
//     an area label), `ELEVATION` (a named view), `CEILING`/`STAIR`/`RAMP`/
//     `FOOTING` (exact solids), `BIMAREA`/`BIMSPACE` (named area/space labels)
//     and the `DUCT`/`PIPE`/`CABLETRAY`/`CONDUIT` MEP runs. Structural framing
//     (`BEAM`/`BRACE`/`COLUMN`) is live as exact solids; the Schedules panel is
//     a real read-only `cad_bim_query` grouping and
//     `BIMEXPORT <path.csv>` exports the document's BIM rows as CSV;
//     `RAILING`/`TRUSS`, `WALLFOUNDATION`/`PILEFOUNDATION`, `REBAR`/`REBARSET`,
//     the four equipment families (`MECHANICALEQUIPMENT`/`PLUMBINGFIXTURE`/
//     `ELECTRICALEQUIPMENT`/`LIGHTINGFIXTURE`), `DUCTFITTING`/`PIPEFITTING` and
//     the static `TAG`/`SYMBOL` annotations are live too;
//   * non-rectangular/freestanding and anchored openings, color schemes,
//     rebar cover, connections, zones/system checks, links and family
//     loading, legends, massing/site, worksharing/coordination,
//     callouts/view duplication, phasing and add-in manifests still have **no
//     kernel operation** and stay `RibbonPendingItem`s in their reference
//     position, disabled, naming the missing capability instead of pretending
//     to run;
//   * generic commands that do exist (`MOVE`, `EXTRUDE`, `DIST`, `XATTACH`,
//     `PDFIMPORT`, `PURGE`, `AUDIT`, `PARAMETERS`, the BIM browse panel, ...)
//     keep their stable token and therefore pass the one shared admission.
//
// No profile enables a command (ADR-0053 D5): a wired row is still disabled when
// the document/carrier cannot service it.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { DOMAIN_PANEL } from '../../ribbon/domain-entry.ts';
import { FILE_PANEL, FILE_UTILITIES_PANEL } from '../../ribbon/panel-items.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { BIM_RIBBON_TABS, BIM_VIEWS, BUILD, CIRCULATION, COLOR_FILL, CONNECTIONS, COORDINATION, CREATE, DATUM, DETAIL, DIMENSION, ELECTRICAL, EXTERNAL, FABRICATION, FAMILY, FOUNDATION, FRAMING, GRAPHICS, IMPORT, INQUIRY, LIBRARY, LINK, LINK_MODELS, MASSING, MEASURE, MECHANICAL, MODEL, MODEL_BY_FACE, MODIFIERS, NAVIGATE, PARAMETERS, PARAMETRIC_CUTS, PLUMBING, PRECAST_CONNECTIONS, PRECAST_MODEL, PRECAST_REINFORCEMENT, PROJECT, PROJECT_SETTINGS, REINFORCEMENT, ROOMS, SCHEDULES, SEGMENTATION, SELECT, SETTINGS, SITE, SPACES, STEEL_CONNECTIONS, SYMBOL, SYSTEMS_CHECK, TAG, TEXT, VISIBILITY, WINDOWS, WORKSHARING, WORK_PLANE, modifyPanel, panel, pending, tab } from "./bim-tabs.ts";
export { BIM_RIBBON_TABS } from "./bim-tabs.ts";
