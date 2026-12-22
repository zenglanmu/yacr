// The status blocks of the open drawing: layouts, references, blocks, groups,
// images, the carrier profile and the performance metrics.
import type { CadViewRange, WorldPoint } from './cad-status-types.ts';

/** The closed set of external-reference states the host can report. */
export type CadReferenceKind =
  | 'loaded'
  | 'missing'
  | 'browser-unavailable'
  | 'refused-path'
  | 'unloaded'
  | 'cycle'
  | 'depth-exceeded'
  | 'skipped-overlay'
  | 'unsupported';

/** One external reference (`cad_status.references[]`). */
export interface CadReferenceStatus {
  /** The reference name stored in the drawing. */
  readonly name: string;
  /** The raw path stored in the drawing (never rewritten by the chrome). */
  readonly path: string;
  /** The path the host really opened, when it did. */
  readonly resolvedPath: string | null;
  readonly status: CadReferenceKind;
  /** `"<stable-code>: <message>"`, or `null` when the host gave no reason. */
  readonly reason: string | null;
  /** Whether the reference is an overlay rather than an attached reference. */
  readonly overlay: boolean;
  /** Nesting depth of the reference in the drawing's reference graph. */
  readonly depth: number;
  /**
   * How the saved path is interpreted (`full`/`relative`/`none`), reported
   * when the row stores an explicit path type. An older host/legacy row omits
   * it and reads as `full`.
   */
  readonly pathType?: 'full' | 'relative' | 'none' | null;
  /**
   * Referenced-file size in bytes when a newer host reports it (additive,
   * optional). The frozen wire does not derive one, so an older/current host
   * omits it and the panel renders no size row rather than guessing.
   */
  readonly size?: number | null;
}

/** One drawing block definition (`cad_status.blocks[]`). */
export interface CadBlockStatus {
  /** The stored table name, or `null` for a definition without metadata. */
  readonly name: string | null;
  /** The definition's real member count. */
  readonly memberCount: number;
  /** The stored insertion base point, or `null` when the block has no metadata. */
  readonly basePoint: WorldPoint | null;
}

/** The real `ATTDEF` flag bits of one definition/value row. */
export interface CadBlockAttributeFlags {
  readonly invisible: boolean;
  readonly constant: boolean;
  readonly verify: boolean;
  readonly preset: boolean;
  readonly lockedPosition: boolean;
  readonly annotative: boolean;
  /**
   * The minor-74 multi-line attribute flag. Optional so an older host payload
   * (which never reported it) still validates; treat absent as `false`.
   */
  readonly multipleLines?: boolean;
}

/** One `ATTDEF` row of a block definition (`blockAttributes.blocks[].attributes[]`). */
export interface CadBlockAttributeDefinitionStatus {
  readonly tag: string;
  /** The stored prompt; `''` when the source left it empty. */
  readonly prompt: string;
  readonly defaultValue: string;
  /** The definition's ordering key (`BATTMAN`/`BATTORDER` order). */
  readonly order: number;
  readonly flags: CadBlockAttributeFlags;
}

/** One block definition that owns attribute definitions (`blockAttributes.blocks[]`). */
export interface CadBlockAttributeBlockStatus {
  /** The stored block name, or `null` for a definition without metadata. */
  readonly name: string | null;
  /** The block id as a decimal string. */
  readonly blockId: string;
  /** Every `INSERT` of this block in the drawing (all spaces). */
  readonly referenceCount: number;
  /** The references in the current drawing space. */
  readonly currentSpaceReferenceCount: number;
  readonly attributes: readonly CadBlockAttributeDefinitionStatus[];
}

/** One attribute value of the selected `INSERT` (`blockAttributes.selectedInsert.attributes[]`). */
export interface CadInsertAttributeValueStatus {
  readonly tag: string;
  /** The matching definition's prompt, or `null` for a stale value. */
  readonly prompt: string | null;
  readonly value: string;
  /** The matching definition's flags (the edit authority), or the value's own flags. */
  readonly flags: CadBlockAttributeFlags;
  /** Text options (angles in degrees); absent on an older host. */
  readonly text?: CadInsertAttributeTextStatus | null;
  /** Layer and display-property tokens; absent on an older host. */
  readonly properties?: CadInsertAttributePropertiesStatus | null;
}

