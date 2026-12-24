// Preferences settings helper split structure (round 176).
//
// The snapshot mapping (`conceptPreferencesSettingsFrom`) and the fresh-draft
// seed (`conceptPreferencesDraftFrom`) live in preferences-draft-settings.ts;
// the draft module re-exports both and keeps the adopt transition and the
// per-field staging. This suite pins the helper's named exports, ownership, the
// one-way imports, the exact re-export set, purity and the line budget.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the settings helper owns the snapshot mapping and draft seed with a pinned export set', async () => {
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');

  const functions = [...settings.matchAll(/^export function (\w+)\(/gm)].map(match => match[1]).sort();
  assert.deepEqual(
    functions,
    [
      'conceptPreferencesDraftFrom',
      'conceptPreferencesSettingsFrom',
      'draftFontsDirEffective',
      'draftFontsDirOverride',
    ],
    'the settings helper exports only the mapping, seed and fonts draft helpers',
  );
  assert.deepEqual(
    [...settings.matchAll(/^export (?:const|let|var) (\w+)/gm)].map(match => match[1]),
    [],
    'the settings helper keeps the vocabulary in the defaults module',
  );
  assert.deepEqual(
    [...settings.matchAll(/^export (?:type|interface) (\w+)/gm)].map(match => match[1]),
    [],
    'the settings helper declares no new public types',
  );
  assert.doesNotMatch(settings, /export \* from/);

  for (const name of ['conceptPreferencesSettingsFrom', 'conceptPreferencesDraftFrom']) {
    assert.match(settings, new RegExp(`export function ${name}\\(`), `${name} lives in the settings helper`);
    assert.doesNotMatch(draft, new RegExp(`export function ${name}\\(`), `${name} is not redefined by the draft`);
  }
  for (const name of ['draftFontsDirOverride', 'draftFontsDirEffective']) {
    assert.match(settings, new RegExp(`export function ${name}\\(`), `${name} is a named helper export`);
  }
  assert.match(draft, /export function withConceptPreferencesSettings\(/, 'the adopt transition stays in the draft');
  assert.match(draft, /export function withConceptPreferencesAutoSave\(/, 'the staged transitions stay in the draft');
  assert.match(draft, /export function conceptPreferencesDraftDirty\(/, 'the dirty check stays in the draft');
  assert.match(draft, /export function resetConceptWorkspace\(/, 'the workspace reset stays in the draft');

  const reexport = draft.match(/export \{([^}]+)\} from '\.\/preferences-draft-settings\.ts';/);
  assert.ok(reexport, 'the draft re-exports the settings helper names');
  assert.deepEqual(
    reexport[1].split(',').map(entry => entry.trim()).filter(Boolean).sort(),
    ['conceptPreferencesDraftFrom', 'conceptPreferencesSettingsFrom'],
    'the draft re-exports exactly the mapping and seed helpers',
  );

  // The draft reaches the mapping and seed through its named imports and
  // re-exports; the helper never reaches back into the draft or the write plan.
  const draftImports = [...draft.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.ok(draftImports.includes('./preferences-draft-settings.ts'));
  assert.match(draft, /import \{[\s\S]*?draftFontsDirEffective,[\s\S]*?draftFontsDirOverride,[\s\S]*?\} from '\.\/preferences-draft-settings\.ts';/);
});

test('the settings helper is one-way, pure and under the file ceiling', async () => {
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const pointer = await readModule('domains/concept/preferences-draft-pointer.ts');
  const background = await readModule('domains/concept/preferences-draft-background.ts');

  const imports = [...settings.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  for (const path of imports) {
    assert.ok(path.endsWith('.ts'), `the settings helper uses an explicit .ts import: ${path}`);
    assert.ok(!path.endsWith('.tsx'), `the settings helper imports no component module: ${path}`);
  }
  assert.deepEqual(
    [...new Set(imports)].sort(),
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
  assert.ok(!imports.includes('./preferences-draft.ts'), 'the settings helper never reaches back into the draft module');
  assert.ok(!imports.includes('./preferences-draft-transitions.ts'), 'the settings helper never reaches into the write plan');

  for (const [name, source] of [
    ['defaults', defaults],
    ['transitions', transitions],
    ['pointer', pointer],
    ['background', background],
  ]) {
    assert.ok(
      !source.includes('./preferences-draft-settings.ts'),
      `${name} never imports the settings helper (one-way split)`,
    );
  }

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
    'indexedDB',
    'createPortal',
    'writeSetting',
    'readSettings',
    'setConceptToolbar',
    'resetConceptTrayPanels',
    'ConceptPreferencesDialog',
    'cad_set_setting',
    'fetch(',
    'WebSocket',
  ]) {
    assert.ok(!settings.includes(forbidden), `the settings helper must not use ${forbidden}`);
  }

  for (const [name, source] of [
    ['preferences-draft-settings.ts', settings],
    ['preferences-draft.ts', draft],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
  }

  assert.ok(settings.split('\n').length >= 100, 'the settings helper keeps its real responsibilities');
  assert.ok(settings.split('\n').length < 1000, 'the settings helper stays below the code-file ceiling');
  assert.ok(draft.split('\n').length >= 550, 'the draft keeps the adopt transition and staging');
  assert.ok(draft.split('\n').length < 700, 'the draft stays inside its post-split band');
  assert.ok(defaults.split('\n').length < 1000, 'the defaults helper stays below the code-file ceiling');
  assert.ok(transitions.split('\n').length < 1000, 'the transitions helper stays below the code-file ceiling');
  assert.ok(pointer.split('\n').length < 1000, 'the pointer helper stays below the code-file ceiling');
  assert.ok(background.split('\n').length < 1000, 'the background helper stays below the code-file ceiling');
});
