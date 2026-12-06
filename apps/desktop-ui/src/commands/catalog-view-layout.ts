// Catalog slice: the view, layout and layer rows that follow the drafting run
// (part of the display table; see `catalog.ts` for the composed list).
import type { CommandCatalogEntry } from './catalog-entry.ts';

export const VIEW_LAYOUT_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  // MODEL (AutoCAD 2026) is the payload-free "switch to the Model tab" selector.
  // The real affordance is the drawing-space strip's existing Model tab, so this
  // is the catalog/command-line row only — no duplicate ribbon button. It is
  // appended last so no shipped row moves, and it reuses the `drawing` glyph.
  { id: 'MODEL', labelKey: 'layout.tab.model', icon: 'drawing', group: 'view' },
  // PLAN (AutoCAD 2026) is the typed "orthographic view of the XY plane". v1 is
  // the top/plan 2D view only: this build has no UCS model, so AutoCAD's
  // UCS/World/Current orientation options are NOT IMPLEMENTED and the command
  // takes no argument. It is the payload-free `CommandId::PlanView` router
  // selector (`cad_command`), not the payload-carrying `STANDARDVIEW` lane, so
  // it is a real name the command line admits. Appended last so no shipped row
  // moves, and it reuses the `view` glyph the other view rows use.
  { id: 'PLAN', labelKey: 'view.plan', icon: 'view', group: 'view' },
  // SELECTSIMILAR (AutoCAD 2026) is the **type-based** sibling of SELECTALL: it
  // takes no payload, needs a non-empty current selection, and adds every
  // visible model-space object of the same geometry kind to that selection.
  // v1 does NOT match attributes (layer/colour/linetype/lineweight/
  // transparency), so nothing here may imply a property filter. Appended last so
  // no shipped row moves, and it reuses the `selectAll` glyph because it is the
  // same "grow the selection" gesture.
  { id: 'SELECTSIMILAR', labelKey: 'draw.kind.selectsimilar', icon: 'selectAll', group: 'modify' },
  // REVCLOUD (AutoCAD 2026) is a router command (`CommandPayload::None`): the
  // button's bare form converts the one selected closed straight-segment
  // polyline into an outward-arc cloud, so the one-object rule lives in
  // `SELECTION_REQUIREMENTS`. The typed line additionally accepts the coordinate
  // construction forms (RECT/POLY/FREEHAND with typed points, optional CLOSE and
  // an optional `ARC <n>`), which build from those points and need no selection;
  // there is still no interactive draw capture behind the button, so nothing
  // here may imply one. Appended last so no shipped row moves, and it reuses the
  // `polyline` glyph: the output is a polyline.
  { id: 'REVCLOUD', labelKey: 'draw.kind.revcloud', icon: 'polyline', group: 'draw' },
  // REVERSE (AutoCAD 2026) reverses the vertex/direction order of the selected
  // LINE / LWPOLYLINE / SPLINE. It is selection-based (`CommandPayload::None`),
  // so it is a payload-free router command with no capture: the one-or-more
  // selected objects are the whole input. v1 does not offer AutoCAD's
  // interactive pick prompt or its helix/3D variants. Appended last so no
  // shipped row moves; the `mirror` glyph is the closest direction glyph in the
  // icon set.
  { id: 'REVERSE', labelKey: 'draw.kind.reverse', icon: 'mirror', group: 'modify' },
  // PEDIT (AutoCAD 2026) is the **declared v1 subset** CLOSE / OPEN / REVERSE,
  // typed as the command's own argument (`PEDIT CLOSE`) because this build has
  // no in-command option prompt. The one selected model-space LWPOLYLINE is the
  // whole input; there is no interactive "Select polyline" prompt and no
  // `Multiple` mode. Join, Width/Halfwidth, Fit, Spline, Decurve, Ltype gen,
  // Undo, Edit vertex and the PEDITACCEPT conversion prompt are NOT
  // IMPLEMENTED, so the hint names the three options and nothing more. Appended
  // last so no shipped row moves; `polyline` is the output-kind glyph.
  { id: 'PEDIT', labelKey: 'draw.kind.pedit', icon: 'polyline', group: 'modify' },
  // OOPS (AutoCAD 2026) restores the objects removed by the last ERASE. It is
  // selection-free and payload-free, so it is a plain router command with no
  // capture and no selection rule (gating count 0). v1 records ERASE only —
  // AutoCAD also restores BLOCK/WBLOCK removals, which this build does not.
  // Appended last so no shipped row moves; `undo` is the closest restore glyph.
  { id: 'OOPS', labelKey: 'draw.kind.oops', icon: 'undo', group: 'modify' },
  // OVERKILL (AutoCAD 2026) v1 deletes **exact duplicate** selected entities.
  // Selection-based and payload-free; the two-object minimum lives in
  // `SELECTION_REQUIREMENTS`. Partial overlaps, collinear merges, arc-over-circle
  // replacement and a tolerance option are NOT IMPLEMENTED, so nothing here may
  // imply them. Appended last; `erase` is the closest removal glyph.
  { id: 'OVERKILL', labelKey: 'draw.kind.overkill', icon: 'erase', group: 'modify' },
  // BREAKATPOINT (AutoCAD 2026) is the **interactive** single-point split: pick
  // the object, then the break point (projected onto it). It is a tool selector
  // (`BeginDraw`), not a selection-based instant command, so `gating.ts` gives it
  // no selection precondition. Only LINE, ARC and open polylines are supported;
  // CIRCLE/closed polylines and SPLINEs are named refusals. Appended last; the
  // `trim` glyph matches BREAK's family.
  { id: 'BREAKATPOINT', labelKey: 'draw.kind.breakatpoint', icon: 'trim', group: 'modify' },
  { id: 'WIPEOUT', labelKey: 'draw.kind.wipeout', icon: 'erase', group: 'draw' },
  // AUDIT (AutoCAD 2026) is the detect-only drawing audit: it reports every
  // stored entity that fails the database's own validity check and repairs
  // nothing (AutoCAD's "corrects some errors" half is NOT IMPLEMENTED). It is a
  // payload-free router command that needs an open drawing, so it is appended
  // last — no shipped row moves — and reuses the `diagnostics` glyph, the same
  // report the File tab's Diagnostics entry opens.
  { id: 'AUDIT', labelKey: 'audit.title', icon: 'diagnostics', group: 'file' },
  // LIST (inquiry): selection-based property report; read-only and Viewer-legal.
  { id: 'LIST', labelKey: 'draw.kind.list', icon: 'properties', group: 'annotate' },
  // MASSPROP (AutoCAD 2026) is the read-only mass-properties report of the
  // current selection (closed planar CIRCLE / full ELLIPSE / closed POLYLINE on
  // one plane). Moments of inertia, principal axes, volume/density and `.mpr`
  // output are NOT implemented; the hint and the host refusal say so.
  { id: 'MASSPROP', labelKey: 'draw.kind.massprop', icon: 'properties', group: 'annotate' },
  // STATUS (inquiry): drawing statistics/modes/extents; document-scoped, read-only.
  { id: 'STATUS', labelKey: 'draw.kind.status', icon: 'diagnostics', group: 'view' },
  // FS (Express tool): command-line only in AutoCAD; direct-touch selection grower.
  { id: 'FS', labelKey: 'draw.kind.fs', icon: 'selectAll', group: 'modify' },
  // HATCHGENERATEBOUNDARY (AutoCAD 2026) creates one non-associative closed
  // polyline per loop of the selected hatch(es), on each hatch's own layer. The
  // selection rule is one hatch (`SELECTION_REQUIREMENTS`); there is no pick
  // prompt and no option prompt. Appended last so no shipped row moves, and it
  // reuses the `hatch` glyph because it belongs to the hatch family. It lives in
  // the Annotate tab, the way AutoCAD exposes it from the Hatch context.
  { id: 'HATCHGENERATEBOUNDARY', labelKey: 'draw.kind.hatchgenerateboundary', icon: 'hatch', group: 'annotate' },
  // HATCHTOBACK (AutoCAD 2026) sends every model-space hatch behind every other
  // object by rewriting the stored draw order. It takes no selection and needs an
  // open drawing (`DOCUMENT_SCOPED_COMMANDS`); paper-space/block hatches are not
  // reordered. Appended after the shipped rows; it reuses the `hatch` glyph.
  { id: 'HATCHTOBACK', labelKey: 'draw.kind.hatchtoback', icon: 'hatch', group: 'modify' },
  // TEXTTOFRONT (AutoCAD 2026) is the selection-based draw-order command: it
  // moves the selected text/leaders/dimensions above every other model-space
  // object. It reads the **current selection** (a declared divergence from the
  // interactive Select objects prompt), so it is an ordinary router button gated
  // by `SELECTION_REQUIREMENTS`, never a capture. It uses the generic `properties`
  // glyph (the icon set has no draw-order mark); the dedicated `text`/`mtext`
  // marks stay owned by the text commands. Paper/block draw order and the
  // all-objects form are NOT IMPLEMENTED.
  { id: 'TEXTTOFRONT', labelKey: 'draw.kind.texttofront', icon: 'properties', group: 'modify' },
  // GRADIENT (AutoCAD 2026) fills the **current selection** with the session
  // gradient parameters (two-colour linear default). It is a router command with
  // no payload and no capture, so its enablement is the one-object selection
  // rule in `gating.ts`; it is a canonical selector of its own, never an alias of
  // HATCH. There is no gradient preview, no `-GRADIENT` option prompt and no
  // .pat handling. Appended last so no shipped row moves.
  { id: 'GRADIENT', labelKey: 'draw.kind.gradient', icon: 'hatch', group: 'draw' },
  // HATCHEDIT (AutoCAD 2026) is the typed v1 hatch edit: exactly one selected
  // model-space hatch plus `HATCHEDIT ANGLE <deg>`, `SCALE <factor>`, `SOLID` or
  // `GRADIENT`. The bare name is a named `hatchedit.needs_option` refusal, and
  // pattern name / colour / properties / draw order / boundary add-remove /
  // associativity are NOT implemented. Router command, selection-gated.
  { id: 'HATCHEDIT', labelKey: 'draw.kind.hatchedit', icon: 'hatch', group: 'annotate' },
  // The 2026-11-07 selection/filter/find/visibility batch. QSELECT/FILTER/
  // GETSEL/-FIND/FIND take a typed argument and have no ribbon button (a button
  // would have to invent the filter or the search text); SSX/SELECTCOUNT and
  // the hide-isolate trio are payload-free and appear in the Modify panels.
  // QSELECT/FILTER/GETSEL replace or grow the selection from a **data** query
  // (model space, layer state does not filter). SSX/SELECTCOUNT compare the
  // first selection's five properties. The find pair searches TEXT/MTEXT/
  // MULTILEADER text; FIND can replace in one transaction. HIDEOBJECTS/
  // ISOLATEOBJECTS/UNISOLATEOBJECTS are session-only visibility state.
  { id: 'QSELECT', labelKey: 'draw.kind.qselect', icon: 'selectAll', group: 'modify' },
  { id: 'FILTER', labelKey: 'draw.kind.filter', icon: 'selectAll', group: 'modify' },
  { id: 'GETSEL', labelKey: 'draw.kind.getsel', icon: 'selectAll', group: 'modify' },
  { id: 'SSX', labelKey: 'draw.kind.ssx', icon: 'selectAll', group: 'modify' },
  { id: 'SELECTCOUNT', labelKey: 'draw.kind.selectcount', icon: 'properties', group: 'modify' },
  { id: '-FIND', labelKey: 'draw.kind.findreport', icon: 'search', group: 'annotate' },
  { id: 'FIND', labelKey: 'draw.kind.find', icon: 'search', group: 'annotate' },
  { id: 'HIDEOBJECTS', labelKey: 'draw.kind.hideobjects', icon: 'clearSelection', group: 'modify' },
  { id: 'ISOLATEOBJECTS', labelKey: 'draw.kind.isolateobjects', icon: 'layers', group: 'modify' },
  { id: 'UNISOLATEOBJECTS', labelKey: 'draw.kind.unisolateobjects', icon: 'layers', group: 'modify' },
  // The 2026-11-07 utility/named-object batch. PURGE/RENAME/SETVAR/TIME/
  // DBLIST/TREESTAT/MREDO/MULTIPLE are real router selectors; the `-` spellings
  // of PURGE/RENAME are aliases and therefore have no catalog row of their own.
  // The typed forms carry their argument on the command line, so a button only
  // starts the (argument-less) selector and the host refuses a missing argument
  // by name rather than inventing one.
  { id: 'PURGE', labelKey: 'draw.kind.purge', icon: 'erase', group: 'file' },
  { id: 'RENAME', labelKey: 'draw.kind.rename', icon: 'properties', group: 'modify' },
  { id: 'SETVAR', labelKey: 'draw.kind.setvar', icon: 'properties', group: 'view' },
  { id: 'TIME', labelKey: 'draw.kind.time', icon: 'diagnostics', group: 'view' },
  { id: 'DBLIST', labelKey: 'draw.kind.dblist', icon: 'properties', group: 'annotate' },
  { id: 'TREESTAT', labelKey: 'draw.kind.treestat', icon: 'diagnostics', group: 'view' },
  { id: 'MREDO', labelKey: 'draw.kind.mredo', icon: 'redo', group: 'modify' },
  { id: 'MULTIPLE', labelKey: 'draw.kind.multiple', icon: 'copy', group: 'modify' },
  // The 2026-11-07 draw/modify batch. DONUT/SOLID/HELIX/MLINE/MLSTYLE are typed
  // creation forms (a bare name is refused by the host, never defaulted);
  // TREX/EXTRIM/MPEDIT/DRAWORDER read the current selection. They are listed in
  // the command catalog so the command line can complete them, and the four
  // selection commands also get ribbon buttons (see `ribbon/ribbon-modify.ts`).
  // `-OVERKILL` is deliberately absent: it is an alias of `OVERKILL`, not a
  // second command row.
  { id: 'DONUT', labelKey: 'draw.kind.donut', icon: 'circle', group: 'draw' },
  { id: 'SOLID', labelKey: 'draw.kind.solid', icon: 'rectang', group: 'draw' },
  { id: 'HELIX', labelKey: 'draw.kind.helix', icon: 'spline', group: 'draw' },
  { id: 'MLINE', labelKey: 'draw.kind.mline', icon: 'line', group: 'draw' },
  { id: 'MLSTYLE', labelKey: 'draw.kind.mlstyle', icon: 'properties', group: 'draw' },
  { id: 'TREX', labelKey: 'draw.kind.trex', icon: 'trim', group: 'modify' },
  { id: 'EXTRIM', labelKey: 'draw.kind.extrim', icon: 'trim', group: 'modify' },
  { id: 'MPEDIT', labelKey: 'draw.kind.mpedit', icon: 'polyline', group: 'modify' },
  { id: 'DRAWORDER', labelKey: 'draw.kind.draworder', icon: 'properties', group: 'modify' },
  // The 2026-11-07 layout/viewport batch. `LAYOUT` takes a typed option
  // (LIST/NEW/RENAME/DELETE/SET); `VPORTS`/`VPCLIP`/`VPSCALE` take their typed
  // argument on the command line. `VPMAX`/`VPMIN` are payload-free session
  // commands. All layout/viewport **writes** are named refusals in this build
  // (cad-db has no post-import write API), so these rows advertise the names the
  // router admits, not a promise that a write will land.
  { id: 'LAYOUT', labelKey: 'draw.kind.layout', icon: 'drawing', group: 'view' },
  { id: 'LAYOUTMERGE', labelKey: 'draw.kind.layoutmerge', icon: 'copy', group: 'view' },
  { id: 'LAYOUTWIZARD', labelKey: 'draw.kind.layoutwizard', icon: 'properties', group: 'view' },
  { id: 'VPORTS', labelKey: 'draw.kind.vports', icon: 'rectang', group: 'view' },
  { id: 'VPMAX', labelKey: 'draw.kind.vpmax', icon: 'view', group: 'view' },
  { id: 'VPMIN', labelKey: 'draw.kind.vpmin', icon: 'view', group: 'view' },
  { id: 'VPCLIP', labelKey: 'draw.kind.vpclip', icon: 'rectang', group: 'view' },
  { id: 'VPSCALE', labelKey: 'draw.kind.vpscale', icon: 'properties', group: 'view' },
  { id: 'LAYVPI', labelKey: 'draw.kind.layvpi', icon: 'layers', group: 'annotate' },
]);
