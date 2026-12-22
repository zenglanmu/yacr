// Options > Profiles contract: strict view parsing, action JSON, the official
// seven-button enablement table, the write/read-back flow (Set Current / Add /
// Rename / Delete / Reset), Export/Import staying disabled and never invoking,
// dirty-draft protection, error text preservation and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  PROFILES_ACTIONS,
  PROFILES_ERROR,
  PROFILES_SETTING_KEY,
  addProfileAction,
  applyProfilesAction,
  deleteProfileAction,
  normalizeProfileName,
  parseProfilesView,
  profileActionReason,
  profilesActionEnabled,
  profilesActionPayload,
  profilesActionState,
  profilesErrorText,
  profilesViewFromSettings,
  renameProfileAction,
  resetProfileAction,
  setCurrentAction,
  validateProfileDescription,
  validateProfileName,
} from '../src/options/profiles.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const DEV_EN = /\b(not model(?:l)?ed|unmodell?ed|in this build|this build|this host|placeholder|official)\b|reference (?:placeholder|default|only)|autocad|2024/i;
const DEV_ZH = /未建模|本构建|本宿主|占位|官方|开发|AutoCAD|2024/;

const HOST_VIEW = {
  current: '<<Unnamed Profile>>',
  entries: [{ name: '<<Unnamed Profile>>', description: '' }],
};

function twoEntries() {
  return {
    current: 'Default',
    entries: [
      { name: 'Default', description: 'factory' },
      { name: 'Work', description: 'day' },
    ],
  };
}

test('parseProfilesView accepts the exact host view and rejects every malformed shape', () => {
  const parsed = parseProfilesView(HOST_VIEW);
  assert.deepEqual(parsed, HOST_VIEW);
  assert.deepEqual(profilesViewFromSettings({ profiles: HOST_VIEW }), HOST_VIEW);
  assert.equal(profilesViewFromSettings(null), null);
  assert.equal(profilesViewFromSettings({}), null);
  assert.equal(profilesViewFromSettings({ profiles: null }), null);

  const bad = [
    null,
    'profiles',
    [],
    {},
    { current: '', entries: [] },
    { current: 'A', entries: [] },
    { current: 'A', entries: [{ name: 'B', description: '' }] },
    { current: 'A', entries: [{ name: 'A', description: '' }, { name: 'a', description: '' }] },
    { current: 'A', entries: [{ name: 'A', description: '', settings: { theme: 'dark' } }] },
    { current: 'A', entries: [{ name: ' A ', description: '' }] },
    { current: 'A', entries: [{ name: 'A', description: 'd'.repeat(257) }] },
    { current: 'A', entries: [{ name: 'A', description: 1 }] },
    { current: 'A', entries: [{ name: 'A', description: '' }], extra: true },
    { current: 'A\n', entries: [{ name: 'A\n', description: '' }] },
    {
      current: 'P0',
      entries: Array.from({ length: 33 }, (_, index) => ({
        name: `P${index}`, description: '',
      })),
    },
  ];
  for (const value of bad) {
    assert.equal(parseProfilesView(value), null, JSON.stringify(value));
  }
});

