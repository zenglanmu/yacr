// Concept Scenes panel Play Animation contract (round 144).
//
// Play Animation is session-local chrome: it walks the ready scene list once
// through the one real `SCENE RESTORE <name>` funnel, waits for each restore
// to settle and then schedules the next step after a fixed delay. It never
// invents a row or a new command, never touches the document directly, and
// stops on the last scene, the Stop control, a host error, a document change,
// another surface changing the active row, or unmount. There is no transition
// setting and no fake animation.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  SCENE_PLAY_DELAY_MS,
  scenePanelFailureReason,
  scenePanelFailureText,
  scenePlayAvailable,
  scenePlayOrder,
} from '../src/domains/concept/scenes-panel.ts';
import { DEFAULT_SCENE_PLAY_DELAY_MS } from '../src/domains/concept/scene-play-delay.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主/i;

test('play order visits every scene once, starting after active or at the first', () => {
  const scenes = [{ name: 'A' }, { name: 'B' }, { name: 'C' }];
  assert.deepEqual(scenePlayOrder(scenes, null), ['A', 'B', 'C']);
  // A known active row is visited last; the walk starts at its next row.
  assert.deepEqual(scenePlayOrder(scenes, 'A'), ['B', 'C', 'A']);
  assert.deepEqual(scenePlayOrder(scenes, 'B'), ['C', 'A', 'B']);
  assert.deepEqual(scenePlayOrder(scenes, 'C'), ['A', 'B', 'C']);
  // The host resolves names ASCII-case-insensitively.
  assert.deepEqual(scenePlayOrder(scenes, 'b'), ['C', 'A', 'B']);
  // An unknown active row starts at the first scene, never a guess.
  assert.deepEqual(scenePlayOrder(scenes, 'Missing'), ['A', 'B', 'C']);
  assert.deepEqual(scenePlayOrder([{ name: 'Only' }], 'Only'), ['Only']);
  assert.deepEqual(scenePlayOrder([], null), []);
  // The list is a fresh array, so playback cannot mutate the host answer.
  assert.notEqual(scenePlayOrder(scenes, null), scenePlayOrder(scenes, null));
  // No row is invented, dropped or duplicated.
  assert.deepEqual(
    scenePlayOrder(scenes, 'A').slice().sort(),
    scenes.map(scene => scene.name).sort(),
  );
});

test('Play Animation needs a ready list of at least two scenes and no editor', () => {
  const ready = {
    canScene: true,
    ready: true,
    sceneCount: 2,
    busy: false,
    editing: false,
  };
  assert.equal(scenePlayAvailable(ready), true);
  assert.equal(scenePlayAvailable({ ...ready, canScene: false }), false);
  assert.equal(scenePlayAvailable({ ...ready, ready: false }), false);
  assert.equal(scenePlayAvailable({ ...ready, sceneCount: 0 }), false);
  assert.equal(scenePlayAvailable({ ...ready, sceneCount: 1 }), false);
  assert.equal(scenePlayAvailable({ ...ready, busy: true }), false);
  assert.equal(scenePlayAvailable({ ...ready, editing: true }), false);
  assert.equal(SCENE_PLAY_DELAY_MS, 1500);
  assert.equal(SCENE_PLAY_DELAY_MS, DEFAULT_SCENE_PLAY_DELAY_MS);
  assert.ok(SCENE_PLAY_DELAY_MS > 0);
});

test('playback failures use the real host/funnel words and keep restore failures intact', () => {
  assert.equal(
    scenePanelFailureReason(tEn, { kind: 'host', detail: 'scene.unknown: A' }),
    'scene.unknown: A',
  );
  const unsupported = {
    kind: 'unsupported',
    command: 'SCENE RESTORE A',
    reasonKey: 'command.unsupported',
  };
  assert.equal(
    scenePanelFailureReason(tEn, { kind: 'result', result: unsupported }),
    'Command SCENE RESTORE A is not supported yet.',
  );
  assert.equal(scenePanelFailureReason(tEn, { kind: 'unconfirmed' }), '');
  assert.equal(
    scenePanelFailureText(tEn, 'restore', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not restore the scene: scene.unknown: A',
  );
});

test('the play controls are bilingual, user-facing and free of development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const suffix of ['play', 'stop', 'play_hint', 'play_disabled', 'play_failed']) {
    const key = `concept.scenes.${suffix}`;
    assert.ok(zhKeys.includes(key), key);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.equal(zh['concept.scenes.play'], '播放动画');
  assert.equal(en['concept.scenes.play'], 'Play Animation');
  assert.equal(zh['concept.scenes.stop'], '停止');
  assert.equal(en['concept.scenes.stop'], 'Stop');
  assert.match(zh['concept.scenes.play_failed'], /\{reason\}/);
  assert.match(en['concept.scenes.play_failed'], /\{reason\}/);
});

