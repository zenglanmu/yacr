// Concept Scenes panel local play interval contract (round 149).
//
// Play Animation keeps its real restore funnel, but the wait between frames is
// an application-owned local preference: one versioned `localStorage` entry,
// editable next to the Play control in seconds, 0.5–5 in 0.5 second steps and
// defaulting to 1.5 seconds. No document field, no host setting, no command and
// no new IPC are involved. Bad input keeps the current interval and writes
// nothing; bad stored data falls back to the default and is not rewritten. The
// input and Reset are disabled while playback runs, so every armed timer uses
// the value in effect when it was scheduled.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_SCENE_PLAY_DELAY_MS,
  MAX_SCENE_PLAY_DELAY_MS,
  MIN_SCENE_PLAY_DELAY_MS,
  SCENE_PLAY_DELAY_STEP_MS,
  SCENE_PLAY_DELAY_STORAGE_KEY,
  SCENE_PLAY_DELAY_STORAGE_VERSION,
  clampScenePlayDelayMs,
  formatScenePlayDelaySeconds,
  getScenePlayDelayMs,
  isValidScenePlayDelayMs,
  parseScenePlayDelayInput,
  parseStoredScenePlayDelayMs,
  readStoredScenePlayDelayMs,
  resetScenePlayDelayStoreForTests,
  resetScenePlayDelayStorageForTests,
  scenePlayDelayMsFromSeconds,
  scenePlayDelaySeconds,
  scenePlayDelayTimeoutMs,
  serializeScenePlayDelayMs,
  setScenePlayDelayMs,
  setScenePlayDelayStorageForTests,
  subscribeScenePlayDelay,
  writeStoredScenePlayDelayMs,
} from '../src/domains/concept/scene-play-delay.ts';
import { BANNED, en, makeStorage, zh } from "./defaults-range.ts";

