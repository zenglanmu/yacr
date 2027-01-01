// The status wire types every reader shares (no validation lives here).

/** The `invoke` callable the shell threads in (Tauri IPC, or a test double). */
export type Invoke = (command: string, args?: Record<string, unknown>) => Promise<unknown>;

/** A world (drawing) point: exactly three finite numbers, `[x, y, z]`. */
export type WorldPoint = readonly [number, number, number];

/**
 * The session's **in-process** clipboard (`cad_status.clipboard`), additive.
 *
 * `length` is the real number of entities the session currently holds (`0` =
 * nothing to paste). It is never the OS clipboard and never an estimate: the
 * drawing-area shortcut menu disables the three paste rows only when the host
 * publishes this block with `length === 0`. An older host (or a carrier with no
 * session) omits the block, which reads as "not published" and leaves paste to
 * the host's own accept/refuse answer.
 */
export interface CadClipboard {
  readonly length: number;
}

/**
 * One saved named layer state in the additive `cad_status.layerStates` block.
 *
 * It is the session store's summary, in save order: the stored name,
 * description, how many layer rows the snapshot captured, and the stored
 * restore mask. `restoreMask` is optional on the wire for an older host; a
 * live session publishes it. The block carries no current-state name because
 * the store does not track one.
 */
export interface CadLayerStateStatus {
  /** Stored name, trimmed (the store never retains an empty name). */
  readonly name: string;
  /** Stored description; empty is the documented default. */
  readonly description?: string;
  /** How many layer attribute rows the snapshot captured. */
  readonly layerCount: number;
  /** Stored `91` restore-property mask; absent on an older host. */
  readonly restoreMask?: number;
}

/**
 * The session's saved named layer states (`cad_status.layerStates`).
 *
 * Additive optional block: a live session always publishes it (an empty store
 * is a real `states: []` with the store's capacity); a carrier with no session
 * omits it, which reads as "not published".
 */
export interface CadLayerStates {
  /** Snapshots in save order (oldest first). */
  readonly states: readonly CadLayerStateStatus[];
  /** The maximum number of snapshots the store retains. */
  readonly capacity: number;
}

/** The camera block of the status (`{center, scale}`). */
export interface CadCamera {
  /** World point at the centre of the viewport. */
  readonly center: readonly [number, number];
  /** World units per logical pixel (strictly positive). */
  readonly scale: number;
}

/**
 * The authoritative 3D/2D view orientation (`cad_status.view`), used by the
 * ViewCube. Every value is the host camera's own state, never a UI guess: a
 * host that cannot report a finite basis sends `null` and the cube refuses to
 * rotate rather than fabricating an orientation. It rides the volatile event,
 * so it must not re-render the shell tree.
 */
export interface CadViewOrientation {
  /** `"2d"` or `"3d"` — the host's real view mode. */
  readonly mode: '2d' | '3d';
  /** `"orthographic"` or `"perspective"`. */
  readonly projection: 'orthographic' | 'perspective';
  readonly eye: WorldPoint;
  readonly target: WorldPoint;
  readonly up: WorldPoint;
}

/**
 * The active user coordinate system (`cad_status.ucs`), projected from the host
 * session for the live UCS icon overlay. Additive: an older host omits the
 * whole block, which reads as "no UCS icon". Axes are unit world vectors and
 * `origin` is the world origin of the active plane.
 */
export interface CadUcs {
  readonly name: string;
  readonly origin: WorldPoint;
  readonly xAxis: WorldPoint;
  readonly yAxis: WorldPoint;
  readonly zAxis: WorldPoint;
  readonly iconVisible: boolean;
  /**
   * `WORKPLANESHOW` session flag: whether the UI draws the work-plane grid
   * overlay projected from this same plane and the live camera. Optional for
   * an older host, which reads as hidden.
   */
  readonly workPlaneVisible?: boolean;
}

/** One durable runtime command alias (`cad_status.runtimeAliases[]`). */
export interface CadRuntimeAlias {
  readonly alias: string;
  readonly command: string;
}

/**
 * The session selection-cycling block (`cad_status.selectionCycling`).
 *
 * `value` is the stored `SELECTIONCYCLING` system variable, verbatim:
 * `0` = display options off, `1` = a badge and a candidate list box when
 * hovering overlapping objects, `2` = badge plus the floating candidate dialog
 * (drawn from the real `candidateRows`), and a negative value = off but the
 * setting is stored (Ctrl+W's toggle). `enabled` is `value > 0`.
 *
 * `candidates`/`index` come from the host's **real** multi-candidate pick:
 * `candidates` is the overlap-stack size at the live cursor (`0` = none/off,
 * `1` = a single object), and `index` is the zero-based candidate `Shift+Space`
 * last selected, or `null` when no cycling step is live (including after the
 * cursor leaves the pickbox, a click, `Esc`, or a capture). Nothing here is a
 * mirrored or invented count.
 *
 * `candidateRows` (additive, omitted when the stack is empty or cannot be
 * projected faithfully) carries the real labels of that same stack in pick
 * order — one row per candidate, so `candidateRows.length === candidates` when
 * present. An older host omits it and the list box simply renders no rows.
 */
