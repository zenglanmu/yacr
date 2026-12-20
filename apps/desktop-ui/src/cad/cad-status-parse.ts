// The runtime validator the chrome runs on every status payload.
import { parseSelection } from './selection-wire.ts';
import { parseOrbitCapability } from './host-profile.ts';
import { parseCadUnits } from './units-format.ts';
import { parsePolarBlocks } from './cad-status-parse-polar.ts';
import { parseDynamicInputBlock } from './cad-status-parse-dyn-input.ts';
import { parseDynSettingFields } from './cad-status-parse-dyn-settings.ts';
import { parseGripSizeBlock } from './cad-status-parse-grip.ts';
import { parseGripSessionBlock } from './grip-session.ts';
import { isTableStyleStatus, parseTableCellBlock } from './cad-status-parse-table.ts';
import { parseCadNavigation } from './navigation.ts';
import { parseOpenProgress, parseOpenSummary } from './open-progress.ts';
import { parseSceneLoad } from './scene-load.ts';
import { parseMake2DProgress } from './make2d-progress.ts';
import { parsePointCloudAttachProgress } from './pointcloud-progress.ts';
import { parseRecoveryProgress } from './recovery-progress.ts';
import type { CadImportProgress } from './open-progress.ts';
import { isActiveSpace, isDrawingBom, isLayoutTab } from './drawing-status.ts';
import type {
  CadCamera,
  CadPendingPrompt,
  CadUcs,
  CadViewExtent,
  CadViewOrientation,
  CadViewRange,
  WorldPoint,
} from './cad-status-types.ts';
import { type CadStatus } from './cad-status-shape.ts';
import { parseSelectionCyclingBlock } from './cad-status-parse-selection-cycling.ts';

// Phase keys the backend reports (`cad_app::import_phase_key`). A phase outside
// this set is a contract violation, not a runtime surprise.
const IMPORT_PHASES = new Set(['reading', 'parsing', 'tables', 'entities', 'resolving', 'finishing']);

/** The closed external-reference state set (`cad_ui_core` reference status). */
const REFERENCE_KINDS = new Set([
  'loaded', 'missing', 'browser-unavailable', 'refused-path', 'unloaded', 'cycle',
  'depth-exceeded', 'skipped-overlay', 'unsupported',
]);

/** The closed plugin-prompt kind set (`cad_ui_core` `pendingPrompt.kind`). */
const PENDING_PROMPT_KINDS = new Set([
  'point', 'entity', 'selection', 'string', 'double', 'integer', 'keyword',
]);

/** Whether `raw` is a non-negative safe integer (a real count, never a guess). */
function nonNegativeInteger(raw: unknown): boolean {
  return typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= 0;
}