export type CadAttributeAlignH = 'left' | 'center' | 'right';
export type CadAttributeAlignV = 'baseline' | 'bottom' | 'middle' | 'top';

/** The Text Options fields of one stored value (`rotation`/`oblique` in degrees). */
export interface CadInsertAttributeTextStatus {
  readonly height: number;
  readonly rotation: number;
  /** Resolved text-style name, or `null` when the style row is absent. */
  readonly style: string | null;
  readonly widthFactor: number;
  readonly hAlign: CadAttributeAlignH;
  readonly vAlign: CadAttributeAlignV;
  readonly wrapWidth: number | null;
  readonly oblique: number;
  /** Whole-run X mirror (`Backwards`, DXF group 71 bit 2). */
  readonly backwards: boolean;
  /** Whole-run Y mirror (`Upside down`, DXF group 71 bit 4). */
  readonly upsideDown: boolean;
}

/** The Properties fields of one stored value (canonical host tokens). */
export interface CadInsertAttributePropertiesStatus {
  readonly layer: string | null;
  readonly color: string;
  readonly linetype: string;
  readonly lineweight: string;
}

/** The one selected top-level `INSERT` (`blockAttributes.selectedInsert`). */
export interface CadSelectedInsertAttributesStatus {
  readonly entityId: string;
  /** The referenced block's stored name, or `null` for an unnamed block. */
  readonly block: string | null;
  readonly blockId: string;
  readonly attributes: readonly CadInsertAttributeValueStatus[];
}

/** The drawing's block-attribute read model (`cad_status.blockAttributes`). */
export interface CadBlockAttributes {
  readonly blocks: readonly CadBlockAttributeBlockStatus[];
  /** Absent/`null` when the selection is not exactly one direct top-level `INSERT`. */
  readonly selectedInsert?: CadSelectedInsertAttributesStatus | null;
  /**
   * The session-only `BATTMAN SETTINGS APPLY ON|OFF` switch (default `true`),
   * which gates the manager's Apply action (`BATTMAN APPLY`). Absent on an
   * older host that does not model the switch; `ATTSYNC` ignores it.
   */
  readonly applyChangesToExistingReferences?: boolean;
}

/** One persisted member reference of a document group. */
export interface CadGroupMember {
  /** The entity id as a decimal string (a `u128` never loses precision). */
  readonly entityId: string;
  /** The nested INSERT chain, root first; empty for a top-level entity. */
  readonly instancePath: readonly string[];
}

/** One persisted document group (`cad_status.groups[]`, `tables/groups.json`). */
export interface CadGroupStatus {
  readonly name: string;
  readonly memberCount: number;
  /** The captured references, in capture order. */
  readonly members: readonly CadGroupMember[];
}

/** One image clip boundary summary (`cad_status.images[].clip`). */
export interface CadImageClipStatus {
  /** Stored vertex count; `2` is the rectangle form. */
  readonly vertexCount: number;
  /** Whether the boundary keeps the inside (`true`) or the outside (`false`). */
  readonly inside: boolean;
}

/** The stored display transfer of one raster image (`cad_status.images[].adjust`). */
export interface CadImageAdjustStatus {
  /** `0..=100`; `50` is neutral. */
  readonly brightness: number;
  /** `0..=100`; `50` is neutral. */
  readonly contrast: number;
  /** `0..=100`; `0` is opaque, `100` fades into the background. */
  readonly fade: number;
  /** Whether the renderer converts the sampled colour to luma first. */
  readonly monochrome: boolean;
}