export interface CadSelectionCycling {
  /** The raw `SELECTIONCYCLING` value (`-2..=2`). */
  readonly value: number;
  /** Whether the display options are on (`value > 0`). */
  readonly enabled: boolean;
  /** The real overlap-stack size at the live cursor (`0` = none). */
  readonly candidates: number;
  /** The selected candidate's zero-based index, or `null` when no step is live. */
  readonly index: number | null;
  /** Real labels of the same stack, in pick order; omitted when empty. */
  readonly candidateRows?: readonly CadSelectionCycleCandidate[];
}

/** One real row of the selection-cycling candidate list. */
export interface CadSelectionCycleCandidate {
  /** Zero-based position in the candidate stack (`0` is the click top hit). */
  readonly index: number;
  /** Stored entity type key (`AcDbLine`, …). */
  readonly kind: string;
  /** Effective layer name. */
  readonly layer: string;
  /** Stored source handle; absent when the entity carries none. */
  readonly handle?: string;
  /** Instance path for a block-instance member; absent for a top-level ref. */
  readonly instance?: string;
  /** Sub-element key; absent for a whole entity. */
  readonly subElement?: string;
}

/** One saved session-scoped named UCS (`cad_status.ucsNamed[]`). */
export interface CadNamedUcs {
  readonly name: string;
  readonly origin: WorldPoint;
  readonly xAxis: WorldPoint;
  readonly yAxis: WorldPoint;
  readonly zAxis: WorldPoint;
}

/**
 * The active 2D plan view's cut plane (`cad_status.viewRange`), or absent when
 * no cut is set. `cut` is the host's world elevation; this is view state, never
 * document geometry.
 */
export interface CadViewRange {
  readonly top: number;
  readonly cut: number;
  readonly bottom: number;
  readonly depth: number;
  readonly crop?: CadViewCrop | null;
}

/** The plan view's rectangular crop in world XY. */
export interface CadViewCrop {
  readonly minX: number;
  readonly minY: number;
  readonly maxX: number;
  readonly maxY: number;
}

/**
 * The two modelled FIND dialog switches (`cad_status.findOptions`), projected
 * from the session's `FINDMATCH` and `FINDINCLUDE` flags. Optional: omitted
 * without a document or on an older host, which disables the switches instead
 * of guessing their state.
 */
export interface CadFindOptions {
  /** Whether `FIND`/`-FIND` compares case-sensitively (`FINDMATCH`). */
  readonly matchCase: boolean;
  /** Whether `FIND`/`-FIND` searches block definitions and loaded xref blocks (`FINDINCLUDE`). */
  readonly includeBlocks: boolean;
}

/** The closed set of editing-control machine keys a selection row may carry. */
export type CadSelectionRowKind = 'text' | 'number' | 'enum' | 'bool';

/** One property row: a value plus its stable machine key and read-side metadata. */
export interface CadSelectionRow {
  readonly key: string;
  /** Shared value, or `null` when the values differ across the selection. */
  readonly value: string | null;
  /** Stable panel group machine key (`entity`, `geometry`, `text`, `display`). */
  readonly group: string;
  /** Whether the values differ across the selection (`value` is `null`). */
  readonly mixed: boolean;
  /** Whether a future write path can change the value for every selected ref. */
  readonly editable: boolean;
  readonly kind: CadSelectionRowKind;
  /** Real named-table values for an `enum` row (sorted, capped by the app). */
  readonly options: readonly string[];
}

/** The `selection` block: always present, always a real selection. */
export interface CadSelection {
  readonly count: number;
  /** Whether nothing is selected (`count === 0`). */
  readonly empty: boolean;
  readonly rows: readonly CadSelectionRow[];
  /** Machine keys of the mixed rows; empty for any single selection. */
  readonly mixedKeys: readonly string[];
  /** The round-trippable current text of a single selected text entity, or `null`. */
  readonly text: string | null;
  /** Wire name: `text_multiline` (see the module header). */
  readonly text_multiline: boolean;
}

/** The typed tool-parameter block (`tool.params`), keyed by machine key. */
export type CadToolParams = Readonly<Record<string, unknown>>;