function parseImportProgress(value: unknown): CadImportProgress | null {
  if (value === null) return null;
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const progress = value as Record<string, unknown>;
  const count = (field: string): boolean => nonNegativeInteger(progress[field]);
  const nullableCount = (field: string): boolean => progress[field] === null || count(field);
  if (!(progress.phase === null || IMPORT_PHASES.has(progress.phase as string))
    || !count('entitiesDone')
    || !nullableCount('entitiesTotal')
    || !nullableCount('bytes')
    || typeof progress.cancellable !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadImportProgress;
}

/** Whether `value` is a well-formed world point: exactly three finite numbers. */
function isWorldPoint(value: unknown): value is WorldPoint {
  return Array.isArray(value) && value.length === 3 && value.every(Number.isFinite);
}

/** Whether `value` is a well-formed `{center, scale}` camera block. */
function isCamera(value: unknown): value is CadCamera {
  if (!value || typeof value !== 'object') return false;
  const camera = value as { center?: unknown; scale?: unknown };
  return Array.isArray(camera.center) && camera.center.length === 2
    && camera.center.every(Number.isFinite)
    && typeof camera.scale === 'number' && Number.isFinite(camera.scale) && camera.scale > 0;
}

/**
 * Parse the ViewCube orientation block. `null` is the host's honest "no
 * authoritative camera"; a present block must carry a real finite basis and one
 * of the two documented modes/projections.
 */
export function parseCadViewOrientation(value: unknown): CadViewOrientation | null {
  if (value === null) return null;
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const view = value as Record<string, unknown>;
  if ((view.mode !== '2d' && view.mode !== '3d')
    || (view.projection !== 'orthographic' && view.projection !== 'perspective')
    || !isWorldPoint(view.eye)
    || !isWorldPoint(view.target)
    || !isWorldPoint(view.up)) {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadViewOrientation;
}

/**
 * Parse the additive `ucs` block: one non-empty name, four finite world vectors
 * (`origin`, `xAxis`, `yAxis`, `zAxis`) and the real `iconVisible` boolean.
 *
 * `parseCadStatus` calls this only when the key is present, so an older host's
 * omission stays tolerated; a present malformed block is a contract violation,
 * never a guessed icon.
 */
function isRuntimeAlias(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.alias === 'string' && row.alias.trim() !== ''
    && typeof row.command === 'string' && row.command.trim() !== '';
}

function isNamedUcs(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.name === 'string' && row.name.trim() !== ''
    && isWorldPoint(row.origin)
    && isWorldPoint(row.xAxis)
    && isWorldPoint(row.yAxis)
    && isWorldPoint(row.zAxis);
}

export function parseCadUcs(value: unknown): CadUcs {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const ucs = value as Record<string, unknown>;
  if (typeof ucs.name !== 'string'
    || ucs.name.trim() === ''
    || !isWorldPoint(ucs.origin)
    || !isWorldPoint(ucs.xAxis)
    || !isWorldPoint(ucs.yAxis)
    || !isWorldPoint(ucs.zAxis)
    || typeof ucs.iconVisible !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadUcs;
}

/**
 * Parse the additive `viewRange` block: one finite world elevation, or
 * `null`/absent when no plan cut is set.
 */
export function parseCadViewRange(value: unknown): CadViewRange | null {
  if (value === null) return null;
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const range = value as Record<string, unknown>;
  for (const key of ['top', 'cut', 'bottom', 'depth']) {
    if (typeof range[key] !== 'number' || !Number.isFinite(range[key])) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  if (range.crop !== undefined && range.crop !== null) {
    if (typeof range.crop !== 'object' || Array.isArray(range.crop)) {
      throw Error('CAD_STATUS_INVALID');
    }
    const crop = range.crop as Record<string, unknown>;
    for (const key of ['minX', 'minY', 'maxX', 'maxY']) {
      if (typeof crop[key] !== 'number' || !Number.isFinite(crop[key])) {
        throw Error('CAD_STATUS_INVALID');
      }
    }
  }
  return value as CadViewRange;
}

/**
 * Parse the additive `viewExtent` block (nested in `currentProperties`): the
 * active 2D viewport's real visible extent. A present block must carry three
 * finite centre coordinates and strictly positive finite height/width; a
 * malformed block is a contract violation, never a guessed view.
 */
export function parseCadViewExtent(value: unknown): CadViewExtent {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const extent = value as Record<string, unknown>;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  if (!finite(extent.centerX) || !finite(extent.centerY) || !finite(extent.centerZ)
    || !finite(extent.height) || !finite(extent.width)
    || (extent.height as number) <= 0 || (extent.width as number) <= 0) {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadViewExtent;
}

/**
 * Parse the pending plugin prompt block.
 *
 * The block is `null` on the host's own "nothing pending" answer; a present
 * object must carry a documented `kind`, a string `message`, a string-only
 * `keywords` list and `error` as a string or `null`. An unknown kind is a
 * contract violation — the chrome must never guess what an answer means.
 */
export function parseCadPendingPrompt(value: unknown): CadPendingPrompt {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const prompt = value as Record<string, unknown>;
  if (typeof prompt.kind !== 'string' || !PENDING_PROMPT_KINDS.has(prompt.kind)
    || typeof prompt.message !== 'string'
    || !Array.isArray(prompt.keywords)
    || !prompt.keywords.every((keyword: unknown) => typeof keyword === 'string')
    || !(prompt.error === null || typeof prompt.error === 'string')) {
    throw Error('CAD_STATUS_INVALID');
  }
  return value as CadPendingPrompt;
}

/** Whether `value` is one well-formed `references[]` row. */
function isReferenceStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const reference = value as Record<string, unknown>;
  return typeof reference.name === 'string'
    && typeof reference.path === 'string'
    && (reference.resolvedPath === null || typeof reference.resolvedPath === 'string')
    && typeof reference.status === 'string'
    && REFERENCE_KINDS.has(reference.status)
    && (reference.reason === null || typeof reference.reason === 'string')
    && typeof reference.overlay === 'boolean'
    && nonNegativeInteger(reference.depth);
}

/** Whether `value` is one well-formed `blocks[]` row. */
function isBlockStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const block = value as Record<string, unknown>;
  return (block.name === null || typeof block.name === 'string')
    && nonNegativeInteger(block.memberCount)
    && (block.basePoint === null || isWorldPoint(block.basePoint));
}

/** Whether `value` is the six real `ATTDEF` flag bits. */
function isBlockAttributeFlags(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const flags = value as Record<string, unknown>;
  return typeof flags.invisible === 'boolean'
    && typeof flags.constant === 'boolean'
    && typeof flags.verify === 'boolean'
    && typeof flags.preset === 'boolean'
    && typeof flags.lockedPosition === 'boolean'
    && typeof flags.annotative === 'boolean';
}

/** Whether `value` is one well-formed `blockAttributes.blocks[].attributes[]` row. */
function isBlockAttributeDefinition(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.tag === 'string'
    && typeof row.prompt === 'string'
    && typeof row.defaultValue === 'string'
    && nonNegativeInteger(row.order)
    && isBlockAttributeFlags(row.flags);
}

/** Whether `value` is one well-formed `blockAttributes.blocks[]` row. */
function isBlockAttributeBlock(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const block = value as Record<string, unknown>;
  return (block.name === null || typeof block.name === 'string')
    && typeof block.blockId === 'string' && block.blockId.trim() !== ''
    && nonNegativeInteger(block.referenceCount)
    && nonNegativeInteger(block.currentSpaceReferenceCount)
    && Array.isArray(block.attributes)
    && block.attributes.every(isBlockAttributeDefinition);
}

/** Whether `value` is one well-formed `blockAttributes.selectedInsert.attributes[]` row. */
function isInsertAttributeValue(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.tag === 'string'
    && (row.prompt === null || typeof row.prompt === 'string')
    && typeof row.value === 'string'
    && isBlockAttributeFlags(row.flags)
    && (row.text === undefined || row.text === null || isInsertAttributeText(row.text))
    && (row.properties === undefined || row.properties === null
      || isInsertAttributeProperties(row.properties));
}

/** Whether `value` is one well-formed stored text-option row. */
function isInsertAttributeText(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const text = value as Record<string, unknown>;
  const finite = (entry: unknown): boolean =>
    typeof entry === 'number' && Number.isFinite(entry);
  return finite(text.height) && (text.height as number) > 0
    && finite(text.rotation)
    && (text.style === null || typeof text.style === 'string')
    && finite(text.widthFactor) && (text.widthFactor as number) > 0
    && (text.hAlign === 'left' || text.hAlign === 'center' || text.hAlign === 'right')
    && (text.vAlign === 'baseline' || text.vAlign === 'bottom'
      || text.vAlign === 'middle' || text.vAlign === 'top')
    && (text.wrapWidth === null
      || (finite(text.wrapWidth) && (text.wrapWidth as number) > 0))
    && finite(text.oblique);
}

/** Whether `value` is one well-formed stored property-token row. */
function isInsertAttributeProperties(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const properties = value as Record<string, unknown>;
  return (properties.layer === null || typeof properties.layer === 'string')
    && typeof properties.color === 'string'
    && typeof properties.linetype === 'string'
    && typeof properties.lineweight === 'string';
}

/** Whether `value` is one well-formed `blockAttributes.selectedInsert` block. */
function isSelectedInsertAttributes(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const insert = value as Record<string, unknown>;
  return typeof insert.entityId === 'string' && insert.entityId.trim() !== ''
    && (insert.block === null || typeof insert.block === 'string')
    && typeof insert.blockId === 'string' && insert.blockId.trim() !== ''
    && Array.isArray(insert.attributes)
    && insert.attributes.every(isInsertAttributeValue);
}

/** Whether `value` is the additive `blockAttributes` read model. */
function isBlockAttributes(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const attributes = value as Record<string, unknown>;
  return Array.isArray(attributes.blocks)
    && attributes.blocks.every(isBlockAttributeBlock)
    && (attributes.selectedInsert === undefined
      || attributes.selectedInsert === null
      || isSelectedInsertAttributes(attributes.selectedInsert));
}

/** Whether `value` is one well-formed group member row. */
function isGroupMember(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const member = value as Record<string, unknown>;
  return typeof member.entityId === 'string'
    && Array.isArray(member.instancePath)
    && member.instancePath.every((id: unknown) => typeof id === 'string');
}

/** Whether `value` is one well-formed `groups[]` row. */
function isGroupStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const group = value as Record<string, unknown>;
  return typeof group.name === 'string'
    && nonNegativeInteger(group.memberCount)
    && Array.isArray(group.members)
    && group.members.every(isGroupMember)
    && group.members.length === group.memberCount;
}

/** Whether `value` is one well-formed `views[]` row. */
function isViewStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const view = value as Record<string, unknown>;
  return typeof view.name === 'string'
    && view.name.trim() !== ''
    && typeof view.is3d === 'boolean'
    && (view.space === 'model' || view.space === 'paper' || view.space === 'block');
}

/** Whether `value` is one well-formed `sourceSurfaces[]` row. */
function isSourceSurface(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  const optionalText = (entry: unknown) => entry === null || typeof entry === 'string';
  return nonNegativeInteger(row.id)
    && (row.kind === 'view' || row.kind === 'sheet' || row.kind === 'viewport')
    && typeof row.name === 'string'
    && row.name.trim() !== ''
    && optionalText(row.number)
    && (row.parent === null || nonNegativeInteger(row.parent))
    && optionalText(row.class)
    && (row.is3d === null || typeof row.is3d === 'boolean')
    && typeof row.hasCamera === 'boolean'
    && typeof row.source === 'string'
    && row.source.trim() !== ''
    && optionalText(row.restore)
    && typeof row.hasView === 'boolean';
}

/** Whether `value` is one well-formed native level row (`levels[]`). */
function isLevel(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.name === 'string'
    && row.name.trim() !== ''
    && typeof row.elevation === 'number'
    && Number.isFinite(row.elevation)
    && typeof row.source === 'string'
    && row.source.trim() !== ''
    && typeof row.editable === 'boolean';
}

/** Whether `value` is a non-empty string (`cad_status` identifier/label). */
function isNonEmptyString(value: unknown): value is string {
  return typeof value === 'string' && value.trim() !== '';
}

/** Whether `value` is one well-formed imported family parameter row. */
function isBimFamilyParameter(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return typeof row.group === 'string'
    && typeof row.name === 'string'
    && typeof row.value === 'string';
}

/** Whether `value` is one well-formed imported family type row. */
function isBimFamilyType(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  return isNonEmptyString(row.id)
    && isNonEmptyString(row.name)
    && (row.category === null || typeof row.category === 'string')
    && (row.class === null || typeof row.class === 'string')
    && isNonEmptyString(row.source)
    && nonNegativeInteger(row.instanceCount)
    && nonNegativeInteger(row.parameterCount)
    && Array.isArray(row.parameters)
    && row.parameters.every(isBimFamilyParameter);
}

/** Whether `value` is one well-formed imported family group. */
function isBimFamily(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const family = value as Record<string, unknown>;
  return isNonEmptyString(family.name)
    && (family.category === null || typeof family.category === 'string')
    && isNonEmptyString(family.source)
    && Array.isArray(family.types)
    && family.types.every(isBimFamilyType);
}

/** Whether `value` is one well-formed image pixel pair. */
function isPixelSize(value: unknown): boolean {
  return Array.isArray(value) && value.length === 2 && value.every(Number.isFinite);
}

/** Whether `value` is one well-formed image clip summary. */
function isImageClip(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const clip = value as Record<string, unknown>;
  return nonNegativeInteger(clip.vertexCount) && typeof clip.inside === 'boolean';
}

/** Whether `value` is one well-formed image display-transfer row. */
function isImageAdjust(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const adjust = value as Record<string, unknown>;
  const percent = (raw: unknown): boolean =>
    nonNegativeInteger(raw) && (raw as number) <= 100;
  return percent(adjust.brightness)
    && percent(adjust.contrast)
    && percent(adjust.fade)
    && typeof adjust.monochrome === 'boolean';
}

/** Whether `value` is one well-formed `dimStyles[]` row. */
function isDimStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  const integer = (raw: unknown): boolean =>
    typeof raw === 'number' && Number.isSafeInteger(raw) && raw >= -32768 && raw <= 32767;
  return typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.current === 'boolean'
    && finite(style.textHeight) && finite(style.arrowSize)
    && finite(style.extOffset) && finite(style.extBeyond)
    && finite(style.textGap) && finite(style.scale)
    && nonNegativeInteger(style.decimals)
    && finite(style.centerMark) && finite(style.linearFactor)
    && finite(style.rounding)
    && typeof style.textStyleName === 'string'
    && (style.textVertical === undefined
      || (nonNegativeInteger(style.textVertical) && (style.textVertical as number) <= 4))
    && (style.postfix === undefined || typeof style.postfix === 'string')
    && (style.suppressExt1 === undefined || typeof style.suppressExt1 === 'boolean')
    && (style.suppressExt2 === undefined || typeof style.suppressExt2 === 'boolean')
    && (style.suppressDim1 === undefined || typeof style.suppressDim1 === 'boolean')
    && (style.suppressDim2 === undefined || typeof style.suppressDim2 === 'boolean')
    && (style.textVerticalPosition === undefined || finite(style.textVerticalPosition))
    && (style.zeroSuppression === undefined || integer(style.zeroSuppression))
    && (style.linearUnitFormat === undefined || integer(style.linearUnitFormat))
    && (style.decimalSeparator === undefined || integer(style.decimalSeparator))
    && (style.textJustification === undefined || integer(style.textJustification))
    && (style.textInsideHorizontal === undefined || typeof style.textInsideHorizontal === 'boolean')
    && (style.textOutsideHorizontal === undefined || typeof style.textOutsideHorizontal === 'boolean')
    && (style.textFit === undefined || integer(style.textFit))
    && (style.textInsideExtensions === undefined || typeof style.textInsideExtensions === 'boolean')
    && (style.textOutsideFlowLine === undefined || typeof style.textOutsideFlowLine === 'boolean')
    && (style.dimLineColor === undefined || integer(style.dimLineColor))
    && (style.extLineColor === undefined || integer(style.extLineColor))
    && (style.textColor === undefined || integer(style.textColor))
    && (style.dimLineExtension === undefined || finite(style.dimLineExtension))
    && (style.dimLineIncrement === undefined || finite(style.dimLineIncrement))
    && (style.continueMode === undefined || typeof style.continueMode === 'boolean')
    && (style.dimLineLinetype === undefined || typeof style.dimLineLinetype === 'string')
    && (style.dimLineLineweight === undefined || typeof style.dimLineLineweight === 'string')
    && (style.extLineLineweight === undefined || typeof style.extLineLineweight === 'string')
    && (style.textFractionScale === undefined || finite(style.textFractionScale))
    && (style.fractionFormat === undefined || integer(style.fractionFormat))
    && (style.arcLengthSymbol === undefined || integer(style.arcLengthSymbol))
    && (style.arrowBlock1 === undefined || typeof style.arrowBlock1 === 'string')
    && (style.arrowBlock2 === undefined || typeof style.arrowBlock2 === 'string')
    && (style.leaderArrowBlock === undefined || typeof style.leaderArrowBlock === 'string');
}

