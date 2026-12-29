// Concept Scene Tabs strip contract (round 123).
//
// The strip is a read-only mirror of the host's `cad_scenes` rows plus two real
// commands (`SCENE RESTORE <name>` on a tab, `SCENE SAVE <name>` on the add
// button). These contracts pin the name/command grammar against the host's
// parser, the automatic name's host-folded collision check, the visibility
// gate, the admission/status transition that refuses to invent success, the
// component wiring, the ShellChrome insert position, the measured stylesheet
// values and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule, readSplitSource } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import { SCENES_COMMAND, readScenes } from '../src/domains/concept/scenes.ts';
import {
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneStatusError,
  sceneTabsBaseline,
  sceneTabsFailureText,
  sceneTabsTransition,
  sceneTabsVisible,
} from '../src/domains/concept/scene-tabs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;

test('the Scene command builders follow the host trimmed-remainder grammar', async () => {
  assert.equal(sceneNameForCommand('  Overview  '), 'Overview');
  assert.equal(sceneNameForCommand('   '), null);
  assert.equal(sceneNameForCommand(''), null);
  assert.equal(sceneNameForCommand('Line\nBreak'), null);
  assert.equal(sceneNameForCommand('Nul\u0000Byte'), null);
  assert.equal(sceneNameForCommand('Del\u007fChar'), null);

  assert.equal(sceneSaveCommand('Overview'), 'SCENE SAVE Overview');
  assert.equal(sceneRestoreCommand('  Hi-Res Front Porch  '), 'SCENE RESTORE Hi-Res Front Porch');
  // The host parser takes the trimmed remainder verbatim: names never gain
  // quotes or escaping on the way to the command line.
  assert.equal(sceneSaveCommand('Wall "A"'), 'SCENE SAVE Wall "A"');
  assert.equal(sceneRestoreCommand('A  B'), 'SCENE RESTORE A  B');
  assert.equal(sceneSaveCommand(''), null);
  assert.equal(sceneRestoreCommand('   '), null);
  assert.equal(sceneSaveCommand('Bad\rName'), null);

  // Pin the host grammar this matches: SAVE/RESTORE keep the trimmed remainder
  // as one name (spaces included) and require it to be non-empty.
  const grammar = await readSplitSource(new URL('../../../crates/cad-ui-core/src/session/commands/scene_grammar.rs', import.meta.url));
  assert.ok(grammar.includes('"SAVE" if !rest.is_empty() => Some(SceneCommand::Save(rest.to_string()))'));
  assert.ok(grammar.includes('"RESTORE" if !rest.is_empty() => Some(SceneCommand::Restore(rest.to_string()))'));
  assert.ok(grammar.includes('"DELETE" if !rest.is_empty() => Some(SceneCommand::Delete(rest.to_string()))'));
});

test('the automatic scene name skips names the host would fold together', () => {
  assert.equal(nextSceneName([], 'Scene {n}'), 'Scene 1');
  assert.equal(nextSceneName(['Scene 1'], 'Scene {n}'), 'Scene 2');
  // The host resolves names with ASCII case folding and trimming.
  assert.equal(nextSceneName(['scene 1', '  SCENE 2 '], 'Scene {n}'), 'Scene 3');
  assert.equal(nextSceneName(['场景 1'], '场景 {n}'), '场景 2');
  assert.equal(nextSceneName(['Start', 'Massing'], '场景 {n}'), '场景 1');
  // A template without the counter still terminates by appending one.
  assert.equal(nextSceneName(['场景 1'], '场景'), '场景 2');
  assert.equal(findSceneName([{ name: 'Massing' }, { name: 'Working' }], 'massing'), 'Massing');
  assert.equal(findSceneName([{ name: 'Massing' }], 'missing'), null);
});

test('the Scene Tabs gate is the concept desktop document with file tabs', () => {
  const visible = {
    domain: 'concept',
    mobile: false,
    cleanScreen: false,
    fileTabs: true,
    viewer: false,
    hasDocument: true,
  };
  assert.equal(sceneTabsVisible(visible), true);
  for (const override of [
    { domain: 'cad2d' },
    { domain: 'bim' },
    { domain: 'mechanical' },
    { mobile: true },
    { cleanScreen: true },
    { fileTabs: false },
    { viewer: true },
    { hasDocument: false },
  ]) {
    assert.equal(sceneTabsVisible({ ...visible, ...override }), false, JSON.stringify(override));
  }
});

