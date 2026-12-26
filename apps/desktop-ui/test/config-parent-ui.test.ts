// ConfigurationManager parent-configuration contracts (round 114).
//
// The host exposes each configuration's parent through `cad_param_list` and
// accepts `-PARAMETERS CONFIGPARENT <config> <parent|NONE>` (round 112). This
// round wires the panel: the create form already passes the chosen parent to
// `createConfigCommand`, and every configuration row now carries a compact
// parent select that writes through the same `cad_command` funnel and re-reads
// the host table. The pure builder is imported and executed; the component and
// the stylesheet are read as text (there is no JSX loader in the Node runner).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { configParentCommand, createConfigCommand } from '../src/params/params.ts';
import { isDashParametersArgument } from '../src/commands/argument-extras-grammar.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/ConfigurationManager.tsx';
const PARAMS_PATH = 'params/params.ts';
const CSS_PATH = 'domains/mechanical/mechanical-configuration-parent.css';

const noCjk = /[\u3400-\u4dbf\u4e00-\u9fff]/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('configParentCommand spells CONFIGPARENT and quotes only what the grammar needs', () => {
  assert.equal(configParentCommand('Child', 'Base'), '-PARAMETERS CONFIGPARENT Child Base');
  assert.equal(configParentCommand('Child', null), '-PARAMETERS CONFIGPARENT Child NONE');
  assert.equal(configParentCommand('  Child  ', '  Base  '), '-PARAMETERS CONFIGPARENT Child Base');
  assert.equal(
    configParentCommand('Wide wall', 'Base wall'),
    '-PARAMETERS CONFIGPARENT "Wide wall" "Base wall"',
  );
  assert.equal(
    configParentCommand('Wide wall', null),
    '-PARAMETERS CONFIGPARENT "Wide wall" NONE',
  );
  // A configuration literally named NONE is a normal first operand; the bare
  // NONE keyword is only the second operand.
  assert.equal(configParentCommand('NONE', 'Base'), '-PARAMETERS CONFIGPARENT NONE Base');
  assert.equal(configParentCommand('NONE', null), '-PARAMETERS CONFIGPARENT NONE NONE');

  // Every built line is one the typed grammar admits.
  for (const line of [
    configParentCommand('Child', 'Base'),
    configParentCommand('Child', null),
    configParentCommand('Wide wall', 'Base wall'),
    configParentCommand('Child', 'NONE'),
  ]) {
    assert.equal(isDashParametersArgument(line.replace('-PARAMETERS ', '')), true, line);
  }
});

test('a parent literally named NONE is quoted, never the bare clear keyword', () => {
  // The host grammar clears on a bare case-insensitive NONE and treats the
  // double-quoted spelling as the literal name; the builder must always quote
  // a parent named NONE so choosing that configuration never clears the link.
  assert.equal(configParentCommand('Child', 'NONE'), '-PARAMETERS CONFIGPARENT Child "NONE"');
  assert.equal(configParentCommand('Child', 'none'), '-PARAMETERS CONFIGPARENT Child "none"');
  assert.equal(configParentCommand('Child', '  None  '), '-PARAMETERS CONFIGPARENT Child "None"');
  assert.equal(configParentCommand('Child', 'NONE '), '-PARAMETERS CONFIGPARENT Child "NONE"');
  // Lowercase bare none parses as a clear; the quoted form is a name.
  assert.equal(isDashParametersArgument('CONFIGPARENT Child none'), true);
  assert.equal(isDashParametersArgument('CONFIGPARENT Child "None"'), true);
  // A name that merely starts with NONE is an ordinary quoted name.
  assert.equal(
    configParentCommand('Child', 'NONE of these'),
    '-PARAMETERS CONFIGPARENT Child "NONE of these"',
  );
});

test('configParentCommand refuses empty, quoted and control-character operands', () => {
  for (const [name, parent] of [
    ['', 'Base'],
    ['   ', 'Base'],
    ['bad"name', 'Base'],
    ['line\nbreak', 'Base'],
    ['Child\tx', 'Base'],
    ['Child', ''],
    ['Child', '   '],
    ['Child', 'bad"parent'],
    ['Child', 'tab\there'],
    ['Child', 'two\nlines'],
    ['Child', 'nul\u0000'],
  ]) {
    assert.equal(configParentCommand(name, parent), null, `${JSON.stringify(name)} / ${JSON.stringify(parent)}`);
  }
});