/** Whether `value` is one well-formed `textStyles[]` row. */
function isTextStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  if (!(typeof style.name === 'string' && style.name.trim().length > 0)) return false;
  if (!(Array.isArray(style.resourceKeys)
    && style.resourceKeys.every(key => typeof key === 'string' && key.trim().length > 0))) {
    return false;
  }
  // The extra text-style fields: absent on a host built before they existed, but
  // strictly validated when present so a malformed row is refused instead of
  // reaching the dialog as a defaulted value.
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  const flag = (raw: unknown): boolean => raw === undefined || typeof raw === 'boolean';
  const token = (raw: unknown): boolean => raw === undefined || raw === null
    || (typeof raw === 'string' && raw.trim().length > 0 && !/[\u0000-\u001f\u007f]/.test(raw));
  if (!(token(style.fontName) && token(style.fontStyle) && token(style.bigFont))) return false;
  // The host derives these two states, so a row that disagrees with itself is a
  // reporting bug rather than a value the dialog should show.
  const hasFont = typeof style.fontName === 'string';
  if (style.bigFont !== undefined && style.bigFont !== null && !hasFont) return false;
  if (style.useBigFont === true && (style.bigFont === undefined || style.bigFont === null)) {
    return false;
  }
  if (style.matchOrientation === true && style.annotative !== true) return false;
  return (style.useBigFont === undefined || typeof style.useBigFont === 'boolean')
    && (style.height === undefined || (finite(style.height) && (style.height as number) >= 0))
    && (style.widthFactor === undefined
      || (finite(style.widthFactor) && (style.widthFactor as number) > 0))
    && (style.obliqueAngle === undefined
      || (finite(style.obliqueAngle) && Math.abs(style.obliqueAngle as number) <= 85))
    && flag(style.backwards) && flag(style.upsideDown) && flag(style.vertical)
    && flag(style.annotative) && flag(style.matchOrientation);
}