/**
 * The session-scoped **Flag** tool parameters (`cad_status.toolParameters`),
 * projected by the host from its session parameter store.
 *
 * A live session publishes every retained flag (the documented default before
 * any write); a no-session/older-host status omits the whole block. The keys
 * are the host's machine keys (`cad_app::ToolParameter::key`), and an absent
 * key is a host with an older flag set — tolerated, never guessed. Numeric
 * parameters stay on `tool.params` while their capture is active. The one
 * command-scoped consumer today is INTERFERE's `interfereCreate` switch, which
 * has no capture to attach to `tool.params`.
 */
export interface CadToolParameters {
  /** ALIGN's scale flag (`AlignScale`, default `false`). */
  readonly alignScale?: boolean;
  /** ARRAYPOLAR's rotate-items flag (`ArrayRotateItems`, default `false`). */
  readonly arrayRotateItems?: boolean;
  /** HATCH's `HPDOUBLE` flag (`HatchDouble`, default `false`). */
  readonly hatchDouble?: boolean;
  /** BREAK's `F` first-point flag (`BreakFirstPoint`, default `false`). */
  readonly breakFirstPoint?: boolean;
  /** DIVIDE's block option (`DivideUseBlock`, default `false`). */
  readonly divideUseBlock?: boolean;
  /** DIVIDE's block-align option (`DivideAlignBlock`, default `false`). */
  readonly divideAlignBlock?: boolean;
  /** INTERFERE's create-solids flag (`InterfereCreate`, default `false`). */
  readonly interfereCreate?: boolean;
}

/**
 * The creation-time boundary options of a live HATCH *Pick points* capture
 * (`cad_status.tool.hatchPick`).
 *
 * Present only while `tool.key === 'draw.hatchpick'`. `boundarySet` is the
 * distinct count of the boundary-set entities, or `null` for the whole-drawing
 * discovery default; `removed`/`added` are the distinct counts of the Remove /
 * Add lists. The host projects these from the real selection the option
 * selectors consumed — never from a UI-side guess.
 */
export interface CadHatchPickSummary {
  readonly boundarySet: number | null;
  readonly removed: number;
  readonly added: number;
}

/**
 * The live SLICE cutting-plane option a host projects (`tool.slicePlane`):
 * `xy`, `yz`, `zx`, `zaxis`, `view`, `object` or `surface`. Absent while the
 * default `3points` capture (or any other tool) is active, so an absent field
 * never claims an option was chosen.
 */
export type CadSlicePlane = 'xy' | 'yz' | 'zx' | 'zaxis' | 'view' | 'object' | 'surface';

/** The active interactive tool, projected from the host's real capture state. */
export interface CadTool {
  /** Stable machine key (`"draw.line"`, `"measure.distance"`, …). */
  readonly key: string;
  /** Points captured so far (the real count from the preview). */
  readonly points: number;
  /** Whether the tool can be confirmed right now. */
  readonly ready: boolean;
  /** Additive: the real open-endedness (PLINE/SPLINE), absent on an older host. */
  readonly openEnded?: boolean;
  /** Wire name: `awaiting_text`; absent on an older host means "no text step". */
  readonly awaiting_text?: boolean;
  /** Wire name: `text_prefill`; the TEXTEDIT prefill, or `null`. */
  readonly text_prefill?: string | null;
  /** Typed tool parameters; `null` fields for a tool that has no such parameter. */
  readonly params?: CadToolParams;
  /** Hatch *Pick points* boundary-option summary; absent for every other tool. */
  readonly hatchPick?: CadHatchPickSummary;
  /** The non-default SLICE cutting-plane option; absent for the default `3points`. */
  readonly slicePlane?: CadSlicePlane;
}

/** Typed measurement echo carried by a `result` command-log entry. */
export interface CadMeasurementEcho {
  readonly algorithm: string;
  readonly value: number;
  readonly unit: string | null;
  readonly precision: string | null;
  readonly points: readonly WorldPoint[];
}

/** One entry of the command-window echo; it carries no message/text field. */
export interface CadCommandLogEntry {
  readonly sequence: number;
  readonly kind: 'command' | 'result' | 'error';
  readonly command: string | null;
  readonly code: string | null;
  readonly measurement: CadMeasurementEcho | null;
}

/**
 * The closed set of values a plugin `Editor` prompt can ask for
 * (`cad_status.pendingPrompt.kind`, serialized lowercase by the host).
 */
export type CadPendingPromptKind =
  | 'point'
  | 'entity'
  | 'selection'
  | 'string'
  | 'double'
  | 'integer'
  | 'keyword';