/** One stored `DIMSTYLE` table row (`cad_status.dimStyles[]`). */
export interface CadDimStyleStatus {
  readonly name: string;
  readonly current: boolean;
  /**
   * Whether any stored dimension references this style; absent on an older
   * host, which keeps the Styles in use filter pending instead of guessing.
   */
  readonly inUse?: boolean;
  /**
   * Number of stored entities whose dimension snapshot names this style
   * (model space, paper layouts and block definitions each counted once);
   * absent on an older host.
   */
  readonly usageCount?: number;
  readonly textHeight: number;
  readonly arrowSize: number;
  readonly extOffset: number;
  readonly extBeyond: number;
  readonly textGap: number;
  readonly scale: number;
  readonly decimals: number;
  readonly centerMark: number;
  readonly linearFactor: number;
  readonly rounding: number;
  readonly textStyleName: string;
  /** `DIMTAD` vertical text position (`0..=4`); absent on an older host. */
  readonly textVertical?: number;
  /** `DIMPOST` prefix/suffix template; absent on an older host. */
  readonly postfix?: string;
  readonly suppressExt1?: boolean;
  readonly suppressExt2?: boolean;
  readonly suppressDim1?: boolean;
  readonly suppressDim2?: boolean;
  readonly textVerticalPosition?: number;
  readonly zeroSuppression?: number;
  readonly linearUnitFormat?: number;
  readonly decimalSeparator?: number;
  readonly textJustification?: number;
  readonly textInsideHorizontal?: boolean;
  readonly textOutsideHorizontal?: boolean;
  readonly textFit?: number;
  readonly textInsideExtensions?: boolean;
  readonly textOutsideFlowLine?: boolean;
  readonly dimLineColor?: number;
  readonly extLineColor?: number;
  readonly textColor?: number;
  readonly dimLineExtension?: number;
  readonly dimLineIncrement?: number;
  readonly continueMode?: boolean;
  /** `DIMLTYPE` dimension-line linetype token; absent on an older host. */
  readonly dimLineLinetype?: string;
  /** `DIMLWD` dimension-line lineweight token; absent on an older host. */
  readonly dimLineLineweight?: string;
  /** `DIMLWE` extension-line lineweight token; absent on an older host. */
  readonly extLineLineweight?: string;
  /** `DIMTFAC` fraction/tolerance height scale; absent on an older host. */
  readonly textFractionScale?: number;
  /** `DIMFRAC` stacked-fraction format code (`0..=4`). */
  readonly fractionFormat?: number;
  /** `DIMARCSYM` arc-length symbol position code (`0..=2`). */
  readonly arcLengthSymbol?: number;
  /** `DIMBLK1` first arrowhead block name (`''` = built-in arrow). */
  readonly arrowBlock1?: string;
  /** `DIMBLK2` second arrowhead block name (`''` = built-in arrow). */
  readonly arrowBlock2?: string;
  /** `DIMLDRBLK` leader arrowhead block name (`''` = built-in arrow). */
  readonly leaderArrowBlock?: string;
  /**
   * Batch A1 stored-only fields (`.ymodel` minor 71). Every one is absent on an
   * older host and strictly validated when present; the host stores and
   * round-trips them, but the synthesized dimension display does not consume
   * them yet.
   */
  /** `DIMFXLON` fixed-length extension lines enabled. */
  readonly fixedLengthExt?: boolean;
  /** `DIMFXL` fixed extension-line length (`1.0` by default, strictly positive). */
  readonly fixedLengthExtLength?: number;
  /** `DIMJOGANG` radius jog angle in degrees (`5..=90`, `45` by default). */
  readonly radiusJogAngle?: number;
  /** `DIMTFILL` text background fill mode (`0..=2`). */
  readonly textFill?: number;
  /** `DIMTFILLCLR` text background fill ACI colour (`0..=256`). */
  readonly textFillColor?: number;
  /** `DIMTXTDIRECTION` text view direction (`false` = left-to-right). */
  readonly textDirection?: boolean;
  /** `DIMSOXD` suppress arrows when they do not fit. */
  readonly suppressOutsideArrows?: boolean;
  /** `DIMTMOVE` text movement mode (`0..=2`). */
  readonly textMove?: number;
  /** `DIMUPT` user-positioned text. */
  readonly placeTextManually?: boolean;
  /** `DIMAUNIT` angular unit format (`0..=3`). */
  readonly angularUnitFormat?: number;
  /** `DIMADEC` angular precision (`-1..=8`). */
  readonly angularDecimals?: number;
  /** `DIMAZIN` angle zero suppression (`0..=3`). */
  readonly angularZeroSuppression?: number;
  /**
   * Batch A2 stored-only fields (`.ymodel` minor 73): Alternate Units and
   * Tolerances. Every one is absent on an older host and strictly validated
   * when present; the host stores and round-trips them, but the synthesized
   * dimension display does not consume them yet.
   */
  /** `DIMALT` display alternate units. */
  readonly displayAlternateUnits?: boolean;
  /** `DIMALTU` alternate unit format (`1..=8`). */
  readonly altUnitFormat?: number;
  /** `DIMALTD` alternate unit precision (`0..=8`). */
  readonly altDecimals?: number;
  /** `DIMALTF` alternate unit multiplier (strictly positive). */
  readonly altMultiplier?: number;
  /** `DIMALTRND` alternate distance rounding (non-negative). */
  readonly altRound?: number;
  /** `DIMAPOST` alternate prefix/suffix template. */
  readonly altPost?: string;
  /** `DIMALTZ` alternate zero-suppression bit field (`0..=15`). */
  readonly altZeroSuppression?: number;
  /** `DIMTOL` generate tolerance values. */
  readonly toleranceGenerate?: boolean;
  /** `DIMLIM` generate limit dimensions. */
  readonly toleranceLimits?: boolean;
  /** `DIMTDEC` tolerance precision (`0..=8`). */
  readonly toleranceDecimals?: number;
  /** `DIMTP` upper tolerance value. */
  readonly toleranceUpper?: number;
  /** `DIMTM` lower tolerance value. */
  readonly toleranceLower?: number;
  /** `DIMTOLJ` tolerance vertical position (`0..=2`). */
  readonly toleranceVertical?: number;
  /** `DIMTZIN` tolerance zero-suppression bit field (`0..=15`). */
  readonly toleranceZeroSuppression?: number;
  /** `DIMALTTD` alternate tolerance precision (`0..=8`). */
  readonly altToleranceDecimals?: number;
  /** `DIMALTTZ` alternate tolerance zero-suppression bit field (`0..=15`). */
  readonly altToleranceZeroSuppression?: number;
  /**
   * Batch A3 stored-only fields (`.ymodel` minor 75): Annotative, extension
   * line linetypes and sub-unit factors/suffixes. Every one is absent on an
   * older host and strictly validated when present.
   */
  /** `DIMANNO` annotative dimension style. */
  readonly annotative?: boolean;
  /** `DIMLTEX1` extension line 1 linetype token (`ByBlock` by default). */
  readonly extLineLinetype1?: string;
  /** `DIMLTEX2` extension line 2 linetype token (`ByBlock` by default). */
  readonly extLineLinetype2?: string;
  /** `DIMTMZF` primary sub-units factor (`100` by default, positive). */
  readonly subUnitsFactor?: number;
  /** `DIMTMZS` primary sub-unit suffix (`''` by default). */
  readonly subUnitSuffix?: string;
  /** `DIMALTMZF` alternate sub-units factor (`100` by default, positive). */
  readonly altSubUnitsFactor?: number;
  /** `DIMALTMZS` alternate sub-unit suffix (`''` by default). */
  readonly altSubUnitSuffix?: string;
}

