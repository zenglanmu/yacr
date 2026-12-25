// ConfigurationManager configuration-description contracts (round 101).
//
// SolidWorks' ConfigurationManager configuration property `Description` is a
// free-form text saved with the document. The host exposes it as
// `cad_param_list` configuration row field `description` (missing/empty is `''`);
// this panel writes it with `-PARAMETERS CONFIGDESC <name> [<description...>]`
// through the existing `cad_command` funnel. The pure pieces are imported and
// executed; the component is read as text (no JSX loader in the Node runner).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  configDescriptionCommand,
  parseParamListAnswer,
} from '../src/params/params.ts';
import { isDashParametersArgument } from '../src/commands/argument-extras-grammar.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/ConfigurationManager.tsx';
const PARAMS_PATH = 'params/params.ts';
const GRAMMAR_PATH = 'commands/argument-extras-grammar.ts';

const noCjk = /[\u3400-\u4dbf\u4e00-\u9fff]/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('configDescriptionCommand spells the typed CONFIGDESC line', () => {
  assert.equal(
    configDescriptionCommand('Thin', 'Wall thickness variant'),
    '-PARAMETERS CONFIGDESC Thin Wall thickness variant',
  );
  assert.equal(
    configDescriptionCommand('  Thin  ', '  Wall thickness variant  '),
    '-PARAMETERS CONFIGDESC Thin Wall thickness variant',
  );
  assert.equal(
    configDescriptionCommand('My config', 'A note'),
    '-PARAMETERS CONFIGDESC "My config" A note',
  );
  // An empty or whitespace-only description emits the clear form (name only).
  assert.equal(configDescriptionCommand('Thin', ''), '-PARAMETERS CONFIGDESC Thin');
  assert.equal(configDescriptionCommand('Thin', '   '), '-PARAMETERS CONFIGDESC Thin');
  // The description is the raw tail: double quotes inside it are literal text.
  assert.equal(
    configDescriptionCommand('Thin', 'say "hi"'),
    '-PARAMETERS CONFIGDESC Thin say "hi"',
  );
  // Unbuildable names and any control character refuse the line locally.
  assert.equal(configDescriptionCommand('', 'note'), null);
  assert.equal(configDescriptionCommand('   ', 'note'), null);
  assert.equal(configDescriptionCommand('bad"name', 'note'), null);
  assert.equal(configDescriptionCommand('Thin', 'two\nlines'), null);
  assert.equal(configDescriptionCommand('Thin', 'tab\there'), null);
  assert.equal(configDescriptionCommand('bad\tname', 'note'), null);
});

test('the typed grammar admits CONFIGDESC and refuses control characters', () => {
  assert.equal(isDashParametersArgument('CONFIGDESC Thin'), true);
  assert.equal(isDashParametersArgument('CONFIGDESC Thin Wall thickness variant'), true);
  assert.equal(isDashParametersArgument('configdesc "Wide wall" a note'), true);
  assert.equal(isDashParametersArgument('CONFIGDESC "Wide wall"'), true);
  // The raw tail may carry its own double quotes (they are not tokens).
  assert.equal(isDashParametersArgument('CONFIGDESC Thin say "hi"'), true);
  assert.equal(isDashParametersArgument('CONFIGDESC'), false);
  assert.equal(isDashParametersArgument('CONFIGDESC ""'), false);
  assert.equal(isDashParametersArgument('CONFIGDESC "" note'), false);
  assert.equal(isDashParametersArgument('CONFIGDESC "unterminated'), false);
  assert.equal(isDashParametersArgument('CONFIGDESC Thin two\nlines'), false);
  assert.equal(isDashParametersArgument('CONFIGDESC Thin tab\there'), false);
});

test('configuration rows parse the description and default missing or malformed to empty', () => {
  const answer = parseParamListAnswer({
    active: null,
    configurations: [
      { name: 'Thin', parent: null, active: false, overrides: 0, suppressed: 0, description: 'Wall variant' },
      { name: 'Plain', parent: null, active: false, overrides: 0, suppressed: 0 },
      { name: 'Odd', parent: null, active: false, overrides: 0, suppressed: 0, description: 7 },
    ],
    rows: [],
    total: 0,
  });
  assert.deepEqual(
    answer.configurations.map(row => [row.name, row.description]),
    [['Thin', 'Wall variant'], ['Plain', ''], ['Odd', '']],
  );
});

test('ConfigurationManager shows and edits the host description through the existing funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));
  // The host row is the only source: the panel reads `config.description` and
  // reloads after the write, never patches locally.
  assert.ok(component.includes("{config?.description ? ("));
  assert.ok(component.includes('title={config.description}'));
  assert.ok(component.includes('configDescriptionCommand'));
  assert.ok(component.includes('configDescriptionCommand(name, descriptionValue)'));
  assert.ok(component.includes('beginDescription(config.name, config.description)'));
  assert.ok(component.includes('void commitDescription(config.name)'));
  assert.ok(component.includes('const [describing, setDescribing] = useState<string | null>(null);'));
  assert.ok(component.includes('const [descriptionValue, setDescriptionValue] = useState(\'\');'));
  assert.ok(component.includes("aria-label={t('configurations.edit_description')}"));
  assert.ok(component.includes("placeholder={t('configurations.description_placeholder')}"));
  assert.ok(component.includes('const send = async ('));
  assert.ok(component.includes("'configurations.invalid_description'"));
  assert.ok(component.includes('setConfigs(parsed.configurations);'));

  // No new IPC channel or command name: the description still rides send(...)
  // and the one cad_command funnel, and the one cad_param_list read.
  assert.deepEqual(
    [...new Set([...component.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
  );
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('@tauri-apps'), false);
  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
  assert.ok(component.includes("from '../../params/params.ts';"));

  const params = stripComments(await readModule(PARAMS_PATH));
  assert.deepEqual(
    [...new Set([...params.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))].sort(),
    ["'cad_command'", "'cad_param_list'"],
    'the params module keeps its two existing wire names only',
  );
  assert.ok(params.includes('export function configDescriptionCommand('));
});

test('both catalogs carry the same description keys with copy', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.description': ['描述', 'Description'],
    'configurations.edit_description': ['编辑描述', 'Edit description'],
    'configurations.description_placeholder': [
      '配置描述（留空清除）',
      'Configuration description (empty clears)',
    ],
    'configurations.invalid_description': [
      '描述不能包含控制字符或换行。',
      'A description cannot contain control characters or line breaks.',
    ],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  // The existing configuration panel copy is untouched.
  assert.equal(zh['configurations.invalid_name'], '请输入配置名称。');
  assert.equal(en['configurations.invalid_name'], 'Enter a configuration name.');
});

test('the description work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['ConfigurationManager.tsx', await readModule(COMPONENT_PATH)],
    ['params.ts', await readModule(PARAMS_PATH)],
    ['argument-extras-grammar.ts', await readModule(GRAMMAR_PATH)],
    [
      'mechanical-configuration-description.test.ts',
      await readFile(new URL('./mechanical-configuration-description.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
