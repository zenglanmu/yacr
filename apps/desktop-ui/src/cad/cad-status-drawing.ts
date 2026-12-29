// The status blocks of the open drawing: layouts, references, blocks, groups,
// images, the carrier profile and the performance metrics.
import type { CadViewRange, WorldPoint } from './cad-status-types.ts';
import type { CadActiveScaleStatus, CadAttributeAlignH, CadAttributeAlignV, CadBlockAttributeBlockStatus, CadBlockAttributeDefinitionStatus, CadBlockAttributeFlags, CadBlockAttributes, CadBlockStatus, CadDimStyleStatus, CadGroupMember, CadGroupStatus, CadImageAdjustStatus, CadImageClipStatus, CadInsertAttributePropertiesStatus, CadInsertAttributeTextStatus, CadInsertAttributeValueStatus, CadMLeaderStyleStatus, CadReferenceKind, CadReferenceStatus, CadScaleStatus, CadSelectedInsertAttributesStatus, CadTableStyleBorderStatus, CadTableStyleColorStatus, CadTextStyleStatus } from "./reference-kind.ts";

/** The four resolved edges of one row value set's border. */
export interface CadTableStyleBordersStatus {
  readonly top: CadTableStyleBorderStatus;
  readonly right: CadTableStyleBorderStatus;
  readonly bottom: CadTableStyleBorderStatus;
  readonly left: CadTableStyleBorderStatus;
}

/** One row value set of the selected table's style snapshot. */
export interface CadTableStyleRowStatus {
  readonly textHeight: number;
  readonly textStyleName: string;
  /** Canonical alignment code (`TL`..`BR`). */
  readonly alignment: string;
  /** Row text colour override; absent inherits the entity colour (ByLayer). */
  readonly textColor?: CadTableStyleColorStatus | null;
  /** Row background fill; absent means no fill. */
  readonly fillColor?: CadTableStyleColorStatus | null;
  /**
   * The row's four border edges. Optional for an older host, which did not
   * project them; when present every edge is required.
   */
  readonly borders?: CadTableStyleBordersStatus;
  /**
   * The row's data format triple. A new host always reports it; an older host
   * omits the key and the chrome treats the row format as the default
   * `General`/`Unitless`/empty triple.
   */
  readonly format?: CadTableCellFormatStatus;
}

/** The selected TABLE's style snapshot (`cad_status.tableStyle`). */
export interface CadTableStyleStatus {
  readonly tableId: string;
  readonly name: string;
  readonly description: string;
  readonly horizontalMargin: number;
  readonly verticalMargin: number;
  readonly dataRow: CadTableStyleRowStatus;
  /** Absent/`null` means the title row inherits the data row values. */
  readonly titleRow?: CadTableStyleRowStatus | null;
  /** Absent/`null` means the header row inherits the data row values. */
  readonly headerRow?: CadTableStyleRowStatus | null;
  readonly titleSuppressed: boolean;
  readonly headerSuppressed: boolean;
  /**
   * Flow direction token (`down` or `up`). A new host always reports it; an
   * older host omits the key and the chrome treats it as the official default
   * `down`.
   */
  readonly direction?: string;
}

/**
 * The table cell the user is currently pointing at (`cad_status.tableCell`).
 *
 * The address is **1-based**, exactly the grammar `TABLEDIT <row> <col> …` and
 * `MATCHCELL <src_row> <src_col> …` take, so the ribbon can append it to a
 * command line unchanged. `rows`/`cols` are the table's real grid dimensions
 * (absent from an older host); the contextual table tab uses them only to prove
 * a neighbour address in range, and keeps that row pending when it cannot.
 */
export interface CadTableCellStatus {
  /** The table entity id as a decimal string. */
  readonly entityId: string;
  /** 1-based row of the current cell. */
  readonly row: number;
  /** 1-based column of the current cell. */
  readonly col: number;
  /** The table's row count, when the host reported it. */
  readonly rows?: number;
  /** The table's column count, when the host reported it. */
  readonly cols?: number;
  /**
   * The cell state byte (content/format lock and recorded linked flags), when
   * any bit is set; absent on an older host or an unlocked cell. The bits are
   * the stored `TableCellState` byte: `0x01` content locked, `0x02` content
   * read-only, `0x04` linked, `0x08` content modified, `0x10` format locked,
   * `0x20` format read-only, `0x40` format modified.
   */
  readonly state?: number;
  /**
   * The cell's stored data-format triple, verbatim from the database cell.
   * A new host always reports it (the default cell is `General` / `Unitless` /
   * empty); an older host omits it and the format dialog entry stays disabled
   * rather than guessing a default triple for a cell it cannot see.
   */
  readonly format?: CadTableCellFormatStatus;
}

/** The stored data-format triple of one table cell (`cad_status.tableCell.format`). */
export interface CadTableCellFormatStatus {
  /** Stored data-type token, verbatim. */
  readonly dataType: string;
  /** Stored unit-type token, verbatim. */
  readonly unitType: string;
  /** Stored format string, verbatim. */
  readonly formatString: string;
}