/**
 * One stored text-style row (`cad_status.textStyles[]`).
 *
 * `name` and `resourceKeys` are the row proper; every other field is one of the
 * extra text-style fields the host stores beside it. They are optional here so a
 * host built before the fields existed still parses (the model fills the
 * documented defaults); when present they are validated strictly.
 */
export interface CadTextStyleStatus {
  readonly name: string;
  /**
   * Whether any stored entity references this text style; absent on an older
   * host, which keeps the Styles in use filter pending instead of guessing.
   */
  readonly inUse?: boolean;
  /**
   * Number of stored entity records referencing this text style (TEXT, MTEXT
   * and the resolved text style of DIMENSION/MULTILEADER records; block
   * definitions are counted once, never expanded per INSERT); absent on an
   * older host.
   */
  readonly usageCount?: number;
  readonly resourceKeys: readonly string[];
  /** Primary font file/family token (`null`/absent = none declared). */
  readonly fontName?: string | null;
  /** Font style token (`Regular`, `Bold`, …). */
  readonly fontStyle?: string | null;
  /** Big-font token (`null`/absent = no big font). */
  readonly bigFont?: string | null;
  /** Whether the row asks for a big font (the dialog's Use Big Font state). */
  readonly useBigFont?: boolean;
  /** Fixed cap height (`0` = not fixed). */
  readonly height?: number;
  /** Glyph width factor (`1` = unchanged). */
  readonly widthFactor?: number;
  /** Glyph slant in degrees (`0` = upright). */
  readonly obliqueAngle?: number;
  /** Text runs backwards. */
  readonly backwards?: boolean;
  /** Text is upside down. */
  readonly upsideDown?: boolean;
  /** Vertical text. */
  readonly vertical?: boolean;
  /** The style is annotative. */
  readonly annotative?: boolean;
  /** Match text orientation to layout (annotative rows only). */
  readonly matchOrientation?: boolean;
}

