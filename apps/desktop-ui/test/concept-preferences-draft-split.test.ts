// Preferences draft helper split structure (rounds 163, 168 and 176).
//
// The settings vocabulary (real keys, numeric bounds, staged shapes, exact-text
// parsers and snapshot coercion helpers) lives in preferences-draft-defaults.ts;
// the snapshot mapping and fresh-draft seeding live in
// preferences-draft-settings.ts; the changed-settings write plan lives in
// preferences-draft-transitions.ts; the adopt transition, per-field staging,
// dirty check, toolbar commit and reset stay in preferences-draft.ts, which
// re-exports the vocabulary, the settings helper and the write plan. This suite
// pins the named exports and the one-way imports so the files cannot grow back
// across the ceiling or import each other cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the draft defaults module owns the settings vocabulary and the draft re-exports it', async () => {
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const background = await readModule('domains/concept/preferences-draft-background.ts');
  const gpu = await readModule('domains/concept/preferences-draft-gpu.ts');
  const exportDefaults = await readModule('domains/concept/preferences-draft-export-defaults.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');

  for (const name of [
    'RECOVERY_INTERVAL_SETTING',
    'ZOOM_WHEEL_SETTING',
    'GRID_SETTING',
    'AXES_SETTING',
    'SELECTION_HIGHLIGHT_SETTING',
    'SNAP_HINTS_SETTING',
    'SNAP_ENABLED_SETTING',
    'HOVER_PREVIEW_SETTING',
    'CROSSHAIR_SIZE_SETTING',
    'PICKBOX_SIZE_SETTING',
    'APERTURE_SIZE_SETTING',
    'GRIP_SIZE_SETTING',
    'GRIP_OBJ_LIMIT_SETTING',
    'SNAP_SPACING_SETTING',
    'LEFT_DRAG_PANS_SETTING',
    'ORBIT_SENSITIVITY_SETTING',
    'PINCH_PAN_DEADZONE_SETTING',
    'PINCH_ZOOM_DEADZONE_SETTING',
    'PINCH_SWITCH_CHANNEL_SETTING',
    'NAVBAR_VISIBLE_SETTING',
    'VIEW_CUBE_IN_2D_SETTING',
    'VIEW_CUBE_IN_3D_SETTING',
    'WGPU_BACKEND_SETTING',
    'FONTS_DIR_SETTING',
    'FONTS_DIR_OVERRIDE_FIELD',
    'REF_PATH_TYPE_SETTING',
    'REF_PATH_TYPE_CHOICES',
    'CROSSHAIR_PERCENT_FIELD',
    'RECOVERY_SECONDS_MAX',
    'CROSSHAIR_SIZE_MIN',
    'CROSSHAIR_SIZE_MAX',
    'PICKBOX_SIZE_MIN',
    'PICKBOX_SIZE_MAX',
    'APERTURE_SIZE_MIN',
    'APERTURE_SIZE_MAX',
    'GRIP_SIZE_MIN',
    'GRIP_SIZE_MAX',
    'GRIP_OBJ_LIMIT_MIN',
    'GRIP_OBJ_LIMIT_MAX',
    'SNAP_SPACING_MIN',
    'SNAP_SPACING_MAX',
    'ORBIT_SENSITIVITY_MIN',
    'ORBIT_SENSITIVITY_MAX',
    'PINCH_PAN_DEADZONE_MIN',
    'PINCH_PAN_DEADZONE_MAX',
    'PINCH_ZOOM_DEADZONE_MIN',
    'PINCH_ZOOM_DEADZONE_MAX',
    'DEFAULT_RECOVERY_SECONDS',
    'GPU_STORAGE_DISABLED_SETTING',
    'GPU_BUDGET_PERCENT_SETTING',
    'GPU_BUDGET_PERCENT_MIN',
    'GPU_BUDGET_PERCENT_MAX',
    'WGPU_BACKEND_CHOICES',
    'MSAA_MODE_SETTING',
    'MSAA_MODE_CHOICES',
    'THEME_SETTING',
    'THEME_SETTING_CHOICES',
    'BACKGROUND_MODEL_SETTING',
    'BACKGROUND_PAPER_SETTING',
  ]) {
    assert.match(defaults, new RegExp(`export const ${name}\\b`), `${name} is defined in the defaults module`);
    assert.doesNotMatch(draft, new RegExp(`export const ${name}\\b`), `${name} is not redefined by the draft`);
  }
  for (const name of [
    'isWgpuBackend',
    'isMsaaMode',
    'isTheme',
    'isRefPathType',
    'parseRecoverySeconds',
    'parseCrosshairSize',
    'parsePickboxSize',
    'parseApertureSize',
    'parseGripSize',
    'parseGripObjLimit',
    'parseSnapSpacing',
    'parseOrbitSensitivity',
    'parseGpuBudgetPercent',
    'parsePinchPanDeadzone',
    'parsePinchZoomDeadzone',
  ]) {
    assert.match(defaults, new RegExp(`export function ${name}\\(`), `${name} is a named helper export`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  for (const name of [
    'ConceptWgpuBackend',
    'ConceptMsaaMode',
    'ConceptTheme',
    'ConceptRefPathType',
    'ConceptPreferencesSettings',
    'ConceptPreferenceWrite',
    'ConceptPreferencesDraft',
    'ConceptPreferencesPlan',
    'ConceptPreferencesPathAddResult',
    'ConceptPreferencesStagedSettings',
  ]) {
    const declaration = name === 'ConceptWgpuBackend' || name === 'ConceptMsaaMode' || name === 'ConceptTheme' || name === 'ConceptRefPathType' || name === 'ConceptPreferenceWrite'
      ? 'export type'
      : 'export interface';
    assert.match(defaults, new RegExp(`${declaration} ${name}`), `${name} is declared in the defaults module`);
    assert.doesNotMatch(draft, new RegExp(`${declaration} ${name}`), `${name} is not redeclared by the draft`);
  }

  const valueReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-defaults\.ts';/);
  assert.ok(valueReexport, 'the draft re-exports the defaults value names');
  const valueNames = valueReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'RECOVERY_INTERVAL_SETTING',
    'ZOOM_WHEEL_SETTING',
    'GRID_SETTING',
    'AXES_SETTING',
    'SELECTION_HIGHLIGHT_SETTING',
    'SNAP_HINTS_SETTING',
    'SNAP_ENABLED_SETTING',
    'HOVER_PREVIEW_SETTING',
    'CROSSHAIR_SIZE_SETTING',
    'PICKBOX_SIZE_SETTING',
    'APERTURE_SIZE_SETTING',
    'GRIP_SIZE_SETTING',
    'GRIP_OBJ_LIMIT_SETTING',
    'SNAP_SPACING_SETTING',
    'LEFT_DRAG_PANS_SETTING',
    'ORBIT_SENSITIVITY_SETTING',
    'PINCH_PAN_DEADZONE_SETTING',
    'PINCH_ZOOM_DEADZONE_SETTING',
    'PINCH_SWITCH_CHANNEL_SETTING',
    'NAVBAR_VISIBLE_SETTING',
    'VIEW_CUBE_IN_2D_SETTING',
    'VIEW_CUBE_IN_3D_SETTING',
    'WGPU_BACKEND_SETTING',
    'FONTS_DIR_SETTING',
    'FONTS_DIR_OVERRIDE_FIELD',
    'REF_PATH_TYPE_SETTING',
    'REF_PATH_TYPE_CHOICES',
    'WGPU_BACKEND_CHOICES',
    'MSAA_MODE_SETTING',
    'MSAA_MODE_CHOICES',
    'THEME_SETTING',
    'THEME_SETTING_CHOICES',
    'CROSSHAIR_PERCENT_FIELD',
    'GPU_STORAGE_DISABLED_SETTING',
    'GPU_BUDGET_PERCENT_SETTING',
    'GPU_BUDGET_PERCENT_MIN',
    'GPU_BUDGET_PERCENT_MAX',
    'isWgpuBackend',
    'isMsaaMode',
    'isTheme',
    'isRefPathType',
    'withConceptPreferencesTheme',
    'withConceptPreferencesRefPathType',
    'parseRecoverySeconds',
    'parseCrosshairSize',
    'parsePickboxSize',
    'parseApertureSize',
    'parseGripSize',
    'parseGripObjLimit',
    'parseSnapSpacing',
    'parseOrbitSensitivity',
    'parseGpuBudgetPercent',
    'parsePinchPanDeadzone',
    'parsePinchZoomDeadzone',
  ]) {
    assert.ok(valueNames.includes(name), `${name} stays a named export of the draft`);
  }
  const typeReexport = draft.match(/export type \{([^}]+)\} from '\.\/preferences-draft-defaults\.ts';/);
  assert.ok(typeReexport, 'the draft re-exports the defaults type names');
  const typeNames = typeReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'ConceptWgpuBackend',
    'ConceptMsaaMode',
    'ConceptTheme',
    'ConceptRefPathType',
    'ConceptPreferencesSettings',
    'ConceptPreferenceWrite',
    'ConceptPreferencesDraft',
    'ConceptPreferencesPlan',
    'ConceptPreferencesPathAddResult',
    'ConceptPreferencesStagedSettings',
  ]) {
    assert.ok(typeNames.includes(name), `${name} stays a named type export of the draft`);
  }

  // The snapshot mapping and fresh-draft seeding live in the settings helper;
  // the adopt transition, per-field staging, dirty check, toolbar commit and
  // reset stay in the draft module; the changed-settings write plan stays in
  // its own module.
  for (const name of [
    'conceptPreferencesSettingsFrom',
    'conceptPreferencesDraftFrom',
  ]) {
    assert.match(settings, new RegExp(`export function ${name}\\(`), `${name} lives in the settings helper`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  const settingsReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-settings\.ts';/);
  assert.ok(settingsReexport, 'the draft re-exports the settings helper names');
  const settingsNames = settingsReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  assert.deepEqual(
    settingsNames.sort(),
    ['conceptPreferencesDraftFrom', 'conceptPreferencesSettingsFrom'],
    'the draft re-exports the settings mapping and seed helpers',
  );
  for (const name of [
    'withConceptPreferencesSettings',
    'withConceptPreferencesAutoSave',
    'withConceptPreferencesLargeToolIcons',
    'withConceptPreferencesMsaaMode',
    'withConceptPreferencesSupportPaths',
    'conceptPreferencesDraftDirty',
    'applyConceptPreferencesToolbarDraft',
    'resetConceptWorkspace',
  ]) {
    assert.match(draft, new RegExp(`export function ${name}\\(`), `${name} stays in the draft`);
  }
  assert.match(
    transitions,
    /export function conceptPreferencesWrites\(/,
    'the changed-settings write plan lives in the transitions module',
  );
  assert.doesNotMatch(draft, /export function conceptPreferencesWrites\(/);
  assert.match(draft, /export \{ conceptPreferencesWrites \};/, 'the draft re-exports the write plan');
  assert.match(draft, /import \{[\s\S]*?\} from '\.\/preferences-draft-defaults\.ts';/);
  assert.match(draft, /import \{ conceptPreferencesWrites \} from '\.\/preferences-draft-transitions\.ts';/);
  const pointerReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-pointer\.ts';/);
  assert.ok(pointerReexport, 'the draft re-exports the pointer/navigation staging names');
  const pointerNames = pointerReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'withConceptPreferencesLeftDragPans',
    'withConceptPreferencesOrbitSensitivityText',
    'withConceptPreferencesPinchPanDeadzoneText',
    'withConceptPreferencesPinchZoomDeadzoneText',
    'withConceptPreferencesPinchSwitchChannel',
  ]) {
    assert.ok(pointerNames.includes(name), `${name} stays a named export of the draft`);
  }
  const backgroundReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-background\.ts';/);
  assert.ok(backgroundReexport, 'the draft re-exports the background staging names');
  const backgroundNames = backgroundReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'withConceptPreferencesBackgroundModelText',
    'withConceptPreferencesBackgroundPaperText',
  ]) {
    assert.ok(backgroundNames.includes(name), `${name} stays a named export of the draft`);
  }
  const backgroundTypeReexport = draft.match(/export type \{([^}]+)\} from '\.\/preferences-draft-background\.ts';/);
  assert.ok(backgroundTypeReexport, 'the draft re-exports the background draft types');
  const backgroundTypeNames = backgroundTypeReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'ConceptPreferencesBackgroundDraft',
    'ConceptPreferencesBackgroundSettings',
  ]) {
    assert.ok(backgroundTypeNames.includes(name), `${name} stays a named type export of the draft`);
  }
  for (const name of [
    'backgroundColourSettingFrom',
    'canonicalBackgroundColour',
    'backgroundPreferenceWrites',
    'backgroundPreferenceWriteVisible',
  ]) {
    assert.match(background, new RegExp(`export function ${name}\\(`), `${name} is a named helper export`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  const gpuReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-gpu\.ts';/);
  assert.ok(gpuReexport, 'the draft re-exports the GPU staging names');
  const gpuNames = gpuReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'gpuBudgetRowVisible',
    'withConceptPreferencesGpuStorageDisabled',
    'withConceptPreferencesGpuBudgetPercentText',
  ]) {
    assert.ok(gpuNames.includes(name), `${name} stays a named export of the draft`);
    assert.match(gpu, new RegExp(`export function ${name}\\(`), `${name} lives in the GPU helper`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  const gpuTypeReexport = draft.match(/export type \{([^}]+)\} from '\.\/preferences-draft-gpu\.ts';/);
  assert.ok(gpuTypeReexport, 'the draft re-exports the GPU draft types');
  const gpuTypeNames = gpuTypeReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'ConceptPreferencesGpuDraft',
    'ConceptPreferencesGpuSettings',
  ]) {
    assert.ok(gpuTypeNames.includes(name), `${name} stays a named type export of the draft`);
  }
  for (const name of [
    'gpuSettingsFrom',
    'gpuDraftFields',
    'gpuKeepFields',
    'sameGpuDraftFields',
    'gpuPreferenceWrites',
  ]) {
    assert.match(gpu, new RegExp(`export function ${name}\\(`), `${name} is a named helper export`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  const exportDefaultsReexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-export-defaults\.ts';/);
  assert.ok(exportDefaultsReexport, 'the draft re-exports the export-default staging names');
  const exportDefaultsNames = exportDefaultsReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'withConceptPreferencesPlotFormat',
    'withConceptPreferencesDxfVersion',
    'withConceptPreferencesAcisVersion',
  ]) {
    assert.ok(exportDefaultsNames.includes(name), `${name} stays a named export of the draft`);
    assert.match(exportDefaults, new RegExp(`export function ${name}\\(`), `${name} lives in the export-default helper`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  const exportDefaultsTypeReexport = draft.match(/export type \{([^}]+)\} from '\.\/preferences-draft-export-defaults\.ts';/);
  assert.ok(exportDefaultsTypeReexport, 'the draft re-exports the export-default draft types');
  const exportDefaultsTypeNames = exportDefaultsTypeReexport[1].split(',').map(entry => entry.trim()).filter(Boolean);
  for (const name of [
    'ConceptPreferencesExportDefaultsDraft',
    'ConceptPreferencesExportDefaultsSettings',
  ]) {
    assert.ok(exportDefaultsTypeNames.includes(name), `${name} stays a named type export of the draft`);
  }
  for (const name of [
    'exportDefaultsSettingsFrom',
    'exportDefaultsDraftFields',
    'exportDefaultsKeepFields',
    'sameExportDefaultsDraftFields',
    'exportDefaultsPreferenceWrites',
  ]) {
    assert.match(exportDefaults, new RegExp(`export function ${name}\\(`), `${name} is a named helper export`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
});

test('the draft defaults helper is pure, one-way and under the file ceiling', async () => {
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const pointer = await readModule('domains/concept/preferences-draft-pointer.ts');
  const background = await readModule('domains/concept/preferences-draft-background.ts');
  const gpu = await readModule('domains/concept/preferences-draft-gpu.ts');
  const exportDefaults = await readModule('domains/concept/preferences-draft-export-defaults.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');

  const imports = [...defaults.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(imports)].sort(),
    [
      '../../cad/format-notice-setting.ts',
      '../../options/gpu-fields.ts',
      '../../options/msaa-fields.ts',
      '../../options/options-files.ts',
      '../../options/options-tables.ts',
      '../../options/options.ts',
      '../../options/orbit-fields.ts',
    ],
    'the defaults helper imports only key definitions and the shared token lists',
  );
  const draftImports = [...draft.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.ok(draftImports.includes('./preferences-draft-defaults.ts'));
  assert.ok(draftImports.includes('./preferences-draft-transitions.ts'));
  assert.ok(draftImports.includes('./preferences-draft-pointer.ts'));
  assert.ok(draftImports.includes('./preferences-draft-background.ts'));
  assert.ok(draftImports.includes('./preferences-draft-gpu.ts'));
  assert.ok(draftImports.includes('./preferences-draft-export-defaults.ts'));
  assert.ok(draftImports.includes('./preferences-draft-io-defaults.ts'));
  assert.ok(draftImports.includes('./preferences-draft-settings.ts'));
  assert.ok(
    ![...draftImports, ...imports].includes('./preferences-draft.ts'),
    'the defaults helper never reaches back into the draft module',
  );
  const transitionImports = [...transitions.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(transitionImports)].sort(),
    [
      '../../cad/format-notice-setting.ts',
      '../../options/options-files.ts',
      './preferences-draft-background.ts',
      './preferences-draft-defaults.ts',
      './preferences-draft-export-defaults.ts',
      './preferences-draft-gpu.ts',
      './preferences-draft-io-defaults.ts',
    ],
    'the transitions helper imports only the vocabulary and the Options key helpers',
  );
  assert.ok(
    !transitionImports.includes('./preferences-draft.ts'),
    'the transitions helper never reaches back into the draft module',
  );
  const pointerImports = [...pointer.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(pointerImports)].sort(),
    [
      '../../options/options.ts',
      './preferences-draft-defaults.ts',
    ],
    'the pointer helper imports only the vocabulary and the snapshot type',
  );
  assert.ok(
    !pointerImports.includes('./preferences-draft.ts'),
    'the pointer helper never reaches back into the draft module',
  );
  const backgroundImports = [...background.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(backgroundImports)].sort(),
    [
      '../../options/options-tables.ts',
      '../../options/options.ts',
      './preferences-draft-defaults.ts',
    ],
    'the background helper imports only the vocabulary, snapshot type and hex pattern',
  );
  assert.ok(
    !backgroundImports.includes('./preferences-draft.ts'),
    'the background helper never reaches back into the draft module',
  );
  const settingsImports = [...settings.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(settingsImports)].sort(),
    [
      '../../cad/format-notice-setting.ts',
      '../../options/fonts-dir.ts',
      '../../options/options.ts',
      './preferences-draft-background.ts',
      './preferences-draft-defaults.ts',
      './preferences-draft-export-defaults.ts',
      './preferences-draft-gpu.ts',
      './preferences-draft-io-defaults.ts',
      './preferences-draft-pointer.ts',
      './preferences-files.ts',
      './toolbar-prefs.ts',
    ],
    'the settings helper imports only the vocabulary, snapshot helpers and sibling field helpers',
  );
  assert.ok(
    !settingsImports.includes('./preferences-draft.ts'),
    'the settings helper never reaches back into the draft module',
  );

  for (const forbidden of [
    'react',
    'useState',
    'useEffect',
    'useRef',
    'useSyncExternalStore',
    'useShell',
    'useI18n',
    'invoke(',
    'submitCommand',
    'localStorage',
    'sessionStorage',
    'createPortal',
    'writeSetting',
    'readSettings',
    'setConceptToolbar',
    'resetConceptTrayPanels',
    'ConceptPreferencesDialog',
  ]) {
    assert.ok(!defaults.includes(forbidden), `the defaults helper must not use ${forbidden}`);
    assert.ok(!transitions.includes(forbidden), `the transitions helper must not use ${forbidden}`);
    assert.ok(!pointer.includes(forbidden), `the pointer helper must not use ${forbidden}`);
    assert.ok(!background.includes(forbidden), `the background helper must not use ${forbidden}`);
    assert.ok(!gpu.includes(forbidden), `the GPU helper must not use ${forbidden}`);
    assert.ok(!exportDefaults.includes(forbidden), `the export-default helper must not use ${forbidden}`);
    assert.ok(!settings.includes(forbidden), `the settings helper must not use ${forbidden}`);
  }

  // Round 176 moves the snapshot mapping and fresh-draft seeding to the
  // settings helper; the draft keeps the adopt transition and staging.
  assert.ok(draft.split('\n').length >= 550, 'the draft keeps the draft transitions');
  assert.ok(draft.split('\n').length < 700, 'the draft stays below its split target');
  assert.ok(settings.split('\n').length < 1000, 'the settings helper stays below the code-file ceiling');
  assert.ok(defaults.split('\n').length < 1000, 'the defaults helper stays below the code-file ceiling');
  assert.ok(transitions.split('\n').length < 1000, 'the transitions helper stays below the code-file ceiling');
  assert.ok(pointer.split('\n').length < 1000, 'the pointer helper stays below the code-file ceiling');
  assert.ok(background.split('\n').length < 1000, 'the background helper stays below the code-file ceiling');
  assert.ok(gpu.split('\n').length < 1000, 'the GPU helper stays below the code-file ceiling');
  assert.ok(exportDefaults.split('\n').length < 1000, 'the export-default helper stays below the code-file ceiling');
});