/** Whether `value` is one well-formed `mleaderStyles[]` row. */
function isMLeaderStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  const path = style.pathType;
  const angle = style.textAngleType;
  return typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.current === 'boolean'
    && (path === 'INVISIBLE' || path === 'STRAIGHT' || path === 'SPLINE')
    && nonNegativeInteger(style.contentType) && (style.contentType as number) <= 3
    && finite(style.textHeight) && finite(style.arrowheadSize)
    && finite(style.landingGap) && finite(style.doglegLength)
    && typeof style.textStyleName === 'string'
    && nonNegativeInteger(style.leftAttachment) && (style.leftAttachment as number) <= 10
    && (angle === 'PARALLEL' || angle === 'HORIZONTAL' || angle === 'OPTIMIZED');
}

/** Whether `value` is one well-formed `scales[]` row. */
function isScaleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const scale = value as Record<string, unknown>;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  return typeof scale.name === 'string' && scale.name.trim().length > 0
    && finite(scale.paperUnits) && finite(scale.drawingUnits) && finite(scale.factor);
}

/** Whether `value` is one well-formed `activeScale` block. */
function isActiveScaleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const active = value as Record<string, unknown>;
  return typeof active.name === 'string' && active.name.trim().length > 0
    && typeof active.value === 'number' && Number.isFinite(active.value)
    && typeof active.named === 'boolean';
}

