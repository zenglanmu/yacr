// Split out of `concept-scenes-play-delay.test.ts` (piece 2) to keep both files within the 500-line gate.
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

test('the defaults, range and step describe the local 0.5–5 second interval', () => {
  assert.equal(DEFAULT_SCENE_PLAY_DELAY_MS, 1500);
  assert.equal(MIN_SCENE_PLAY_DELAY_MS, 500);
  assert.equal(MAX_SCENE_PLAY_DELAY_MS, 5000);
  assert.equal(SCENE_PLAY_DELAY_STEP_MS, 500);
  assert.equal(SCENE_PLAY_DELAY_STORAGE_KEY, 'yacr.concept.scenePlayDelay');
  assert.equal(SCENE_PLAY_DELAY_STORAGE_VERSION, 1);

  assert.equal(scenePlayDelaySeconds(1500), 1.5);
  assert.equal(scenePlayDelaySeconds(500), 0.5);
  assert.equal(scenePlayDelayMsFromSeconds(1.5), 1500);
  assert.equal(scenePlayDelayMsFromSeconds(0.5), 500);
  assert.equal(scenePlayDelayMsFromSeconds(5), 5000);

  for (const valid of [500, 1000, 1500, 2000, 2500, 5000]) {
    assert.equal(isValidScenePlayDelayMs(valid), true, String(valid));
  }
  for (const invalid of [
    0, 499, 501, 750, 1250, 1300, 5001, -500,
    Number.NaN, Number.POSITIVE_INFINITY, '1500', null, undefined,
  ]) {
    assert.equal(isValidScenePlayDelayMs(invalid), false, String(invalid));
  }

  assert.equal(clampScenePlayDelayMs(0), 500);
  assert.equal(clampScenePlayDelayMs(250), 500);
  assert.equal(clampScenePlayDelayMs(750), 1000);
  assert.equal(clampScenePlayDelayMs(1499), 1500);
  assert.equal(clampScenePlayDelayMs(5001), 5000);
  assert.equal(clampScenePlayDelayMs(Number.NaN), 1500);
  assert.equal(clampScenePlayDelayMs(Number.POSITIVE_INFINITY), 1500);

  assert.equal(formatScenePlayDelaySeconds(1500), '1.5');
  assert.equal(formatScenePlayDelaySeconds(500), '0.5');
  assert.equal(formatScenePlayDelaySeconds(2000), '2');
  assert.equal(formatScenePlayDelaySeconds(750), '1.5');

  assert.equal(scenePlayDelayTimeoutMs(2000), 2000);
  assert.equal(scenePlayDelayTimeoutMs(750), 1500);
  assert.equal(scenePlayDelayTimeoutMs('2000'), 1500);
  assert.equal(scenePlayDelayTimeoutMs(Number.NaN), 1500);
});

test('the seconds field parses valid drafts and refuses empty, non-numeric, out-of-range and off-step input', () => {
  assert.deepEqual(parseScenePlayDelayInput('1.5'), { ok: true, delayMs: 1500 });
  assert.deepEqual(parseScenePlayDelayInput(' 2 '), { ok: true, delayMs: 2000 });
  assert.deepEqual(parseScenePlayDelayInput('0.5'), { ok: true, delayMs: 500 });
  assert.deepEqual(parseScenePlayDelayInput('5'), { ok: true, delayMs: 5000 });
  assert.deepEqual(parseScenePlayDelayInput('.5'), { ok: true, delayMs: 500 });

  assert.deepEqual(parseScenePlayDelayInput(''), { ok: false, problem: 'empty' });
  assert.deepEqual(parseScenePlayDelayInput('   '), { ok: false, problem: 'empty' });
  for (const raw of ['abc', '1e3', '-1', '+2', '1,5', '1.2.3', 'NaN', 'Infinity']) {
    assert.deepEqual(parseScenePlayDelayInput(raw), { ok: false, problem: 'number' }, raw);
  }
  assert.deepEqual(parseScenePlayDelayInput('0.4'), { ok: false, problem: 'range' });
  assert.deepEqual(parseScenePlayDelayInput('5.1'), { ok: false, problem: 'range' });
  assert.deepEqual(parseScenePlayDelayInput('10'), { ok: false, problem: 'range' });
  assert.deepEqual(parseScenePlayDelayInput('1.3'), { ok: false, problem: 'step' });
  assert.deepEqual(parseScenePlayDelayInput('1.25'), { ok: false, problem: 'step' });
});

test('stored payloads are versioned and anything stale or malformed falls back to 1.5 seconds', () => {
  assert.equal(
    parseStoredScenePlayDelayMs(serializeScenePlayDelayMs(2000)),
    2000,
  );
  assert.equal(
    serializeScenePlayDelayMs(1500),
    '{"version":1,"delayMs":1500}',
  );
  // Extra fields are ignored; the version and delay still control the result.
  assert.equal(
    parseStoredScenePlayDelayMs('{"version":1,"delayMs":2500,"extra":true}'),
    2500,
  );
  // A bare legacy number, the wrong version, a bad value, wrong types, arrays,
  // empty, oversized and unreadable payloads are all the default.
  for (const raw of [
    '2000',
    '{"version":0,"delayMs":2000}',
    '{"version":2,"delayMs":2000}',
    '{"version":1,"delayMs":750}',
    '{"version":1,"delayMs":250}',
    '{"version":1,"delayMs":6000}',
    '{"version":1,"delayMs":"2000"}',
    '{"version":1,"delayMs":null}',
    '{"version":1}',
    '{"delayMs":2000}',
    '[1,2,3]',
    'null',
    'true',
    '',
    '{bad',
    'x'.repeat(300),
  ]) {
    assert.equal(parseStoredScenePlayDelayMs(raw), 1500, raw.slice(0, 40));
  }
  for (const raw of [null, undefined, 2000, {}, []]) {
    assert.equal(parseStoredScenePlayDelayMs(raw), 1500, String(raw));
  }
});