test('ScenesBody plays through the one restore funnel and waits for each accepted step', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const helpers = await readModule('domains/concept/scenes-panel.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));
  assert.ok(panel.includes("import { useScenesPlayback } from './useScenesPlayback.ts';"));

  for (const needle of [
    'const [playing, setPlaying] = useState(false);',
    'const playingRef = useRef(false);',
    'const playTimerRef = useRef<number | null>(null);',
    'window.setTimeout(',
    'window.clearTimeout(',
    'scenePlayDelayTimeoutMs(playDelayRef.current)',
    'const clearPlayTimer = () => {',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    'playSubmitRef.current();',
    'const submitPlayStep = () => {',
    'playQueueRef.current = scenePlayOrder(scenes, active);',
    "if (!submitActionRef.current('restore', target)) stopPlayback();",
    'if (playTimerRef.current !== null) {',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    "return () => document.removeEventListener('pointerdown', onPointerDown, true);",
    'if (active !== null && active === playAwaitingRef.current) return;',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  for (const needle of [
    'const playAvailable = scenePlayAvailable({',
    'const busy = actionBusy || playing;',
    'const playDisabled = !playing && !playAvailable;',
    "t('concept.scenes.play_hint')",
    "t('concept.scenes.play_disabled')",
    "t('concept.scenes.play_failed', { reason: scenePanelFailureReason(t, problem.failure) })",
    '} = useScenesPlayback({',
  ]) {
    assert.ok(body.includes(needle), needle);
  }

  // The last step stops playback: the queue index reaches the end.
  const schedule = playback.slice(
    playback.indexOf('const scheduleNextPlayStep = () => {'),
    playback.indexOf('// A click outside'),
  );
  assert.ok(schedule.includes('if (playIndexRef.current >= playQueueRef.current.length) {'));
  assert.ok(schedule.indexOf('stopPlayback();') < schedule.indexOf('window.setTimeout('));

  // Only an accepted restore schedules the next frame, after the active row
  // already moved; no local active mutation and no optimistic schedule.
  const restoreBranch = body.slice(
    body.indexOf("if (current.kind === 'restore') {"),
    body.indexOf("if (current.kind === 'update') {"),
  );
  assert.ok(restoreBranch.includes('const playbackStep = playingRef.current && playAwaitingRef.current === current.name;'));
  assert.ok(restoreBranch.includes('playAwaitingRef.current = null;'));
  assert.ok(restoreBranch.includes('playConfirmedRef.current = current.name;'));
  assert.ok(restoreBranch.indexOf('playAwaitingRef.current = null;') < restoreBranch.indexOf('setActiveScene(documentLabel, current.name);'));
  assert.ok(restoreBranch.indexOf('setActiveScene(documentLabel, current.name);') < restoreBranch.indexOf('scheduleNextPlayStep();'));
  assert.ok(restoreBranch.includes('} else if (playingRef.current) {\n        stopPlayback();'));

  // A host refusal settles the failure with the host's own words, stops the
  // animation and never schedules another frame.
  const failedBranch = body.slice(
    body.indexOf("if (transition.kind === 'failed') {"),
    body.indexOf("if (current.kind === 'restore') {"),
  );
  assert.ok(failedBranch.includes("if (playingRef.current && current.kind === 'restore') {"));
  assert.ok(failedBranch.includes('stopPlayback();'));
  assert.ok(failedBranch.includes('playback: true'));
  assert.ok(failedBranch.includes('setProblem({ action: current.kind, failure: transition.failure });'));
  assert.ok(!failedBranch.includes('scheduleNextPlayStep'));
  assert.ok(body.includes('const playback = kind === \'restore\' && playingRef.current;'));
  assert.ok(body.includes('if (playback) stopPlayback();'));
  assert.ok(body.includes('playback,'));

  // One funnel site and one read site remain; no direct IPC, no fake command,
  // no direct storage access in the body (the interval helper owns the one
  // local key) and no optimistic active write in the play path.
  assert.equal(panel.split('shell.submitCommand(').length - 1, 1);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!panel.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.ok(!panel.includes("invoke('cad_command'"));
  assert.ok(!panel.includes('runCommand('));
  assert.ok(!panel.includes('localStorage'));
  assert.ok(!panel.includes('sessionStorage'));
  assert.ok(!body.includes('SCENE PLAY'));
  assert.ok(!body.includes('SCENE ANIMATION'));
  assert.ok(!body.includes('SCENE UPDATE'));
  assert.equal(playback.split("submitActionRef.current('restore', target)").length - 1, 1);
  const submitPlay = playback.slice(
    playback.indexOf('const submitPlayStep = () => {'),
    playback.indexOf('playSubmitRef.current = submitPlayStep;'),
  );
  assert.ok(!submitPlay.includes('setActiveScene'));
  assert.ok(!submitPlay.includes('renameActiveScene'));
  assert.ok(!submitPlay.includes('submitCommand'));
  assert.ok(!submitPlay.includes('invoke('));
  assert.ok(helpers.includes('export function scenePlayOrder('));
  assert.ok(helpers.includes('export function scenePlayAvailable('));
  assert.ok(helpers.includes('export const SCENE_PLAY_DELAY_MS = DEFAULT_SCENE_PLAY_DELAY_MS;'));
  assert.ok(helpers.includes("import { DEFAULT_SCENE_PLAY_DELAY_MS } from './scene-play-delay.ts';"));
});

test('Play Animation disables conflicting edits while Stop stays usable', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));
  for (const needle of [
    'const actionBusy = pending !== null || shell.pending;',
    'const busy = actionBusy || playing;',
    'const restoreDisabled = !canScene || busy;',
    'const playDisabled = !playing && !playAvailable;',
    'saveDisabled={saveDisabled}',
    'updateDisabled={updateDisabled}',
    'playDisabled={playDisabled}',
    'onTogglePlay={playing ? stopPlayback : startPlayback}',
  ]) {
    assert.ok(body.includes(needle), needle);
  }
  // Opening a row menu ends playback before the menu takes over.
  assert.ok(menuHook.includes('if (playingRef.current) { stopPlayback(); return; }'));
  for (const needle of [
    'disabled={updateDisabled}',
    'disabled={saveDisabled}',
    'disabled={!canScene || busy}',
    'disabled={playDisabled}',
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  for (const needle of [
    'disabled={restoreDisabled}',
    'disabled={busy}',
    'disabled={!canScene || busy}',
  ]) {
    assert.ok(row.includes(needle), needle);
  }
  assert.ok((row.match(/disabled=\{!canScene \|\| busy\}/g) ?? []).length >= 2);
  // The Play button becomes Stop and is not disabled by its own playback.
  const markup = actions.slice(actions.indexOf('className="concept-scenespanel__play"'));
  assert.ok(markup.includes("data-playing={playing ? 'true' : undefined}"));
  assert.ok(markup.includes("aria-label={playing ? t('concept.scenes.stop') : t('concept.scenes.play')}"));
  assert.ok(markup.includes('title={playTitle}'));
  assert.ok(markup.includes('onClick={onTogglePlay}'));
  assert.ok(markup.includes("{playing ? t('concept.scenes.stop') : t('concept.scenes.play')}"));
  assert.ok(body.includes('onTogglePlay={playing ? stopPlayback : startPlayback}'));
  assert.ok(body.includes('const playTitle = playing'));
  assert.ok(body.includes('? t(\'concept.scenes.stop\')'));
});

test('the play timer keeps the shared local interval and is still disabled while playing', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const component = await readModule('domains/concept/ScenePlayInterval.tsx');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));

  // The playback hook binds the shared-store hook; the interval component owns
  // the subscription and the timer still reads the latest valid ref.
  assert.ok(playback.includes('useScenePlayInterval()'));
  assert.ok(!panel.includes('useScenePlayInterval()'));
  assert.ok(body.includes('playing={playing}'));
  assert.ok(actions.includes('disabled={playing}'));
  assert.ok(playback.includes('scenePlayDelayTimeoutMs(playDelayRef.current)'));
  assert.ok(component.includes('useSyncExternalStore('));
  assert.ok(component.includes('subscribeScenePlayDelay,'));
  assert.ok(component.includes('disabled={disabled}'));
  assert.ok(!panel.includes('localStorage'));
  // Saving one local interval never issues a document or host command.
  assert.ok(!component.includes('submitCommand'));
  assert.ok(!component.includes('invoke('));
});

