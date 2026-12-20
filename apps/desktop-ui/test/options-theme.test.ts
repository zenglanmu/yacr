// Display > Color theme contract: the host's existing `theme` setting exposed
// through the Options staging seam, applied only after the read-back confirms
// it, with no fabricated default and no optimistic flip.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  SETTINGS_ERROR,
  THEME_CHOICES,
  applyFailureView,
  applyPayload,
  dirtyFields,
  draftFromSettings,
  entryVisible,
  fieldById,
  fieldsForTab,
  normalizeValue,
  settleSettings,
  validateField,
  writeAll,
} from '../src/options/options.ts';
import {
  THEME_SETTING_KEY,
  THEME_STORAGE_KEY,
  applyConfirmedTheme,
} from '../src/theme/theme.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');

/** Record every IPC the dialog makes, in order. */
function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push(args === undefined ? { command } : { command, args });
    const answer = typeof handler === 'function' ? handler(command, args, calls.length) : handler;
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

test('Color theme is the host theme setting exposed as the official Display row', () => {
  const field = fieldById('theme');
  assert.ok(field, 'theme row exists');
  assert.equal(field.kind, 'select');
  assert.equal(field.tab, 'display');
  // The snapshot field and the write key are the host's existing `theme`
  // setting; the theme toggle writes the same key.
  assert.equal(field.wire, 'theme');
  assert.equal(field.key, 'theme');
  assert.equal(field.key, THEME_SETTING_KEY);
  assert.deepEqual(field.choices, ['dark', 'light']);
  assert.deepEqual(THEME_CHOICES, ['dark', 'light']);
  assert.equal(field.choiceKeyPrefix, 'options.theme');
  assert.equal(field.labelKey, 'options.field.theme');
  assert.equal(field.helpKey, 'options.help.theme');
  // Official Display order: Color theme (Window Elements) is the first row;
  // every pre-existing Display row is still present.
  assert.deepEqual(fieldsForTab('display').map(entry => entry.id), [
    'theme', 'backgroundModel', 'backgroundPaper', 'crosshairSize', 'grid', 'axes',
    'selectionHighlight', 'snapHints', 'gpuStorageDisabled', 'gpuBudgetPercent', 'msaaMode',
  ]);
  // Both catalogs carry the row copy and a readable label for each token; the
  // wire spelling is never rendered raw.
  assert.equal(en[field.labelKey], 'Color theme');
  assert.equal(zh[field.labelKey], '颜色主题');
  assert.equal(en['options.theme.dark'], 'Dark');
  assert.equal(en['options.theme.light'], 'Light');
  assert.equal(zh['options.theme.dark'], '深色');
  assert.equal(zh['options.theme.light'], '浅色');
  for (const choice of field.choices) {
    const key = `${field.choiceKeyPrefix}.${choice}`;
    assert.notEqual(tEn(key), key, `en ${key}`);
    assert.notEqual(tZh(key), key, `zh-CN ${key}`);
  }
  for (const key of [field.labelKey, field.helpKey, 'options.theme.dark', 'options.theme.light']) {
    assert.equal(/autocad|2024/i.test(en[key]), false, `en ${key} names a product`);
    assert.equal(/autocad|2024/i.test(zh[key]), false, `zh-CN ${key} names a product`);
  }
});

test('theme reads from cad_settings, stages only a real change and writes the existing key', async () => {
  const dark = { theme: 'dark' };
  const light = { theme: 'light' };
  assert.equal(draftFromSettings(dark).theme, 'dark');
  assert.equal(draftFromSettings(light).theme, 'light');
  // No default is invented for an unreported or malformed host answer.
  assert.equal(draftFromSettings({}).theme, null);
  assert.equal(draftFromSettings({ theme: 'Dark' }).theme, null);
  assert.equal(draftFromSettings({ theme: 1 }).theme, null);
  // The closed two-token set mirrors the host, with no clamping.
  assert.equal(validateField('theme', 'dark'), null);
  assert.equal(validateField('theme', 'light'), null);
  for (const bad of ['Dark', 'LIGHT', 'auto', '', null, true, 1]) {
    assert.equal(validateField('theme', bad), SETTINGS_ERROR.invalidValue, String(bad));
  }
  assert.equal(normalizeValue('theme', 'light'), 'light');
  assert.equal(normalizeValue('theme', 'Light'), null);
  // Unchanged, clean or unreported: nothing to write.
  assert.deepEqual(dirtyFields(draftFromSettings(dark), dark), []);
  assert.deepEqual(applyPayload(draftFromSettings({}), {}), []);
  const draft = { ...draftFromSettings(dark), theme: 'light' };
  assert.deepEqual(dirtyFields(draft, dark), ['theme']);
  const payload = applyPayload(draft, dark);
  assert.deepEqual(payload, [{ field: 'theme', key: 'theme', value: 'light' }]);
  // One typed string write under the existing cad_set_setting key.
  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, payload), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'theme', value: 'light' } },
  ]);
  // The read-back check accepts only the written token.
  const entry = payload[0];
  assert.equal(entryVisible(light, entry), true);
  assert.equal(entryVisible(dark, entry), false);
});

