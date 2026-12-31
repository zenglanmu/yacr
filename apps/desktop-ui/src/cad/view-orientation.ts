// Split out of `cad-status-parse.ts` (piece 2) to keep both files within the 500-line gate.
import { parseSelection } from './selection-wire.ts';
import { parseOrbitCapability } from './host-profile.ts';
import { parseCadUnits } from './units-format.ts';
import { parsePolarBlocks } from './cad-status-parse-polar.ts';
import { parseDynamicInputBlock } from './cad-status-parse-dyn-input.ts';
import { parseDynSettingFields } from './cad-status-parse-dyn-settings.ts';
import { parseGripSizeBlock } from './cad-status-parse-grip.ts';
import { parseGripSessionBlock } from './grip-session.ts';
import { parseTableCellBlock } from './cad-status-parse-table.ts';
import { isInsertAttributeProperties, isInsertAttributeText } from './cad-status-parse-attributes.ts';
import { isValidStyleUsage } from './cad-status-parse-styles.ts';
import { isMLeaderStyleStatus } from './cad-status-parse-mleader-style.ts';
import { isDimStyleStatus } from './cad-status-parse-dim-style.ts';
import { parseCadNavigation } from './navigation.ts';
import { parseOpenProgress, parseOpenSummary } from './open-progress.ts';
import { parseSceneLoad } from './scene-load.ts';
import { parseMake2DProgress } from './make2d-progress.ts';
import { parsePointCloudAttachProgress } from './pointcloud-progress.ts';
import { parseRecoveryProgress } from './recovery-progress.ts';
import type { CadImportProgress } from './open-progress.ts';
import { isActiveSpace, isDrawingBom, isLayoutTab, isRevisions } from './drawing-status.ts';
import type {
  CadCamera, CadPendingPrompt, CadUcs, CadViewExtent, CadViewOrientation, CadViewRange, WorldPoint,
} from './cad-status-types.ts';
import { type CadStatus } from './cad-status-shape.ts';
import { parseSelectionCyclingBlock } from './cad-status-parse-selection-cycling.ts';
import { parsePickAddStatus } from './cad-status-parse-pickadd.ts';
import { parseViewportStatusBlocks } from './cad-status-parse-viewport.ts';
import { parseStatusFonts } from './cad-status-parse-fonts.ts';
import { parseUiConfigBlock } from './quick-properties-config.ts';
import { isViewStatus } from './cad-status-parse-views.ts';
import { isWeldProfiles } from './cad-status-parse-weld-profile.ts';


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
    || typeof ucs.iconVisible !== 'boolean'
    || (ucs.workPlaneVisible !== undefined
      && typeof ucs.workPlaneVisible !== 'boolean')) {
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
    && nonNegativeInteger(reference.depth)
    && (reference.size === undefined || reference.size === null || nonNegativeInteger(reference.size))
    && (reference.pathType === undefined
      || reference.pathType === null
      || reference.pathType === 'full'
      || reference.pathType === 'relative'
      || reference.pathType === 'none');
}

/** Whether `value` is one well-formed dynamic-block parameter scalar value. */
function isDynamicBlockParameterValue(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const scalar = value as Record<string, unknown>;
  switch (scalar.kind) {
    case 'real':
      return typeof scalar.value === 'number' && Number.isFinite(scalar.value);
    case 'text':
      return typeof scalar.value === 'string';
    case 'integer':
      return typeof scalar.value === 'number' && Number.isSafeInteger(scalar.value);
    case 'empty':
      return scalar.value === undefined;
    default:
      return false;
  }
}

/** Whether `value` is one well-formed `blocks[].dynamicParameters[]` row. */
function isDynamicBlockParameter(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const parameter = value as Record<string, unknown>;
  return typeof parameter.name === 'string'
    && typeof parameter.description === 'string'
    && typeof parameter.typeCode === 'number' && Number.isInteger(parameter.typeCode)
    && typeof parameter.units === 'number' && Number.isInteger(parameter.units)
    && isDynamicBlockParameterValue(parameter.value)
    && Array.isArray(parameter.allowedValues)
    && parameter.allowedValues.every(isDynamicBlockParameterValue)
    && typeof parameter.readOnly === 'boolean'
    && typeof parameter.show === 'boolean'
    && typeof parameter.visible === 'boolean'
    && (parameter.parameterHandle === null
      || (typeof parameter.parameterHandle === 'number'
        && Number.isSafeInteger(parameter.parameterHandle)
        && parameter.parameterHandle >= 0))
    && typeof parameter.sourceUnresolved === 'boolean';
}