test('playback cleanup covers buttons, tabs, closing the tray and document switches', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));

  // The document-switch effect stops playback before resetting local state.
  const documentEffect = body.slice(
    body.indexOf('// A new drawing starts with no local selection'),
    body.indexOf('}, [documentLabel]);'),
  );
  assert.ok(documentEffect.indexOf('stopPlayback();') < documentEffect.indexOf('pendingRef.current = null;'));
  // A read error during playback also stops it.
  const readCatch = dataHook.slice(
    dataHook.indexOf('.catch((error: unknown) => {'),
    dataHook.indexOf('return () => { live = false; };'),
  );
  assert.ok(readCatch.includes('if (playingRef.current) stopPlayback();'));
  // The unmount cleanup clears the pending timer without touching the document.
  const unmount = playback.slice(
    playback.indexOf('// Unmounting (closing the tray)'),
    playback.indexOf('// Another surface'),
  );
  assert.ok(unmount.includes('window.clearTimeout(playTimerRef.current);'));
  assert.ok(unmount.includes('playingRef.current = false;'));
  assert.ok(!unmount.includes('submitCommand'));
  // Outside clicks end playback before the row/tab/other panel can act.
  const outside = playback.slice(
    playback.indexOf('// A click outside Play/Stop'),
    playback.indexOf('// Unmounting (closing the tray)'),
  );
  assert.ok(outside.includes("document.addEventListener('pointerdown', onPointerDown, true);"));
  assert.ok(outside.includes("target.closest('.concept-scenespanel__play')"));
  assert.ok(outside.includes('stopPlayback();'));
  // A reset or another surface changing active stops; the initial unknown
  // active row on the bound document is not mistaken for an external change.
  const activeEffect = playback.slice(
    playback.indexOf('// Another surface'),
    playback.indexOf('const submitPlayStep = () => {'),
  );
  assert.ok(activeEffect.includes('if (!playingRef.current) return;'));
  assert.ok(activeEffect.includes('active === playAwaitingRef.current'));
  assert.ok(activeEffect.includes('active === playConfirmedRef.current'));
  assert.ok(activeEffect.includes('activeSnapshot.document === documentRef.current'));
  assert.ok(activeEffect.includes('stopPlayback();'));
});

test('the Play Animation control uses the panel bottom-action styling', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  assert.match(css, /\.concept-scenespanel__actions \{[^}]*flex-wrap: wrap/);
  assert.match(css, /\.concept-scenespanel__play \{[^}]*min-height: 24px/);
  assert.match(css, /\.concept-scenespanel__play \{[^}]*background: linear-gradient\(#fdfdfd, #eceef1\)/);
  assert.match(css, /\.concept-scenespanel__play:hover:not\(:disabled\) \{[^}]*border-color: #7fa6cf/);
  assert.match(css, /\.concept-scenespanel__play\[data-playing='true'\] \{[^}]*border-color: #7fa6cf/);
  assert.match(css, /\.concept-scenespanel__play:disabled \{[^}]*color: var\(--sw-scenespanel-disabled\)/);
  assert.match(css, /\.concept-scenespanel__play:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const selectorList of [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim())) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(
        selector.includes('.concept-scenespanel') || selector.includes('.concept-tray--default'),
        `unscoped selector: ${selector}`,
      );
    }
  }
  assert.ok(!/url\(|data:image/i.test(css));
});
