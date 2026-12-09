// The dynamic-input switches: `DYNPROMPT` (prompt only) and `DYNMODE` (the
// AutoCAD 0..3 pointer/dimensional mode).
//
// Both are persisted options: the host owns the value, `cad_set_setting` writes
// `preference.json`, and every status poll reports the effective result. This
// suite pins the typed grammar, the local selector result, the status-bar chip,
// the rejected bare `DYNMODE`, and the pure visibility resolver.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DYNMODE_COMMAND,
  DYNPROMPT_COMMAND,
  dynModeValue,
  dynPromptValue,
  isDynModeCommand,
  isDynPromptCommand,
} from '../src/commands/chrome-commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText } from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { dynamicInputVisibility, statusDynMode, statusDynamicPrompt } from '../src/cad/dynamic-input.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('DYNPROMPT is a bare toggle plus its two system-variable values', () => {
  assert.equal(DYNPROMPT_COMMAND, 'DYNPROMPT');
  for (const text of ['DYNPROMPT', 'dynprompt', '  DynPrompt  ']) {
    assert.equal(dynPromptValue(text), 'toggle', text);
  }
  for (const text of ['DYNPROMPT 1', 'dynprompt on', ' DYNPROMPT  ON ']) {
    assert.equal(dynPromptValue(text), true, text);
  }
  for (const text of ['DYNPROMPT 0', 'dynprompt off', ' DYNPROMPT  OFF ']) {
    assert.equal(dynPromptValue(text), false, text);
  }
  for (const text of ['DYNPROMPT 2', 'DYNPROMPT ON 1', 'DYNMODE', '', null, undefined]) {
    assert.equal(dynPromptValue(text), null, String(text));
    assert.equal(isDynPromptCommand(text), false, String(text));
  }
});

test('DYNMODE needs one of 0..3 and rejects a bare word at dispatch', () => {
  assert.equal(DYNMODE_COMMAND, 'DYNMODE');
  for (const [text, expected] of [
    ['DYNMODE 0', 0],
    ['dynmode 1', 1],
    ['  DYNMODE 2  ', 2],
    ['DYNMODE 3', 3],
  ]) {
    assert.equal(dynModeValue(text), expected, text);
    assert.equal(isDynModeCommand(text), true, text);
  }
  assert.equal(dynModeValue('DYNMODE'), 'missing');
  assert.equal(isDynModeCommand('DYNMODE'), true);
  for (const text of ['DYNMODE 4', 'DYNMODE ON', 'DYNMODE 1 2', '', null, undefined]) {
    assert.equal(dynModeValue(text), null, String(text));
    assert.equal(isDynModeCommand(text), false, String(text));
  }
});

test('the local selectors resolve both switches on every layout', () => {
  assert.deepEqual(localSelectorFor('DYNPROMPT', 'desktop'), { kind: 'dynamicPrompt', value: 'toggle' });
  assert.deepEqual(localSelectorFor('dynprompt on', 'mobile'), { kind: 'dynamicPrompt', value: true });
  assert.deepEqual(localSelectorFor('DYNPROMPT OFF', 'desktop'), { kind: 'dynamicPrompt', value: false });
  assert.deepEqual(localSelectorFor('DYNMODE 2', 'desktop'), { kind: 'dynMode', value: 2 });
  assert.deepEqual(localSelectorFor('dynmode 0', 'mobile'), { kind: 'dynMode', value: 0 });
  assert.deepEqual(localSelectorFor('DYNMODE', 'desktop'), { kind: 'dynMode', value: 'missing' });
  assert.equal(localSelectorFor('DYNMODE 4', 'desktop'), null);
});

test('both switches are admitted without a document or host vocabulary', () => {
  assert.equal(LOCAL_CHROME_COMMANDS.includes('DYNPROMPT'), true);
  assert.equal(LOCAL_CHROME_COMMANDS.includes('DYNMODE'), true);
  assert.equal(admitCommandText('DYNPROMPT', { status: null }).kind, 'admitted');
  assert.equal(admitCommandText('DYNPROMPT OFF', { status: null, pending: true }).kind, 'admitted');
  assert.equal(admitCommandText('DYNMODE', { status: null }).kind, 'admitted');
  assert.equal(admitCommandText('DYNMODE 2', { status: { documentLabel: null, loading: false } }).kind, 'admitted');
  assert.equal(admitCommandText('DYNMODE 4', { status: null }).kind, 'unsupported');
});