test('profile name and description validation mirrors the host rules', () => {
  assert.equal(normalizeProfileName('  Work  '), 'Work');
  assert.equal(normalizeProfileName(''), null);
  assert.equal(normalizeProfileName('   '), null);
  assert.equal(normalizeProfileName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(normalizeProfileName('a'.repeat(65)), null);
  assert.equal(normalizeProfileName('bad\nname'), null);
  assert.equal(validateProfileName(''), PROFILES_ERROR.nameInvalid);
  assert.equal(validateProfileName('ok'), null);
  assert.equal(validateProfileDescription(''), null);
  assert.equal(validateProfileDescription('d'.repeat(256)), null);
  assert.equal(validateProfileDescription('d'.repeat(257)), PROFILES_ERROR.descriptionInvalid);
  assert.equal(validateProfileDescription(7), PROFILES_ERROR.descriptionInvalid);
});

test('the seven actions are the official order and Export/Import have no payload builder', async () => {
  assert.deepEqual(PROFILES_ACTIONS.map(action => action.id), [
    'set_current', 'add_to_list', 'rename', 'delete', 'export', 'import', 'reset',
  ]);
  assert.deepEqual(PROFILES_ACTIONS.map(action => en[action.labelKey]), [
    'Set Current', 'Add to List...', 'Rename...', 'Delete', 'Export...', 'Import...', 'Reset',
  ]);
  assert.deepEqual(PROFILES_ACTIONS.map(action => zh[action.labelKey]), [
    '置为当前', '添加到列表…', '重命名…', '删除', '输出…', '输入…', '重置',
  ]);
  // The real action JSON shapes are exactly the host contract.
  assert.equal(
    profilesActionPayload(setCurrentAction('Work')),
    '{"action":"setCurrent","name":"Work"}',
  );
  assert.equal(
    profilesActionPayload(addProfileAction('Work', 'day')),
    '{"action":"add","name":"Work","description":"day"}',
  );
  assert.equal(
    profilesActionPayload(renameProfileAction('Work', 'Job', 'day')),
    '{"action":"rename","name":"Work","newName":"Job","description":"day"}',
  );
  assert.equal(
    profilesActionPayload(deleteProfileAction('Work')),
    '{"action":"delete","name":"Work"}',
  );
  assert.equal(
    profilesActionPayload(resetProfileAction('Work')),
    '{"action":"reset","name":"Work"}',
  );
  const model = await readModule('options/profiles.ts');
  assert.equal(model.includes('"action":"export"'), false);
  assert.equal(model.includes('"action":"import"'), false);
  assert.ok(model.includes('PROFILES_SETTING_KEY'));
  assert.ok(model.includes('writeSetting('));
  assert.ok(model.includes('profilesActionPayload(action)'));
});

test('the action state and disabled reasons cover selection, current, last, dirty and busy', () => {
  const view = twoEntries();
  // Selected current entry: Set Current/Delete disabled with their own reasons.
  let state = profilesActionState(view, 'Default', false, false);
  assert.deepEqual(state, {
    setCurrent: false, add: true, rename: true, delete: false, reset: true,
  });
  assert.equal(profileActionReason('set_current', view, 'Default', false, false), 'options.profiles.reason.already_current');
  assert.equal(profileActionReason('delete', view, 'Default', false, false), 'options.profiles.reason.cannot_delete_current');
  assert.equal(profileActionReason('add_to_list', view, 'Default', false, false), null);
  assert.equal(profileActionReason('export', view, 'Default', false, false), 'options.profiles.reason.export_unavailable');
  assert.equal(profileActionReason('import', view, 'Default', false, false), 'options.profiles.reason.import_unavailable');

  // Selected non-current entry: Set Current and Delete enabled.
  state = profilesActionState(view, 'Work', false, false);
  assert.equal(state.setCurrent, true);
  assert.equal(state.delete, true);
  assert.equal(profilesActionEnabled('delete', state), true);
  assert.equal(profilesActionEnabled('export', state), false);
  assert.equal(profilesActionEnabled('import', state), false);
  assert.equal(profileActionReason('delete', view, 'Work', false, false), null);

  // One profile only: Delete is disabled as last profile.
  const single = { current: 'Only', entries: [{ name: 'Only', description: '' }] };
  assert.equal(profilesActionState(single, 'Only', false, false).delete, false);
  assert.equal(profileActionReason('delete', single, 'Only', false, false), 'options.profiles.reason.last_profile');

  // Dirty draft: every real action disabled with the apply/discard hint.
  state = profilesActionState(view, 'Work', true, false);
  assert.deepEqual(state, {
    setCurrent: false, add: false, rename: false, delete: false, reset: false,
  });
  for (const id of ['set_current', 'add_to_list', 'rename', 'delete', 'reset']) {
    assert.equal(profileActionReason(id, view, 'Work', true, false), 'options.profiles.reason.dirty', id);
  }
  // Busy: real actions disabled with the busy reason.
  assert.equal(profileActionReason('reset', view, 'Work', false, true), 'options.profiles.reason.busy');

  // No view (old host): everything is unavailable; selection missing: ask to select.
  assert.equal(profileActionReason('add_to_list', null, null, false, false), 'options.pending.unavailable');
  assert.equal(profileActionReason('rename', view, null, false, false), 'options.profiles.reason.no_selection');
});

function makeHost(options = {}) {
  const state = {
    settings: {
      profiles: options.view ?? twoEntries(),
    },
  };
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    if (command === 'cad_settings') return state.settings;
    if (command !== 'cad_set_setting') throw new Error(`unexpected command ${command}`);
    if (options.failWrite) throw new Error(options.failWrite);
    const action = JSON.parse(args.value);
    const view = state.settings.profiles;
    const find = name => view.entries.find(entry => entry.name.toLowerCase() === name.toLowerCase());
    if (action.action === 'setCurrent') {
      const target = find(action.name);
      if (!target) throw new Error('profiles.not_found');
      view.current = target.name;
    } else if (action.action === 'add') {
      if (find(action.name)) throw new Error('profiles.duplicate_name');
      if (action.name === 'Boom') throw new Error('profiles.apply_failed: theme: settings.not_persisted: read-only');
      view.entries.push({ name: action.name, description: action.description });
    } else if (action.action === 'rename') {
      const target = find(action.name);
      if (!target) throw new Error('profiles.not_found');
      if (action.newName.toLowerCase() !== action.name.toLowerCase() && find(action.newName)) {
        throw new Error('profiles.duplicate_name');
      }
      if (view.current === target.name) view.current = action.newName;
      target.name = action.newName;
      target.description = action.description;
    } else if (action.action === 'delete') {
      const index = view.entries.findIndex(entry => entry.name.toLowerCase() === action.name.toLowerCase());
      if (index < 0) throw new Error('profiles.not_found');
      if (view.entries.length <= 1) throw new Error('profiles.last_profile');
      if (view.entries[index].name === view.current) throw new Error('profiles.cannot_delete_current');
      view.entries.splice(index, 1);
    } else if (action.action === 'reset') {
      if (!find(action.name)) throw new Error('profiles.not_found');
    } else {
      throw new Error('profiles.invalid_action');
    }
    state.settings = { profiles: { current: view.current, entries: view.entries.map(e => ({ ...e })) } };
    return { accepted: true };
  };
  const refresh = async () => {
    const read = await invoke('cad_settings');
    return read;
  };
  return { invoke, refresh, calls, state };
}

