// Model Info > Animation Scene Delay contract (round 152).
//
// The Scene Delay field is a real local preference, not a document field: it
// edits the same `yacr.concept.scenePlayDelay` value as the Scenes panel's
// Play interval and both mounted controls subscribe to one shared store. The
// official Scene Transitions controls stay disabled. Classifications and
// Geo-location stay display-only. No host setting, command or IPC is added.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DEFAULT_SCENE_PLAY_DELAY_MS,
  SCENE_PLAY_DELAY_STORAGE_KEY,
  getScenePlayDelayMs,
  parseScenePlayDelayInput,
  resetScenePlayDelayStoreForTests,
  resetScenePlayDelayStorageForTests,
  setScenePlayDelayMs,
  setScenePlayDelayStorageForTests,
  subscribeScenePlayDelay,
} from '../src/domains/concept/scene-play-delay.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主/i;

function makeStorage(seed = {}) {
  const map = new Map(Object.entries(seed));
  return {
    map,
    getItem(key) {
      return map.has(key) ? map.get(key) : null;
    },
    setItem(key, value) {
      map.set(key, value);
    },
    removeItem(key) {
      map.delete(key);
    },
  };
}

test('Animation renders a real editable Scene Delay while Scene Transitions stays disabled', async () => {
  const pages = await readModule('domains/concept/ConceptModelInfoStaticPages.tsx');
  const animation = pages.slice(0, pages.indexOf('export function ClassificationsPage'));

  // The page reads and writes the shared local delay through the Scenes hook.
  assert.ok(animation.includes("import { useScenePlayInterval } from './ScenePlayInterval.tsx';"));
  for (const constant of [
    'MAX_SCENE_PLAY_DELAY_MS',
    'MIN_SCENE_PLAY_DELAY_MS',
    'SCENE_PLAY_DELAY_STEP_MS',
  ]) {
    assert.ok(animation.includes(constant), constant);
  }
  assert.ok(animation.includes('} = useScenePlayInterval();'));
  for (const handler of ['draft,', 'error,', 'onChange,', 'onBlur,', 'onKeyDown,', 'onReset,']) {
    assert.ok(animation.includes(handler), handler);
  }

  // Scene Transitions keeps the exact disabled official controls.
  assert.ok(animation.includes(
    '<Group titleKey="concept.model_info.animation.scene_transitions" t={t}>',
  ));
  assert.ok(animation.includes(
    '<DisabledCheck labelKey="concept.model_info.animation.enable_scene_transitions" t={t} />',
  ));
  assert.ok(animation.includes(
    '<DisabledSpinbox labelKey="concept.model_info.animation.scene_transitions" t={t} />',
  ));
  assert.equal(animation.split('<DisabledCheck').length - 1, 1);
  assert.equal(animation.split('<DisabledSpinbox').length - 1, 1);
  assert.ok(!animation.includes('<DisabledSpinbox labelKey="concept.model_info.animation.scene_delay"'));

  // Scene Delay is a controlled number field with the same range and step.
  assert.ok(animation.includes(
    '<Group titleKey="concept.model_info.animation.scene_delay" t={t}>',
  ));
  for (const needle of [
    'id="concept-model-info-animation-scene-delay"',
    'type="number"',
    'className="concept-model-info__input concept-model-info__scene-delay-input"',
    'min={MIN_SCENE_PLAY_DELAY_MS / 1000}',
    'max={MAX_SCENE_PLAY_DELAY_MS / 1000}',
    'step={SCENE_PLAY_DELAY_STEP_MS / 1000}',
    'value={draft}',
    "aria-label={t('concept.model_info.animation.scene_delay')}",
    'aria-describedby="concept-model-info-animation-scene-delay-hint"',
    'aria-invalid={error ? true : undefined}',
    "title={t('concept.model_info.animation.scene_delay_hint')}",
    'onChange={event => { onChange(event.currentTarget.value); }}',
    'onBlur={onBlur}',
    'onKeyDown={onKeyDown}',
    'onClick={onReset}',
    "t('concept.model_info.animation.seconds')",
    "t('concept.model_info.animation.scene_delay_reset')",
    "t('concept.model_info.animation.scene_delay_reset_hint')",
    "t('concept.model_info.animation.scene_delay_hint')",
    "t('concept.model_info.animation.scene_delay_invalid')",
    'id="concept-model-info-animation-scene-delay-hint"',
    'className="concept-model-info__hint concept-model-info__scene-delay-hint"',
    'className="concept-model-info__error concept-model-info__scene-delay-error"',
    'role="alert"',
  ]) {
    assert.ok(animation.includes(needle), needle);
  }
  // The Scenes input stays disabled during playback; this page has no
  // playback state and its local field is always editable.
  assert.ok(!animation.includes('disabled={disabled}'));
  assert.ok(!animation.includes('playing'));

  // The hint sits after the row, and the reset button lives in the row.
  assert.ok(
    animation.indexOf('id="concept-model-info-animation-scene-delay-hint"')
      > animation.indexOf('onClick={onReset}'),
  );
  assert.ok(
    animation.indexOf('role="alert"')
      > animation.indexOf('id="concept-model-info-animation-scene-delay-hint"'),
  );
});

