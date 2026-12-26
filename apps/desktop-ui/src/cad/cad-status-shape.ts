// The status snapshot and the tolerant readers the chrome calls.
import type { CadImportProgress, CadOpenProgress, CadOpenSummary } from './open-progress.ts';
import type { CadSceneLoad } from './scene-load.ts';
import type { CadMake2DProgress } from './make2d-progress.ts';
import type { CadPointCloudAttachProgress } from './pointcloud-progress.ts';
import type { CadRecoveryProgress } from './recovery-progress.ts';
import type { FontsAnswer } from '../fonts/fonts.ts';
import type { CadNavigationSettings } from './navigation.ts';
import { parseCadUnits } from './units-format.ts';
import type {
  CadCamera,
  CadCommandLogEntry,
  CadCurrentProperties,
  CadFindOptions,
  CadPendingPrompt,
  CadPopup,
  CadSelection,
  CadSelectionCycleCandidate,
  CadTool,
  CadNamedUcs,
  CadRuntimeAlias,
  CadSelectionCycling,
  CadUcs,
  CadViewExtent,
  CadViewOrientation,
  CadViewRange,
  CadWeldProfileStatus,
  WorldPoint,
} from './cad-status-types.ts';
import {
  MAX_SELECTION_CYCLE_CANDIDATES,
  SELECTION_CYCLING_MAX,
  SELECTION_CYCLING_MIN,
  parseSelectionCyclingBlock,
} from './cad-status-parse-selection-cycling.ts';
export {
  MAX_SELECTION_CYCLE_CANDIDATES,
  SELECTION_CYCLING_MAX,
  SELECTION_CYCLING_MIN,
} from './cad-status-parse-selection-cycling.ts';
import type {
  CadActiveSpace,
  CadDrawingBom,
  CadRevisionStatus,
  CadLayoutTab,
  CadStatusViewport,
} from './drawing-status.ts';
import type {
  CadBimFamilyStatus,
  CadBlockAttributes,
  CadBlockStatus,
  CadDimStyleStatus,
  CadGroupStatus,
  CadActiveScaleStatus,
  CadMLeaderStyleStatus,
  CadMultilineStyleStatus,
  CadSystemVariableStatus,
  CadTableCellStatus,
  CadTableStyleRowStatus,
  CadTableStyleStatus,
  CadLevelStatus,
  CadSourceSurfaceStatus,
  CadTextStyleStatus,
  CadViewStatus,
  CadHostProfile,
  CadImageStatus,
  CadPerformance,
  CadReferenceStatus,
  CadScaleStatus,
} from './cad-status-drawing.ts';
import type { CadUiConfig } from './quick-properties-config.ts';

/**
 * The polar-tracking token block (`cad_status.polar`).
 *
 * All six fields are session state: `AUTOSNAP` bit `8` is the polar switch (F10)
 * and is mutually exclusive with `orthoEnabled`; bit `16` (object snap tracking) is
 * stored but not implemented by this host. The rest are the documented `POLARANG` /
 * `POLARADDANG` / `POLARMODE` / `POLARDIST` / `SNAPTYPE` values.
 */
export interface CadPolarSettings {
  /** `AUTOSNAP` bitcode (`0..=63`). */
  readonly autosnap: number;
  /** `POLARANG` increment in degrees, `(0, 360)`. */
  readonly incrementDegrees: number;
  /** `POLARADDANG` angles in degrees, in typed order (at most ten). */
  readonly additionalAngles: readonly number[];
  /** `POLARMODE` bitcode (`0..=15`). */
  readonly mode: number;
  /** `POLARDIST` distance (`0` = use the `SNAPUNIT` spacing). */
  readonly distance: number;
  /** `SNAPTYPE`: `0` grid snap, `1` PolarSnap. */
  readonly snapType: number;
}

/** The acquired polar tracking angle and its projected distance. */
export interface CadPolarTracking {
  /** The tracked angle in degrees, `[0, 360)`. */
  readonly angleDegrees: number;
  /** The projected distance along the tracking ray, in drawing units. */
  readonly distance: number;
}

/**
 * One editable dynamic-input value field, in the host's stable wire spelling.
 *
 * `x`/`y` are the pointer-input pair of a free point entry; `distance`/`angle`
 * are the dimensional-input pair of a free point entered from a base point;
 * `distance` alone is the single length field a distance prompt offers (CIRCLE's
 * radius). `angle` never stands alone and never carries an invented `0`.
 */
export type CadDynFieldKind = 'x' | 'y' | 'distance' | 'angle';

/**
 * The constraint-free live offset from the dynamic-input base point.
 *
 * The active polar/`ORTHO` direction is what the *committed* point additionally
 * obeys, so it is deliberately not folded in here: the field shows where the
 * cursor and the input snap actually are.
 */
export interface CadDynDelta {
  /** Planar distance in drawing units (finite, strictly positive). */
  readonly distance: number;
  /** Direction in degrees, `[0, 360)`. */
  readonly angleDegrees: number;
}

/**
 * One field value the host has locked for the pending dynamic-input step
 * (`cad_status.dynamicInput.locked[]`).
 *
 * Additive and optional: an unlocked step omits `locked` entirely (an older host
 * never sends it), and the chrome paints a padlock only for an entry the **host
 * really returned**. The value is the host-side constraint the preview and the
 * commit obey, never a chrome-side guess.
 */
