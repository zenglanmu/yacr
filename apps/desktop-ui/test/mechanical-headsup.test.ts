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
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { splitCommandText } from '../src/commands/command-text.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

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
  ['mechanical.headsup.hide', 'hideShow', 'command', 'HIDEOBJECTS'],
  ['mechanical.headsup.show', 'hideShow', 'command', 'SHOWOBJECTS'],
  ['mechanical.headsup.appearance', 'appearance', 'command', 'MATERIALS'],
  ['mechanical.headsup.orbit', 'navigation', 'command', 'ORBIT'],
  ['mechanical.headsup.pan', 'navigation', 'command', 'PAN'],
  ['mechanical.headsup.zoomin', 'navigation', 'command', 'ZOOMIN'],
  ['mechanical.headsup.zoomout', 'navigation', 'command', 'ZOOMOUT'],
];

const EXPANDED = [
  'fit', 'previous', '|', 'section', '|', 'isometric', 'style', '|',
  'hide', 'show', '|', 'appearance', '|', 'orbit', 'pan', 'zoomin', 'zoomout',
];

// `SHOWOBJECTS` is a real session command (ADR-0091) in the host vocabulary
// that has no display catalog row yet; it is not a new command for this row.
const HOST_ONLY_COMMANDS = ['SHOWOBJECTS'];

const DOC_WITHOUT_SELECTION = {
  documentLabel: 'untitled',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: null,
};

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
  assert.deepEqual(MECHANICAL_HEADSUP_GROUPS, ['zoom', 'section', 'orientation', 'hideShow', 'appearance', 'navigation']);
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

test('the appearance row is the real MATERIALS entry between hide/show and navigation', () => {
  const appearance = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.appearance');
  assert.ok(appearance, 'the appearance row exists');
  assert.deepEqual(
    { labelKey: appearance.labelKey, icon: appearance.icon, group: appearance.group, command: appearance.command, standardView: appearance.standardView },
    {
      labelKey: 'mechanical.item.appearance',
      icon: 'palette',
      group: 'appearance',
      command: 'MATERIALS',
      standardView: undefined,
    },
  );
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(ids.indexOf('mechanical.headsup.hide'), ids.indexOf('mechanical.headsup.style') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.show'), ids.indexOf('mechanical.headsup.hide') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.appearance'), ids.indexOf('mechanical.headsup.show') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.orbit'), ids.indexOf('mechanical.headsup.appearance') + 1);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 12);
});

test('the hide/show group exposes the real HIDEOBJECTS and SHOWOBJECTS commands', () => {
  const hide = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.hide');
  const show = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.show');
  assert.ok(hide, 'the hide row exists');
  assert.ok(show, 'the show row exists');
  assert.deepEqual(
    { labelKey: hide.labelKey, icon: hide.icon, group: hide.group, command: hide.command, standardView: hide.standardView },
    {
      labelKey: 'draw.kind.hideobjects',
      icon: 'eyeOff',
      group: 'hideShow',
      command: 'HIDEOBJECTS',
      standardView: undefined,
    },
  );
  assert.deepEqual(
    { labelKey: show.labelKey, icon: show.icon, group: show.group, command: show.command, standardView: show.standardView },
    {
      labelKey: 'draw.kind.showobjects',
      icon: 'eye',
      group: 'hideShow',
      command: 'SHOWOBJECTS',
      standardView: undefined,
    },
  );
  for (const command of ['HIDEOBJECTS', 'SHOWOBJECTS']) {
    const owners = commandOwnerDomains(command);
    assert.ok(owners.length === 0 || owners.includes('mechanical'), `${command} is admitted in mechanical`);
  }
});

test('hide and show are admitted through the shared command path in mechanical', () => {
  assert.deepEqual(admitCommandText('HIDEOBJECTS', { status: { ...DOC_WITHOUT_SELECTION, selection: { count: 1 } }, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'HIDEOBJECTS',
    reasonKey: null,
  });
  assert.deepEqual(admitCommandText('HIDEOBJECTS', { status: DOC_WITHOUT_SELECTION, domain: 'mechanical' }), {
    kind: 'unavailable',
    command: 'HIDEOBJECTS',
    reasonKey: 'draw.kind.hideobjects.hint',
  });
  assert.deepEqual(admitCommandText('SHOWOBJECTS', { status: { ...DOC_WITHOUT_SELECTION, selection: { count: 1 } }, domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'SHOWOBJECTS',
    reasonKey: null,
  });
});

test('the orientation row is labelled as the standard-view menu, not as isometric alone', () => {
  const orientation = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.isometric');
  assert.ok(orientation, 'the orientation row exists');
  assert.equal(orientation.labelKey, 'view.standard_label');
  assert.equal(orientation.standardView, 'isometric');
  assert.equal(orientation.command, undefined);
});

test('the appearance, visibility and standard-view labels resolve in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    for (const key of ['mechanical.item.appearance', 'view.standard_label', 'draw.kind.hideobjects', 'draw.kind.showobjects']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(zh['view.standard_label'], '标准视图');
  assert.equal(zh['mechanical.item.appearance'], '外观');
  assert.equal(zh['draw.kind.hideobjects'], '隐藏对象');
  assert.equal(zh['draw.kind.showobjects'], '显示对象');
  assert.equal(en['draw.kind.hideobjects'], 'Hide Objects');
  assert.equal(en['draw.kind.showobjects'], 'Show Objects');
});

test('every row has a unique id and exactly one real token', () => {
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'ids must be unique');

  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const name of HOST_ONLY_COMMANDS) {
    assert.ok(HOST_NAMES.includes(name), `${name} is in the host vocabulary mirror`);
  }
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    const tokens = [item.command ?? null, item.standardView ?? null].filter(value => value !== null);
    assert.equal(tokens.length, 1, `${item.id} must carry exactly one token`);
    assert.ok(item.labelKey, `${item.id} needs a label key`);
    assert.ok(item.group, `${item.id} needs a group`);
    if (item.command) {
      const split = splitCommandText(item.command);
      const known = knownCommands.has(split.text)
        || knownCommands.has(split.name)
        || HOST_ONLY_COMMANDS.includes(split.name)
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
  assert.ok(source.includes("aria-haspopup={isOrientation ? 'menu' : undefined}"));
  assert.ok(source.includes('aria-expanded={isOrientation ? orientationAnchor !== null : undefined}'));
  assert.ok(source.includes('standardViewAvailable(shell, button.standardView)'));
  assert.ok(source.includes('shell.canCommand(button.command)'));
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  assert.equal(source.includes("'HIDEOBJECTS'"), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes('"HIDEOBJECTS"'), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes("'SHOWOBJECTS'"), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes('"SHOWOBJECTS"'), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes("'MATERIALS'"), false, 'appearance uses the generic command branch, with no special case');
  assert.equal(source.includes('"MATERIALS"'), false, 'appearance uses the generic command branch, with no special case');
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
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${path}: no hardcoded CJK`);
    const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${path} is ${lines} lines`);
  }
});