/** One stored `MLEADERSTYLE` table row (`cad_status.mleaderStyles[]`). */
export interface CadMLeaderStyleStatus {
  readonly name: string;
  readonly current: boolean;
  /**
   * Whether any stored multileader references this style; absent on an older
   * host, which keeps the Styles in use filter pending instead of guessing.
   */
  readonly inUse?: boolean;
  /**
   * Number of stored multileaders that name this style (model space, paper
   * layouts and block definitions each counted once); absent on an older host.
   */
  readonly usageCount?: number;
  readonly pathType: 'INVISIBLE' | 'STRAIGHT' | 'SPLINE' | string;
  readonly contentType: number;
  readonly textHeight: number;
  readonly arrowheadSize: number;
  readonly landingGap: number;
  readonly doglegLength: number;
  readonly textStyleName: string;
  readonly leftAttachment: number;
  readonly textAngleType: 'PARALLEL' | 'HORIZONTAL' | 'OPTIMIZED' | string;
  /** Leader-line colour token (`ByBlock`, `ByLayer`, ACI or `#rrggbb`). Absent on an older host. */
  readonly leaderColor?: string;
  readonly leaderLinetype?: string;
  readonly leaderLineweight?: string;
  readonly arrowheadBlock?: string;
  readonly breakSize?: number;
  readonly maxLeaderPoints?: number;
  readonly firstSegmentAngle?: number;
  readonly secondSegmentAngle?: number;
  /** Automatically include landing (DXF `290`). */
  readonly autoLanding?: boolean;
  readonly annotative?: boolean;
  /** Scale factor for the specify-scale control. */
  readonly scaleFactor?: number;
  readonly defaultText?: string;
  readonly textColor?: string;
  readonly alwaysLeftJustify?: boolean;
  readonly frameText?: boolean;
  readonly rightAttachment?: number;
  readonly topAttachment?: number;
  readonly bottomAttachment?: number;
  readonly blockName?: string;
  readonly blockConnection?: number;
  readonly blockColor?: string;
  readonly blockScale?: number;
}

/** One stored annotation scale (`cad_status.scales[]`, ACAD_SCALELIST). */
export interface CadScaleStatus {
  readonly name: string;
  readonly paperUnits: number;
  readonly drawingUnits: number;
  /** Paper/drawing factor as the database resolves it. */
  readonly factor: number;
}

/** The drawing's active annotation scale (`cad_status.activeScale`). */
export interface CadActiveScaleStatus {
  /** The stored `CANNOSCALE` name. */
  readonly name: string;
  /** The stored `CANNOSCALEVALUE` paper/drawing factor. */
  readonly value: number;
  /** Whether the name resolves to a row in the drawing's scale table. */
  readonly named: boolean;
}

/**
 * One stored table-style colour override (`tableStyle.*.textColor`,
 * `fillColor` or `borders.*.color`).
 *
 * `rgb` is the stored sRGB triple. `aci` is its canonical palette index
 * (`1..=255`) when the host could name one; absent/`null` means a true colour
 * the typed `TABLESTYLE … COLOR/FILL/BORDERCOLOR` grammar cannot write, so the
 * dialog keeps it while unchanged and never invents an index for it.
 */
export interface CadTableStyleColorStatus {
  readonly rgb: readonly [number, number, number];
  readonly aci?: number | null;
}

/** One border edge of one row value set (`tableStyle.*.borders.*`). */
export interface CadTableStyleBorderStatus {
  readonly visible: boolean;
  /** Inward offset of a double line in drawing units; `0` is single. */
  readonly doubleSpacing: number;
  /** The edge's own colour override; absent means the entity colour. */
  readonly color?: CadTableStyleColorStatus | null;
  /** The edge's own lineweight in 1/100 mm; absent means the entity weight. */
  readonly lineweightHundredths?: number | null;
}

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