export interface CadDynLock {
  /** The locked field. */
  readonly field: CadDynFieldKind;
  /** The locked numeric value (finite; strictly positive for `distance`). */
  readonly value: number;
}

/**
 * The near-cursor dynamic-input projection (`cad_status.dynamicInput`).
 *
 * Absent while no drawing capture is active or on a host that predates the
 * block. `pickOnly` marks an entity-pick step, whose value fields are suppressed;
 * an empty `fields` list is the honest "this step has no editable field" (a ready
 * capture waiting for `CONFIRM`), never a fabricated pair.
 */
export interface CadDynamicInput {
  /** The fields the pending step accepts, in cycle order (possibly empty). */
  readonly fields: readonly CadDynFieldKind[];
  /** The relative base point `[x, y, z]`, or `null` for a first entry / a pick. */
  readonly base: WorldPoint | null;
  /** The live constraint-free delta, or `null` without a base or a live cursor. */
  readonly delta: CadDynDelta | null;
  /** Whether the pending step takes an entity pick only (no value field). */
  readonly pickOnly: boolean;
  /**
   * The locked field values the host constrains the pointer by. Omitted while
   * nothing is locked, so the unlocked wire shape is unchanged.
   */
  readonly locked?: readonly CadDynLock[];
}

/** One custom document property (`DWGPROPS CUSTOM <name> <value>`). */
export interface CadCustomDocumentProperty {
  readonly name: string;
  readonly value: string;
}

/** Stored document summary metadata (`cad_status.documentProperties`). */
export interface CadDocumentProperties {
  readonly title?: string | null;
  readonly author?: string | null;
  readonly subject?: string | null;
  readonly keywords?: string | null;
  readonly comments?: string | null;
  readonly custom?: readonly CadCustomDocumentProperty[];
}

/**
 * The `cad_status` snapshot consumed by the chrome.
 *
 * Every field the validator below enforces is required; the additive blocks an
 * older host may omit (`hoverPreview`, `snapEnabled`, `snapKind`, `crosshair`,
 * `commandLog`, `popup`, `gripDrag`, `gripSize`, `hostProfile`) are optional, and the
 * consumers already read them tolerantly (`?? []`, `!= null`, `Boolean(...)`).
 */
