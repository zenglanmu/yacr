// Split out of `cad-status-shape.ts` (piece 2) to keep both files within the 500-line gate.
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