test('the Scene Delay field and Scenes Play interval share one subscribed local store', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const component = await readModule('domains/concept/ScenePlayInterval.tsx');
  const pages = await readModule('domains/concept/ConceptModelInfoStaticPages.tsx');
  const helper = await readModule('domains/concept/scene-play-delay.ts');

  // Both surfaces call the same hook; the hook subscribes to the shared store.
  assert.equal(pages.split('useScenePlayInterval()').length - 1, 1);
  assert.ok(playback.includes('useScenePlayInterval()'));
  assert.ok(panel.includes("import { useScenesPlayback } from './useScenesPlayback.ts';"));
  assert.ok(!panel.includes('useScenePlayInterval()'));
  assert.ok(component.includes('useSyncExternalStore('));
  assert.ok(component.includes('subscribeScenePlayDelay,'));
  assert.ok(component.includes('getScenePlayDelayMs,'));
  assert.ok(component.includes('setScenePlayDelayMs(parsed.delayMs);'));
  assert.ok(component.includes('setScenePlayDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS);'));
  assert.ok(component.includes('const [syncedDelayMs, setSyncedDelayMs] = useState(playDelayMs);'));
  assert.ok(component.includes('if (syncedDelayMs !== playDelayMs) {'));
  assert.ok(!component.includes('useState(() => readStoredScenePlayDelayMs())'));
  assert.ok(!component.includes('writeStoredScenePlayDelayMs'));

  // The store helper owns the only storage access and the versioned key.
  for (const needle of [
    "export const SCENE_PLAY_DELAY_STORAGE_KEY = 'yacr.concept.scenePlayDelay';",
    'export const SCENE_PLAY_DELAY_STORAGE_VERSION = 1;',
    'export function getScenePlayDelayMs(): number',
    'export function subscribeScenePlayDelay(',
    'export function setScenePlayDelayMs(delayMs: unknown): boolean',
    'export function resetScenePlayDelayStoreForTests(): void',
    'if (!isValidScenePlayDelayMs(delayMs)) return false;',
    'writeStoredScenePlayDelayMs(delayMs);',
  ]) {
    assert.ok(helper.includes(needle), needle);
  }
  // Invalid input returns before any notify or write.
  const setter = helper.slice(
    helper.indexOf('export function setScenePlayDelayMs('),
    helper.indexOf('/** Test hook: forget the cached value'),
  );
  assert.ok(setter.indexOf('if (!isValidScenePlayDelayMs(delayMs)) return false;') < setter.indexOf('cachedDelayMs = delayMs;'));
  assert.ok(setter.indexOf('cachedDelayMs = delayMs;') < setter.indexOf('notifyScenePlayDelay()'));
  assert.ok(setter.indexOf('notifyScenePlayDelay()') < setter.indexOf('writeStoredScenePlayDelayMs(delayMs);'));
  assert.ok(!setter.includes('sessionStorage'));

  // No new document field, command, IPC, shell or storage in the page module.
  for (const forbidden of [
    'useState',
    'useEffect',
    'useRef',
    'useSyncExternalStore',
    'useShell',
    'submitCommand',
    'runCommand',
    'invoke(',
    'cad_set_setting',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'SCENE SAVE',
    'SCENE UPDATE',
  ]) {
    assert.ok(!pages.includes(forbidden), `StaticPages must not contain ${forbidden}`);
  }
  // Classifications and Geo-location stay display-only after Animation.
  const afterAnimation = pages.slice(pages.indexOf('export function ClassificationsPage'));
  assert.ok(!afterAnimation.includes('useScenePlayInterval'));
  assert.ok(!afterAnimation.includes('disabled={'));
});