export interface CadStatus {
  readonly documentLabel: string | null;
  /** Effective document domain (`cad2d|bim|concept|mechanical`; null with no document). */
  readonly applicationDomain?: string | null;
  /**
   * Mechanical document context derived from the authoritative document:
   * `part`, `assembly` or `drawing`; absent without a document and on an older
   * host. Unknown strings are ignored by the Simplified Interface (it falls
   * back to the part tab set), never guessed into a context.
   */
  readonly documentKind?: 'part' | 'assembly' | 'drawing' | null;
  /**
   * Standard paper format of the active drawing sheet (`A4`..`A0`), derived
   * from the drawn layer-0 paper frame; absent in model space, without a
   * standard frame or on an older host. Never a guessed default.
   */
  readonly sheetFormat?: string | null;
  readonly constraintGlyphs?: readonly { readonly kind: string; readonly x: number; readonly y: number; readonly text?: string }[];
  readonly constraintCount?: number;
  /** The session's 3D body style token (`WIREFRAME`/`SHADED`), when reported. */
  readonly visualStyle?: string | null;
  /** The persisted canvas anti-aliasing token (`off`/`2x`/`4x`); absent on older hosts. */
  readonly msaaMode?: 'off' | '2x' | '4x';
  readonly bodyEdges?: boolean | null; readonly bodyEdgeColor?: readonly [number, number, number] | null;
  /** Shared construction-guide style (`GUIDE STYLE`); absent without a document. */
  readonly guideStyle?: { readonly color: readonly [number, number, number]; readonly dashed: boolean } | null;
  /** Current-property tokens for the Properties palette's empty state; absent without a document. */
  readonly currentProperties?: CadCurrentProperties | null;
  readonly entityCount: number | null;
  readonly loading: boolean;
  readonly importProgress: CadImportProgress | null;
  /** One live open pipeline (import → vendor → representations), or `null`. */
  readonly openProgress?: CadOpenProgress | null;
  /** Live scene-painting progress, or `null`/absent with no attached renderer. */
  readonly sceneLoad?: CadSceneLoad | null;
  /** Live Make 2D job progress, or `null`/absent when no job is running. */
  readonly make2dProgress?: CadMake2DProgress | null;
  /** Live POINTCLOUDATTACH decode progress, or `null`/absent when idle. */
  readonly pointCloudAttachProgress?: CadPointCloudAttachProgress | null;
  /** Live background recovery-snapshot progress, or `null`/absent when idle. */
  readonly recoveryProgress?: CadRecoveryProgress | null;
  /** Whether the current document finished its open pipeline (SAVE gate). */
  readonly documentReady?: boolean;
  /** The terminal summary of the last successful open, or `null`. */
  readonly openSummary?: CadOpenSummary | null;
  readonly error: string | null;
  readonly canNew: boolean;
  readonly canOpen: boolean;
  readonly canSave: boolean;
  readonly canPlot: boolean;
  readonly canFit: boolean;
  readonly backend: string | null;
  readonly adapter: string | null;
  readonly camera: CadCamera | null;
  /** Persisted UI theme (`"dark"`/`"light"`); absent pre-theme (readers default `"dark"`). */
  readonly theme?: string;
  /**
   * The real view orientation for the ViewCube, or `null` when the host has no
   * authoritative camera (no document, or a non-finite basis). Optional for an
   * older host; absent means "cannot report" and disables cube rotation.
   */
  readonly view?: CadViewOrientation | null;
  /**
   * The active 2D plan view's cut plane, or absent when no cut is set. View
   * state only (`VIEWRANGE CUT <height>` / `OFF`).
   */
  readonly viewRange?: CadViewRange | null;
  /**
   * The active UCS (name, world axes, origin and icon visibility). Optional for
   * an older host; absent means no UCS icon and no UCS readout.
   */
  readonly ucs?: CadUcs;
  /** Saved session-scoped named UCS rows; absent means `[]` (older host). */
  readonly ucsNamed?: readonly CadNamedUcs[];
  /** Durable runtime command aliases; absent means `[]` (older host). */
  readonly runtimeAliases?: readonly CadRuntimeAlias[];
  /**
   * The host's navigation-chrome switches, or absent on an older host (the
   * readers then apply the AutoCAD defaults: navbar on, ViewCube display 3,
   * 2D gate off, 3D gate on, orbit sensitivity 100 %).
   */
  readonly navigation?: CadNavigationSettings;
  readonly selection: CadSelection;
  /**
   * Stable identity of the current selection (sorted selected refs), or
   * absent when nothing is selected / on an older host. The Quick Properties
   * automatic-display state keys its manual dismissal on this identity, so
   * editing a selected object's properties never looks like a new selection.
   * Optional: when absent the chrome falls back to the selection rows.
   */
  readonly selectionKey?: string;
  readonly tool?: CadTool | null;
  readonly hoverPreview?: boolean;
  readonly snapEnabled?: boolean;
  /**
   * The session object-snap mode bitcode (`OSMODE`), an integer `0..=32767`.
   * The AutoCAD 2024 initial value is `4133` (endpoint 1, center 4,
   * intersection 32 and the unmodelled extension bit 4096). Only the six bits
   * this host models filter snap candidates: endpoint 1, midpoint 2, center 4,
   * quadrant 16, intersection 32, perpendicular 128; every other bit is stored
   * and preserved verbatim. Optional so an older host payload still parses.
   */
  readonly osnapMode?: number;
  /**
   * The session Quick Properties mode (`QPMODE`), an integer
   * `-32768..=32767`, mirrored from the persisted `qpMode` preference
   * (initial value `-1`, off but retained). `1` = on for all objects; `2` =
   * only objects with CUI-supported quick properties (stored verbatim, but this
   * build has no CUI object list so it does not auto-show); `0`/negative = off.
   * Optional so an older host payload still parses.
   */
  readonly qpMode?: number;
  /**
   * The session Quick Properties location mode (`QPLOCATION`): `0` =
   * cursor-dependent (initial value), `1` = static, mirrored from the persisted
   * `qpLocation` preference. Optional so an older host payload still parses.
   */
  readonly qpLocation?: number;
  /**
   * The additive user-profile UI preferences (`cad_status.uiConfig`), absent on
   * an older host. Strictly validated by `parseCadStatus` when present.
   */
  readonly uiConfig?: CadUiConfig;
  readonly gridEnabled: boolean;
  readonly snapGridEnabled: boolean;
  /** Session grid-snap spacing in drawing units (finite, strictly positive). */
  readonly snapSpacing: number;
  readonly orthoEnabled: boolean;
  /**
   * The polar-tracking session tokens (`AUTOSNAP`, `POLARANG`, `POLARADDANG`,
   * `POLARMODE`, `POLARDIST`, `SNAPTYPE`), as one flat block.
   *
   * Optional so a pre-polar host payload still parses; the readers then apply the
   * documented initial values (`autosnap` 63, `incrementDegrees` 90, no additional
   * angles, `mode` 0, `distance` 0, `snapType` 0). Every field is a
   * registry-style session variable: `SETVAR` writes it and the next snapshot
   * echoes it, so the chrome never mirrors a local copy.
   */
  readonly polar?: CadPolarSettings;
  /**
   * The live polar tracking vector, or `null`/absent while nothing is acquired.
   *
   * Additive optional projection: the near-cursor overlay prints the same angle
   * and distance the next click would use. An absent value means "no tracking
   * vector", never a fabricated one.
   */
  readonly polarTracking?: CadPolarTracking | null;
  /**
   * AutoCAD `DYNMODE` (`0` off, `1` pointer input, `2` dimensional input,
   * `3` both). Absent on an older host, which reads as the documented default
   * `3`. Dynamic prompts are the separate `dynamicPrompt` switch.
   */
  readonly dynMode?: number;
  /**
   * AutoCAD `DYNPROMPT`: whether the near-cursor prompt is shown. Absent on an
   * older host, which reads as the documented default `true`.
   */
  readonly dynamicPrompt?: boolean;
  /**
   * AutoCAD `DYNPIVIS`: when pointer input is displayed (`0` only while typing
   * at a point prompt, `1` automatically at a point prompt, `2` always). Absent
   * on an older host, which reads as the documented default `1`.
   */
  readonly dynPiVis?: number;
  /**
   * AutoCAD `DYNPICOORDS`: `0` relative, `1` absolute coordinates for the
   * second or next pointer point. Absent on an older host, default `0`.
   */
  readonly dynPiCoords?: number;
  /**
   * AutoCAD `DYNPIFORMAT`: `0` polar, `1` Cartesian format for the second or
   * next pointer point. Absent on an older host, default `0`.
   */
  readonly dynPiFormat?: number;
  /** AutoCAD `DYNDIGRIP` (`interaction.dynDigrip`, default `31`). */
  readonly dynDigrip?: number;
  /** AutoCAD `DYNDIVIS` (`interaction.dynDiVis`, default `1`). */
  readonly dynDiVis?: number;
  /** AutoCAD `DYNTOOLTIPS` (`interaction.dynTooltips`, default `1`). */
  readonly dynTooltips?: number;
  /** AutoCAD `DYNINFOTIPS` (`interaction.dynInfoTips`, default `1`). */
  readonly dynInfoTips?: number;
  /**
   * The near-cursor dynamic-input value fields (`cad_status.dynamicInput`):
   * which fields the pending step really accepts, their relative base point and
   * the constraint-free live delta from it.
   *
   * Additive and optional: a host that predates the block (or a session with no
   * drawing capture) omits it, and the field machine then owns nothing at all
   * rather than guessing a field set. Every value is the host's projection; the
   * chrome re-derives no geometry.
   */
  readonly dynamicInput?: CadDynamicInput;
  /** Additive host session surfaces: text screen open (`TEXTSCR`) and status-bar tray shown (`TRAYSETTINGS`); absent = closed / shown. */
  readonly textScreen?: boolean; readonly traySettings?: boolean;
  /**
   * The session selection-cycling block (`SELECTIONCYCLING` plus the real overlap
   * stack), or absent on an older host / a host with no session. The status-bar
   * chip and the Drafting Settings list box read exactly this block.
   */
  readonly selectionCycling?: CadSelectionCycling;
  /**
   * The modelled FIND dialog switches (`matchCase` = `FINDMATCH`, `includeBlocks`
   * = `FINDINCLUDE`), projected only with a document. Optional: absent on an
   * older host or without a document, which disables the two switches.
   */
  readonly findOptions?: CadFindOptions;
  /**
   * Whether the renderer applies image-based lighting to PBR meshes
   * (`cad_status.iblEnabled`, set by the `IBL` command). Required: the View tab's
   * IBL toggle reads exactly this flag, so a guessed value would show a wrong
   * checked state.
   */
  readonly iblEnabled: boolean;
  readonly snapKind?: string | null;
  readonly crosshair?: boolean;
  readonly cursorWorld: WorldPoint | null;
  readonly importCount: number;
  readonly frameCount: number;
  readonly commandLog?: readonly CadCommandLogEntry[];
  readonly popup?: CadPopup | null;
  /**
   * The pending plugin `Editor` prompt, or `null`/absent when none is open.
   *
   * Additive: an older host sends no field at all, which reads as "no prompt"
   * (`pendingPromptOf`). When present, `null` is the host's own "nothing is
   * pending" answer and an object must be well-formed — an unknown `kind` is a
   * parse refusal, never a coerced prompt.
   */
  readonly pendingPrompt?: CadPendingPrompt | null;
  /**
   * Whether a grip drag is armed (`cad_ui_core::session::CadStatus::grip_drag`).
   *
   * Additive, optional for an older host. It is **not** an active tool: `tool`
   * stays `null` while it is `true`; the chrome reads it only to route Escape to
   * `CANCEL`, which the host answers by dropping the armed drag (nothing was
   * written before the release). A `dom-canvas` carrier never arms a drag and
   * therefore always reports `false`.
   */
  readonly gripDrag?: boolean;
  /**
   * The effective grip square size (`GRIPSIZE`, `view.grip.size`), or absent on
   * a host that predates the block.
   *
   * `sizeDip` is the side of the square **in logical pixels** (`1..=255`): the
   * one preference the host derives both the drawn handle marker and the press
   * hit region from. The chrome never re-derives a size of its own — the Options
   * row is seeded from `cad_settings.gripSize`, and this block exists so any
   * chrome-side reader sizes itself from the same number. A present block is
   * validated strictly (a zero, a fraction or an out-of-range value is a parse
   * refusal); an absent one stays "not reported".
   */
  readonly gripSize?: { readonly sizeDip: number } | null;
  /**
   * The live **grip session** (a hot handle and its mode), or absent when no
   * handle is hot.
   *
   * Additive optional block: the host omits it while nothing is hot (and a
   * carrier with no grip path never sends it), so an idle payload is unchanged.
   * `mode`/`availableModes` are locale-neutral tokens (`stretch`, `move`, …) that
   * map to `grip.mode.<token>`; `availableModes` is the **host's** capability
   * answer (only the modes whose commit really exists), so a menu must not offer
   * a mode it does not list. A present block is validated strictly by
   * `cad/grip-session.ts` (a zero/absent `hotCount`, a non-boolean `copy`, a
   * non-finite `base` or an unknown token is a parse refusal).
   */
  readonly gripSession?: {
    readonly mode: string;
    readonly availableModes: readonly string[];
    readonly copy: boolean;
    readonly base: readonly [number, number, number] | null;
    readonly basePicking?: boolean;
    readonly hotCount: number;
  } | null;
  /**
   * The carrier profile: which surface runs this chrome, who owns the CAD
   * document, and the carrier's palette / standard-view capabilities.
   *
   * Optional **only** so a pre-P1 payload still parses (see [`CadHostProfile`]);
   * the current Rust wire always sends it. When a key is absent the readers apply
   * the historical defaults — never a guessed capability.
   */
  readonly hostProfile?: CadHostProfile;
  /** Layout tabs of the open drawing; absent on an older host means `[]`. */
  readonly layouts?: readonly CadLayoutTab[];
  /** The active drawing space; absent on an older host means model space. */
  readonly activeSpace?: CadActiveSpace;
  /**
   * The active paper layout's current layout viewport state, or absent when the
   * active space is model space, the layout has no viewport, or the host is
   * older. Additive: a present block must carry a real boolean `off`.
   */
  readonly viewport?: CadStatusViewport | null;
  /**
   * The drawing header's `$MAXACTVP` value (`1..=256`), or absent without a
   * document / on an older host. Additive: a present value must be a whole
   * integer in range; `null` is tolerated as "not reported".
   */
  readonly maxActiveViewports?: number | null;
  /** Editable BOM rows of the active sheet, omitted when none is inserted. */
  readonly drawingBom?: CadDrawingBom | null;
  /** Document-level drawing revision rows; absent on an older host means `[]`. */
  readonly revisions?: readonly CadRevisionStatus[];
  /** External references of the open drawing; absent means `[]`. */
  readonly references?: readonly CadReferenceStatus[];
  /** Drawing block definitions; absent means `[]`. */
  readonly blocks?: readonly CadBlockStatus[];
  /** Document weldment profiles (`tables/weldment-profiles.json`); absent means `[]`. */
  readonly weldProfiles?: readonly CadWeldProfileStatus[];
  /**
   * The block-attribute read model (definitions per block + the selected
   * `INSERT`'s values); absent without a document or on an older host.
   */
  readonly blockAttributes?: CadBlockAttributes | null;
  /** Persisted document groups (`tables/groups.json`); absent means `[]`. */
  readonly groups?: readonly CadGroupStatus[];
  /** Document named views (`tables/views.json`); absent means `[]`. */
  readonly views?: readonly CadViewStatus[];
  /** Imported source views/sheets/viewports; absent means `[]`. */
  readonly sourceSurfaces?: readonly CadSourceSurfaceStatus[];
  /** Native levels (`LEVEL`/`LEVELEDIT`); absent means `[]`. */
  readonly levels?: readonly CadLevelStatus[];
  /** Imported BIM family definitions (`bimFamilies`); absent means `[]`. */
  readonly bimFamilies?: readonly CadBimFamilyStatus[];
  /** Raster IMAGE entities in every space; absent means `[]`. */
  readonly images?: readonly CadImageStatus[];
  /** Stored DIMSTYLE table rows; absent means `[]` (older host). */
  readonly dimStyles?: readonly CadDimStyleStatus[];
  /** Stored MLEADERSTYLE table rows; absent means `[]` (older host). */
  readonly mleaderStyles?: readonly CadMLeaderStyleStatus[];
  /** Stored text-style rows; absent means `[]` (older host). */
  readonly textStyles?: readonly CadTextStyleStatus[];
  /** Host font report (`cad_fonts` shape); absent on an older host. */
  readonly fonts?: FontsAnswer | null;
  /** Stored annotation scales (`ACAD_SCALELIST`); absent means `[]`. */
  readonly scales?: readonly CadScaleStatus[];
  /** Active `CANNOSCALE` header value; absent when unset (older host). */
  readonly activeScale?: CadActiveScaleStatus | null;
  /** Session-only MLSTYLE rows; absent means `[]` (older host). */
  readonly multilineStyles?: readonly CadMultilineStyleStatus[];
  /** Modelled system variables; absent means `[]` (older host). */
  readonly systemVariables?: readonly CadSystemVariableStatus[];
  /** Selected TABLE style snapshot; absent when no single table is selected. */
  readonly tableStyle?: CadTableStyleStatus | null;
  /** The table cell the user is pointing at; absent when no cell is picked. */
  readonly tableCell?: CadTableCellStatus | null;
  /**
   * Host-reported performance metrics, or `null`/absent when the host does not
   * publish them. Absence is an explicit "not measured", never a fabricated
   * zero: the panel renders an em dash for each missing value.
   */
  readonly performance?: CadPerformance | null;
  /** Stored `UNITS` readout settings, or `null`/absent. */ readonly units?: ReturnType<typeof parseCadUnits>;
  /** Stored summary metadata (`DWGPROPS`), absent when the document stores none. */
  readonly documentProperties?: CadDocumentProperties | null;
}