/** One modelled system variable (`cad_status.systemVariables[]`). */
export interface CadSystemVariableStatus {
  readonly name: string;
  readonly value: string | null;
  readonly kind: string | null;
  readonly absent: string | null;
  readonly watched: boolean;
}

/** One session-only multiline style (`cad_status.multilineStyles[]`). */
export interface CadMultilineStyleStatus {
  readonly name: string;
  readonly spacing: number;
  readonly current: boolean;
}

/** One raster IMAGE entity (`cad_status.images[]`). */
export interface CadImageStatus {
  /** The entity id as a decimal string. */
  readonly id: string;
  /** Stable space key (`model`, `paper`, `block`). */
  readonly space: 'model' | 'paper' | 'block';
  /** The layout/block id for paper/block space, `null` for model space. */
  readonly spaceId: number | null;
  /** The logical resource key stored on the entity, if any. */
  readonly file: string | null;
  /** Pixel size `[width, height]` as stored. */
  readonly pixels: readonly [number, number];
  /** The entity's stored visibility flag. */
  readonly visible: boolean;
  /** The stored clip summary, or `null` when the image is unclipped. */
  readonly clip: CadImageClipStatus | null;
  /** The stored display transfer; absent only on an older host. */
  readonly adjust?: CadImageAdjustStatus;
}

/**
 * The host's carrier profile (`cad_status.hostProfile`), one always-present
 * nested object on the current wire.
 *
 * The Rust host serialises all four keys on every status. They are `unknown`
 * here because `cad/surface.ts` and `cad/view3d.ts` are the narrowing readers —
 * the JSON contract is authoritative, not a second declaration of it.
 *
 * The object itself is optional on [`CadStatus`] (and in the parser) **only**
 * for compatibility with a recorded pre-P1 payload (a captured wire sample or an
 * external evidence ledger can predate the field): a status without this block
 * must still parse and keep the documented legacy defaults (`native-below`,
 * palettes available, standard views undeclared). In-repo fixtures all carry the
 * block. A host that does send a profile is validated strictly for every key it
 * carries.
 */
export interface CadHostProfile {
  /** `native-below` or `dom-canvas` on the wire; readers narrow it. */
  readonly surfaceMode?: unknown;
  /** `native` or `wasm` on the wire; readers narrow it. */
  readonly documentOwner?: unknown;
  /** Whether this carrier renders the desktop palettes (a real boolean). */
  readonly palettesAvailable?: unknown;
  /** `null` (undeclared) or the authoritative array of view keys. */
  readonly standardViews?: unknown;
  /**
   * Whether this carrier can orbit at all (`cad_orbit`).
   *
   * `false` is an **affirmative** limitation (the 2D-only `dom-canvas` wasm
   * session, which has no 3D camera and would answer
   * `unsupported-runtime: cad_orbit`); `true` is an explicit yes; `null`/absent
   * is undeclared and keeps the desktop rule (allowed once a 3D drawing is open).
   * The front-end admission helper (`cad/orbit.ts`) reads exactly this, so a
   * gesture the carrier cannot honour is disabled with a reason instead of
   * reaching the transport. Only a real boolean or `null` is accepted; the rule
   * itself lives in `cad/host-profile.ts` (`parseOrbitCapability`).
   */
  readonly orbit?: unknown;
  /**
   * Whether this carrier is the browser read-only viewer (`true`) rather than
   * the full desktop session. Absent on every host that did not declare it.
   */
  readonly readOnly?: unknown;
}

/**
 * Host-reported performance metrics for the performance/diagnostics panel.
 *
 * Every field is `null` when the host or its backend cannot measure it — an
 * absent number is never rendered as `0`. The GPU numbers are the **renderer's
 * own accounting**, not device-wide usage; `vramTotalBytes` is the advertised
 * device-local VRAM proxy (Vulkan only), not free memory.
 */
export interface CadPerformance {
  /** Process CPU over the last sample window, percent of one core. */
  readonly cpuPercent: number | null;
  /** Resident set size of this process in bytes. */
  readonly processRssBytes: number | null;
  /** Virtual address space of this process in bytes. */
  readonly processVirtualBytes: number | null;
  /** Total physical memory of the machine in bytes. */
  readonly systemTotalBytes: number | null;
  /** Currently available physical memory in bytes. */
  readonly systemAvailableBytes: number | null;
  /** Bytes this renderer currently charges against the GPU device. */
  readonly gpuMemoryUsedBytes: number | null;
  /** Peak of that accounting since the renderer started. */
  readonly gpuMemoryPeakBytes: number | null;
  /** Driver-reserved bytes from the wgpu allocator (whole Device), if any. */
  readonly gpuMemoryReservedBytes: number | null;
  /** Advertised device-local VRAM proxy (largest heap; Vulkan only). */
  readonly vramTotalBytes: number | null;
}