test('storage reads and writes are safe and never rewrite a bad stored value', () => {
  resetScenePlayDelayStorageForTests();
  setScenePlayDelayStorageForTests(null);
  assert.equal(readStoredScenePlayDelayMs(), 1500);
  assert.equal(writeStoredScenePlayDelayMs(2000), false);

  const storage = makeStorage();
  setScenePlayDelayStorageForTests(storage);
  try {
    assert.equal(readStoredScenePlayDelayMs(), 1500);
    assert.equal(writeStoredScenePlayDelayMs(2000), true);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2000}',
    );
    assert.equal(readStoredScenePlayDelayMs(), 2000);

    // Invalid values are refused and leave the stored payload alone.
    assert.equal(writeStoredScenePlayDelayMs(750), false);
    assert.equal(writeStoredScenePlayDelayMs(9999), false);
    assert.equal(writeStoredScenePlayDelayMs(Number.NaN), false);
    assert.equal(writeStoredScenePlayDelayMs('2000'), false);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2000}',
    );

    // A corrupt existing payload reads as the default and is not rewritten.
    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, '{bad');
    assert.equal(readStoredScenePlayDelayMs(), 1500);
    assert.equal(storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY), '{bad');

    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, '{"version":1,"delayMs":750}');
    assert.equal(readStoredScenePlayDelayMs(), 1500);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":750}',
    );

    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, '{"version":0,"delayMs":2000}');
    assert.equal(readStoredScenePlayDelayMs(), 1500);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":0,"delayMs":2000}',
    );
  } finally {
    resetScenePlayDelayStorageForTests();
  }

  // A blocked or throwing storage is a silent no-op with the default read.
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
  };
  setScenePlayDelayStorageForTests(throwing);
  try {
    assert.equal(readStoredScenePlayDelayMs(), 1500);
    assert.equal(writeStoredScenePlayDelayMs(1500), false);
  } finally {
    resetScenePlayDelayStorageForTests();
  }
});

test('the shared local delay store notifies every subscriber and never writes bad input', () => {
  resetScenePlayDelayStorageForTests();
  resetScenePlayDelayStoreForTests();
  const storage = makeStorage();
  setScenePlayDelayStorageForTests(storage);
  resetScenePlayDelayStoreForTests();
  try {
    // The first read seeds the shared value from the versioned storage entry.
    assert.equal(getScenePlayDelayMs(), 1500);
    const seen = [];
    const unsubscribe = subscribeScenePlayDelay(() => {
      seen.push(getScenePlayDelayMs());
    });

    assert.equal(setScenePlayDelayMs(2000), true);
    assert.equal(getScenePlayDelayMs(), 2000);
    assert.deepEqual(seen, [2000]);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2000}',
    );

    // The same value is persisted again without waking subscribers.
    assert.equal(setScenePlayDelayMs(2000), true);
    assert.deepEqual(seen, [2000]);

    // Invalid input changes nothing, notifies nobody and writes nothing.
    for (const invalid of [0, 499, 750, 5001, Number.NaN, '2000', null, undefined]) {
      assert.equal(setScenePlayDelayMs(invalid), false, String(invalid));
      assert.equal(getScenePlayDelayMs(), 2000);
    }
    assert.deepEqual(seen, [2000]);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":2000}',
    );

    // Two subscribers see the same value; unsubscribing one leaves the other.
    const other = [];
    const offOther = subscribeScenePlayDelay(() => {
      other.push(getScenePlayDelayMs());
    });
    assert.equal(setScenePlayDelayMs(3500), true);
    assert.deepEqual(seen, [2000, 3500]);
    assert.deepEqual(other, [3500]);
    unsubscribe();
    offOther();
    assert.equal(setScenePlayDelayMs(1000), true);
    assert.deepEqual(seen, [2000, 3500]);
    assert.deepEqual(other, [3500]);

    // A bad stored payload falls back to 1.5 seconds on a fresh store and is
    // never rewritten by the read.
    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, '{"version":1,"delayMs":750}');
    resetScenePlayDelayStoreForTests();
    assert.equal(getScenePlayDelayMs(), 1500);
    assert.equal(
      storage.map.get(SCENE_PLAY_DELAY_STORAGE_KEY),
      '{"version":1,"delayMs":750}',
    );

    // A stored valid value seeds a fresh store.
    storage.map.set(SCENE_PLAY_DELAY_STORAGE_KEY, serializeScenePlayDelayMs(3000));
    resetScenePlayDelayStoreForTests();
    assert.equal(getScenePlayDelayMs(), 3000);
  } finally {
    resetScenePlayDelayStorageForTests();
    resetScenePlayDelayStoreForTests();
  }

  // A throwing storage keeps the in-memory value and silently refuses the
  // persisted copy; invalid input is still rejected first.
  const throwing = {
    getItem() { throw new Error('blocked'); },
    setItem() { throw new Error('blocked'); },
  };
  setScenePlayDelayStorageForTests(throwing);
  resetScenePlayDelayStoreForTests();
  try {
    assert.equal(getScenePlayDelayMs(), 1500);
    assert.equal(setScenePlayDelayMs(2500), true);
    assert.equal(getScenePlayDelayMs(), 2500);
    assert.equal(setScenePlayDelayMs(750), false);
    assert.equal(getScenePlayDelayMs(), 2500);
  } finally {
    resetScenePlayDelayStorageForTests();
    resetScenePlayDelayStoreForTests();
  }
});
export { BANNED, en, makeStorage, zh };