/** The open drawing's layout tabs; an older host's omission is an empty list. */
export function layoutTabsOf(status: Partial<CadStatus> | null | undefined): readonly CadLayoutTab[] {
  return status?.layouts ?? [];
}

/** The active space; an older host's omission means model space. */
export function activeSpaceOf(status: Partial<CadStatus> | null | undefined): CadActiveSpace {
  return status?.activeSpace ?? { kind: 'model' };
}

/** The open drawing's external references; an omission is an empty list. */
export function referencesOf(status: Partial<CadStatus> | null | undefined): readonly CadReferenceStatus[] {
  return status?.references ?? [];
}

/** The drawing's block definitions; an omission is an empty list. */
export function blocksOf(status: Partial<CadStatus> | null | undefined): readonly CadBlockStatus[] {
  return status?.blocks ?? [];
}

/** The document's weldment profiles; an omission is an empty list. */
export function weldProfilesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadWeldProfileStatus[] {
  return status?.weldProfiles ?? [];
}

/**
 * The block-attribute read model, or `null` when the host did not report it
 * (no document, or an older host). `null` disables the manager/editor instead
 * of rendering invented rows.
 */
export function blockAttributesOf(
  status: Partial<CadStatus> | null | undefined,
): CadBlockAttributes | null {
  return status?.blockAttributes ?? null;
}

