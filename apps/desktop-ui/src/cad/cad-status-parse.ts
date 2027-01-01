// The runtime validator the chrome runs on every status payload.
import { parseSelection } from './selection-wire.ts';
import { parseOrbitCapability } from './host-profile.ts';
import { parseCadUnits } from './units-format.ts';
import { parsePolarBlocks } from './cad-status-parse-polar.ts';
import { parseDynamicInputBlock } from './cad-status-parse-dyn-input.ts';
import { parseDynSettingFields } from './cad-status-parse-dyn-settings.ts';
import { parseGripSizeBlock } from './cad-status-parse-grip.ts';
import { parseGripSessionBlock } from './grip-session.ts';
import { parseLayerStatesBlock } from './cad-status-parse-layer-states.ts';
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
import { isAssemblies } from './cad-status-parse-assemblies.ts';
import { IMPORT_PHASES, PENDING_PROMPT_KINDS, REFERENCE_KINDS, isBimFamily, isBimFamilyParameter, isBimFamilyType, isBlockAttributeBlock, isBlockAttributeDefinition, isBlockAttributeFlags, isBlockAttributes, isBlockStatus, isCamera, isGroupMember, isGroupStatus, isImageAdjust, isImageClip, isInsertAttributeValue, isLevel, isNamedUcs, isNonEmptyString, isPixelSize, isReferenceStatus, isRuntimeAlias, isScaleStatus, isSelectedInsertAttributes, isSourceSurface, isTextStyleStatus, isWorldPoint, nonNegativeInteger, parseCadPendingPrompt, parseCadUcs, parseCadViewExtent, parseCadViewOrientation, parseCadViewRange, parseImportProgress } from "./view-orientation.ts";
import { PERFORMANCE_FIELDS, isActiveScaleStatus, isImageStatus, isMultilineStyleStatus, isOptionalMetric, isSystemVariableStatus, parsePerformance } from "./active-scale.ts";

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
  // The mechanical document context is optional for older hosts and omitted
  // without a document. A present value must be a string; an unknown token is
  // tolerated and ignored by the Simplified Interface (part fallback), never a
  // guessed context and never a reason to reject the whole status.
  if (status.documentKind !== undefined
    && status.documentKind !== null
    && typeof status.documentKind !== 'string') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The active drawing sheet's standard paper format is optional for older
  // hosts and omitted when no standard frame is active. A present value must
  // be a string; an unknown token is tolerated (the panel simply matches none
  // of its offered formats), never a guessed highlight.
  if (status.sheetFormat !== undefined
    && status.sheetFormat !== null
    && typeof status.sheetFormat !== 'string') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The active workset name is optional for older hosts and omitted when the
  // drawing stores no worksets record. A present value must be a string (the
  // host's stored name is validated); `null` reads as "no worksets".
  if (status.activeWorkset !== undefined
    && status.activeWorkset !== null
    && typeof status.activeWorkset !== 'string') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The project workset list is optional for older hosts and omitted when the
  // drawing stores no worksets record. When present it must be an array of
  // strings (an empty array is legal); any other type is refused.
  if (status.worksets !== undefined
    && (!Array.isArray(status.worksets)
      || status.worksets.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The document view-template names are optional for older hosts and omitted
  // when the drawing stores no view-template table. When present they must be
  // an array of strings (an empty array is legal); `null`, a non-array or any
  // non-string element is refused, never coerced.
  if (status.viewTemplates !== undefined
    && (!Array.isArray(status.viewTemplates)
      || status.viewTemplates.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The document view-filter names are optional for older hosts and omitted
  // when the drawing stores no view-filter table. When present they must be an
  // array of strings (an empty array is legal); `null`, a non-array or any
  // non-string element is refused, never coerced.
  if (status.viewFilters !== undefined
    && (!Array.isArray(status.viewFilters)
      || status.viewFilters.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The session's active view-filter names are optional for older hosts and
  // omitted when no filter is active. When present they must be an array of
  // strings (an empty array is legal); `null`, a non-array or any non-string
  // element is refused, never coerced.
  if (status.activeViewFilters !== undefined
    && (!Array.isArray(status.activeViewFilters)
      || status.activeViewFilters.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The document global parameters are optional for older hosts and omitted
  // when the drawing stores no global-parameter table. When present they must
  // be an array of `name = value` strings (an empty array is legal); `null`, a
  // non-array or any non-string element is refused, never coerced.
  if (status.globalParameters !== undefined
    && (!Array.isArray(status.globalParameters)
      || status.globalParameters.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The document keynote library is optional for older hosts and omitted when
  // the drawing stores no keynote-library table. When present it must be an
  // array of `key = text` strings (an empty array is legal); `null`, a
  // non-array or any non-string element is refused, never coerced.
  if (status.keynoteLibrary !== undefined
    && (!Array.isArray(status.keynoteLibrary)
      || status.keynoteLibrary.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The document project information is optional for older hosts and omitted
  // when the drawing stores no project-info record; `null` reads as "no
  // project information". When present it must be a plain object whose
  // present known fields are strings; a non-object or a non-string field is
  // refused, never coerced. Unknown keys are ignored for forward compatibility.
  if (status.projectInfo !== undefined && status.projectInfo !== null) {
    if (typeof status.projectInfo !== 'object' || Array.isArray(status.projectInfo)) {
      throw Error('CAD_STATUS_INVALID');
    }
    const info = status.projectInfo as Record<string, unknown>;
    for (const field of ['name', 'number', 'client', 'address', 'status', 'issueDate', 'author']) {
      if (info[field] !== undefined && typeof info[field] !== 'string') {
        throw Error('CAD_STATUS_INVALID');
      }
    }
  }
  // The active design option name is optional for older hosts and omitted when
  // the drawing stores no design-options record. A present value must be a
  // string (the host's stored name is validated); `null` reads as "no design
  // options".
  if (status.activeDesignOption !== undefined
    && status.activeDesignOption !== null
    && typeof status.activeDesignOption !== 'string') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The design option list is optional for older hosts and omitted when the
  // drawing stores no design-options record. When present it must be an array
  // of strings (an empty array is legal); any other type is refused.
  if (status.designOptions !== undefined
    && (!Array.isArray(status.designOptions)
      || status.designOptions.some(entry => typeof entry !== 'string'))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // The session view detail level is optional for older hosts and omitted when
  // there is no session, but when present it must be one of the three real
  // tokens: `null`, another string or a non-string never becomes a guessed
  // highlight.
  if (status.detailLevel !== undefined
    && status.detailLevel !== 'coarse'
    && status.detailLevel !== 'medium'
    && status.detailLevel !== 'fine') {
    throw Error('CAD_STATUS_INVALID');
  }
  // The canvas anti-aliasing token is optional for older hosts, but a present
  // value must be one of the three real schema tokens: a guess would show a
  // wrong anti-aliasing state in Model Info.
  if (status.msaaMode !== undefined
    && status.msaaMode !== 'off' && status.msaaMode !== '2x' && status.msaaMode !== '4x') {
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
  // The additive `gripSession` block is strict when present; absent means "no hot handle".
  parseGripSessionBlock(status);
  // The additive `clipboard` block publishes the session's in-process clipboard
  // size. Absent keeps "not published" (older host / no session); when present
  // the length must be a real non-negative safe integer, so the menu's empty
  // gate is never built on a coerced number.
  if (status.clipboard !== undefined) {
    const clipboard = status.clipboard;
    if (!clipboard || typeof clipboard !== 'object' || Array.isArray(clipboard)
      || !nonNegativeInteger((clipboard as Record<string, unknown>).length)) {
      throw Error('CAD_STATUS_INVALID');
    }
  }
  // The additive `layerStates` block publishes the session's named-layer-state
  // store summary. Absent keeps "not published" (older host / no session); a
  // present block is validated strictly by its own module so the manager's
  // layer counts and restore masks never come from a coerced value.
  parseLayerStatesBlock(status);
  // The additive `uiConfig` block is strict when present; older hosts omit it.
  parseUiConfigBlock(status);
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
  if (status.revisions !== undefined && !isRevisions(status.revisions)) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.activeSpace !== undefined && !isActiveSpace(status.activeSpace)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Additive layout-viewport blocks: absent on older hosts, strictly checked
  // when present (a malformed `off` or `maxActiveViewports` is never coerced).
  parseViewportStatusBlocks(status);
  if (status.references !== undefined
    && (!Array.isArray(status.references) || !status.references.every(isReferenceStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (status.blocks !== undefined
    && (!Array.isArray(status.blocks) || !status.blocks.every(isBlockStatus))) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Additive: the document weldment profile catalog is omitted while empty
  // (and by an older host); a present block is strictly validated so a
  // malformed row never becomes a listed profile.
  if (status.weldProfiles !== undefined && !isWeldProfiles(status.weldProfiles)) {
    throw Error('CAD_STATUS_INVALID');
  }
  // Additive: the document assembly rows (`{ name, memberCount }`) are always
  // an array from the current host (empty when none), and an older host omits
  // the key. When present, a non-array or any malformed row is a contract
  // violation, never coerced into an empty list.
  if (status.assemblies !== undefined && !isAssemblies(status.assemblies)) {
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
  if (status.fonts !== undefined && status.fonts !== null) parseStatusFonts(status.fonts);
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
  parsePickAddStatus(status.systemVariables);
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
  // The session-scoped Flag tool parameters (`cad_status.toolParameters`) are
  // optional for an older host or a no-session status, but a present block is a
  // flat map of flag machine keys to real booleans: a non-object, an array,
  // `null` or any non-boolean value is a contract violation, never coerced into
  // a guessed switch state. Missing keys (an older host's smaller flag set) and
  // unknown boolean keys are tolerated.
  if (status.toolParameters !== undefined) {
    const parameters = status.toolParameters;
    if (!parameters || typeof parameters !== 'object' || Array.isArray(parameters)) {
      throw Error('CAD_STATUS_INVALID');
    }
    for (const value of Object.values(parameters as Record<string, unknown>)) {
      if (typeof value !== 'boolean') {
        throw Error('CAD_STATUS_INVALID');
      }
    }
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
export { parseCadPendingPrompt, parseCadUcs, parseCadViewExtent, parseCadViewOrientation, parseCadViewRange } from "./view-orientation.ts";