test('a refused or unconfirmed theme write is reported, never treated as applied', async () => {
  const entry = { field: 'theme', key: 'theme', value: 'light' };
  const refused = recordingInvoke(() => {
    throw 'settings.invalid_value: theme must be dark or light';
  });
  assert.deepEqual(await writeAll(refused.invoke, [entry]), {
    kind: 'failed', field: 'theme', key: 'theme', code: 'settings.invalid_value',
  });
  // `accepted: true` means queued, not applied: settle retries until the
  // snapshot shows the token, and reports stale when it never does.
  let reads = 0;
  const neverShown = recordingInvoke(command => {
    if (command === 'cad_set_setting') return { accepted: true };
    reads += 1;
    return { theme: 'dark' };
  });
  const stale = await settleSettings(neverShown.invoke, [entry], {
    attempts: 3, delayMs: 0, sleep: async () => {},
  });
  assert.deepEqual(stale, { kind: 'stale', settings: { theme: 'dark' } });
  assert.equal(reads, 3, 'every attempt re-read the snapshot');
  // Once the host reports the new value, the re-read confirms it.
  const confirmed = recordingInvoke(command => {
    if (command === 'cad_set_setting') return { accepted: true };
    return { theme: 'light' };
  });
  const ok = await settleSettings(confirmed.invoke, [entry], {
    attempts: 2, delayMs: 0, sleep: async () => {},
  });
  assert.deepEqual(ok, { kind: 'ok', settings: { theme: 'light' } });
  // A failed read is its own result, never a stale success.
  const failed = recordingInvoke(() => { throw new Error('ipc closed'); });
  assert.deepEqual(await settleSettings(failed.invoke, [entry], {
    attempts: 2, delayMs: 0, sleep: async () => {},
  }), { kind: 'failed', error: 'Error: ipc closed' });
  // The existing failure view never claims the change was applied.
  const view = applyFailureView('settings.not_persisted', null, tEn);
  assert.equal(view.code, 'settings.not_persisted');
  assert.equal(view.text, en['options.error.settings.not_persisted']);
});

test('a confirmed theme applies the document attribute and cache; unknown values do nothing', () => {
  const dataset = {};
  const store = new Map();
  const previousDocument = globalThis.document;
  const previousWindow = globalThis.window;
  globalThis.document = { documentElement: { dataset } };
  globalThis.window = {
    localStorage: {
      getItem: key => (store.has(key) ? store.get(key) : null),
      setItem: (key, value) => { store.set(key, String(value)); },
    },
  };
  try {
    assert.equal(applyConfirmedTheme('blue'), null);
    assert.equal(applyConfirmedTheme(undefined), null);
    assert.equal(applyConfirmedTheme('Light'), null);
    assert.equal(dataset.theme, undefined, 'an unknown value writes no attribute');
    assert.equal(store.size, 0, 'an unknown value writes no cache');
    assert.equal(applyConfirmedTheme('light'), 'light');
    assert.equal(dataset.theme, 'light');
    assert.equal(store.get(THEME_STORAGE_KEY), 'light');
    assert.equal(applyConfirmedTheme('dark'), 'dark');
    assert.equal(dataset.theme, 'dark');
    assert.equal(store.get(THEME_STORAGE_KEY), 'dark');
  } finally {
    if (previousDocument === undefined) delete globalThis.document;
    else globalThis.document = previousDocument;
    if (previousWindow === undefined) delete globalThis.window;
    else globalThis.window = previousWindow;
  }
});

test('the Options dialog applies a written theme only after the read-back confirms it', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes("import { THEME_SETTING_KEY, applyConfirmedTheme } from '../theme/theme.ts';"));
  // Staging a different choice (the update callback) never touches the theme.
  const updateStart = dialog.indexOf('const update = useCallback');
  const updateEnd = dialog.indexOf('const browse = useCallback');
  assert.ok(updateStart > 0 && updateEnd > updateStart);
  const updateSource = dialog.slice(updateStart, updateEnd);
  assert.equal(updateSource.includes('applyConfirmedTheme'), false, 'staging never applies the theme');
  assert.equal(updateSource.includes('applyTheme'), false);
  assert.equal(updateSource.includes('THEME_SETTING_KEY'), false);
  // The apply call sits after the settled read-back's failure branch and only
  // runs when the write payload really carried the theme key.
  const settledAt = dialog.indexOf('const settled = await settleSettings');
  const failureAt = dialog.indexOf("if (settled.kind !== 'ok')", settledAt);
  const guardAt = dialog.indexOf('if (entries.some(entry => entry.key === THEME_SETTING_KEY))', failureAt);
  const applyAt = dialog.indexOf('applyConfirmedTheme(settled.settings.theme)', guardAt);
  const draftAt = dialog.indexOf('setDraft(draftFromSettings(settled.settings', applyAt);
  assert.ok(settledAt > 0, 'the dialog re-reads after writing');
  assert.ok(failureAt > settledAt, 'the failure branch precedes the success branch');
  assert.ok(guardAt > failureAt, 'the theme guard is in the success branch');
  assert.ok(applyAt > guardAt, 'the confirmed host value is applied');
  assert.ok(draftAt > applyAt, 'the draft is reseeded from the confirmed snapshot');
  assert.equal((dialog.match(/applyConfirmedTheme\(/g) ?? []).length, 1, 'one confirmed apply only');
  // The shared select editor carries the field: no per-field branch.
  const control = await readModule('components/OptionControl.tsx');
  assert.equal(control.includes('theme'), false, 'Color theme uses the shared select editor');
  assert.ok(control.includes('field.choiceKeyPrefix'), 'the select labels come from the catalog');
});