/** The drawing's persisted entity groups; an omission is an empty list. */
export function groupsOf(status: Partial<CadStatus> | null | undefined): readonly CadGroupStatus[] {
  return status?.groups ?? [];
}

/** The document's named views; an omission is an empty list. */
export function viewsOf(status: Partial<CadStatus> | null | undefined): readonly CadViewStatus[] {
  return status?.views ?? [];
}

/** The imported source views/sheets/viewports; an omission is an empty list. */
export function sourceSurfacesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadSourceSurfaceStatus[] {
  return status?.sourceSurfaces ?? [];
}

/** The document's native levels; an omission is an empty list. */
export function levelsOf(status: Partial<CadStatus> | null | undefined): readonly CadLevelStatus[] {
  return status?.levels ?? [];
}

/** The imported BIM family definitions; an omission is an empty list. */
export function bimFamiliesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadBimFamilyStatus[] {
  return status?.bimFamilies ?? [];
}

/** The drawing's raster IMAGE entities; an omission is an empty list. */
export function imagesOf(status: Partial<CadStatus> | null | undefined): readonly CadImageStatus[] {
  return status?.images ?? [];
}

/** The drawing's stored DIMSTYLE rows; an omission is an empty list. */
export function dimStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadDimStyleStatus[] {
  return status?.dimStyles ?? [];
}