/** One imported source view/sheet/viewport (`cad_status.sourceSurfaces[]`). */
export interface CadSourceSurfaceStatus {
  /** The source file's own element id. */
  readonly id: number;
  /** `view` | `sheet` | `viewport`. */
  readonly kind: string;
  readonly name: string;
  readonly number: string | null;
  /** The owning sheet's source id, for a viewport. */
  readonly parent: number | null;
  readonly class: string | null;
  /** `true` only for a source `DBView3d`. */
  readonly is3d: boolean | null;
  /**
   * Whether the source record had a readable camera. The camera itself is not
   * stored; this is a fact, not a restorable view.
   */
  readonly hasCamera: boolean;
  /** The connector token (`rvt`). */
  readonly source: string;
  /** A named view this source row restores, or `null` when informational. */
  readonly restore: string | null;
  /**
   * Whether the row carries a derived 2D camera/work plane that opens through
   * `VIEWSOURCE <id>` (plan/section/drafting views). `false` means the row has
   * no camera to restore.
   */
  readonly hasView: boolean;
}

/** One level (`cad_status.levels[]`), for the BIM level manager. */
export interface CadLevelStatus {
  readonly name: string;
  readonly elevation: number;
  /** `native` for a `LEVEL` datum, or the source connector (`rvt`, `ifc`, …). */
  readonly source: string;
  /** `true` for a native datum (editable by `LEVELEDIT`); imported rows are read-only. */
  readonly editable: boolean;
}

/** One parameter row of an imported family type (`cad_status.bimFamilies`). */
export interface CadBimFamilyParameterStatus {
  readonly group: string;
  readonly name: string;
  readonly value: string;
}

/** One imported family type (`cad_status.bimFamilies[].types[]`). */
export interface CadBimFamilyTypeStatus {
  readonly id: string;
  readonly name: string;
  readonly category: string | null;
  readonly class: string | null;
  /** The source connector token (`rvt`, `ifc`, …). */
  readonly source: string;
  /** Number of drawing instances of this type reported by the host. */
  readonly instanceCount: number;
  /** Total parameter count (the `parameters` list may be capped at 128). */
  readonly parameterCount: number;
  readonly parameters: readonly CadBimFamilyParameterStatus[];
}

/** One imported family group (`cad_status.bimFamilies[]`). */
export interface CadBimFamilyStatus {
  readonly name: string;
  readonly category: string | null;
  /** The source connector token (`rvt`, `ifc`, …). */
  readonly source: string;
  readonly types: readonly CadBimFamilyTypeStatus[];
}

/** One saved view's stored camera (`cad_status.views[].camera`). */
export interface CadViewCameraStatus {
  /** Camera eye point in world coordinates. */
  readonly eye: WorldPoint;
  /** Camera target point in world coordinates. */
  readonly target: WorldPoint;
  /** Camera up hint in world coordinates. */
  readonly up: WorldPoint;
  /** The stored projection kind. */
  readonly projection: 'orthographic' | 'perspective';
  /** Orthographic world units per logical pixel; only for orthographic cameras. */
  readonly orthoScale?: number;
  /** Perspective full vertical field of view in radians; only for perspective cameras. */
  readonly perspectiveFovRadians?: number;
}

/** One saved view's stored plan work plane (`cad_status.views[].workPlane`). */
export interface CadViewWorkPlaneStatus {
  readonly origin: WorldPoint;
  readonly u: WorldPoint;
  readonly v: WorldPoint;
}

/**
 * One document named view (`cad_status.views[]`).
 *
 * `camera`, `workPlane` and `viewRange` are additive read-back fields of the
 * same stored row. They are optional because an older host omits them; an
 * absent value is reported as "not projected", never replaced by a default.
 */
export interface CadViewStatus {
  /** The stored view name (trimmed, non-empty). */
  readonly name: string;
  /** Whether the saved camera was a 3D observation view. */
  readonly is3d: boolean;
  /** The drawing space the view was saved in. */
  readonly space: 'model' | 'paper' | 'block';
  /** The stored camera; absent on an older host. */
  readonly camera?: CadViewCameraStatus | null;
  /** The stored plan work plane; absent on an older host. */
  readonly workPlane?: CadViewWorkPlaneStatus | null;
  /** The stored plan view range; absent for a 3D view, a pre-range row or an older host. */
  readonly viewRange?: CadViewRange | null;
}
export type { CadActiveScaleStatus, CadAttributeAlignH, CadAttributeAlignV, CadBlockAttributeBlockStatus, CadBlockAttributeDefinitionStatus, CadBlockAttributeFlags, CadBlockAttributes, CadBlockStatus, CadDimStyleStatus, CadGroupMember, CadGroupStatus, CadImageAdjustStatus, CadImageClipStatus, CadInsertAttributePropertiesStatus, CadInsertAttributeTextStatus, CadInsertAttributeValueStatus, CadMLeaderStyleStatus, CadReferenceKind, CadReferenceStatus, CadScaleStatus, CadSelectedInsertAttributesStatus, CadTableStyleBorderStatus, CadTableStyleColorStatus, CadTextStyleStatus } from "./reference-kind.ts";