test('the scene read goes through the one cad_scenes IPC command', async () => {
  const calls = [];
  const answer = await readScenes(async command => {
    calls.push(command);
    return {
      scenes: [
        { name: 'Overview', is3d: false, space: 'Model', style: 'SHADED' },
        { name: 'Massing', is3d: true, space: 'A1', style: 'WIREFRAME' },
      ],
      total: 2,
      truncated: false,
    };
  });
  assert.deepEqual(calls, [SCENES_COMMAND]);
  assert.equal(SCENES_COMMAND, 'cad_scenes');
  assert.deepEqual(answer.scenes.map(scene => scene.name), ['Overview', 'Massing']);

  // A read failure rejects (the component shows the real reason, not []).
  await assert.rejects(
    readScenes(async () => { throw new Error('unsupported-runtime: scenes'); }),
    /unsupported-runtime: scenes/,
  );
});

test('the transition never treats queue admission as completion', () => {
  const before = { error: '', commandLog: [] };
  const baseline = sceneTabsBaseline(before, null);
  assert.equal(sceneStatusError(before), '');
  assert.equal(sceneStatusError(null), '');
  assert.equal(sceneStatusError({ error: 7 }), '');

  // Nothing has happened yet.
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: before, commandResult: null }),
    { kind: 'wait' },
  );
  // An accepted line without a fresh status is only queue admission.
  const accepted = { kind: 'accepted', command: 'SCENE SAVE Scene 1' };
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: before, commandResult: accepted }),
    { kind: 'wait' },
  );
  // The next fresh status with no error settles the action once.
  const after = { error: '', commandLog: [{ command: 'SCENE SAVE Scene 1' }] };
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: after, commandResult: accepted }),
    { kind: 'accepted' },
  );
  // A later status update while the save confirmation read runs does not
  // report acceptance a second time.
  assert.deepEqual(
    sceneTabsTransition({
      baseline,
      accepted: true,
      status: { error: '', commandLog: [{}, {}] },
      commandResult: accepted,
    }),
    { kind: 'wait' },
  );

  // The funnel's refusal reaches the user with that real result.
  const failed = { kind: 'failed', command: 'SCENE RESTORE A', error: 'CAD_COMMAND_NOT_ACCEPTED' };
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: before, commandResult: failed }),
    { kind: 'failed', failure: { kind: 'result', result: failed } },
  );
  const unsupported = { kind: 'unsupported', command: 'SCENE SAVE A', reasonKey: 'command.unsupported' };
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: before, commandResult: unsupported }),
    { kind: 'failed', failure: { kind: 'result', result: unsupported } },
  );
  const blocked = { kind: 'blocked', command: 'SCENE SAVE A', messageKey: 'plugin.veto' };
  assert.deepEqual(
    sceneTabsTransition({ baseline, accepted: false, status: before, commandResult: blocked }),
    { kind: 'failed', failure: { kind: 'result', result: blocked } },
  );

  // A new host error on the fresh status is a failure in the host's words.
  assert.deepEqual(
    sceneTabsTransition({
      baseline,
      accepted: false,
      status: { error: 'scene.unknown: A', commandLog: [{}] },
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'scene.unknown: A' } },
  );
  // The same status error that existed before the submit still fails a fresh
  // accepted line, exactly like the View Manager controller.
  const stale = { error: 'scene.unknown: old' };
  assert.deepEqual(
    sceneTabsTransition({
      baseline: sceneTabsBaseline(stale, null),
      accepted: false,
      status: { error: 'scene.unknown: old', commandLog: [{}] },
      commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: 'scene.unknown: old' } },
  );

  // Failure sentences wrap the real reason or name the unconfirmed save.
  assert.equal(
    sceneTabsFailureText(tEn, 'restore', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not switch scenes: scene.unknown: A',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'save', { kind: 'result', result: unsupported }),
    'Could not save the scene: Command SCENE SAVE A is not supported yet.',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'restore', {
      kind: 'result',
      result: { kind: 'failed', command: 'SCENE RESTORE A', error: 'CAD_COMMAND_NOT_ACCEPTED' },
    }),
    'Could not switch scenes: Operation failed: CAD_COMMAND_NOT_ACCEPTED',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'save', { kind: 'unconfirmed' }),
    en['concept.scene_tabs.save_unconfirmed'],
  );
});