/**
 * The pending plugin `Editor` prompt (`cad_status.pendingPrompt`).
 *
 * A prompt is **answer data**, not a command: while one is pending the user's
 * typed line completes it (`cad_set_tool_text`), Enter is `CONFIRM` and Escape
 * is `CANCEL`. `message` is the sentence the shell shows (the plugin's own, or
 * the host's default for the kind), `keywords` the accepted options in the
 * caller's spelling, and `error` the last invalid-input sentence while the
 * prompt stays pending (re-prompt semantics).
 *
 * `keywords`/`error` are never interpreted here — the host matches the answer,
 * so this type carries them verbatim.
 */
export interface CadPendingPrompt {
  readonly kind: CadPendingPromptKind;
  readonly message: string;
  readonly keywords: readonly string[];
  readonly error: string | null;
}

/** The open modal popup of the host (`{ kind, label, modal }`). */
export interface CadPopup {
  /** Stable popup kind key (`"about"`, `"textEdit"` or `"options"`). */
  readonly kind: string;
  /** Frozen legacy wire label; addresses no window (the popup is in-DOM). */
  readonly label: string;
  /** Whether the host holds the modal input gate for this popup. */
  readonly modal: boolean;
}

/**
 * The active 2D viewport's visible extent (`currentProperties.viewExtent`).
 *
 * The centre is the authoritative camera target (including its real world Z),
 * and `height`/`width` are the viewport's logical pixel size times the camera's
 * world-units-per-pixel. Absent for a 3D view, without a document, or on an
 * older host — never a fabricated extent.
 */
export interface CadViewExtent {
  readonly centerX: number;
  readonly centerY: number;
  readonly centerZ: number;
  readonly height: number;
  readonly width: number;
}

/**
 * The current-property values that new objects inherit while nothing is
 * selected (`cad_status.currentProperties`): the session COLOR/CELTYPE/
 * CELWEIGHT/CETRANSPARENCY/TEXTSTYLE tokens, the session TEXTSIZE height, the
 * drawing's real text-style table rows and the drawing header's `$LTSCALE`.
 * The block is absent without a document or on an older host.
 */
export interface CadCurrentProperties {
  /** `0` = ByBlock, `1..=255` = ACI palette, `256` = ByLayer. */
  readonly colorAci: number;
  /** The session CELTYPE token (`ByLayer`, `ByBlock`, or a linetype name). */
  readonly linetype?: string;
  /** Every linetype value the host accepts for CELTYPE (symbols + table). */
  readonly linetypeOptions?: readonly string[];
  /** The session CELWEIGHT token (symbol or canonical millimetre string). */
  readonly lineweight?: string;
  /** Every lineweight value the host accepts for CELWEIGHT. */
  readonly lineweightOptions?: readonly string[];
  /** The session CETRANSPARENCY token (`ByLayer`, `ByBlock`, or `0..=90`). */
  readonly transparency?: string;
  /** Every transparency value the host accepts for CETRANSPARENCY. */
  readonly transparencyOptions?: readonly string[];
  /**
   * The drawing-global linetype scale (`$LTSCALE`), always finite and positive.
   * Optional for an older host that omits the field.
   */
  readonly linetypeScale?: number;
  /**
   * The session `TEXTSTYLE` token: the text style new text objects resolve
   * (`Standard` until set). Optional for an older host that omits the field.
   */
  readonly textStyle?: string;
  /**
   * Every real text-style table row name in the open drawing (no symbolic
   * entries and no fabricated default). Optional for an older host.
   */
  readonly textStyleOptions?: readonly string[];
  /**
   * The session `TEXTSIZE` text height (`ToolParameter::TextHeight`), finite
   * and strictly positive. Optional: absent on an older host or when the
   * parameter does not hold a positive number.
   */
  readonly textHeight?: number;
  /**
   * The active 2D viewport's visible extent (AutoCAD's no-selection View
   * group). Optional: absent for a 3D view, without a document, or on an older
   * host; when present every field is a real host projection.
   */
  readonly viewExtent?: CadViewExtent;
}

/**
 * One document weldment profile (`cad_status.weldProfiles[]`), read from the
 * document catalog. `kind` is `tube` for a square tube (`width == height ==
 * size`, `wall` present) and `rect` for a solid rectangle (`wall` absent).
 */
export interface CadWeldProfileStatus {
  /** The stored catalog name. */
  readonly name: string;
  /** `rect` | `tube`. */
  readonly kind: 'rect' | 'tube';
  /** Stored width (the side length for a tube). */
  readonly width: number;
  /** Stored height (the side length for a tube). */
  readonly height: number;
  /** Wall thickness for a tube; absent (or `null`) for a solid rectangle. */
  readonly wall?: number | null;
}
