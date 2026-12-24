// The mechanical heads-up view toolbar: official group order, one real token
// per row, explicit group separators and the scoped separator style.
//
// Pure data and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MECHANICAL_HEADSUP_GROUPS,
  MECHANICAL_HEADSUP_ITEMS,
  headsupEntries,
} from '../src/domains/mechanical/headsup.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { splitCommandText } from '../src/commands/command-text.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { readModule } from './helpers.ts';

const CSS = 'domains/mechanical/mechanical-chrome.css';
const TOOLBAR = 'domains/mechanical/HeadsUpToolbar.tsx';
const DATA = 'domains/mechanical/headsup.ts';
const SCOPE = ':root[data-domain="mechanical"]';

const EXPECTED = [
  ['mechanical.headsup.fit', 'zoom', 'command', 'FIT'],
  ['mechanical.headsup.previous', 'zoom', 'command', 'VIEWBACK'],
  ['mechanical.headsup.section', 'section', 'command', 'SECTIONPLANE'],
  ['mechanical.headsup.isometric', 'orientation', 'standardView', 'isometric'],
  ['mechanical.headsup.style', 'orientation', 'command', 'VSCURRENT'],
  ['mechanical.headsup.orbit', 'navigation', 'command', 'ORBIT'],
  ['mechanical.headsup.pan', 'navigation', 'command', 'PAN'],
  ['mechanical.headsup.zoomin', 'navigation', 'command', 'ZOOMIN'],
  ['mechanical.headsup.zoomout', 'navigation', 'command', 'ZOOMOUT'],
];

const EXPANDED = [
  'fit', 'previous', '|', 'section', '|', 'isometric', 'style', '|',
  'orbit', 'pan', 'zoomin', 'zoomout',
];

function rules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

test('the rows follow the official group order and keep each group contiguous', () => {
  assert.deepEqual(MECHANICAL_HEADSUP_GROUPS, ['zoom', 'section', 'orientation', 'navigation']);
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => [
      item.id,
      item.group,
      item.command !== undefined ? 'command' : 'standardView',
      item.command ?? item.standardView,
    ]),
    EXPECTED,
  );

  const seen = [];
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    if (seen[seen.length - 1] === item.group) continue;
    assert.equal(seen.includes(item.group), false, `${item.group} must stay contiguous`);
    seen.push(item.group);
  }
  assert.deepEqual(seen, [...MECHANICAL_HEADSUP_GROUPS]);
});

test('every row has a unique id and exactly one real token', () => {
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'ids must be unique');

  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    const tokens = [item.command ?? null, item.standardView ?? null].filter(value => value !== null);
    assert.equal(tokens.length, 1, `${item.id} must carry exactly one token`);
    assert.ok(item.labelKey, `${item.id} needs a label key`);
    assert.ok(item.group, `${item.id} needs a group`);
    if (item.command) {
      const split = splitCommandText(item.command);
      const known = knownCommands.has(split.text)
        || knownCommands.has(split.name)
        || (split.argument !== null && ARGUMENT_COMMANDS[split.name] !== undefined);
      assert.ok(known, `${item.id}: unknown command ${item.command}`);
      const owners = commandOwnerDomains(item.command);
      assert.ok(
        owners.length === 0 || owners.includes('mechanical'),
        `${item.id}: ${item.command} is owned by ${owners.join(', ')}`,
      );
    }
    if (item.standardView) {
      assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown view ${item.standardView}`);
    }
  }
});

test('the rendered rows put one separator on every group boundary and nowhere else', () => {
  const entries = headsupEntries(MECHANICAL_HEADSUP_ITEMS);
  assert.deepEqual(
    entries.map(entry => (entry.kind === 'separator'
      ? '|'
      : entry.item.id.replace('mechanical.headsup.', ''))),
    EXPANDED,
  );

  const keys = entries.map(entry => entry.key);
  assert.equal(new Set(keys).size, keys.length, 'rendered keys must be unique');

  const buttons = entries.filter(entry => entry.kind === 'button');
  assert.deepEqual(buttons.map(entry => entry.item), [...MECHANICAL_HEADSUP_ITEMS]);
  for (const entry of buttons) assert.equal(entry.key, entry.item.id, 'buttons keep their id as key');

  const separators = entries.filter(entry => entry.kind === 'separator');
  assert.equal(separators.length, MECHANICAL_HEADSUP_GROUPS.length - 1);
});

test('the layout helper separates any group change', () => {
  const rows = headsupEntries([
    { id: 'a', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'b', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'c', labelKey: 'x', icon: 'fit', group: 'section', command: 'SECTIONPLANE' },
    { id: 'd', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
  ]);
  assert.deepEqual(
    rows.map(entry => (entry.kind === 'separator' ? '|' : entry.key)),
    ['a', 'b', '|', 'c', '|', 'd'],
  );
});

test('the toolbar renders real separators and keeps the shared dispatch path', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('headsupEntries(MECHANICAL_HEADSUP_ITEMS)'));
  assert.ok(source.includes('role="toolbar"'));
  assert.ok(source.includes("aria-label={t('mechanical.headsup.label')}"));
  assert.ok(source.includes('className="sw-headsup__separator"'));
  assert.ok(source.includes('role="separator"'));
  assert.ok(source.includes('aria-hidden="true"'));
  assert.ok(source.includes('key={button.id}'));
  assert.ok(source.includes('title={t(button.labelKey)}'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('standardViewAvailable(shell, button.standardView)'));
  assert.ok(source.includes('shell.canCommand(button.command)'));
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"']) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
});

test('the separator is styled inside the mechanical scope with no positional hack', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.equal(clean.includes('nth-child(4)'), false, 'the child-position divider hack is gone');
  assert.ok(!clean.includes('--ribbon-h'), 'shared band geometry stays with the shell');
  assert.ok(!/https?:|@import|url\(/.test(clean), 'no external resource');

  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }

  const separator = blockFor(css, `${SCOPE} .sw-headsup__separator`);
  assert.ok(separator.includes('width: 1px;'));
  assert.ok(separator.includes('height: 16px;'));
  assert.ok(separator.includes('background: var(--mech-divider);'));
  assert.ok(separator.includes('pointer-events: none;'));
  assert.ok(!/display:\s*none/.test(separator));

  const button = blockFor(css, `${SCOPE} .sw-headsup__button`);
  assert.ok(button.includes('width: 24px;'));
  assert.ok(button.includes('height: 24px;'));
  assert.ok(button.includes('margin-left: 0;'));
  assert.ok(button.includes('box-shadow: none;'));
});

test('the data and toolbar modules add no command, IPC or storage surface', async () => {
  for (const path of [DATA, TOOLBAR]) {
    const source = await readModule(path);
    for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(']) {
      assert.equal(source.includes(banned), false, `${path} must not add ${banned}`);
    }
  }
});