/** The drawing's stored MLEADERSTYLE rows; an omission is an empty list. */
export function mleaderStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMLeaderStyleStatus[] {
  return status?.mleaderStyles ?? [];
}

/** The drawing's stored text-style rows; an omission is an empty list. */
export function textStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadTextStyleStatus[] {
  return status?.textStyles ?? [];
}

/** The host font report, or `null` when absent (older host / no report). */
export function fontsOf(
  status: Partial<CadStatus> | null | undefined,
): FontsAnswer | null {
  return status?.fonts ?? null;
}

/**
 * The pending plugin prompt, or `null` when none is open.
 *
 * The one reader for the block: the `native-below` and `dom-canvas` carriers
 * both report it on `cad_status`, and an older host without the field means "no
 * prompt" — never a guessed one. The parser has already validated it.
 */
export function pendingPromptOf(
  status: Partial<CadStatus> | null | undefined,
): CadPendingPrompt | null {
  return status?.pendingPrompt ?? null;
}

/** The drawing's stored annotation scales; an omission is an empty list. */
export function scalesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadScaleStatus[] {
  return status?.scales ?? [];
}

/** The drawing's active annotation scale, or `null` when unset. */
export function activeScaleOf(
  status: Partial<CadStatus> | null | undefined,
): CadActiveScaleStatus | null {
  return status?.activeScale ?? null;
}

/**
 * The active 2D viewport's visible extent (`currentProperties.viewExtent`), or
 * `null` when the host reported none (a 3D view, no document, or an older
 * host). Never derived from a UI-side default.
 */
export function viewExtentOf(
  status: Partial<CadStatus> | null | undefined,
): CadViewExtent | null {
  return status?.currentProperties?.viewExtent ?? null;
}

/** The selected TABLE style snapshot, or `null` when none is reported. */
export function tableStyleOf(
  status: Partial<CadStatus> | null | undefined,
): CadTableStyleStatus | null {
  return status?.tableStyle ?? null;
}

/**
 * The table cell the user is pointing at, or `null` when none is reported.
 *
 * An older host omits the block entirely and a host with no cell picked omits it
 * too: both mean "no current cell", never a fabricated address.
 */
export function tableCellOf(
  status: Partial<CadStatus> | null | undefined,
): CadTableCellStatus | null {
  return status?.tableCell ?? null;
}

/** The modelled system variable rows; an omission is an empty list. */
export function systemVariablesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadSystemVariableStatus[] {
  return status?.systemVariables ?? [];
}

/** The `OSMODE` bit for one modelled snap mode. */
export const OSNAP_MODE_BITS = Object.freeze({
  endpoint: 1,
  midpoint: 2,
  center: 4,
  quadrant: 16,
  intersection: 32,
  perpendicular: 128,
} as const);