test('the Scenes panel exposes a real editable interval next to Play and arms timers with the current value', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const component = await readModule('domains/concept/ScenePlayInterval.tsx');
  const helper = await readModule('domains/concept/scene-play-delay.ts');
  const helpers = await readModule('domains/concept/scenes-panel.ts');
  const body = panel.slice(panel.indexOf('export function ScenesBody()'));

  assert.ok(playback.includes("from './scene-play-delay.ts';"), 'the playback hook imports the delay helper');
  assert.ok(component.includes("from './scene-play-delay.ts';"), 'interval component imports the delay helper');
  for (const needle of [
    'useScenePlayInterval()',
    'ref: playDelayRef,',
    'scenePlayDelayTimeoutMs(playDelayRef.current)',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  for (const needle of [
    'playing={playing}',
    'playDelayDraft={playDelayDraft}',
    'playDelayError={playDelayError}',
    'changePlayDelay={changePlayDelay}',
    'normalizePlayDelayDraft={normalizePlayDelayDraft}',
    'playDelayKeyDown={playDelayKeyDown}',
    'resetPlayDelay={resetPlayDelay}',
  ]) {
    assert.ok(body.includes(needle), needle);
  }
  for (const needle of [
    '<ScenePlayInterval',
    'draft={playDelayDraft}',
    'error={playDelayError}',
    'disabled={playing}',
    'onChange={changePlayDelay}',
    'onBlur={normalizePlayDelayDraft}',
    'onKeyDown={playDelayKeyDown}',
    'onReset={resetPlayDelay}',
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  // The interval state, handlers and field markup live in the display module;
  // the body only binds them to the Play button's `playing` flag and the timer.
  for (const needle of [
    'const playDelayMs = useSyncExternalStore(',
    'subscribeScenePlayDelay,',
    'getScenePlayDelayMs,',
    'const [playDelayDraft, setPlayDelayDraft] = useState(',
    'const [playDelayError, setPlayDelayError] = useState(false);',
    'const playDelayRef = useRef(playDelayMs);',
    'const [syncedDelayMs, setSyncedDelayMs] = useState(playDelayMs);',
    'playDelayRef.current = playDelayMs;',
    'className="concept-scenespanel__play-interval"',
    'className="concept-scenespanel__play-interval-label"',
    'htmlFor="concept-scenespanel-play-interval"',
    'id="concept-scenespanel-play-interval"',
    'type="number"',
    'className="concept-scenespanel__play-interval-input"',
    'min={MIN_SCENE_PLAY_DELAY_MS / 1000}',
    'max={MAX_SCENE_PLAY_DELAY_MS / 1000}',
    'step={SCENE_PLAY_DELAY_STEP_MS / 1000}',
    'value={draft}',
    "aria-label={t('concept.scenes.play_interval')}",
    'aria-describedby="concept-scenespanel-play-interval-hint"',
    'aria-invalid={error ? true : undefined}',
    "title={t('concept.scenes.play_interval_hint')}",
    'onChange={event => { onChange(event.currentTarget.value); }}',
    'onBlur={onBlur}',
    'onClick={onReset}',
    "t('concept.scenes.play_interval_unit')",
    "t('concept.scenes.play_interval_reset')",
    "t('concept.scenes.play_interval_reset_hint')",
    "t('concept.scenes.play_interval_invalid')",
    'role="alert"',
    'const changePlayDelay = (raw: string) => {',
    'const normalizePlayDelayDraft = () => {',
    'const playDelayKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {',
    'const resetPlayDelay = () => {',
  ]) {
    assert.ok(component.includes(needle), needle);
  }

  // The control sits after Play in the same bottom-action group.
  assert.ok(
    actions.indexOf('className="concept-scenespanel__play"')
      < actions.indexOf('<ScenePlayInterval'),
  );
  assert.ok(
    actions.indexOf('<ScenePlayInterval')
      < actions.indexOf('className="concept-scenespanel__update"'),
  );
  assert.ok(
    component.indexOf('className="concept-scenespanel__play-interval"')
      < component.indexOf('className="concept-scenespanel__play-interval-label"'),
  );

  // Empty/non-numeric/out-of-range/off-step input returns before any state
  // update or write; a valid draft updates the ref immediately and only then
  // persists it.
  const change = component.slice(
    component.indexOf('const changePlayDelay = (raw: string) => {'),
    component.indexOf('const normalizePlayDelayDraft = () => {'),
  );
  assert.ok(change.includes('const parsed = parseScenePlayDelayInput(raw);'));
  assert.ok(change.indexOf('if (!parsed.ok) {') < change.indexOf('setPlayDelayError(true);'));
  assert.ok(change.indexOf('setPlayDelayError(true);') < change.indexOf('return;'));
  assert.ok(change.indexOf('return;') < change.indexOf('setPlayDelayError(false);'));
  assert.ok(change.indexOf('setPlayDelayError(false);') < change.indexOf('setSyncedDelayMs(parsed.delayMs);'));
  assert.ok(change.indexOf('setSyncedDelayMs(parsed.delayMs);') < change.indexOf('playDelayRef.current = parsed.delayMs;'));
  assert.ok(change.indexOf('playDelayRef.current = parsed.delayMs;') < change.indexOf('setScenePlayDelayMs(parsed.delayMs);'));
  assert.equal(change.split('setScenePlayDelayMs(').length - 1, 1);
  assert.ok(!change.includes('writeStoredScenePlayDelayMs'));

  // Blur, Enter on a valid draft and Escape keep their exact re-normalization
  // branch in the same handler module.
  const keyDown = component.slice(
    component.indexOf('const playDelayKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {'),
    component.indexOf('const resetPlayDelay = () => {'),
  );
  assert.ok(keyDown.includes("if (event.key === 'Enter') {"));
  assert.ok(keyDown.includes('event.preventDefault();'));
  assert.ok(keyDown.includes('if (parseScenePlayDelayInput(playDelayDraft).ok) normalizePlayDelayDraft();'));
  assert.ok(keyDown.includes("} else if (event.key === 'Escape') {"));
  assert.ok(keyDown.includes('normalizePlayDelayDraft();'));

  // The timer reads the latest valid ref every time it arms a frame.
  const schedule = playback.slice(
    playback.indexOf('const scheduleNextPlayStep = () => {'),
    playback.indexOf('// A click outside'),
  );
  assert.ok(schedule.includes('}, scenePlayDelayTimeoutMs(playDelayRef.current));'));
  assert.ok(!schedule.includes('SCENE_PLAY_DELAY_MS'));

  // Reset returns to the 1.5 second default in state, ref, draft and storage.
  const reset = component.slice(
    component.indexOf('const resetPlayDelay = () => {'),
    component.indexOf('\n  return {\n    draft: playDelayDraft,'),
  );
  assert.ok(reset.length > 0);
  assert.ok(reset.includes('setSyncedDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS);'));
  assert.ok(reset.includes('playDelayRef.current = DEFAULT_SCENE_PLAY_DELAY_MS;'));
  assert.ok(reset.includes('setPlayDelayDraft(formatScenePlayDelaySeconds(DEFAULT_SCENE_PLAY_DELAY_MS));'));
  assert.ok(reset.includes('setScenePlayDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS);'));

  // The input and Reset are disabled while playing, so no value can change
  // between arming an already scheduled frame and playing it.
  const interval = component.slice(
    component.indexOf('className="concept-scenespanel__play-interval"'),
    component.indexOf('\n  );\n}'),
  );
  assert.ok((interval.match(/disabled=\{disabled\}/g) ?? []).length >= 2);
  assert.ok(interval.includes('disabled={disabled}\n        onChange='));
  assert.ok(interval.includes('disabled={disabled}\n        onClick={onReset}'));
  assert.ok(interval.length > 0);
  const intervalWiring = actions.slice(
    actions.indexOf('<ScenePlayInterval'),
    actions.indexOf('className="concept-scenespanel__update"'),
  );
  assert.ok(intervalWiring.includes('disabled={playing}'));
  assert.ok(body.includes('playing={playing}'));
  assert.ok(!component.includes('playing'), 'the display module has no playback state of its own');
  assert.ok(!body.includes('const [playDelayMs, setPlayDelayMs]'), 'the body never duplicates interval state');

  // Local only: one read site and one funnel site remain, no host setting
  // command, no new IPC and no fake scene/animation command.
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!panel.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.equal(panel.split('shell.submitCommand(').length - 1, 1);
  for (const forbidden of [
    'cad_set_setting',
    'SCENE PLAY',
    'SCENE ANIMATION',
    'SCENE UPDATE',
    "invoke('cad_command'",
    'localStorage',
    'sessionStorage',
    'Model Info',
  ]) {
    assert.ok(!panel.includes(forbidden), forbidden);
  }
  const panelLines = panel.endsWith('\n') ? panel.slice(0, -1).split('\n').length : panel.split('\n').length;
  assert.ok(panelLines >= 380 && panelLines <= 450, `panel ${panelLines} lines within 380-450`);
  assert.ok(playback.split('\n').length < 1000, 'playback hook stays under the code-file ceiling');
  assert.ok(component.split('\n').length < 1000, 'interval component stays under the code-file ceiling');
  assert.ok(!panel.includes('className="concept-scenespanel__play-interval"'));
  assert.ok(!panel.includes('parseScenePlayDelayInput'));
  assert.ok(!panel.includes('readStoredScenePlayDelayMs'));
  assert.ok(!panel.includes('writeStoredScenePlayDelayMs'));
  assert.ok(helpers.includes('export const SCENE_PLAY_DELAY_MS = DEFAULT_SCENE_PLAY_DELAY_MS;'));
  assert.ok(helpers.includes("import { DEFAULT_SCENE_PLAY_DELAY_MS } from './scene-play-delay.ts';"));

  // The one local key and all storage access live in the helper; it cannot
  // reach the command funnel or another storage.
  assert.ok(component.includes('getScenePlayDelayMs'));
  assert.ok(component.includes('subscribeScenePlayDelay'));
  assert.ok(component.includes('setScenePlayDelayMs'));
  assert.ok(!component.includes('readStoredScenePlayDelayMs'));
  assert.ok(!component.includes('writeStoredScenePlayDelayMs'));
  assert.ok(!component.includes('localStorage'));
  assert.ok(!component.includes('sessionStorage'));
  assert.ok(!component.includes("invoke('"));
  assert.ok(!component.includes('cad_set_setting'));
  assert.ok(!component.includes('SCENE '));
  assert.ok(helper.includes("export const SCENE_PLAY_DELAY_STORAGE_KEY = 'yacr.concept.scenePlayDelay';"));
  assert.ok(helper.includes('localStorage'));
  assert.ok(helper.includes('try {'));
  assert.ok(helper.includes('catch {'));
  assert.ok(helper.includes('storage.getItem(SCENE_PLAY_DELAY_STORAGE_KEY)'));
  assert.ok(helper.includes('storage.setItem('));
  assert.ok(helper.includes('export function getScenePlayDelayMs(): number'));
  assert.ok(helper.includes('export function subscribeScenePlayDelay('));
  assert.ok(helper.includes('export function setScenePlayDelayMs(delayMs: unknown): boolean'));
  assert.ok(helper.includes('writeStoredScenePlayDelayMs(delayMs);'));
  assert.ok(helper.includes('export function resetScenePlayDelayStoreForTests(): void'));
  assert.ok(!helper.includes('sessionStorage'));
  assert.ok(!helper.includes("invoke('"));
  assert.ok(!helper.includes('cad_set_setting'));
  assert.ok(!helper.includes('SCENE '));
});

test('the interval controls keep the Scenes panel CSS scope and neutral styling', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  for (const selector of [
    '.concept-scenespanel__play-interval {',
    '.concept-scenespanel__play-interval-label {',
    '.concept-scenespanel__play-interval-input {',
    '.concept-scenespanel__play-interval-input:focus-visible {',
    '.concept-scenespanel__play-interval-input:disabled {',
    '.concept-scenespanel__play-interval-unit {',
    '.concept-scenespanel__play-interval-reset {',
    '.concept-scenespanel__play-interval-reset:hover:not(:disabled) {',
    '.concept-scenespanel__play-interval-reset:disabled {',
    '.concept-scenespanel__play-interval-reset:focus-visible {',
    '.concept-scenespanel__play-interval-hint,',
    '.concept-scenespanel__play-interval-error {',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
  assert.match(css, /\.concept-scenespanel__play-interval \{[^}]*flex-wrap: wrap/);
  assert.match(css, /\.concept-scenespanel__play-interval-input \{[^}]*min-height: 24px/);
  assert.match(css, /\.concept-scenespanel__play-interval-input:disabled \{[^}]*color: var\(--sw-scenespanel-disabled\)/);
  assert.match(css, /\.concept-scenespanel__play-interval-error \{[^}]*color: #7a2b2b/);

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

test('the play interval copy is bilingual, user-facing and free of brand or development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const suffix of [
    'play_interval',
    'play_interval_unit',
    'play_interval_hint',
    'play_interval_invalid',
    'play_interval_reset',
    'play_interval_reset_hint',
  ]) {
    const key = `concept.scenes.${suffix}`;
    assert.ok(zhKeys.includes(key), key);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.equal(zh['concept.scenes.play_interval'], '播放间隔');
  assert.equal(en['concept.scenes.play_interval'], 'Play interval');
  assert.equal(zh['concept.scenes.play_interval_unit'], '秒');
  assert.equal(en['concept.scenes.play_interval_unit'], 's');
  assert.match(zh['concept.scenes.play_interval_hint'], /0\.5–5/);
  assert.match(en['concept.scenes.play_interval_hint'], /0\.5.*5/);
  assert.match(zh['concept.scenes.play_interval_invalid'], /0\.5/);
  assert.match(en['concept.scenes.play_interval_invalid'], /0\.5/);
  assert.match(zh['concept.scenes.play_interval_reset_hint'], /1\.5/);
  assert.match(en['concept.scenes.play_interval_reset_hint'], /1\.5/);
});