/** Whether `value` is one well-formed `systemVariables[]` row. */
function isSystemVariableStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const row = value as Record<string, unknown>;
  const nullableString = (raw: unknown): boolean => raw === null || typeof raw === 'string';
  return typeof row.name === 'string' && row.name.trim().length > 0
    && nullableString(row.value) && nullableString(row.kind) && nullableString(row.absent)
    && typeof row.watched === 'boolean'
    && ((row.value === null) !== (row.absent === null))
    && (row.value === null ? row.kind === null : typeof row.kind === 'string');
}

/** Whether `value` is one well-formed `multilineStyles[]` row. */
function isMultilineStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  return typeof style.name === 'string' && style.name.trim().length > 0
    && typeof style.spacing === 'number' && Number.isFinite(style.spacing) && style.spacing > 0
    && typeof style.current === 'boolean';
}

/** Whether `value` is one well-formed `images[]` row. */
function isImageStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const image = value as Record<string, unknown>;
  const space = image.space;
  return typeof image.id === 'string'
    && (space === 'model' || space === 'paper' || space === 'block')
    && (image.spaceId === null || nonNegativeInteger(image.spaceId))
    && (image.file === null || typeof image.file === 'string')
    && isPixelSize(image.pixels)
    && typeof image.visible === 'boolean'
    && (image.clip === null || isImageClip(image.clip))
    && (image.adjust === undefined || isImageAdjust(image.adjust));
}

/** The keys a `cad_status.performance` block must carry when it is present. */
const PERFORMANCE_FIELDS = [
  'cpuPercent',
  'processRssBytes',
  'processVirtualBytes',
  'systemTotalBytes',
  'systemAvailableBytes',
  'gpuMemoryUsedBytes',
  'gpuMemoryPeakBytes',
  'gpuMemoryReservedBytes',
  'vramTotalBytes',
] as const;

/** A metric that is either a real non-negative finite number or `null`. */
function isOptionalMetric(value: unknown): boolean {
  return value === null
    || (typeof value === 'number' && Number.isFinite(value) && value >= 0);
}

/**
 * Validate a present `performance` block.
 *
 * All keys are required when the block exists (the Rust wire always serializes
 * them); a missing key is a contract violation, never a guessed `null`. `null`
 * itself is the host's explicit "no metrics on this carrier".
 */
function parsePerformance(value: unknown): void {
  if (!value || typeof value !== 'object' || Array.isArray(value)) {
    throw Error('CAD_STATUS_INVALID');
  }
  const record = value as Record<string, unknown>;
  if (!PERFORMANCE_FIELDS.every(field => field in record && isOptionalMetric(record[field]))) {
    throw Error('CAD_STATUS_INVALID');
  }
}