/** The six modelled `OSMODE` bits (`1 | 2 | 4 | 16 | 32 | 128 = 183`). */
export const OSNAP_MODE_MODELLED_BITS = 183;

/** The largest valid `OSMODE` bitcode (a 15-bit value). */
export const OSNAP_MODE_MAX = 32767;

/**
 * The status's real `OSMODE`, or `null` when the host did not report a valid
 * one. Absence is an explicit "cannot report" (disables the mode controls),
 * never a guessed default.
 */
export function statusOsnapMode(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const mode = status?.osnapMode;
  return typeof mode === 'number' && Number.isInteger(mode) && mode >= 0 && mode <= OSNAP_MODE_MAX
    ? mode
    : null;
}

/** The smallest valid `QPMODE` value (signed 16-bit minimum). */
export const QP_MODE_MIN = -32768;
/** The largest valid `QPMODE` value (signed 16-bit maximum). */
export const QP_MODE_MAX = 32767;
/** `QPLOCATION` value: display relative to the cursor. */
export const QP_LOCATION_CURSOR = 0;
/** `QPLOCATION` value: fixed display position. */
export const QP_LOCATION_STATIC = 1;
/** `QPMODE` value: automatic display on for all objects. */
export const QP_MODE_ALL = 1;
/** `QPMODE` value: only objects with CUI-supported quick properties. */
export const QP_MODE_CUI_SUPPORTED = 2;

/**
 * The status's real `QPMODE`, or `null` when the host did not report a valid
 * one. Absence is an explicit "cannot report" (disables the Quick Properties
 * controls), never a guessed default.
 */
export function statusQpMode(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const mode = status?.qpMode;
  return typeof mode === 'number' && Number.isInteger(mode)
    && mode >= QP_MODE_MIN && mode <= QP_MODE_MAX
    ? mode
    : null;
}

/**
 * The status's real `QPLOCATION`, or `null` when the host did not report a
 * valid one. Only `0` (cursor-dependent) and `1` (static) are valid.
 */
export function statusQpLocation(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const location = status?.qpLocation;
  return location === QP_LOCATION_CURSOR || location === QP_LOCATION_STATIC
    ? location
    : null;
}

/**
 * Whether `QPMODE` turns automatic Quick Properties display on: only `1` (all
 * objects). `2` (only the object types enabled in the local Quick Properties
 * customization) is eligible too, but its runtime gate additionally needs the
 * host customization projection and a single enabled type with a property key
 * (`quick-properties-auto.ts` decides that); without the projection (an older
 * host) `2` still never auto-shows. `0`, negative and other positive values are
 * off.
 */
export function qpModeAutoEnabled(mode: number): boolean {
  return mode === QP_MODE_ALL || mode === 2;
}

/**
 * The status's selection-cycling block, or `null` when the host did not report a
 * valid one.
 *
 * Absence is an explicit "cannot report" (the chip renders nothing and the
 * Drafting Settings page disables), never a guessed `SELECTIONCYCLING 0`: a
 * host without the block must not look like a host with the feature switched
 * off.
 */
export function statusSelectionCycling(
  status: Partial<CadStatus> | null | undefined,
): CadSelectionCycling | null {
  const block = status?.selectionCycling;
  if (!block) return null;
  return parseSelectionCyclingBlock(block);
}

/** Whether the reported value turns selection cycling's display options on. */
export function selectionCyclingEnabled(value: number): boolean {
  return value > 0;
}

/**
 * The `SETVAR` line that writes the Drafting Settings "Allow selection cycling"
 * checkbox, or `null` when the requested state already holds.
 *
 * Turning it off writes the documented `0` (the display options off) rather than
 * a negative value: the negative form is Ctrl+W's "off, but the stored level is
 * remembered", and the checkbox does not claim to write it. Turning it back on
 * restores a stored level from a negative value (`-1 -> 1`, `-2 -> 2`) so the
 * checkbox cannot silently downgrade a remembered `2`; from `0` there is no level
 * to restore, so it enables the badge (`1`).
 */
export function selectionCyclingAllowCommand(value: number, allow: boolean): string | null {
  if (!allow) return value === 0 ? null : 'SETVAR SELECTIONCYCLING 0';
  if (value > 0) return null;
  const next = value < 0 ? -value : 1;
  return `SETVAR SELECTIONCYCLING ${next}`;
}

/**
 * `Ctrl+W`'s documented toggle as the one `SETVAR` write, or `null` when the
 * reported value is missing.
 *
 * AutoCAD: "Press Ctrl+W to toggle the current setting on and off" and "When
 * SELECTIONCYCLING is set to a negative value, selection cycling is turned off,
 * but the setting is stored." So a positive value becomes its negative
 * (`1 -> -1`, `2 -> -2`), a negative value restores its stored level
 * (`-1 -> 1`, `-2 -> 2`), and `0` — which stores no level — turns the badge on
 * (`0 -> 1`). The status-bar chip uses this same helper, so the key and the
 * chip can never disagree; the host setter still validates the value.
 */
export function selectionCyclingToggleCommand(
  status: Partial<CadStatus> | null | undefined,
): string | null {
  const block = statusSelectionCycling(status);
  if (block === null) return null;
  const value = block.value;
  const next = value === 0 ? 1 : -value;
  return `SETVAR SELECTIONCYCLING ${next}`;
}

