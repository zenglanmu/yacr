// Split out of `cad-status-shape.ts` (piece 3) to keep both files within the 500-line gate.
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
  CadClipboard,
  CadLayerStates,
  CadCommandLogEntry,
  CadCurrentProperties,
  CadFindOptions,
  CadPendingPrompt,
  CadPopup,
  CadSelection,
  CadSelectionCycleCandidate,
  CadTool,
  CadToolParameters,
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

import type { CadCustomDocumentProperty, CadDocumentProperties, CadDynDelta, CadDynFieldKind, CadDynLock, CadDynamicInput, CadPolarSettings, CadPolarTracking } from "./polar-settings.ts";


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
  /** Active drawing sheet format (`A4`..`A0` or `ANSI_A`..`ANSI_E`) from the drawn frame; absent otherwise. */
  readonly sheetFormat?: string | null;
  /** Document active workset (`tables/worksets.json` active name); absent without a worksets record/document or on an older host. */
  readonly activeWorkset?: string | null;
  /** Document project workset list (`tables/worksets.json` `worksets`) in stored order; absent without a worksets record/document or on an older host. */
  readonly worksets?: readonly string[];
  /** Document view-template names (`tables/view-templates.json` rows) in table order (sorted by name); absent without a view-template table/document or on an older host. */
  readonly viewTemplates?: readonly string[];
  /** Document view-filter names (`tables/view-filters.json` rows) in table order (sorted by name); absent without a view-filter table/document or on an older host. */
  readonly viewFilters?: readonly string[];
  /** Session active view-filter names (sorted by name, unique); absent when no view filter is active in this session or on an older host. */
  readonly activeViewFilters?: readonly string[];
  /** Document global parameters (`tables/global-parameters.json` rows) as `name = value` entries in table order (sorted by name); absent without a global-parameter table/document or on an older host. */
  readonly globalParameters?: readonly string[];
  /** Document keynote library (`tables/keynote-library.json` rows) as `key = text` entries in table order (sorted by key); absent without a keynote-library table/document or on an older host. */
  readonly keynoteLibrary?: readonly string[];
  /** Document project information (`tables/project-info.json` record); absent without a project-info record/document or on an older host. Unset fields are omitted; `null` reads as no project information. */
  readonly projectInfo?: {
    readonly name?: string;
    readonly number?: string;
    readonly client?: string;
    readonly address?: string;
    readonly status?: string;
    readonly issueDate?: string;
    readonly author?: string;
  } | null;
  /** Document active design option (`tables/design-options.json` active name); absent without a design-options record/document or on an older host. */
  readonly activeDesignOption?: string | null;
  /** Document design option list (`tables/design-options.json` `options`) in stored order; absent without a design-options record/document or on an older host. */
  readonly designOptions?: readonly string[];
  readonly constraintGlyphs?: readonly { readonly kind: string; readonly x: number; readonly y: number; readonly text?: string }[];
  readonly constraintCount?: number;
  /** The session's 3D body style token (`WIREFRAME`/`SHADED`), when reported. */
  readonly visualStyle?: string | null;
  /**
   * The session's view detail level (`coarse`/`medium`/`fine`, default
   * `medium`), when reported; absent without a session or on an older host.
   * Set by `DETAIL <COARSE|MEDIUM|FINE>`; `parseCadStatus` strictly validates
   * the three token spellings.
   */
  readonly detailLevel?: 'coarse' | 'medium' | 'fine';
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
  /**
   * The session-scoped **Flag** tool parameters (`cad_status.toolParameters`):
   * the host's real stored session values, including INTERFERE's
   * `interfereCreate` switch. A live session always publishes the retained set;
   * absent on an older host or a no-session status. Optional so an older
   * payload still parses; a present block is validated strictly (a flat map of
   * flag machine keys to booleans, missing keys tolerated).
   */
  readonly toolParameters?: CadToolParameters;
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
   * The session's in-process clipboard (`cad_status.clipboard`), or absent on a
   * carrier with no session / an older host.
   *
   * Additive optional block: a live session always publishes the real entry
   * count (`length: 0` when nothing was copied), so the drawing-area shortcut
   * menu can disable `PASTECLIP`/`PASTEORIG`/`PASTEBLOCK` with the catalog's
   * `draw.error.clipboard_empty` sentence while the clipboard is empty. Absent
   * means "not published": the menu never invents an empty clipboard, and the
   * paste rows stay enabled for the host to accept or refuse. A present block is
   * validated strictly (a negative, fractional or non-number `length` is a parse
   * refusal).
   */
  readonly clipboard?: CadClipboard;
  /**
   * The session's saved named layer states (`cad_status.layerStates`), or
   * absent on a carrier with no session / an older host.
   *
   * Additive optional block: a live session always publishes the store summary
   * in save order (an empty store is a real `states: []` with `capacity: 32`),
   * so the Layer States Manager can show each state's layer count and restore
   * mask from the live snapshot. Absent means "not published": the manager
   * keeps its own typed `cad_layer_states` read and never invents a store. A
   * present block is validated strictly (a malformed states array or field
   * type is a parse refusal).
   */
  readonly layerStates?: CadLayerStates;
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
   * Document assemblies (`cad_status.assemblies`, the `assembly` category BIM
   * elements in ascending entity-id order); absent on an older host means
   * `[]`. The current host always sends an array (empty with no assembly).
   */
  readonly assemblies?: readonly { name: string; memberCount: number }[];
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