test('the shared store reflects edits between two mounted controls, refuses bad input and falls back safely', () => {
  resetScenePlayDelayStorageForTests();
  resetScenePlayDelayStoreForTests();
  const storage = makeStorage();
  setScenePlayDelayStorageForTests(storage);
  resetScenePlayDelayStoreForTests();
  try {
    assert.equal(getScenePlayDelayMs(), DEFAULT_SCENE_PLAY_DELAY_MS);
    const modelInfoSeen = [];
    const scenesSeen = [];
    const offModelInfo = subscribeScenePlayDelay(() => {
      modelInfoSeen.push(getScenePlayDelayMs());
    });
    const offScenes = subscribeScenePlayDelay(() => {
      scenesSeen.push(getScenePlayDelayMs());
    });

    // A valid draft parsed exactly like the field is written once and both
    // subscribers see the same new value.
    const parsed = parseScenePlayDelayInput('2.5');
    assert.equal(parsed.ok, true);
    assert.equal(setScenePlayDelayMs(parsed.delayMs), true);
    assert.deepEqual(modelInfoSeen, [2500]);
    assert.deepEqual(scenesSeen, [2500]);
    assert.equal(getScenePlayDelayMs(), 2500);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2500}',
    );

    // Off-step, out-of-range, empty and non-numeric drafts keep the value and
    // never touch storage or notify either control.
    for (const raw of ['1.3', '0.4', '9', '', 'abc']) {
      const bad = parseScenePlayDelayInput(raw);
      assert.equal(bad.ok, false, raw);
      if (!bad.ok) assert.equal(setScenePlayDelayMs(bad.delayMs), false);
    }
    assert.equal(getScenePlayDelayMs(), 2500);
    assert.deepEqual(modelInfoSeen, [2500]);
    assert.deepEqual(scenesSeen, [2500]);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2500}',
    );

    // Reset from either surface returns both to the default.
    assert.equal(setScenePlayDelayMs(DEFAULT_SCENE_PLAY_DELAY_MS), true);
    assert.deepEqual(modelInfoSeen, [2500, 1500]);
    assert.deepEqual(scenesSeen, [2500, 1500]);
    assert.equal(getScenePlayDelayMs(), 1500);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":1500}',
    );
    offModelInfo();
    offScenes();

    // A corrupt stored payload reads as 1.5 seconds and is never rewritten.
    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, '{bad');
    resetScenePlayDelayStoreForTests();
    assert.equal(getScenePlayDelayMs(), 1500);
    assert.equal(storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY), '{bad');
  } finally {
    resetScenePlayDelayStorageForTests();
    resetScenePlayDelayStoreForTests();
  }

  // A blocked storage keeps the local value in use and never throws.
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
  };
  setScenePlayDelayStorageForTests(throwing);
  resetScenePlayDelayStoreForTests();
  try {
    assert.equal(getScenePlayDelayMs(), 1500);
    assert.equal(setScenePlayDelayMs(3000), true);
    assert.equal(getScenePlayDelayMs(), 3000);
    assert.equal(setScenePlayDelayMs(750), false);
    assert.equal(getScenePlayDelayMs(), 3000);
  } finally {
    resetScenePlayDelayStorageForTests();
    resetScenePlayDelayStoreForTests();
  }
});

test('the Animation Scene Delay copy is bilingual and free of brand or development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.model_info.animation.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.model_info.animation.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const suffix of [
    'scene_transitions',
    'enable_scene_transitions',
    'seconds',
    'scene_delay',
    'scene_delay_hint',
    'scene_delay_reset',
    'scene_delay_reset_hint',
    'scene_delay_invalid',
  ]) {
    const key = `concept.model_info.animation.${suffix}`;
    assert.ok(zhKeys.includes(key), key);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.equal(zh['concept.model_info.animation.scene_delay'], '场景延迟');
  assert.equal(en['concept.model_info.animation.scene_delay'], 'Scene Delay');
  assert.equal(zh['concept.model_info.animation.scene_delay_reset'], '重置');
  assert.equal(en['concept.model_info.animation.scene_delay_reset'], 'Reset');
  assert.match(zh['concept.model_info.animation.scene_delay_hint'], /本机/);
  assert.match(en['concept.model_info.animation.scene_delay_hint'], /this device/);
  assert.match(zh['concept.model_info.animation.scene_delay_hint'], /0\.5–5/);
  assert.match(en['concept.model_info.animation.scene_delay_hint'], /0\.5.*5/);
  assert.match(zh['concept.model_info.animation.scene_delay_reset_hint'], /1\.5/);
  assert.match(en['concept.model_info.animation.scene_delay_reset_hint'], /1\.5/);
  assert.match(zh['concept.model_info.animation.scene_delay_invalid'], /0\.5/);
  assert.match(en['concept.model_info.animation.scene_delay_invalid'], /0\.5/);
  // Scene Transitions copy is unchanged by this round.
  assert.equal(zh['concept.model_info.animation.scene_transitions'], '场景过渡');
  assert.equal(en['concept.model_info.animation.scene_transitions'], 'Scene Transitions');
  assert.equal(zh['concept.model_info.animation.enable_scene_transitions'], '启用场景过渡');
  assert.equal(en['concept.model_info.animation.enable_scene_transitions'], 'Enable scene transitions');
});

test('the Scene Delay styles stay scoped to the Model Info window', async () => {
  const css = await readModule('domains/concept/concept-model-info.css');
  for (const selector of [
    '.concept-model-info__scene-delay-input {',
    ".concept-model-info__scene-delay-input[aria-invalid='true'] {",
    '.concept-model-info__scene-delay-input:focus-visible {',
    '.concept-model-info__scene-delay-hint {',
  ]) {
    assert.ok(css.includes(selector), selector);
  }
  assert.match(css, /\.concept-model-info__scene-delay-input \{[^}]*width: 58px/);
  assert.match(css, /\.concept-model-info__scene-delay-input \{[^}]*text-align: right/);
  assert.match(css, /\.concept-model-info__scene-delay-input\[aria-invalid='true'\] \{[^}]*border-color: #b3261e/);

  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const selectorList of [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim())) {
    if (selectorList.startsWith('@')) continue;
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(
        selector.includes('.concept-model-info'),
        `unscoped selector: ${selector}`,
      );
    }
  }
  assert.ok(!/url\(|data:image/i.test(css));
});