export function parseCadStatus(value: unknown): CadStatus {
  // Still unvalidated: every read below goes through this loose record view and
  // the checks themselves are the validator. A non-object short-circuits before
  // any field helper runs, exactly as the guard order below spells out.
  const status = value as Record<string, unknown>;
  const nullableString = (field: string): boolean =>
    status[field] === null || typeof status[field] === 'string';
  const count = (field: string): boolean => nonNegativeInteger(status[field]);
  const camera = status?.camera;
  if (!value || typeof value !== 'object' || Array.isArray(value)
    || !['documentLabel', 'error', 'backend', 'adapter'].every(nullableString)
    || !['loading', 'canOpen', 'canNew', 'canSave', 'canPlot', 'canFit', 'gridEnabled', 'orthoEnabled', 'snapGridEnabled', 'iblEnabled'].every(field => typeof status[field] === 'boolean')
    || !(status.entityCount === null || count('entityCount'))
    || !['importCount', 'frameCount'].every(count)
    || !(camera === null || isCamera(camera))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The payload as the chrome reads it. Only one block can need normalising
  // (the orbit sensitivity, see below), so a valid payload is returned as the
  // very object it came in as.
  let normalized: unknown = value;
  // The grid-snap spacing is required and must be a real, usable spacing: a
  // finite number strictly greater than zero. The host never sends 0/NaN (the
  // session setter refuses those), so a malformed value is a contract violation
  // rather than something to render as a guessed spacing.
  if (!(typeof status.snapSpacing === 'number' && Number.isFinite(status.snapSpacing) && status.snapSpacing > 0)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Live import progress is optional (`null` when idle) but, when present, must
  // be well-formed; a malformed block is never rendered as a guessed bar.
  parseImportProgress(status.importProgress);
  parseOpenProgress(status.openProgress);
  parseOpenSummary(status.openSummary);
  parseSceneLoad(status.sceneLoad);
  parseMake2DProgress(status.make2dProgress);
  parsePointCloudAttachProgress(status.pointCloudAttachProgress);
  parseRecoveryProgress(status.recoveryProgress);
  if (status.documentReady !== undefined && typeof status.documentReady !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  parseCadUnits(status.units);
  // The selection block is always present; a malformed one is rejected outright.
  parseSelection(status.selection);
  // The selection identity is optional for older hosts, but when present it
  // must be a real non-empty string (the chrome keys dismissal on it).
  if (status.selectionKey !== undefined
    && !(typeof status.selectionKey === 'string' && status.selectionKey.length > 0)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Idle hover preview is optional for older hosts, but a present flag must be a
  // real boolean rather than a truthy string the UI would render as "on".
  if (status.hoverPreview !== undefined && typeof status.hoverPreview !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The object-snap master switch is likewise optional for older hosts, but a
  // present flag must be a real boolean; a coercion would show a wrong chip.
  if (status.snapEnabled !== undefined && typeof status.snapEnabled !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The object-snap mode bitcode is optional for older hosts, but when present
  // it must be one integer in 0..=32767: a fractional, negative, oversized or
  // non-numeric value is a contract violation, never a guessed mask.
  if (status.osnapMode !== undefined
    && !(typeof status.osnapMode === 'number'
      && Number.isInteger(status.osnapMode)
      && status.osnapMode >= 0
      && status.osnapMode <= 32767)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The Quick Properties mode is optional for older hosts, but when present it
  // must be one integer in -32768..=32767: fractional, oversized or non-numeric
  // values are contract violations, never a guessed mode. Negative values are
  // valid (off but retained).
  if (status.qpMode !== undefined
    && !(typeof status.qpMode === 'number'
      && Number.isInteger(status.qpMode)
      && status.qpMode >= -32768
      && status.qpMode <= 32767)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The Quick Properties location is optional for older hosts; when present it is
  // exactly 0 (cursor-dependent) or 1 (static).
  if (status.qpLocation !== undefined && status.qpLocation !== 0 && status.qpLocation !== 1) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.selectionCycling !== undefined && parseSelectionCyclingBlock(status.selectionCycling) === null) throw Error('CAD_STATUS_INVALID');
  parsePolarBlocks(status);
  parseDynamicInputBlock(status);
  // The seven dynamic-input preference fields are validated by their own
  // module: absent is tolerated, a malformed value is a contract violation.
  parseDynSettingFields(status);
  // The FIND dialog switches are optional for older hosts (and omitted without
  // a document), but when present both booleans must be real: the checkboxes
  // paint their checked state from this block, so a malformed value is a
  // contract violation rather than a guessed off state.
  if (status.findOptions !== undefined) {
    const findOptions = status.findOptions;
    if (!findOptions || typeof findOptions !== 'object' || Array.isArray(findOptions)
      || typeof (findOptions as Record<string, unknown>).matchCase !== 'boolean'
      || typeof (findOptions as Record<string, unknown>).includeBlocks !== 'boolean') {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  // The current snap candidate kind is optional (`null`/absent when there is no
  // candidate, or on an older host), but a present value must be a real string:
  // a coercion would render a wrong label.
  if (status.snapKind !== undefined && status.snapKind !== null && typeof status.snapKind !== 'string') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The pointer-crosshair gate is optional for older hosts, but a present flag
  // must be a real boolean: a truthy non-boolean would hide the system cursor
  // over a view that draws no crosshair, leaving the pointer invisible.
  if (status.crosshair !== undefined && typeof status.crosshair !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The armed-grip-drag flag is optional for older hosts, but a present value
  // must be a real boolean: a truthy non-boolean would swallow Escape (or, worse,
  // claim a drag that no host gesture owns).
  if (status.gripDrag !== undefined && typeof status.gripDrag !== 'boolean') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The additive `gripSize` block (`GRIPSIZE`) and the polar blocks are
  // validated by their own modules, so this file stays inside the code-size
  // gate; both tolerate an absent block and refuse a malformed one.
  parseGripSizeBlock(status);
  // The additive `gripSession` block (a hot handle and its mode) is validated by
  // the module that reads it: absent is the host's own "no hot handle", and a
  // present block is strict (an unknown mode token or a capability list that is
  // not an array of known tokens is a contract violation, never coerced).
  parseGripSessionBlock(status);
  // The additive table blocks (`tableStyle`, `tableCell`) are validated by their
  // own module: both tolerate an absent block and refuse a malformed one, so an
  // address the host could not have validated never reaches the ribbon.
  parseTableCellBlock(status);
  // The carrier profile. The block is optional as a whole: a recorded pre-P1
  // payload has no `hostProfile` at all, and it must still parse — the readers
  // then apply the documented legacy
  // defaults (`native-below`, palettes available, standard views undeclared)
  // rather than a guessed capability. When the block is present, every key it
  // carries is validated against the frozen JSON contract: an unknown
  // `surfaceMode`/`documentOwner`, a non-boolean palette flag or a non-array
  // standard-view list is a contract violation, never a value to coerce.
  const hostProfile = status.hostProfile;
  if (hostProfile !== undefined) {
    if (!hostProfile || typeof hostProfile !== 'object' || Array.isArray(hostProfile)) {
      throw Error('CAD_STATUS_INVALID');
    }
    const profile = hostProfile as Record<string, unknown>;
    if (profile.surfaceMode !== undefined
      && profile.surfaceMode !== 'native-below' && profile.surfaceMode !== 'dom-canvas') {
      throw Error('CAD_STATUS_INVALID');
    }
    if (profile.documentOwner !== undefined
      && profile.documentOwner !== 'native' && profile.documentOwner !== 'wasm') {
      throw Error('CAD_STATUS_INVALID');
    }
    if (profile.palettesAvailable !== undefined && typeof profile.palettesAvailable !== 'boolean') {
      throw Error('CAD_STATUS_INVALID');
    }
    // `null` is the declared "no standard views are known" answer: it means the
    // carrier never declared a list and keeps the historic allow-all rule. An
    // array is authoritative (including `[]`, which declares none), so anything
    // other than `null` or an array of strings is rejected here.
    if (profile.standardViews !== undefined && profile.standardViews !== null) {
      if (!Array.isArray(profile.standardViews)
        || !profile.standardViews.every((key: unknown) => typeof key === 'string')) {
        throw Error('CAD_STATUS_INVALID');
      }
    }
    // The orbit capability: its own reader validates it (`cad/host-profile.ts`).
    parseOrbitCapability(profile.orbit);
    if (profile.readOnly !== undefined && typeof profile.readOnly !== 'boolean') {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  // The additive layout/reference blocks: absent is the older-host answer
  // (`[]` / model / `[]`), but a present block is validated strictly so a
  // malformed row can never become a guessed tab or reference state.
  if (status.layouts !== undefined
    && (!Array.isArray(status.layouts) || !status.layouts.every(isLayoutTab))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.drawingBom !== undefined && status.drawingBom !== null && !isDrawingBom(status.drawingBom)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.activeSpace !== undefined && !isActiveSpace(status.activeSpace)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.references !== undefined
    && (!Array.isArray(status.references) || !status.references.every(isReferenceStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.blocks !== undefined
    && (!Array.isArray(status.blocks) || !status.blocks.every(isBlockStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Additive: omitted without a document (and by an older host). A present
  // block is validated strictly so a malformed row can never become a guessed
  // definition or value in the manager/editor.
  if (status.blockAttributes !== undefined && status.blockAttributes !== null
    && !isBlockAttributes(status.blockAttributes)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.groups !== undefined
    && (!Array.isArray(status.groups) || !status.groups.every(isGroupStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.images !== undefined
    && (!Array.isArray(status.images) || !status.images.every(isImageStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.dimStyles !== undefined
    && (!Array.isArray(status.dimStyles) || !status.dimStyles.every(isDimStyleStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.mleaderStyles !== undefined
    && (!Array.isArray(status.mleaderStyles)
      || !status.mleaderStyles.every(isMLeaderStyleStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.textStyles !== undefined
    && (!Array.isArray(status.textStyles) || !status.textStyles.every(isTextStyleStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.scales !== undefined
    && (!Array.isArray(status.scales) || !status.scales.every(isScaleStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.activeScale !== undefined && status.activeScale !== null
    && !isActiveScaleStatus(status.activeScale)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.multilineStyles !== undefined
    && (!Array.isArray(status.multilineStyles)
      || !status.multilineStyles.every(isMultilineStyleStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.systemVariables !== undefined
    && (!Array.isArray(status.systemVariables)
      || !status.systemVariables.every(isSystemVariableStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.tableStyle !== undefined && status.tableStyle !== null
    && !isTableStyleStatus(status.tableStyle)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.views !== undefined
    && (!Array.isArray(status.views) || !status.views.every(isViewStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.sourceSurfaces !== undefined
    && (!Array.isArray(status.sourceSurfaces)
      || !status.sourceSurfaces.every(isSourceSurface))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.levels !== undefined
    && (!Array.isArray(status.levels) || !status.levels.every(isLevel))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.bimFamilies !== undefined
    && (!Array.isArray(status.bimFamilies) || !status.bimFamilies.every(isBimFamily))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Performance metrics are optional (an older host, or a carrier that publishes
  // none), but a present block must be well-formed: a malformed number is never
  // rendered as a measured value.
  if (status.performance !== undefined && status.performance !== null) {
    parsePerformance(status.performance);
  }
  // The UI theme is optional for a recorded pre-theme payload; a present value
  // must be one of the two documented names (never a free-form CSS token).
  if (status.theme !== undefined && status.theme !== 'dark' && status.theme !== 'light') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The ViewCube orientation is optional (`null`/absent when the host cannot
  // report one), but a present block must be a real finite camera basis.
  if (status.view !== undefined) parseCadViewOrientation(status.view);
  if (status.viewRange !== undefined) parseCadViewRange(status.viewRange);
  // The active UCS is additive (`ucs` absent on older hosts), but a present
  // block must carry finite vectors and a real icon switch: malformed axes are
  // never projected into a guessed icon.
  if (status.ucs !== undefined) parseCadUcs(status.ucs);
  // Additive current-property tokens (Properties palette empty state): absent on
  // older hosts, but a present block must carry one real `COLOR` ACI token.
  if (status.currentProperties !== undefined && status.currentProperties !== null) {
    const current = status.currentProperties as Record<string, unknown>;
    if (!current || typeof current !== 'object' || Array.isArray(current)
      || !Number.isSafeInteger(current.colorAci)
      || (current.colorAci as number) < 0 || (current.colorAci as number) > 256) {
      throw Error('CAD_STATUS_INVALID');
    }
    const optionalString = (field: string): boolean =>
      current[field] === undefined || (typeof current[field] === 'string');
    const optionalStringList = (field: string): boolean =>
      current[field] === undefined
      || (Array.isArray(current[field]) && (current[field] as unknown[]).every(entry => typeof entry === 'string'));
    const optionalPositiveNumber = (field: string): boolean =>
      current[field] === undefined
      || (typeof current[field] === 'number'
        && Number.isFinite(current[field] as number)
        && (current[field] as number) > 0);
    if (!optionalString('linetype') || !optionalStringList('linetypeOptions')
      || !optionalString('lineweight') || !optionalStringList('lineweightOptions')
      || !optionalString('transparency') || !optionalStringList('transparencyOptions')
      || !optionalPositiveNumber('linetypeScale')
      || !optionalString('textStyle') || !optionalStringList('textStyleOptions')
      || !optionalPositiveNumber('textHeight')) {
      throw Error('CAD_STATUS_INVALID');
    }
    if (current.viewExtent !== undefined) parseCadViewExtent(current.viewExtent);
  }
  if (status.ucsNamed !== undefined
    && (!Array.isArray(status.ucsNamed) || !status.ucsNamed.every(isNamedUcs))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.runtimeAliases !== undefined
    && (!Array.isArray(status.runtimeAliases)
      || !status.runtimeAliases.every(isRuntimeAlias))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The pending plugin prompt is optional (`null`/absent when none is open), but
  // a present block must be complete and its kind documented: this block is what
  // routes the user's next line as *answer data*, so a malformed one is refused
  // outright rather than coerced into a guessed prompt.
  if (status.pendingPrompt !== undefined && status.pendingPrompt !== null) {
    parseCadPendingPrompt(status.pendingPrompt);
  }
  // The navigation switches are optional for an older host, but a present block
  // must be complete: a partial block would hide a real host state. The one
  // normalising field is the orbit sensitivity, read as 100 when malformed; the
  // status is then a copy of the payload with that block replaced, so readers see
  // the value the chrome acts on.
  if (status.navigation !== undefined) {
    const navigation = parseCadNavigation(status.navigation);
    if (navigation !== status.navigation) {
      normalized = { ...(value as Record<string, unknown>), navigation };
    }
  }
  // The cursor's world coordinate is required: `null` (no reliable 2D cursor) or
  // exactly three finite numbers. Anything else is rejected outright — a
  // malformed point (a string, a 2-element array, a NaN) is never rendered as a
  // drawing coordinate the host did not compute.
  if (!(status.cursorWorld === null || isWorldPoint(status.cursorWorld))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The active-tool block is `null`/absent when no tool runs, and an object when
  // one does. Its text-step flag (ADR 0019 A.2) is optional for older hosts, but
  // a present value must be a real boolean: a truthy non-boolean must never open
  // the text prompt, and the field — not the tool key or point count — is what
  // decides that mode.
  const tool = status.tool;
  if (tool !== undefined && tool !== null && (typeof tool !== 'object' || Array.isArray(tool))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (tool !== undefined && tool !== null) {
    const awaitingText = (tool as Record<string, unknown>).awaiting_text;
    if (awaitingText !== undefined && typeof awaitingText !== 'boolean') {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  return normalized as CadStatus;
}
