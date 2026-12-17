// Layout strip "+" (new layout) affordance contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { layoutNewCommand } from '../src/layout/layout-tabs.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('layoutNewCommand builds the host LAYOUT NEW line from a real name', () => {
  assert.equal(layoutNewCommand(''), null);
  assert.equal(layoutNewCommand('   '), null);
  assert.equal(layoutNewCommand('a\nb'), null);
  assert.equal(layoutNewCommand('a\tb'), null);
  assert.equal(layoutNewCommand('  QA Sheet  '), 'LAYOUT NEW QA Sheet');
  assert.equal(layoutNewCommand('布局 1'), 'LAYOUT NEW 布局 1');
  assert.equal(ARGUMENT_COMMANDS.LAYOUT.parse('NEW QA Sheet'), true);
  assert.equal(ARGUMENT_COMMANDS.LAYOUT.parse('NEW '), false);
});

test('the layout strip offers an inline new-layout form through the command funnel', async () => {
  const component = await readModule('components/LayoutTabs.tsx');
  assert.ok(component.includes("import { layoutCopyCommand, layoutDeleteCommand, layoutNewCommand, layoutRenameCommand, layoutTabsView, layoutUnsupportedTitle } from '../layout/layout-tabs.ts'"));
  assert.ok(component.includes('layoutNewCommand(draft)'));
  assert.ok(component.includes('void shell.submitCommand(line)'));
  assert.ok(component.includes('icon="plus"'));
  assert.ok(component.includes("label={t('layout.new')}"));
  assert.ok(component.includes("placeholder={t('layout.new_placeholder')}"));
  assert.ok(component.includes('layout-tab__input'));
  assert.ok(component.includes('onKeyDown={event => {'));
  assert.ok(component.includes("event.key === 'Escape'"));
  assert.ok(component.includes('cancelCreate()'));
  assert.ok(component.includes("shell.canCommand('LAYOUT NEW Layout1')"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(component), false, 'no hardcoded CJK');
  for (const key of ['layout.new', 'layout.new_placeholder']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
});

test('the layout add control keeps the 26px strip geometry', async () => {
  const css = await readCss();
  assert.match(css, /\.layout-tab-add\s*\{[^}]*width:\s*22px/);
  assert.match(css, /\.layout-tabs__new\s*\{[^}]*display:\s*flex/);
  assert.match(css, /\.layout-tab__input\s*\{[^}]*height:\s*22px/);
  assert.match(css, /\.layout-tab__input\s*\{[^}]*background:\s*var\(--field\)/);
});