const FAST = { attempts: 2, delayMs: 0, sleep: async () => {} };

test('Set Current / Add / Rename / Delete / Reset write the JSON action and confirm by re-reading', async () => {
  const host = makeHost();
  const set = await applyProfilesAction(host.invoke, setCurrentAction('Work'), host.refresh, FAST);
  assert.equal(set.kind, 'ok');
  assert.equal(set.view.current, 'Work');
  assert.deepEqual(host.calls[0], {
    command: 'cad_set_setting',
    args: { key: PROFILES_SETTING_KEY, value: '{"action":"setCurrent","name":"Work"}' },
  });
  assert.ok(host.calls.some(call => call.command === 'cad_settings'), 'confirms by re-reading');

  const added = await applyProfilesAction(host.invoke, addProfileAction('Extra', 'note'), host.refresh, FAST);
  assert.equal(added.kind, 'ok');
  assert.ok(added.view.entries.some(entry => entry.name === 'Extra' && entry.description === 'note'));

  const renamed = await applyProfilesAction(host.invoke, renameProfileAction('Extra', 'Renamed', 'desc'), host.refresh, FAST);
  assert.equal(renamed.kind, 'ok');
  assert.ok(renamed.view.entries.some(entry => entry.name === 'Renamed' && entry.description === 'desc'));
  assert.equal(renamed.view.entries.some(entry => entry.name === 'Extra'), false);

  const removed = await applyProfilesAction(host.invoke, deleteProfileAction('Renamed'), host.refresh, FAST);
  assert.equal(removed.kind, 'ok');
  assert.equal(removed.view.entries.some(entry => entry.name === 'Renamed'), false);

  const reset = await applyProfilesAction(host.invoke, resetProfileAction('Work'), host.refresh, FAST);
  assert.equal(reset.kind, 'ok');
  assert.equal(reset.view.entries.some(entry => entry.name === 'Work'), true);
  assert.deepEqual(
    host.calls.filter(call => call.command === 'cad_set_setting').map(call => JSON.parse(call.args.value).action),
    ['setCurrent', 'add', 'rename', 'delete', 'reset'],
  );
});

