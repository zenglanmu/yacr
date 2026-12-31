// Catalog slice: the drafting, modify, measure, annotate and layer rows (part of
// the display table; see `catalog.ts` for the composed list).
import type { CommandCatalogEntry } from './catalog-entry.ts';

export const DRAW_ANNOTATE_COMMAND_CATALOG: readonly CommandCatalogEntry[] = Object.freeze([
  { id: 'FIT', labelKey: 'toolbar.fit', icon: 'fit', group: 'view' },
  { id: 'UNDO', labelKey: 'toolbar.undo', icon: 'undo', group: 'modify' },
  { id: 'REDO', labelKey: 'toolbar.redo', icon: 'redo', group: 'modify' },
  { id: 'LINE', labelKey: 'draw.kind.line', icon: 'line', group: 'draw' },
  { id: 'CIRCLE', labelKey: 'draw.kind.circle', icon: 'circle', group: 'draw' },
  // Circle modes (`CIRCLE 2P/3P/D`) are canonical selectors of their own, not
  // aliases: the capture differs and each mode commits exactly one circle.
  //
  // The ids are **multi-word**, exactly like `AREA OBJECT`: the host canonicalises
  // the whole trimmed line, so the space is part of one name here and in the
  // vocabulary mirror. Admission resolves the whole line before the
  // base-plus-argument grammar, so a correctly advertised `CIRCLE 2P` is admitted
  // as one selector instead of being refused as `CIRCLE` with a typed argument.
  //
  // No mode takes a parameter: the picks are the whole input, and no variant may
  // imply a radius/diameter switch on the plain `CIRCLE`. All three reuse the
  // `circle` glyph — every mode produces the same entity and the icon set has no
  // per-mode badge; the label names the definition method (the `AREA` /
  // `AREA OBJECT` precedent).
  { id: 'CIRCLE 2P', labelKey: 'draw.kind.circle2p', icon: 'circle', group: 'draw' },
  { id: 'CIRCLE 3P', labelKey: 'draw.kind.circle3p', icon: 'circle', group: 'draw' },
  { id: 'CIRCLE D', labelKey: 'draw.kind.circlediameter', icon: 'circle', group: 'draw' },
  { id: 'ARC', labelKey: 'draw.kind.arc', icon: 'arc', group: 'draw' },
  // XLINE and RAY (2026-11-01) are the two **construction** captures, listed
  // directly after the primitives they belong with (LINE, CIRCLE, ARC), so no
  // shipped row moves and the draw run still opens with the plain primitives.
  //
  // Both take exactly two points — a base and a through point — and commit **one
  // finite bounded segment** clipped to the model bounds: the entity keeps its
  // construction type key (`AcDbXline` / `AcDbRay`), but there is **no infinite
  // geometry** anywhere in this build. That is why the labels name the type
  // (`draw.kind.xline` says "construction line (XLINE)") and the hint says the
  // drawn span is finite: a reader must never infer an unbounded line from the
  // AutoCAD name.
  //
  // They carry no parameter: two picks are the whole input, there is no options
  // sub-prompt, and neither is a pre-selection tool (the picks are the input).
  // The glyphs are their own (`xline` / `ray`), drawn in the same 24px stroke
  // language as `line` so the three read as one family.
  { id: 'XLINE', labelKey: 'draw.kind.xline', icon: 'xline', group: 'draw' },
  { id: 'RAY', labelKey: 'draw.kind.ray', icon: 'ray', group: 'draw' },
  // ARC2POINT (SketchUp 2 Point Arc) follows the construction pair so the
  // pre-existing XLINE/RAY "directly after ARC" order stays intact.
  { id: 'ARC2POINT', labelKey: 'concept.tool.arc_2point', icon: 'arc', group: 'draw' },
  { id: 'PLINE', labelKey: 'draw.kind.polyline', icon: 'polyline', group: 'draw' },
  { id: 'RECTANG', labelKey: 'draw.kind.rectang', icon: 'rectang', group: 'draw' },
  { id: 'RECTANGROTATED', labelKey: 'draw.kind.rectangrotated', icon: 'rectang', group: 'draw' },
  { id: 'PIE', labelKey: 'draw.kind.pie', icon: 'circle', group: 'draw' },
  { id: 'ELLIPSE', labelKey: 'draw.kind.ellipse', icon: 'ellipse', group: 'draw' },
  { id: 'POLYGON', labelKey: 'draw.kind.polygon', icon: 'polygon', group: 'draw' },
  // POLYGON CIRCUMSCRIBED (2026-11-07) is AutoCAD's `POLYGON` →
  // `Circumscribed about circle` (`C`) construction, listed directly after the
  // `POLYGON` it belongs to. It is a **canonical selector of its own**, never an
  // alias: the second pick is a point on the **tangent** circle (not a vertex), the
  // picked direction is the midpoint of the first edge, and the ring is
  // `R = r / cos(π/n)` instead of `r`. The side count is the same session
  // `POLYSIDES` sysvar, so there is no parameter row and no `Edge` variant (that
  // construction is NOT IMPLEMENTED). The id is multi-word exactly like
  // `POLYGON CIRCUMSCRIBED`'s `CIRCLE 2P`/`CHAMFER POLYLINE` neighbours; the glyph
  // is the parent's own (same LWPOLYLINE output, different construction).
  { id: 'POLYGON CIRCUMSCRIBED', labelKey: 'draw.kind.polygon_circumscribed', icon: 'polygon', group: 'draw' },
  { id: 'POINT', labelKey: 'draw.kind.point', icon: 'point', group: 'draw' },
  { id: 'SPLINE', labelKey: 'draw.kind.spline', icon: 'spline', group: 'draw' },
  // INSERT (2026-11-01) places a reference to a block that **already exists** in
  // the drawing: one pick sets the insertion point, then the block name is typed
  // as the terminal text step (the host commits after the text). It is listed at
  // the end of the draw group's creation run, directly after SPLINE, so no
  // shipped row moves. There is no block list/palette in v1 and no
  // scale/rotation/attribute control, so no variant or option row may suggest
  // one. The glyph is `copy` — the icon set has no insert mark, and the output is
  // a reference to the block, the same as a copied definition.
  { id: 'INSERT', labelKey: 'draw.kind.insertblock', icon: 'copy', group: 'draw' },
  // BLOCK (2026-11-01) is the other half of the block pair and sits directly
  // beside INSERT: it turns the **current selection** into a new block definition
  // and replaces it with a reference placed at the picked base point. The flow is
  // selection already made → pick base point → type a new block name (the
  // terminal text step). It is not a pre-selection tool: the base pick is the
  // input, so a preselection entry would hide it. v1 has no attributes, no
  // dynamic-block options and no retain/delete choice — the selected objects move
  // into the new block — so no variant row or option caret may imply otherwise.
  // The glyph is the shared `copy` mark, like INSERT: the icon set has no
  // block-specific name, and the output is a reference to the block definition.
  { id: 'BLOCK', labelKey: 'draw.kind.blockdefine', icon: 'copy', group: 'draw' },
  // Assembly slice (Work-only): INSERT block reference, coincident mate, DELMATE.
  { id: 'INSERTCOMPONENT', labelKey: 'draw.kind.insertcomponent', icon: 'copy', group: 'draw' },
  { id: 'REPLACECOMPONENT', labelKey: 'draw.kind.replacecomponent', icon: 'copy', group: 'modify' },
  { id: 'MATE', labelKey: 'draw.kind.mate', icon: 'align', group: 'modify' },
  { id: 'DELMATE', labelKey: 'draw.kind.delmate', icon: 'erase', group: 'modify' },
  // Flip the last flippable mate's alignment (origin/face/edge parallel or
  // face/edge coincident) and re-solve; the flag persists in the mates table.
  { id: 'MATEFLIP', labelKey: 'draw.kind.mateflip', icon: 'align', group: 'modify' },
  // Single-line TEXT (ADR 0019 decision A): a point and then its text, which is
  // the command's terminal step and travels on `cad_set_tool_text`.
  { id: 'TEXT', labelKey: 'draw.kind.text', icon: 'text', group: 'draw' },
  // MTEXT (2026-10-26): the multiline counterpart of TEXT. The bare selector
  // starts the two-corner tool (first corner = insertion point, opposite corner =
  // wrap width) and the text is the same terminal `cad_set_tool_text` step. It
  // has no variant entry: rotation/attachment/line spacing/columns/background are
  // deliberately not implemented, and nothing here may imply them.
  { id: 'MTEXT', labelKey: 'draw.kind.mtext', icon: 'mtext', group: 'draw' },
  // SCALETEXT (2026-11-01) scales the glyph height of the **selected** Text/MTEXT
  // objects (and the MTEXT wrap width) by one positive factor. It is a
  // selection-based, **zero-point** command, so it is listed beside the text
  // commands it edits, directly after MTEXT; the later creation and annotation
  // rows keep their relative order. The glyph is the shared `scale` mark — the
  // operation is a scale, applied to text rather than to picked geometry.
  { id: 'SCALETEXT', labelKey: 'draw.kind.scaletext', icon: 'scale', group: 'draw' },
  // MLEADER (ADR 0019 decision F.2): two points — the arrowhead position, then
  // the landing point — and then that same terminal text step. It carries no
  // variant entry because the command has no `Options` sub-prompt (leader type /
  // content type / max points / angular constraint), and nothing here may imply
  // one.
  { id: 'MLEADER', labelKey: 'draw.kind.mleader', icon: 'mleader', group: 'draw' },
  { id: 'HATCH', labelKey: 'draw.kind.hatch', icon: 'hatch', group: 'draw' },
  // HATCHPOINT is HATCH's point-pick entry: one pick inside a closed boundary
  // (circle, full ellipse, closed polyline) and the host finds the containing
  // boundary with its nested islands. It reuses the `hatch` glyph — the icon set
  // has no separate point mark, and the fill output is the same entity — and it
  // sits directly after HATCH so no shipped row moves.
  { id: 'HATCHPOINT', labelKey: 'draw.kind.hatchpoint', icon: 'hatch', group: 'draw' },
  // BOUNDARY (AutoCAD 2026) is the other internal-point selector: it reuses
  // HATCHPOINT's discovery but creates one closed, non-associative polyline per
  // loop on the active layer. It is a canonical selector of its own (never an
  // alias of HATCH/HATCHPOINT; `BO`/`BPOLY` are deliberately not admitted) and it
  // is a capture, not a pre-selection tool. It reuses the `polyline` glyph — the
  // output is a polyline — and sits directly after HATCHPOINT so the HATCH family
  // stays contiguous. `-BOUNDARY` options are NOT IMPLEMENTED; the hint says so.
  { id: 'BOUNDARY', labelKey: 'draw.kind.boundary', icon: 'polyline', group: 'draw' },
  { id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', group: 'modify' },
  { id: 'COPY', labelKey: 'draw.kind.copy', icon: 'copy', group: 'modify' },
  // Clipboard selectors with a base point (2026-10-27), placed directly after the
  // modify `COPY` they refine so no shipped row moves. `COPYBASE`/`CUTBASE` put
  // the selection on the clipboard **with a base point**, so the following
  // `PASTECLIP` is placed relative to that point; `PASTEORIG` pastes at the
  // coordinates the clipboard came from and takes no insertion pick.
  //
  // PASTEBLOCK (2026-11-01) closes the same run: it pastes the clipboard as a
  // **new auto-named block** (`PasteBlock1`, `PasteBlock2`, …) plus one reference
  // at a picked insertion point. It is a one-point capture like `PASTECLIP`, but
  // it is its own selector: the output is a block reference, not loose geometry,
  // and the clipboard is not cleared (so it may be pasted again). All four reuse
  // the `copy` glyph — the icon set has no cut/paste/block-paste mark, and they
  // are the same clipboard family (the JOIN/AREA OBJECT precedent).
  { id: 'COPYBASE', labelKey: 'draw.kind.copybase', icon: 'copy', group: 'modify' },
  { id: 'CUTBASE', labelKey: 'draw.kind.cutbase', icon: 'copy', group: 'modify' },
  { id: 'PASTEORIG', labelKey: 'draw.kind.pasteorig', icon: 'copy', group: 'modify' },
  { id: 'PASTEBLOCK', labelKey: 'draw.kind.pasteblock', icon: 'copy', group: 'modify' },
  { id: 'TRIM', labelKey: 'draw.kind.trim', icon: 'trim', group: 'modify' },
  { id: 'EXTEND', labelKey: 'draw.kind.extend', icon: 'extend', group: 'modify' },
  // The three single-curve edits (2026-11-01) are listed directly after the
  // TRIM/EXTEND pair they belong with, so no shipped row moves.
  //
  // BREAK takes **two picks**: the first pick selects the curve *and* is the first
  // break point, the second is the other end of the span that is removed. It is
  // therefore **not** a pre-selection tool — the pick is the input. Its glyph is
  // the `trim` mark (scissors), because the operation is a trim between two
  // points; the icon set has no break-specific name.
  //
  // DIVIDE and LENGTHEN take **no point at all**: the one preselected curve is the
  // whole input, exactly like HATCH, and their settings are the existing tool
  // parameters (`divideSegments`; `lengthenMode` + `lengthenValue`) rather than a
  // second settings surface. The glyphs are borrowed: `point` for the division
  // marks DIVIDE creates, `scale` for the length change LENGTHEN makes (the icon
  // set has no divide/lengthen mark; SCALE keeps its own row below).
  //
  // BREAK accepts one LINE/ARC/CIRCLE/polyline.
  { id: 'BREAK', labelKey: 'draw.kind.break', icon: 'trim', group: 'modify' },
  { id: 'DIVIDE', labelKey: 'draw.kind.divide', icon: 'point', group: 'modify' },
  { id: 'LENGTHEN', labelKey: 'draw.kind.lengthen', icon: 'scale', group: 'modify' },
  // MEASURE (2026-12-19) is DIVIDE's **interval** sibling: DIVIDE places a fixed
  // number of equal parts, MEASURE places one POINT every typed segment length
  // along the same one selected curve. It is listed **after** the BREAK/DIVIDE/
  // LENGTHEN run so no shipped row moves. The length is an argument
  // (`MEASURE <distance>`, see `ARGUMENT_COMMANDS.MEASURE`), so the bare name is
  // the host's `measure.needs_interval` answer — the `draw.kind.measure.hint`
  // sentence says how to run it. The distance measurement keeps its own official
  // row (`DIST`) in the measure group.
  { id: 'MEASURE', labelKey: 'draw.kind.measure', icon: 'point', group: 'modify' },
  { id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', group: 'modify' },
  { id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', group: 'modify' },
  { id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', group: 'modify' },
  { id: 'OFFSET', labelKey: 'draw.kind.offset', icon: 'offset', group: 'modify' },
  { id: 'CHAMFER', labelKey: 'draw.kind.chamfer', icon: 'chamfer', group: 'modify' },
  { id: 'FILLET', labelKey: 'draw.kind.fillet', icon: 'fillet', group: 'modify' },
  // The **Polyline modes** (2026-10-27) are selectors of their own, directly
  // after the two-line pair they share a name with and never aliases of it: the
  // two-pick `CHAMFER`/`FILLET` capture is unchanged, and an alias would route a
  // polyline edit into that capture. Each takes `CommandPayload::None` — the one
  // preselected polyline is the whole input — and acts on the current selection,
  // so `SELECTION_REQUIREMENTS` (not a draw tool) decides when it can run. The
  // radius and the two chamfer distances are the existing `filletRadius` /
  // `chamferDistanceA` / `chamferDistanceB` tool parameters: no new setting row.
  //
  // Both ids are **multi-word**, exactly like `AREA OBJECT`: the host
  // canonicalises the whole trimmed line, so the space is part of one name here
  // and in the vocabulary mirror. The glyphs are the parents' own — the operation
  // is the same corner treatment, only its input differs.
  { id: 'CHAMFER POLYLINE', labelKey: 'draw.kind.chamfer_polyline', icon: 'chamfer', group: 'modify' },
  { id: 'FILLET POLYLINE', labelKey: 'draw.kind.fillet_polyline', icon: 'fillet', group: 'modify' },
  { id: 'ARRAYRECT', labelKey: 'draw.kind.arrayrect', icon: 'arrayrect', group: 'modify' },
  { id: 'ARRAYPOLAR', labelKey: 'draw.kind.arraypolar', icon: 'arraypolar', group: 'modify' },
  // ARRAYPATH (2026-11-10): the 2D path array. The typed form is
  // `ARRAYPATH <count> [ALIGN]` (see `ARGUMENT_COMMANDS.ARRAYPATH`); the current
  // selection is the input — the first selected entity is the path, the rest are
  // the items. It is its own selector, never an alias of ARRAYRECT/ARRAYPOLAR.
  { id: 'ARRAYPATH', labelKey: 'draw.kind.arraypath', icon: 'arrayrect', group: 'modify' },
  { id: 'ALIGN', labelKey: 'draw.kind.align', icon: 'align', group: 'modify' },
  { id: 'STRETCH', labelKey: 'draw.kind.stretch', icon: 'stretch', group: 'modify' },
  { id: 'ERASE', labelKey: 'draw.kind.erase', icon: 'erase', group: 'modify' },
  { id: 'EXPLODE', labelKey: 'draw.kind.explode', icon: 'explode', group: 'modify' },
  // MATCHPROP (the selection-based property painter) sits after the other
  // selection-acting modify commands. It is a **payload-free** router command, so
  // it is listed and typeable; whether it can run is decided by
  // `SELECTION_REQUIREMENTS` (it needs a source *and* at least one target), so a
  // one-object selection is refused with the sentence that says so.
  { id: 'MATCHPROP', labelKey: 'draw.kind.matchprop', icon: 'matchprop', group: 'modify' },
  // JOIN (2026-10-26) closes the modify run: welding the current selection into
  // one entity acts on that selection exactly like MATCHPROP, so it is appended
  // after it (no shipped row moves). It is a payload-free router command, and the
  // "at least two objects" rule is `SELECTION_REQUIREMENTS`' — the host refuses a
  // one-object join outright, so the button is never a live affordance that can
  // only fail. The glyph is the polyline one: the icon set has no dedicated join
  // mark yet, and the merge output is a curve either way.
  { id: 'JOIN', labelKey: 'draw.kind.join', icon: 'polyline', group: 'modify' },
  { id: 'DIST', labelKey: 'measure.kind.distance', icon: 'distance', group: 'measure' },
  { id: 'MEASUREPOLYLINE', labelKey: 'measure.kind.polyline', icon: 'polyline', group: 'measure' },
  { id: 'MEASUREANGLE', labelKey: 'measure.kind.angle', icon: 'angle', group: 'measure' },
  { id: 'PROTRACTOR', labelKey: 'measure.kind.protractor', icon: 'angle', group: 'measure' },
  { id: 'AREA', labelKey: 'measure.kind.area', icon: 'area', group: 'measure' },
  // AREA OBJECT (2026-10-27) is the selection-based area variant: it takes the
  // current selection (exactly one closed object — a circle, an ellipse or a
  // closed polyline with bulges) instead of a picked boundary, and echoes the
  // exact area under its own algorithm token (`area_object`). Sharing the `area`
  // glyph is deliberate: it is the same measurement, only its input differs.
  //
  // The id is **multi-word**, which matters for the local admission path: the
  // host canonicalises the whole trimmed line, so a space-separated selector is
  // one name there, while `splitCommandText` here reads the first word as the
  // base name (`AREA`) and the rest as a typed argument (`OBJECT`). This entry is
  // therefore the *catalogue* half only — the surface that names and suggests the
  // command; the local admission path still refuses the line because it splits on
  // the space before the vocabulary is consulted (pinned by
  // `test/area-object-layerp.test.ts` and reported, never patched into the parser
  // with a one-off exception). It is listed beside `AREA` because it is the same
  // measurement kind, and no shipped row moves.
  { id: 'AREA OBJECT', labelKey: 'measure.kind.area_object', icon: 'area', group: 'measure' },
  // MEASUREGEOM (AutoCAD 2026) is the inquiry **router** over the measurement
  // tools already listed above. The bare name needs an option (`DISTANCE`,
  // `ANGLE`, `AREA`, `POLYLINE`, `RADIUS`, `VOLUME`), which the ribbon sends as
  // the full `MEASUREGEOM <OPTION>` line; `VOLUME` is an explicit refusal (no 3D
  // solid/volume model) and must never be presented as a working measurement.
  { id: 'MEASUREGEOM', labelKey: 'measure.kind.measuregeom', icon: 'distance', group: 'measure' },
  // ID (2026-10-26) is the point-coordinate readout: one point pick, reported as
  // X/Y/Z plus the object snap that produced it. It is the fifth measurement kind
  // and is listed last there so no shipped entry moves. It reuses the `point`
  // glyph (a crosshair on a marker) because the command is "which point is this",
  // and it has no variant popover: there is no options sub-prompt.
  { id: 'ID', labelKey: 'measure.kind.id', icon: 'point', group: 'measure' },
  { id: 'DIMLINEAR', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMALIGNED', labelKey: 'draw.kind.dimaligned', icon: 'dimaligned', group: 'annotate' },
  { id: 'DIMRADIUS', labelKey: 'draw.kind.dimradius', icon: 'dimradius', group: 'annotate' },
  { id: 'DIMDIAMETER', labelKey: 'draw.kind.dimdiameter', icon: 'dimdiameter', group: 'annotate' },
  { id: 'DIMCENTER', labelKey: 'draw.kind.dimcenter', icon: 'dimcenter', group: 'annotate' },
  { id: 'DIMANGULAR', labelKey: 'draw.kind.dimangular', icon: 'dimangular', group: 'annotate' },
  { id: 'DIMORDINATE', labelKey: 'draw.kind.dimordinate', icon: 'dimordinate', group: 'annotate' },
  // Baseline/continue dimensions (ADR 0017 decision C, P5f): both pick an
  // existing linear dimension first, then accept any number of points and commit
  // with Enter — never a fixed three-point capture like the linear pair.
  { id: 'DIMBASELINE', labelKey: 'draw.kind.dimbaseline', icon: 'dimbaseline', group: 'annotate' },
  { id: 'DIMCONTINUE', labelKey: 'draw.kind.dimcontinue', icon: 'dimcontinue', group: 'annotate' },
  // The text and rotated/spaced dimension commands (2026-11-07) close the run.
  { id: 'DIMROTATED', labelKey: 'draw.kind.dimrotated', icon: 'dimrotated', group: 'annotate' },
  { id: 'DIMSPACE', labelKey: 'draw.kind.dimspace', icon: 'dimspace', group: 'annotate' },
  // The 2026-11-07 dimension-editing batch. These are command-line forms first
  // (the host owns the grammar and every refusal): DIMSTYLE/-DIMSTYLE report the
  // style table, DIMTEDIT/DIMEDIT/DIMOVERRIDE edit selected dimensions, and
  // DIMREGEN (rebuild associated dimensions) / DIMDISASSOCIATE (clear selected
  // association records) are real writes since R59.
  // QDIM is selection-based; DIMJOGLINE/DIMBREAK are catalogued capability
  // refusals so a typed or clicked attempt names the missing domain field.
  { id: 'DIMSTYLE', labelKey: 'draw.kind.dimstyle', icon: 'properties', group: 'annotate' },
  { id: '-DIMSTYLE', labelKey: 'draw.kind.dimstyle_alias', icon: 'terminal', group: 'annotate' },
  { id: 'DIMTEDIT', labelKey: 'draw.kind.dimtedit', icon: 'pencil', group: 'annotate' },
  { id: 'DIMEDIT', labelKey: 'draw.kind.dimedit', icon: 'pencil', group: 'annotate' },
  { id: 'DIMOVERRIDE', labelKey: 'draw.kind.dimoverride', icon: 'properties', group: 'annotate' },
  { id: 'DIMREGEN', labelKey: 'draw.kind.dimregen', icon: 'rotate', group: 'annotate' },
  { id: 'DIMDISASSOCIATE', labelKey: 'draw.kind.dimdisassociate', icon: 'reference', group: 'annotate' },
  { id: 'QDIM', labelKey: 'draw.kind.qdim', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMJOGLINE', labelKey: 'draw.kind.dimjogline', icon: 'dimlinear', group: 'annotate' },
  { id: 'DIMBREAK', labelKey: 'draw.kind.dimbreak', icon: 'trim', group: 'annotate' },
  // The 2026-11-07 annotation/group batch. The group commands write the
  // document's persisted `tables/groups.json`; QLEADER/LEADER create a
  // MULTILEADER; TEXTFIT and the hatch/xdata commands read the selection.
  // `-GROUP` is the host alias spelling.
  { id: 'GROUP', labelKey: 'draw.kind.group', icon: 'properties', group: 'annotate' },
  { id: '-GROUP', labelKey: 'draw.kind.group_alias', icon: 'terminal', group: 'annotate' },
  { id: 'UNGROUP', labelKey: 'draw.kind.ungroup', icon: 'explode', group: 'annotate' },
  { id: 'GROUPEDIT', labelKey: 'draw.kind.groupedit', icon: 'pencil', group: 'annotate' },
  { id: 'QLEADER', labelKey: 'draw.kind.qleader', icon: 'pencil', group: 'annotate' },
  { id: 'LEADER', labelKey: 'draw.kind.leader', icon: 'reference', group: 'annotate' },
  { id: 'TEXTFIT', labelKey: 'draw.kind.textfit', icon: 'pencil', group: 'annotate' },
  { id: 'HATCHSETBOUNDARY', labelKey: 'draw.kind.hatchsetboundary', icon: 'properties', group: 'annotate' },
  { id: 'HATCHSETORIGIN', labelKey: 'draw.kind.hatchsetorigin', icon: 'reference', group: 'annotate' },
  { id: 'XDLIST', labelKey: 'draw.kind.xdlist', icon: 'properties', group: 'annotate' },
  { id: 'TORIENT', labelKey: 'draw.kind.torient', icon: 'rotate', group: 'annotate' },
  { id: 'TCASE', labelKey: 'draw.kind.tcase', icon: 'pencil', group: 'annotate' },
  { id: 'TXT2MTXT', labelKey: 'draw.kind.txt2mtxt', icon: 'copy', group: 'annotate' },
  // The 2026-11-07 2D text batch. The five argument-taking entries are
  // command-line first: clicking one inserts the bare name and the user types the
  // argument (`JUSTIFYTEXT LEFT TOP`, `TSCALE 2`, `TEXTALIGN LEFT`,
  // `TCOUNT 1 1 A -`, `TCIRCLE CIRCLE`); the host refuses a bare argument form by
  // name. TEXTMASK/TEXTUNMASK take no argument and are selection-based.
  { id: 'JUSTIFYTEXT', labelKey: 'draw.kind.justifytext', icon: 'pencil', group: 'annotate' },
  { id: 'TSCALE', labelKey: 'draw.kind.tscale', icon: 'scale', group: 'annotate' },
  // The new entries must not reuse the dedicated `text`/`mtext`/`hatch` glyphs:
  // those names belong to exactly one catalogued command each (the chrome glyph
  // contracts assert it). `align` reads as the shared edge, `pencil` as an edit,
  // `eyeOff`/`eye` as mask/unmask.
  { id: 'TEXTALIGN', labelKey: 'draw.kind.textalign', icon: 'align', group: 'annotate' },
  { id: 'TCOUNT', labelKey: 'draw.kind.tcount', icon: 'pencil', group: 'annotate' },
  { id: 'TCIRCLE', labelKey: 'draw.kind.tcircle', icon: 'circle', group: 'annotate' },
  { id: 'TEXTMASK', labelKey: 'draw.kind.textmask', icon: 'eyeOff', group: 'annotate' },
  { id: 'TEXTUNMASK', labelKey: 'draw.kind.textunmask', icon: 'eye', group: 'annotate' },
  // The two aliases are real advertised names (host `COMMAND_ALIASES`), not
  // second commands: MTEDIT starts the existing TEXTEDIT pick tool and `-MTEXT`
  // starts the existing two-corner MTEXT tool.
  { id: 'MTEDIT', labelKey: 'draw.kind.mtedit', icon: 'pencil', group: 'annotate' },
  { id: '-MTEXT', labelKey: 'draw.kind.mtext', icon: 'copy', group: 'annotate' },
  { id: 'LAYER', labelKey: 'layers.panel', icon: 'layers', group: 'annotate' },
  // Layer isolate / unisolate (2026-10-26). Unlike `LAYER` they are **router**
  // commands (`LAYISO`/`LAYUNISO`), not chrome-local selectors, so they are
  // admitted by the host vocabulary alone. Their glyphs are the layers palette's
  // own visibility pair — isolating hides the other layers (dimmed eye),
  // unisolating shows them again (plain eye) — because the operation is a
  // visibility change, not a palette toggle.
  { id: 'LAYISO', labelKey: 'layers.isolate', icon: 'eyeOff', group: 'annotate' },
  { id: 'LAYUNISO', labelKey: 'layers.unisolate', icon: 'eye', group: 'annotate' },
  // Layer off / on (2026-10-26) close the layer run. `LAYOFF` turns **off** every
  // layer the current selection sits on (the current layer excepted), and `LAYON`
  // is the router's restore selector: it turns every layer back on and takes no
  // selection. Both are **router** commands like the isolate pair — never
  // chrome-local selectors — so the host vocabulary alone admits them. They reuse
  // the same visibility glyph pair for the same reason: turning layers off hides
  // geometry (dimmed eye) and restoring shows it again (plain eye), which is a
  // visibility change, not a palette toggle.
  { id: 'LAYOFF', labelKey: 'draw.kind.layoff', icon: 'eyeOff', group: 'annotate' },
  { id: 'LAYON', labelKey: 'draw.kind.layon', icon: 'eye', group: 'annotate' },
  // LAYERP (2026-10-27) is **no longer an alias of the restore command**: it
  // restores the *previous* layer-override state and names itself (`layers.previous`),
  // so it is a selector in its own right at the same layer run's end. `LAYUNISO`
  // and `LAYON` keep meaning "clear every override"; this one does not, which is
  // why it never borrows `layers.restore` or `draw.kind.layon` as its label.
  { id: 'LAYERP', labelKey: 'layers.previous', icon: 'eye', group: 'annotate' },
  // The AutoCAD 2026 layer-selection run (LAYCUR/LAYMCUR/LAYFRZ/LAYTHW/
  // LAYLCK/LAYULK/SETBYLAYER) is **pre-selection based** in this build: the
  // fixed capture machine cannot ask "Select objects", so the current session
  // selection is the input, exactly like MATCHPROP/LAYISO. All are Work-only
  // router commands in the layers palette's run; their effects are layer state,
  // so they reuse the layer glyphs and are dropped with the palette on a
  // palette-less carrier (`PALETTE_COMMANDS`). `SETBYLAYER` is included here as
  // the layer-property reset it is, not as a general Modify button.
  { id: 'LAYCUR', labelKey: 'draw.kind.laycur', icon: 'layers', group: 'annotate' },
  { id: 'LAYMCUR', labelKey: 'draw.kind.laymcur', icon: 'layers', group: 'annotate' },
  { id: 'LAYFRZ', labelKey: 'draw.kind.layfrz', icon: 'eyeOff', group: 'annotate' },
  { id: 'LAYTHW', labelKey: 'draw.kind.laythw', icon: 'eye', group: 'annotate' },
  { id: 'LAYLCK', labelKey: 'draw.kind.laylck', icon: 'layers', group: 'annotate' },
  { id: 'LAYULK', labelKey: 'draw.kind.layulk', icon: 'layers', group: 'annotate' },
  { id: 'SETBYLAYER', labelKey: 'draw.kind.setbylayer', icon: 'layers', group: 'annotate' },
  // The 2026-11-07 layer batch. LAYMCH/LAYMRG/LAYDEL are pre-selection based;
  // LAYERSTATE, LTSCALE and LAYWALK take typed arguments, so their catalogue rows
  // are the command-line affordance (no variant popover). The `-` spellings are
  // aliases of the same commands and therefore get no row of their own.
  { id: 'LAYMCH', labelKey: 'draw.kind.laymch', icon: 'layers', group: 'annotate' },
  { id: 'LAYMRG', labelKey: 'draw.kind.laymrg', icon: 'layers', group: 'annotate' },
  { id: 'LAYDEL', labelKey: 'draw.kind.laydel', icon: 'erase', group: 'annotate' },
  { id: 'LAYERSTATE', labelKey: 'draw.kind.layerstate', icon: 'layers', group: 'annotate' },
  { id: 'LAYERPMODE', labelKey: 'draw.kind.layerpmode', icon: 'layers', group: 'annotate' },
  { id: 'LTSCALE', labelKey: 'draw.kind.ltscale', icon: 'layers', group: 'annotate' },
  { id: 'LAYWALK', labelKey: 'draw.kind.laywalk', icon: 'eye', group: 'annotate' },
  // FONTS opens the read-only Font Manager (`cad_fonts`). It is a chrome-local
  // selector like LAYER/PROPERTIES, so the command line and the ribbon open the
  // panel without the router ever seeing the word. It closes the annotation run
  // (typefaces are an annotation property) without moving the layer run above it.
  { id: 'FONTS', labelKey: 'resources.fonts', icon: 'font', group: 'annotate' },
  { id: 'PROPERTIES', labelKey: 'properties.panel', icon: 'properties', group: 'annotate' },
  { id: 'SELECTALL', labelKey: 'selection.all', icon: 'selectAll', group: 'annotate' },
  { id: 'ZOOMIN', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', group: 'view' },
  { id: 'ZOOMOUT', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', group: 'view' },
  { id: 'PAN', labelKey: 'toolbar.pan', icon: 'pan', group: 'view' },
  // RESETVIEW is a payload-free router command (`CommandId::ResetView`) that
  // restores the drawing's saved view; it has no capability gate and no
  // document-scoped precondition of its own.
  { id: 'RESETVIEW', labelKey: 'view.reset', icon: 'view', group: 'view' },
  { id: 'ORBIT', labelKey: 'view.orbit_label', icon: 'orbit', group: 'view' },
  // 3D view selectors: both are payload-free router commands (typing them in the
  // command line already works), and both need an open drawing — the ribbon
  // disables them on the start page. `STANDARDVIEW` is deliberately **absent**:
  // it carries a payload and travels on `cad_standard_view`, never on
  // `cad_command`, so it is not a name this catalog may offer for typing.
  { id: 'SWITCH2D3D', labelKey: 'ribbon.command.view_switch2d3d', icon: 'view', group: 'view' },
  { id: 'PROJECTION', labelKey: 'view.projection', icon: 'axes', group: 'view' },
  // Navigation chrome: these are real host setting selectors now (NAVBAR/
  // NAVVCUBE toggles, and the three ViewCube sysvars). They need no document —
  // they write the user's preference — so they are not document-scoped.
  { id: 'NAVBAR', labelKey: 'draw.kind.navbar', icon: 'view', group: 'view' },
  { id: 'NAVVCUBE', labelKey: 'draw.kind.navvcube', icon: 'view', group: 'view' },
  { id: 'NAVVCUBEDISPLAY', labelKey: 'draw.kind.navvcubedisplay', icon: 'settings', group: 'view' },
  { id: 'DISPLAYVIEWCUBEIN2D', labelKey: 'draw.kind.displayviewcubein2d', icon: 'settings', group: 'view' },
  { id: 'DISPLAYVIEWCUBEIN3D', labelKey: 'draw.kind.displayviewcubein3d', icon: 'settings', group: 'view' },
  { id: 'GRID', labelKey: 'overlay.grid', icon: 'grid', group: 'view' },
  { id: 'SNAP', labelKey: 'status.toggle.snap', icon: 'snap', group: 'view' },
  { id: 'ORTHO', labelKey: 'status.toggle.ortho', icon: 'angle', group: 'view' },
  { id: 'OSNAP', labelKey: 'status.toggle.osnap', icon: 'snap', group: 'view' },
  // POINT display style sysvars (2026-10-26). They are **command-line settings**
  // like `SNAPUNIT`, not buttons: typing `PDMODE 3` / `PDSIZE 2.5` on the command
  // line is the whole affordance, so neither gets a ribbon item — the
  // `SNAPUNIT` precedent, which also has no ribbon button. They are listed at
  // the end of the drafting-aid run (after `OSNAP`) because no shipped row may
  // move, and they reuse the `point` glyph: the setting is how POINTs are drawn.
  // Both change the open drawing's in-memory display style only; nothing here
  // may imply undo or that the exporter writes the values.
  { id: 'PDMODE', labelKey: 'point.display.mode', icon: 'point', group: 'view' },
  { id: 'PDSIZE', labelKey: 'point.display.size', icon: 'point', group: 'view' },
  // ABOUT (AutoCAD 2026) is a chrome-local selector, not a router command: typing
  // it opens the same host-owned About dialog the File tab's About action opens.
  // It is appended at the very end so no shipped row moves; the `app` glyph is
  // the ribbon entry's own mark for the same dialog.
  { id: 'ABOUT', labelKey: 'file.about', icon: 'app', group: 'file' },
  // CLEANSCREENON (AutoCAD 2026) is a chrome-local selector too: typing it sets
  // the same clean-screen state the File tab's toggle flips (it sets, never
  // toggles), sending nothing to the router. Appended last so no shipped row
  // moves; it reuses the `cleanScreen` glyph of the toggle it shares state with.
  { id: 'CLEANSCREENON', labelKey: 'status.clean_screen_on', icon: 'cleanScreen', group: 'view' },
  // CLEANSCREENOFF (AutoCAD 2026) is the leaving half of the same pair: typing it
  // clears the state CLEANSCREENON set and the File tab's toggle flips (it sets,
  // never toggles), sending nothing to the router. Appended last so no shipped
  // row moves; it reuses the `cleanScreen` glyph and the same shared state.
  { id: 'CLEANSCREENOFF', labelKey: 'status.clean_screen_off', icon: 'cleanScreen', group: 'view' },
  // PROPERTIESCLOSE (AutoCAD 2026) closes the properties window the palette's own
  // close button closes, sending nothing to the router. It is appended last so no
  // shipped row moves, and it reuses the `close` glyph and the `properties.close`
  // label the window's own close control already uses.
  { id: 'PROPERTIESCLOSE', labelKey: 'properties.close', icon: 'close', group: 'annotate' },
  // LAYERCLOSE (AutoCAD 2026) is the layers palette's own close word: typing it
  // closes the same palette the palette's close control closes, sending nothing
  // to the router. Appended last so no shipped row moves, and it reuses the
  // `close` glyph and the `layers.close` label that window already uses.
  { id: 'LAYERCLOSE', labelKey: 'layers.close', icon: 'close', group: 'annotate' },
  // The paper annotation placements (BALLOON / DATUMFEATURE / GEOMTOL) are typed
  // command lines, never capture tools: the coordinates and item/letter/text are
  // the whole input. Appended last so no shipped row moves.
  { id: 'BALLOON', labelKey: 'draw.kind.balloon', icon: 'circle', group: 'annotate' },
  // BALLOONSTACK is the stacked-balloon form of BALLOON: one typed line places
  // several item bullets along a direction with optional per-item leaders.
  // Appended right after BALLOON so no other shipped row moves.
  { id: 'BALLOONSTACK', labelKey: 'draw.kind.balloonstack', icon: 'circle', group: 'annotate' },
  { id: 'DATUMFEATURE', labelKey: 'draw.kind.datumfeature', icon: 'axes', group: 'annotate' },
  { id: 'GEOMTOL', labelKey: 'draw.kind.geomtol', icon: 'check', group: 'annotate' },
  // SURFACEFINISH / HOLECALLOUT are further typed paper annotations: one text
  // plus a short underline tick, and one text plus a short (or explicit
  // leader-target) leader line. Appended last so no shipped row moves.
  { id: 'SURFACEFINISH', labelKey: 'draw.kind.surfacefinish', icon: 'check', group: 'annotate' },
  { id: 'HOLECALLOUT', labelKey: 'draw.kind.holecallout', icon: 'pencil', group: 'annotate' },
]);