/**
 * The status bar's `SC i/n` selection-cycling badge: the host's live overlap
 * stack, or `null` when there is nothing real to read.
 *
 * Both conditions are the host's own: the display options are on (`enabled`, a
 * positive `SELECTIONCYCLING` value) and the overlap stack at the live cursor
 * holds more than one object (`candidates > 1`). A single object, an empty
 * stack or an off switch renders no badge at all — and the values are never a
 * local tally.
 */
export interface SelectionCyclingBadge {
  /**
   * The zero-based candidate `Shift+Space` last selected, or `null` before the
   * first cycling step. The host does not project the candidates' names, so
   * the badge never shows one.
   */
  readonly index: number | null;
  /** The real overlap-stack size (`> 1`). */
  readonly count: number;
}

/**
 * The `SC i/n` badge for a reported status block, or `null` when the badge
 * must not render: no block (an older host or a host with no session), the
 * display options off, or fewer than two real candidates under the cursor.
 */
export function selectionCyclingBadge(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingBadge | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.candidates < 2) return null;
  return { index: block.index, count: block.candidates };
}

/** The selection-cycling list box model: the real rows plus the live index. */
export interface SelectionCyclingList {
  /** The zero-based candidate `Shift+Space` last selected, or `null` before a step. */
  readonly index: number | null;
  /** The real labels in pick order, exactly one row per real candidate. */
  readonly rows: readonly CadSelectionCycleCandidate[];
}

/**
 * The candidate list for the reported status, or `null` when the list box must
 * not render: no block, the display options off, fewer than two real
 * candidates, or a host that reports only a count (no real labels to show).
 *
 * Every row is a real candidate projected by the host; the UI never invents a
 * row, a label or a direct-select target.
 */
export function selectionCyclingList(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingList | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.candidates < 2) return null;
  const rows = block.candidateRows;
  if (!rows || rows.length !== block.candidates || rows.length < 2) return null;
  return { index: block.index, rows };
}

/**
 * The candidate dialog for `SELECTIONCYCLING = 2`, or `null` when it must not
 * render.
 *
 * Value `2` is the documented "display options on + Selection dialog" level.
 * The dialog reads the same real candidate rows as the value-1 list box; a host
 * that reports only a count (older host) has nothing real to list, so the
 * dialog stays absent rather than inventing rows. Values `0`, `1` and the
 * remembered-off negatives never open this dialog — value `1` keeps the
 * simplified list box.
 */
export function selectionCyclingModal(
  status: Partial<CadStatus> | null | undefined,
): SelectionCyclingList | null {
  const block = statusSelectionCycling(status);
  if (block === null || !block.enabled || block.value !== 2 || block.candidates < 2) return null;
  const rows = block.candidateRows;
  if (!rows || rows.length !== block.candidates || rows.length < 2) return null;
  return { index: block.index, rows };
}

/**
 * How many real `cycle_selection` steps reach `target` from the host's reported
 * candidate state, or `null` when `target` is not a row of this real stack.
 *
 * The session exposes only the `Shift+Space` cycle input — there is no direct
 * candidate-select wire — so activating a row is modelled as the same input
 * sent the number of times the host's step semantics require
 * (`crates/cad-host/src/input/selection_cycle.rs`): a first step selects index
 * `1` (index `0` is what a click already selects), and every following step
 * advances `(index + 1) % count`. `0` means the host already has that candidate
 * selected (no input is needed).
 */
export function selectionCycleStepsTo(
  list: SelectionCyclingList,
  target: number,
): number | null {
  const count = list.rows.length;
  if (count < 2 || !Number.isInteger(target) || target < 0 || target >= count) return null;
  if (list.index === null) return target === 0 ? count : target;
  if (!Number.isInteger(list.index) || list.index < 0 || list.index >= count) return null;
  return (target - list.index + count) % count;
}

/** Whether `mode` enables the bit for one modelled snap mode. */
export function osnapModeAllows(mode: number, bit: number): boolean {
  return (mode & bit) !== 0;
}

/** Set or clear one modelled `OSMODE` bit, leaving every other bit untouched. */
export function osnapModeWithBit(mode: number, bit: number, checked: boolean): number {
  return checked ? mode | bit : mode & ~bit;
}

/**
 * Set or clear all six modelled `OSMODE` bits (Select All / Clear All).
 *
 * Unmodelled bits stored in `mode` are preserved verbatim: they take no part
 * in the snap filter, and this build never invents a value for them.
 */
export function osnapModeWithModelledBits(mode: number, checked: boolean): number {
  return checked
    ? mode | OSNAP_MODE_MODELLED_BITS
    : mode & ~OSNAP_MODE_MODELLED_BITS;
}

/** The session-only multiline style rows; an omission is an empty list. */
export function multilineStylesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMultilineStyleStatus[] {
  return status?.multilineStyles ?? [];
}

/** The durable runtime command aliases; an omission is an empty list. */
export function runtimeAliasesOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadRuntimeAlias[] {
  return status?.runtimeAliases ?? [];
}

/** The session-scoped named UCS rows; an omission is an empty list. */
export function ucsNamedOf(
  status: Partial<CadStatus> | null | undefined,
): readonly CadNamedUcs[] {
  return status?.ucsNamed ?? [];
}