test('the catalog names both switches once, with real copy', () => {
  const catalog = (id) => COMMAND_CATALOG.filter(row => row.id === id);
  const prompt = catalog('DYNPROMPT');
  const mode = catalog('DYNMODE');
  assert.equal(prompt.length, 1);
  assert.equal(mode.length, 1);
  assert.equal(prompt[0].labelKey, 'draw.kind.dynprompt');
  assert.equal(mode[0].labelKey, 'draw.kind.dynmode');
  for (const locale of [zh, en]) {
    for (const key of [
      'status.toggle.dynamic_prompt',
      'draw.kind.dynprompt', 'draw.kind.dynprompt.hint',
      'draw.kind.dynmode', 'draw.kind.dynmode.hint',
      'command.dynmode.needs_value',
    ]) {
      assert.equal(typeof locale[key], 'string', key);
      assert.ok(locale[key].trim().length > 0, key);
    }
  }
});

test('the status resolver maps DYNMODE and DYNPROMPT to the two halves', () => {
  assert.equal(statusDynMode(null), 3);
  assert.equal(statusDynMode({ dynMode: 0 }), 0);
  assert.equal(statusDynMode({ dynMode: 2 }), 2);
  assert.equal(statusDynMode({ dynMode: 9 }), 3, 'an invalid wire value falls back to the default');
  assert.equal(statusDynamicPrompt(null), true);
  assert.equal(statusDynamicPrompt({ dynamicPrompt: false }), false);

  assert.deepEqual(dynamicInputVisibility(null), { prompt: true, coordinates: true });
  assert.deepEqual(dynamicInputVisibility({ dynMode: 0 }), { prompt: false, coordinates: false });
  assert.deepEqual(dynamicInputVisibility({ dynMode: 1 }), { prompt: false, coordinates: true });
  assert.deepEqual(dynamicInputVisibility({ dynMode: 2 }), { prompt: true, coordinates: false });
  assert.deepEqual(dynamicInputVisibility({ dynMode: 3 }), { prompt: true, coordinates: true });
  assert.deepEqual(
    dynamicInputVisibility({ dynMode: 3, dynamicPrompt: false }),
    { prompt: false, coordinates: true },
    'DYNPROMPT hides the prompt half only',
  );
});

test('the shell writes the options file; the status chip and overlay read the host', async () => {
  const app = await readModule('App.tsx');
  const shell = await readModule('shell/shell-value.ts');
  const statusbar = await readModule('components/StatusBar.tsx');
  const dynamic = await readModule('components/DynamicInput.tsx');
  const selectors = await readModule('commands/local-selectors.ts');
  // One write path: `cad_set_setting`, never a local state mirror.
  assert.ok(app.includes("writeSetting(invoke, 'dynamicPrompt', next)"));
  assert.ok(app.includes("writeSetting(invoke, 'dynMode', mode)"));
  assert.ok(!app.includes('const [dynamicPrompt, setDynamicPrompt] = useState'));
  // The chip reads the host-reported boolean and writes through the shell.
  assert.ok(statusbar.includes('on={shell.status?.dynamicPrompt !== false}'));
  assert.ok(statusbar.includes("shell.setDynamicPrompt('toggle')"));
  // The overlay resolves the two halves from the status helper.
  assert.ok(dynamic.includes('dynamicInputVisibility(shell.status)'));
  assert.ok(shell.includes('readonly setDynamicPrompt: ShellValue[\'setDynamicPrompt\']'));
  // Both typed words dispatch locally, never to `cad_command`.
  assert.ok(selectors.includes("case 'dynamicPrompt': setDynamicPrompt(result.value); break;"));
  assert.ok(selectors.includes("case 'dynMode':"));
  assert.ok(selectors.includes("translate('command.dynmode.needs_value')"));
});