/** Whether `value` is one well-formed `blocks[]` row. */
function isBlockStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const block = value as Record<string, unknown>;
  return (block.name === null || typeof block.name === 'string')
    && nonNegativeInteger(block.memberCount)
    && (block.basePoint === null || isWorldPoint(block.basePoint))
    && (block.dynamicParameters === undefined
      || (Array.isArray(block.dynamicParameters)
        && block.dynamicParameters.every(isDynamicBlockParameter)));
}

/**
 * Whether `value` is the six real `ATTDEF` group-70 flag bits plus the
 * optional minor-74 `multipleLines` flag (absent on an older host).
 */
function isBlockAttributeFlags(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const flags = value as Record<string, unknown>;
  return typeof flags.invisible === 'boolean'
    && typeof flags.constant === 'boolean'
    && typeof flags.verify === 'boolean'
    && typeof flags.preset === 'boolean'
    && typeof flags.lockedPosition === 'boolean'
    && typeof flags.annotative === 'boolean'
    && (flags.multipleLines === undefined
      || typeof flags.multipleLines === 'boolean');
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

/** Whether `value` is one well-formed `blockAttributes.selectedInsert` block. */
function isSelectedInsertAttributes(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const insert = value as Record<string, unknown>;
  return typeof insert.entityId === 'string' && insert.entityId.trim() !== ''
    && (insert.block === null || typeof insert.block === 'string')
    && typeof insert.blockId === 'string' && insert.blockId.trim() !== ''
    && Array.isArray(insert.attributes)
    && insert.attributes.every(isInsertAttributeValue)
    && (insert.dynamicParameters === undefined
      || (Array.isArray(insert.dynamicParameters)
        && insert.dynamicParameters.every(isDynamicBlockParameter)));
}

/** Whether `value` is the additive `blockAttributes` read model. */
function isBlockAttributes(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const attributes = value as Record<string, unknown>;
  return Array.isArray(attributes.blocks)
    && attributes.blocks.every(isBlockAttributeBlock)
    && (attributes.selectedInsert === undefined
      || attributes.selectedInsert === null
      || isSelectedInsertAttributes(attributes.selectedInsert))
    && (attributes.applyChangesToExistingReferences === undefined
      || typeof attributes.applyChangesToExistingReferences === 'boolean');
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

/** Whether `value` is one well-formed `textStyles[]` row. */
function isTextStyleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const style = value as Record<string, unknown>;
  if (!(typeof style.name === 'string' && style.name.trim().length > 0)) return false;
  if (!isValidStyleUsage(style)) return false;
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

/** Whether `value` is one well-formed `scales[]` row. */
function isScaleStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const scale = value as Record<string, unknown>;
  const finite = (raw: unknown): boolean => typeof raw === 'number' && Number.isFinite(raw);
  return typeof scale.name === 'string' && scale.name.trim().length > 0
    && finite(scale.paperUnits) && finite(scale.drawingUnits) && finite(scale.factor);
}
export { IMPORT_PHASES, PENDING_PROMPT_KINDS, REFERENCE_KINDS, isBimFamily, isBimFamilyParameter, isBimFamilyType, isBlockAttributeBlock, isBlockAttributeDefinition, isBlockAttributeFlags, isBlockAttributes, isBlockStatus, isCamera, isGroupMember, isGroupStatus, isImageAdjust, isImageClip, isInsertAttributeValue, isLevel, isNamedUcs, isNonEmptyString, isPixelSize, isReferenceStatus, isRuntimeAlias, isScaleStatus, isSelectedInsertAttributes, isSourceSurface, isTextStyleStatus, isWorldPoint, nonNegativeInteger, parseImportProgress };