test('a refused action keeps the host error code, re-reads the real state and never fakes success', async () => {
  const host = makeHost();
  const duplicate = await applyProfilesAction(
    host.invoke,
    addProfileAction('Work', 'again'),
    host.refresh,
    FAST,
  );
  assert.deepEqual(duplicate, { kind: 'failed', code: 'profiles.duplicate_name' });

  // The host error text wins when the queue carries a wrapped message; the
  // failed key stays named in the visible error.
  const failing = makeHost({ failWrite: 'profiles.apply_failed: theme: settings.not_persisted: read-only' });
  const result = await applyProfilesAction(
    failing.invoke,
    setCurrentAction('Work'),
    failing.refresh,
    {
      ...FAST,
      readHostError: () => 'profiles.apply_failed: theme: settings.not_persisted: read-only',
    },
  );
  assert.equal(result.kind, 'failed');
  assert.equal(result.code, 'profiles.apply_failed: theme: settings.not_persisted: read-only');
  assert.ok(
    failing.calls.some(call => call.command === 'cad_settings'),
    'the real state is re-read after a refusal',
  );
  assert.equal(
    profilesErrorText(result.code, tEn),
    'profiles.apply_failed: theme: settings.not_persisted: read-only',
    'unrecognised host text is shown verbatim',
  );
  assert.equal(profilesErrorText('profiles.duplicate_name', tEn), 'A profile with that name already exists.');
  assert.equal(profilesErrorText('profiles.name_invalid', tZh), '请输入 1 到 64 个字符的配置名称。');
});

test('the Profiles page renders a real listbox, readonly description and seven buttons', async () => {
  const component = await readModule('components/ProfilesPage.tsx');
  assert.ok(component.includes('role="listbox"'));
  assert.ok(component.includes('role="option"'));
  assert.ok(component.includes('aria-selected={selected}'));
  assert.ok(component.includes('readOnly'));
  assert.ok(component.includes('value={descriptionText}'));
  assert.ok(component.includes('PROFILES_ACTIONS.map'));
  assert.ok(component.includes('data-profiles-action={action.id}'));
  assert.ok(component.includes('disabled={disabled}'));
  assert.ok(component.includes('title={disabled && reason !== null ? t(reason) : undefined}'));
  assert.ok(component.includes('profilesActionEnabled(action.id, state)'));
  assert.ok(component.includes('profileActionReason(action.id, view, selectedName, dirty, busy)'));
  // Add/Rename use a small modal with name + description inputs.
  assert.ok(component.includes('role="dialog"'));
  assert.ok(component.includes('aria-modal="true"'));
  assert.ok(component.includes('options.profiles.dialog.name'));
  assert.ok(component.includes('options.profiles.dialog.description'));
  assert.ok(component.includes('options.profiles.dialog.add_title'));
  assert.ok(component.includes('options.profiles.dialog.rename_title'));
  assert.ok(component.includes('validateProfileDescription'));
  assert.ok(component.includes('PROFILES_ERROR.nameInvalid'));
  // The page uses the shared write/read-back flow; Export/Import have no call.
  assert.ok(component.includes('applyProfilesAction(invoke, action, onRefresh'));
  const exportCase = component.slice(component.indexOf("case 'export':"));
  const exportBody = exportCase.slice(0, exportCase.indexOf('}'));
  assert.equal(exportBody.includes('perform('), false, 'Export never calls the host');
  assert.equal(exportBody.includes('invoke('), false, 'Export never calls the host');
  const importCase = component.slice(component.indexOf("case 'import':"));
  const importBody = importCase.slice(0, importCase.indexOf('}'));
  assert.equal(importBody.includes('perform('), false, 'Import never calls the host');
  assert.equal(importBody.includes('invoke('), false, 'Import never calls the host');
});