test('the component reads hosts rows and dispatches only real SCENE lines', async () => {
  const source = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const needed = [
    "import './concept-scene-tabs.css';",
    'useRenderedDomain(shell.status)',
    'sceneTabsVisible({',
    'hasDocument: documentLabel !== null',
    'sceneSaveCommand(name)',
    'sceneRestoreCommand(name)',
    'nextSceneName(existing, t(\'concept.scene_tabs.default_name\'))',
    'shell.submitCommand(command)',
    'sceneTabsBaseline(',
    'if (!visible) return null;',
  ];
  for (const needle of needed) assert.ok(source.includes(needle), needle);
  const dataNeeded = [
    'readScenes(invoke)',
    'sceneTabsTransition({',
    'findSceneName(answer.scenes, current.name)',
    "kind: 'unconfirmed'",
    'readSequenceRef',
  ];
  for (const needle of dataNeeded) assert.ok(dataHook.includes(needle), `data hook: ${needle}`);
  const displayNeeded = [
    'role="tablist"',
    'role="tab"',
    'aria-selected={selected}',
    "aria-label={t('concept.scene_tabs.label')}",
    'disabled={restoreDisabled}',
    'disabled={addDisabled}',
    "title={canScene ? scene.name : t('concept.scene_tabs.unavailable')}",
    "title={addDisabled ? t('concept.scene_tabs.unavailable') : t('concept.scene_tabs.add')}",
    'role="alert"',
    "t('concept.scene_tabs.retry')",
    "t('concept.scene_tabs.read_error', { reason: data.reason })",
    "t('concept.scene_tabs.empty')",
    "t('concept.scene_tabs.loading')",
  ];
  for (const needle of displayNeeded) assert.ok(strip.includes(needle), needle);

  // One funnel site and one read site: no second cad_command, no local rows.
  const code = `${source}\n${dataHook}\n${strip}`;
  assert.equal(code.split('shell.submitCommand(').length - 1, 1);
  assert.equal(code.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!code.includes("invoke('cad_command'"), 'never a second cad_command site');
  assert.ok(!code.includes("'cad_command'"), 'no cad_command string');
  assert.ok(!code.includes('localStorage'), 'no local scene persistence');
  assert.ok(!code.includes('window.confirm'));
  // Scene tabs carry no per-tab close control: deletion stays behind the tab
  // context menu's confirming second step.
  assert.ok(!code.includes('<Icon name="close"'));
  // A save only becomes active after the fresh list shows its row.
  assert.ok(
    dataHook.indexOf('findSceneName(answer.scenes, current.name)')
      > dataHook.indexOf("setData({ phase: 'ready'"),
  );
  assert.ok(dataHook.indexOf("setProblem({ action: 'save', failure: { kind: 'unconfirmed' } })") > 0);
  // Errors keep the old rows visible and offer the real retry control.
  assert.ok(dataHook.includes("setData(previous => ({ phase: 'error', answer: previous.answer, reason }))"));
  assert.ok(source.includes('setRefreshNonce(value => value + 1)'));
  assert.ok(dataHook.includes('setRefreshNonce(value => value + 1)'));
});

