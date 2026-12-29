// Split out of `cad-status-parse.ts` (piece 3) to keep both files within the 500-line gate.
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

import { IMPORT_PHASES, PENDING_PROMPT_KINDS, REFERENCE_KINDS, isBimFamily, isBimFamilyParameter, isBimFamilyType, isBlockAttributeBlock, isBlockAttributeDefinition, isBlockAttributeFlags, isBlockAttributes, isBlockStatus, isCamera, isGroupMember, isGroupStatus, isImageAdjust, isImageClip, isInsertAttributeValue, isLevel, isNamedUcs, isNonEmptyString, isPixelSize, isReferenceStatus, isRuntimeAlias, isScaleStatus, isSelectedInsertAttributes, isSourceSurface, isTextStyleStatus, isWorldPoint, nonNegativeInteger, parseCadPendingPrompt, parseCadUcs, parseCadViewExtent, parseCadViewOrientation, parseCadViewRange, parseImportProgress } from "./view-orientation.ts";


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
export { PERFORMANCE_FIELDS, isActiveScaleStatus, isImageStatus, isMultilineStyleStatus, isOptionalMetric, isSystemVariableStatus, parsePerformance };