test('the dialog wires the profiles page with dirty protection and refresh', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes("import { ProfilesPage } from './ProfilesPage.tsx';"));
  assert.ok(dialog.includes("const profilesTab = tab === 'profiles';"));
  assert.ok(dialog.includes('<ProfilesPage'));
  assert.ok(dialog.includes('settings={settings ?? {}}'));
  assert.ok(dialog.includes('dirty={dirty.length > 0}'));
  assert.ok(dialog.includes('onRefresh={refreshSettingsFromHost}'));
  assert.ok(dialog.includes('readHostError={() => statusErrorRef.current}'));
  assert.ok(dialog.includes('readSettings(invoke)'));
  assert.ok(dialog.includes('profilesViewFromSettings(settings)'));
  assert.ok(dialog.includes('profilesView ? profilesView.current : OPTIONS_UNSET_VALUE'));
  assert.ok(dialog.includes("import { profilesViewFromSettings } from '../options/profiles.ts';"));
});

test('profiles copy is bilingual, short, neutral and never hardcodes the profile name', async () => {
  const keys = [
    'options.profiles.action.add_to_list',
    'options.profiles.action.delete',
    'options.profiles.action.export',
    'options.profiles.action.import',
    'options.profiles.action.rename',
    'options.profiles.action.reset',
    'options.profiles.action.set_current',
    'options.profiles.available_label',
    'options.profiles.description_label',
    'options.profiles.dialog.add_title',
    'options.profiles.dialog.description',
    'options.profiles.dialog.name',
    'options.profiles.dialog.rename_title',
    'options.profiles.error.cannot_delete_current',
    'options.profiles.error.description_invalid',
    'options.profiles.error.duplicate_name',
    'options.profiles.error.invalid_action',
    'options.profiles.error.invalid_settings',
    'options.profiles.error.last_profile',
    'options.profiles.error.name_invalid',
    'options.profiles.error.not_found',
    'options.profiles.error.not_visible',
    'options.profiles.list_label',
    'options.profiles.reason.already_current',
    'options.profiles.reason.busy',
    'options.profiles.reason.cannot_delete_current',
    'options.profiles.reason.dirty',
    'options.profiles.reason.export_unavailable',
    'options.profiles.reason.import_unavailable',
    'options.profiles.reason.last_profile',
    'options.profiles.reason.no_selection',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(DEV_EN.test(en[key]), false, `en dev tone in ${key}: ${en[key]}`);
    assert.equal(DEV_ZH.test(zh[key]), false, `zh-CN dev tone in ${key}: ${zh[key]}`);
  }
  const oldKeys = [
    'options.pending.profiles.field.available_profiles',
    'options.pending.profiles.action.set_current',
    'options.pending.profiles.action.add_to_list',
    'options.pending.profiles.action.rename',
    'options.pending.profiles.action.delete',
    'options.pending.profiles.action.export',
    'options.pending.profiles.action.import',
    'options.pending.profiles.action.reset',
  ];
  for (const key of oldKeys) {
    assert.equal(en[key], undefined, `old key removed ${key}`);
    assert.equal(zh[key], undefined, `old key removed ${key}`);
  }
  // No catalog value and no source module hardcodes the default profile name;
  // the name always comes from the host snapshot.
  for (const catalog of [en, zh]) {
    for (const [key, value] of Object.entries(catalog)) {
      assert.equal(/unnamed profile/i.test(value), false, `${key} hardcodes the profile name`);
    }
  }
  for (const file of [
    'options/profiles.ts',
    'components/ProfilesPage.tsx',
    'components/OptionsDialog.tsx',
  ]) {
    const source = await readModule(file);
    assert.equal(source.includes('Unnamed Profile'), false, `${file} hardcodes the default name`);
    assert.equal(CJK.test(source), false, `${file} carries hardcoded CJK`);
  }
});