test('ShellChrome mounts the strip between the drawing tabs and the workspace', async () => {
  const shell = await readModule('shell/ShellChrome.tsx');
  assert.ok(shell.includes("import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';"));
  assert.ok(shell.includes('{mobile || cleanScreen || !chromeVisibility.fileTabs ? null : <DocTabs />}'));
  const docTabs = shell.indexOf('<DocTabs />');
  const sceneTabs = shell.indexOf('<ConceptSceneTabs />');
  const workspace = shell.indexOf('<Workspace />');
  assert.ok(docTabs > 0 && sceneTabs > docTabs && workspace > sceneTabs);
  // The rest of the region order is untouched.
  assert.ok(shell.indexOf('<TitleBar />') < shell.indexOf('<DomainRibbon />'));
  assert.ok(shell.indexOf('<DomainRibbon />') < docTabs);
  assert.ok(shell.indexOf('<LayoutTabs />') > workspace);
  // The compact/clean-screen gating stays in the component: only one Workspace
  // in the tree (the breakpoint crossing must not remount the session).
  const app = `${await readModule('App.tsx')}\n${shell}`;
  assert.equal((app.match(/^\s*<Workspace \/>$/gm) ?? []).length, 1);
});

test('the Scene Tabs stylesheet carries the locked metrics and stays scoped', async () => {
  const css = await readModule('domains/concept/concept-scene-tabs.css');
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-scene-tabs.json', import.meta.url),
    'utf8',
  ));
  const hex = rgb => `#${rgb.map(value => value.toString(16).padStart(2, '0')).join('')}`;
  const custom = name => {
    const match = new RegExp(`--${name}:\\s*([^;]+);`).exec(css);
    assert.ok(match, `missing --${name}`);
    return match[1].trim();
  };

  assert.equal(custom('sw-scene-tabs-strip-h'), `${fixture.sceneTabs.stripHeight}px`);
  assert.equal(custom('sw-scene-tabs-tab-h'), `${fixture.sceneTabs.tabHeight}px`);
  assert.equal(custom('sw-scene-tabs-tab-active-h'), `${fixture.sceneTabs.activeTabHeight}px`);
  assert.equal(custom('sw-scene-tabs-tab-min-w'), `${fixture.sceneTabs.tabMinWidth}px`);
  assert.equal(custom('sw-scene-tabs-tab-max-w'), `${fixture.sceneTabs.tabMaxWidth}px`);
  assert.equal(custom('sw-scene-tabs-tab-pad-x'), `${fixture.sceneTabs.tabPaddingX}px`);
  assert.equal(custom('sw-scene-tabs-gap'), `${fixture.sceneTabs.gap}px`);
  assert.equal(custom('sw-scene-tabs-font-size'), `${fixture.sceneTabs.fontSize}px`);
  assert.equal(custom('sw-scene-tabs-add-size'), `${fixture.sceneTabs.addSize}px`);
  assert.equal(custom('sw-scene-tabs-radius'), `${fixture.sceneTabs.radius}px`);
  assert.equal(custom('sw-scene-tabs-strip-bg'), hex(fixture.colors.stripRgb));
  assert.equal(custom('sw-scene-tabs-tab-bg'), hex(fixture.colors.tabRgb));
  assert.equal(custom('sw-scene-tabs-active-bg'), hex(fixture.colors.activeRgb));
  assert.equal(custom('sw-scene-tabs-border'), hex(fixture.colors.borderRgb));
  assert.equal(custom('sw-scene-tabs-top-border'), hex(fixture.colors.topBorderRgb));
  assert.equal(custom('sw-scene-tabs-text'), hex(fixture.colors.textRgb));
  assert.equal(custom('sw-scene-tabs-active-text'), hex(fixture.colors.activeTextRgb));
  assert.equal(custom('sw-scene-tabs-accent'), hex(fixture.colors.accentRgb));
  assert.equal(custom('sw-scene-tabs-hover'), hex(fixture.colors.hoverRgb));
  // The measured reference row is kept for provenance, not as a CSS value.
  assert.ok(fixture.referencePhysicalPx.tabWidths.length > 0);
  assert.ok(fixture.referencePhysicalPx.activeTabHeight >= fixture.referencePhysicalPx.inactiveTabHeight);

  // The rules consume those variables (strip scroll, tab size, active tab, add).
  assert.match(css, /\.concept-scene-tabs__strip \{[^}]*height: var\(--sw-scene-tabs-strip-h\)/);
  assert.match(css, /\.concept-scene-tabs__strip \{[^}]*overflow-x: auto/);
  assert.match(css, /\.concept-scene-tabs__tab \{[^}]*min-width: var\(--sw-scene-tabs-tab-min-w\)/);
  assert.match(css, /\.concept-scene-tabs__tab \{[^}]*max-width: var\(--sw-scene-tabs-tab-max-w\)/);
  assert.match(css, /\.concept-scene-tabs__tab \{[^}]*font-size: var\(--sw-scene-tabs-font-size\)/);
  assert.match(css, /\.concept-scene-tabs__tab \{[^}]*padding: 0 var\(--sw-scene-tabs-tab-pad-x\)/);
  assert.match(css, /\.concept-scene-tabs__tab\[aria-selected='true'\] \{[^}]*height: var\(--sw-scene-tabs-tab-active-h\)/);
  assert.match(css, /\.concept-scene-tabs__tab\[aria-selected='true'\] \{[^}]*background: var\(--sw-scene-tabs-active-bg\)/);
  assert.match(css, /\.concept-scene-tabs__tab:hover:not\(:disabled\) \{[^}]*background: var\(--sw-scene-tabs-hover\)/);
  assert.match(css, /\.concept-scene-tabs__add \{[^}]*width: var\(--sw-scene-tabs-add-size\)/);
  assert.match(css, /\.concept-scene-tabs__add \{[^}]*height: var\(--sw-scene-tabs-add-size\)/);
  assert.match(css, /\.concept-scene-tabs__label \{[^}]*text-overflow: ellipsis/);

  // Every selector is scoped by the strip prefix; no global tab rule, copied
  // image, or shape outside the concept namespace.
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim());
  assert.ok(selectors.length >= 10);
  for (const selectorList of selectors) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(selector.startsWith('.concept-scene-tabs'), `unscoped selector: ${selector}`);
    }
  }
  assert.ok(!/url\(|data:image/i.test(css), 'no copied reference image');
});