test('the create form passes the chosen parent and the row select writes through the same funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));

  // Create: the optional parent select feeds `createConfigCommand(name, parent)`.
  assert.ok(component.includes("const [draftParent, setDraftParent] = useState('');"));
  assert.ok(component.includes("const parent = draftParent === '' ? null : draftParent;"));
  assert.ok(component.includes('createConfigCommand(draftName, parent)'));
  assert.ok(component.includes('value={draftParent}'));
  assert.ok(component.includes("t('configurations.parent_none')"));
  assert.ok(component.includes('setDraftParent(\'\');'));

  // Per-row reparent: the stored host parent is the value, onChange clears to
  // null and calls the builder through `send` (the one cad_command funnel).
  assert.ok(component.includes('configParentCommand,'));
  assert.ok(component.includes('configParentCommand(name, parent)'));
  assert.ok(component.includes('const changeParent = async (name: string, parent: string | null) => {'));
  assert.ok(component.includes("await send(configParentCommand(name, parent), 'configurations.parent_invalid');"));
  assert.ok(component.includes("void changeParent(config.name, next === '' ? null : next);"));
  assert.ok(component.includes("value={config.parent ?? ''}"));
  assert.ok(component.includes("aria-label={t('configurations.edit_parent', { name: config.name })}"));
  assert.ok(component.includes('parentOptions(config).map('));
  assert.ok(component.includes('const parentOptions = (config: ParamConfigRow): readonly string[] => {'));
  assert.ok(component.includes('.filter(name => name !== config.name);'));

  // Disabled without a document or while a write is in flight; the host table
  // is re-read on admission and nothing is patched locally.
  assert.ok(component.includes("const [busy, setBusy] = useState(false);"));
  assert.ok(component.includes('disabled={documentLabel === null || busy}'));
  assert.ok(component.includes('await load();'));
  assert.ok(component.includes('setConfigs(parsed.configurations);'));
  // Reparenting does not change which configuration is applied.
  assert.equal(component.includes('activate(config.name)'), false);
  assert.ok(component.includes('configActivationCommand(name)'));

  // One command funnel, no storage, no fetch and no hardcoded CJK.
  assert.deepEqual(
    [...new Set([...component.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))],
    ["'cad_command'"],
  );
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('fetch('), false);
  assert.equal(component.includes('@tauri-apps'), false);
  assert.doesNotMatch(component, noCjk);
  assert.doesNotMatch(component, /\b(enum|namespace)\b/);
  assert.ok(component.includes("import './mechanical-configuration-parent.css';"));
  for (const match of component.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }

  const params = stripComments(await readModule(PARAMS_PATH));
  assert.ok(params.includes('export function configParentCommand(name: string, parent: string | null): string | null {'));
  assert.deepEqual(
    [...new Set([...params.matchAll(/'cad_[a-z_]+'/g)].map(match => match[0]))].sort(),
    ["'cad_command'", "'cad_param_list'"],
    'the params module keeps its two existing wire names only',
  );
});

test('both catalogs carry the same parent keys with the requested copy', async () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.edit_parent': ['改父配置：{name}', 'Change parent: {name}'],
    'configurations.parent_invalid': ['父配置名称无效。', 'The parent configuration name is invalid.'],
    'configurations.parent_none': ['（无）', '(None)'],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  // The existing row label and create-form placeholder copy are untouched.
  assert.equal(zh['configurations.parent'], '父配置：{name}');
  assert.equal(en['configurations.parent'], 'Parent: {name}');
  assert.equal(zh['configurations.parent_placeholder'], '父配置（可选）');
  assert.equal(en['configurations.parent_placeholder'], 'Parent (optional)');
  assert.equal(zh['configurations.invalid_name'], '请输入配置名称。');
  assert.equal(en['configurations.invalid_name'], 'Enter a configuration name.');
});

test('the parent selector stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS_PATH);
  const component = await readModule(COMPONENT_PATH);
  assert.ok(component.includes("import './mechanical-configuration-parent.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 3);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  for (const className of [
    '.configuration-manager__parent-select',
    '.configuration-manager__parent-select:focus-visible',
    '.configuration-manager__parent-select:disabled',
  ]) {
    assert.ok(clean.includes(className), `stylesheet styles ${className}`);
  }
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the parent work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['ConfigurationManager.tsx', await readModule(COMPONENT_PATH)],
    ['params.ts', await readModule(PARAMS_PATH)],
    ['mechanical-configuration-parent.css', await readModule(CSS_PATH)],
    ['config-parent-ui.test.ts', await readFile(new URL('./config-parent-ui.test.ts', import.meta.url), 'utf8')],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