test('the Scene Tabs copy is bilingual and free of product or development wording', async () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scene Tabs keys');
  const added = [
    'concept.scene_tabs.label',
    'concept.scene_tabs.add',
    'concept.scene_tabs.empty',
    'concept.scene_tabs.loading',
    'concept.scene_tabs.read_error',
    'concept.scene_tabs.restore_failed',
    'concept.scene_tabs.save_failed',
    'concept.scene_tabs.save_unconfirmed',
    'concept.scene_tabs.rename_input',
    'concept.scene_tabs.rename_failed',
    'concept.scene_tabs.rename_unconfirmed',
    'concept.scene_tabs.retry',
    'concept.scene_tabs.unavailable',
    'concept.scene_tabs.default_name',
    'concept.scene_tabs.menu_label',
    'concept.scene_tabs.menu_restore',
    'concept.scene_tabs.menu_update',
    'concept.scene_tabs.menu_rename',
    'concept.scene_tabs.menu_delete',
    'concept.scene_tabs.menu_unavailable',
    'concept.scene_tabs.menu_update_inactive',
    'concept.scene_tabs.delete_confirm',
    'concept.scene_tabs.delete_confirm_action',
    'concept.scene_tabs.cancel',
    'concept.scene_tabs.update_failed',
    'concept.scene_tabs.update_unconfirmed',
    'concept.scene_tabs.delete_failed',
    'concept.scene_tabs.delete_unconfirmed',
  ];
  assert.deepEqual(zhKeys, added.slice().sort());
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
  assert.ok(zh['concept.scene_tabs.default_name'].includes('{n}'));
  assert.ok(en['concept.scene_tabs.default_name'].includes('{n}'));
  // New production files avoid product branding and calendar-version names in
  // their code and styles; comments may cite the fixture's own source note, so
  // strip comments before checking what ships to the user.
  const withoutComments = source => source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
  for (const path of [
    'domains/concept/ConceptSceneTabs.tsx',
    'domains/concept/useSceneTabsData.ts',
    'domains/concept/SceneTabStrip.tsx',
    'domains/concept/SceneTabContextMenu.tsx',
    'domains/concept/scene-tabs.ts',
    'domains/concept/concept-scene-tabs.css',
  ]) {
    const code = withoutComments(await readModule(path));
    assert.doesNotMatch(code, /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented/i, path);
  }
});
