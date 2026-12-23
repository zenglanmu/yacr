// Round 129: toolbar tool feedback for the concept profile.
//
// The top Getting Started bar, the left Large Tool Set and custom toolbars all
// share one `RibbonItem` model. This suite pins the real active-tool mapping
// (only host-routed captures light up; Select is the idle state), the tooltip
// shortcut suffix resolved from the live default/override table, and the source
// wiring that keeps both bars on the same helpers. Plain Node: no DOM, source
// checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_SELECT_ID,
  CONCEPT_TOOLBAR,
  conceptItemActive,
  conceptToolKeyForCommand,
  conceptToolTooltip,
} from '../src/domains/concept/toolbar.ts';
import {
  activeShortcutForCommandIn,
  clearShortcut,
  resetAllShortcuts,
  resetConceptShortcutStoreForTests,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutKeyLabel,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../src/domains/concept/shortcut-overrides.ts';
import { customToolbarToolItem } from '../src/domains/concept/custom-toolbars.ts';

const FIXTURE = new URL('./fixtures/concept-tool-feedback.json', import.meta.url);
const ALL_ITEMS = CONCEPT_TOOLBAR.flatMap(group => [...group.items]);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function itemById(id) {
  const item = ALL_ITEMS.find(entry => entry.id === id);
  assert.ok(item, `missing toolbar item ${id}`);
  return item;
}

function fakeStorage() {
  const store = {};
  return {
    store,
    getItem(key) {
      return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null;
    },
    setItem(key, value) {
      store[key] = String(value);
    },
  };
}

function freshStore() {
  setConceptShortcutStorageForTests(fakeStorage());
  resetConceptShortcutStoreForTests();
}

function shortcutLabel(command) {
  return shortcutKeyLabel(activeShortcutForCommandIn(shortcutOverridesSnapshot(), command));
}

function rule(css, selector) {
  const at = css.indexOf(`${selector} {`);
  assert.ok(at !== -1, `expected a rule for ${selector}`);
  const end = css.indexOf('}', at);
  assert.ok(end !== -1, `unterminated rule for ${selector}`);
  return css.slice(at + selector.length, end);
}

function codeOnly(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('every mapped row lights only for its real host tool key', async () => {
  const fx = await fixture();
  for (const [id, key] of Object.entries(fx.activeToolByItem)) {
    const item = itemById(id);
    assert.equal(conceptToolKeyForCommand(item.command), key, `${id} command maps to ${key}`);
    assert.equal(conceptItemActive(item, { key }), true, `${id} lights for ${key}`);
    assert.equal(conceptItemActive(item, null), false, `${id} stays dark when idle`);
    assert.equal(conceptItemActive(item, undefined), false, `${id} stays dark without a status`);
    assert.equal(conceptItemActive(item, { key: 'draw.unknown' }), false, `${id} ignores an unknown tool`);
    assert.equal(conceptItemActive(item, { key: '' }), false, `${id} ignores an empty tool key`);
  }
  for (const command of fx.instantCommands) {
    assert.equal(conceptToolKeyForCommand(command), null, `${command} is not an active tool`);
  }
  assert.equal(conceptToolKeyForCommand(''), null);
  assert.equal(conceptToolKeyForCommand('   '), null);
  assert.equal(conceptToolKeyForCommand(undefined), null);
});

test('Select is the idle state and pending, variant and unknown rows never light', () => {
  const select = itemById(CONCEPT_SELECT_ID);
  assert.equal(conceptItemActive(select, null), true);
  assert.equal(conceptItemActive(select, undefined), true);
  assert.equal(conceptItemActive(select, { key: 'draw.line' }), false);

  // The Arc parent runs ARC; the 2-point arc is its own command. The parent
  // must not claim the variant's active tool.
  const arc = itemById('ARC');
  const arc2 = itemById('ARC2POINT');
  assert.equal(arc.command, 'ARC');
  assert.equal(arc2.command, 'ARC2POINT');
  assert.equal(conceptItemActive(arc, { key: 'draw.arc2point' }), false);
  assert.equal(conceptItemActive(arc, { key: 'draw.arc' }), true);
  assert.equal(conceptItemActive(arc2, { key: 'draw.arc2point' }), true);

  // The Freehand variant dispatches SKETCH while the host reports draw.freehand.
  const freehand = itemById('FREEHAND');
  assert.equal(freehand.command, 'SKETCH');
  assert.equal(conceptItemActive(freehand, { key: 'draw.freehand' }), true);

  // Instantaneous rows never become active tools.
  for (const id of ['ERASE', 'MATERIALS', 'ORBIT', 'PAN', 'ZOOM WINDOW', 'FIT', 'NEW', 'UNDO', 'UNION', 'TEXT3D', 'UCS']) {
    const item = itemById(id);
    assert.equal(conceptItemActive(item, { key: 'draw.line' }), false, `${id} is not draw.line`);
  }

  // Section Plane is an instant toggle: the parent and its typed rows start no
  // host capture, so they never light up as an active tool.
  const section = itemById('SECTIONPLANES');
  assert.equal(section.command, 'SECTIONPLANE');
  assert.equal(conceptToolKeyForCommand('SECTIONPLANE'), null);
  for (const command of [
    'SECTIONPLANE ON', 'SECTIONPLANE OFF', 'SECTIONPLANE TOGGLE',
    'SECTIONPLANE LIST', 'SECTIONPLANE CLEAR',
  ]) {
    assert.equal(conceptToolKeyForCommand(command), null, command);
  }
  assert.equal(conceptItemActive(section, { key: 'draw.line' }), false);
  assert.equal(conceptItemActive(section, { key: 'draw.sectionplane' }), false);
  assert.equal(conceptItemActive(section, null), false);

  const pending = {
    id: 'PENDING',
    labelKey: 'concept.pending.kernel',
    icon: 'dot',
    pendingKey: 'concept.pending.kernel',
  };
  assert.equal(conceptItemActive(pending, { key: 'draw.line' }), false);

  const view = itemById('viewTop');
  assert.equal('command' in view, false, 'a standard view has no command token');
  assert.equal(conceptItemActive(view, { key: 'draw.line' }), false);

  const unknownCommand = { id: 'UNKNOWN', labelKey: 'draw.kind.line', icon: 'line', command: 'BOGUS' };
  assert.equal(conceptItemActive(unknownCommand, { key: 'draw.bogus' }), false);

  // Custom toolbars resolve the very same registered row, so the shared
  // button cell applies the same active rule.
  assert.equal(customToolbarToolItem('LINE'), itemById('LINE'));
});

test('tooltip suffixes follow defaults, overrides, disabling and Shift chords', async () => {
  const fx = await fixture();
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  freshStore();

  assert.equal(shortcutLabel('LINE'), 'L');
  assert.equal(shortcutLabel('RECTANG'), 'R');
  assert.equal(shortcutLabel('FIT'), 'Shift+Z');
  assert.equal(shortcutLabel('ARC'), null, 'ARC has no default; its 2-point variant owns A');
  assert.equal(shortcutLabel('MIRROR'), null);

  assert.equal(
    conceptToolTooltip(en['draw.kind.line'], shortcutLabel('LINE')),
    fx.defaultTooltips.LINE,
  );
  assert.equal(
    conceptToolTooltip(en['draw.kind.rectang'], shortcutLabel('RECTANG')),
    fx.defaultTooltips.RECTANG,
  );
  assert.equal(
    conceptToolTooltip(en['concept.tool.zoom_extents'], shortcutLabel('FIT')),
    fx.defaultTooltips.FIT,
  );
  assert.equal(
    conceptToolTooltip(en['draw.kind.arc'], shortcutLabel('ARC')),
    fx.defaultTooltips.ARC,
  );
  assert.equal(
    conceptToolTooltip(en['draw.kind.mirror'], shortcutLabel('MIRROR')),
    fx.defaultTooltips.MIRROR,
  );
  assert.equal(conceptToolTooltip(zh['draw.kind.line'], shortcutLabel('LINE')), `${zh['draw.kind.line']} (L)`);

  // Unknown, empty and command-less items never get an invented binding.
  assert.equal(shortcutLabel(undefined), null);
  assert.equal(shortcutLabel(''), null);
  assert.equal(shortcutLabel('BOGUS'), null);
  assert.equal(conceptToolTooltip('Top', null), 'Top');
  assert.equal(
    conceptToolTooltip('Push/Pull', 'P', 'Push or pull a face to add or remove volume.'),
    'Push/Pull (P) — Push or pull a face to add or remove volume.',
  );
  assert.equal(conceptToolTooltip('Arc', null, 'Arc hint'), 'Arc hint');

  // A custom key replaces the default and shows uppercase; Shift chords keep
  // their canonical spelling.
  assert.deepEqual(setShortcut('LINE', 'x'), { ok: true, changed: true, persisted: true });
  assert.equal(shortcutLabel('LINE'), 'X');
  assert.equal(conceptToolTooltip('Line', shortcutLabel('LINE')), 'Line (X)');
  assert.deepEqual(setShortcut('ORBIT', 'shift+o'), { ok: true, changed: true, persisted: true });
  assert.equal(shortcutLabel('ORBIT'), 'Shift+O');
  assert.equal(conceptToolTooltip('Orbit', shortcutLabel('ORBIT')), 'Orbit (Shift+O)');

  // Clearing the custom key restores the default; clearing the default
  // disables it and drops the suffix.
  assert.deepEqual(clearShortcut('LINE', 'x'), { ok: true, changed: true, persisted: true });
  assert.equal(shortcutLabel('LINE'), 'L');
  assert.deepEqual(clearShortcut('LINE', 'l'), { ok: true, changed: true, persisted: true });
  assert.equal(shortcutLabel('LINE'), null);
  assert.equal(conceptToolTooltip('Line', shortcutLabel('LINE')), 'Line');

  assert.equal(shortcutKeyLabel('shift+z'), 'Shift+Z');
  assert.equal(shortcutKeyLabel('l'), 'L');
  assert.equal(shortcutKeyLabel(''), null);
  assert.equal(shortcutKeyLabel(null), null);

  assert.deepEqual(resetAllShortcuts(), { ok: true, changed: true, persisted: true });
  assert.equal(shortcutLabel('LINE'), 'L');
  assert.equal(shortcutLabel('ORBIT'), 'O');
});

test('the shortcut store notifies the live tooltip lookup', () => {
  freshStore();
  let calls = 0;
  const off = subscribeConceptShortcuts(() => { calls += 1; });
  assert.equal(shortcutLabel('LINE'), 'L');
  assert.deepEqual(setShortcut('LINE', 'x'), { ok: true, changed: true, persisted: true });
  assert.equal(calls, 1);
  assert.equal(shortcutLabel('LINE'), 'X');
  assert.deepEqual(clearShortcut('LINE', 'x'), { ok: true, changed: true, persisted: true });
  assert.equal(calls, 2);
  assert.equal(shortcutLabel('LINE'), 'L');
  off();
  assert.deepEqual(setShortcut('LINE', 'y'), { ok: true, changed: true, persisted: true });
  assert.equal(calls, 2, 'an unsubscribed listener is not called');
});

test('top, left and custom toolbar cells share the active/shortcut wiring', async () => {
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  const left = await readModule('domains/ui/DomainToolbar.tsx');
  const custom = await readModule('domains/concept/ConceptCustomToolbars.tsx');

  for (const source of [top, left]) {
    assert.ok(source.includes('useSyncExternalStore('));
    assert.ok(source.includes('subscribeConceptShortcuts'));
    assert.ok(source.includes('shortcutOverridesSnapshot'));
    assert.ok(source.includes('activeShortcutForCommandIn'));
    assert.ok(source.includes('shortcutKeyLabel'));
    assert.ok(source.includes('conceptToolTooltip'));
    assert.ok(source.includes('conceptItemActive(item, shell.status?.tool)'));
    assert.ok(source.includes("'is-active'"));
    assert.ok(source.includes('aria-pressed={active ? true : select ? false : undefined}'));
    assert.ok(source.includes('title={tooltips ? title : undefined}'));
  }

  // Select remains the only domain-local id check; every other row goes
  // through the shared command-to-tool mapping.
  assert.equal((top.match(/item\.id ===/g) ?? []).length, 1);
  assert.match(top, /select \|\| itemEnabled\(shell, item\)/);

  // The left column applies the new active/shortcut rule only on concept and
  // keeps the original Select-only rule for every other profile.
  assert.ok(left.includes('concept\n    ? conceptItemActive(item, shell.status?.tool)\n    : select && !toolActive;'));
  assert.ok(left.includes('concept && enabled && command !== null'));

  // Custom toolbars reuse the shared top-bar cell, so they inherit the same
  // active class and tooltip without a second renderer.
  assert.ok(custom.includes("import { TopToolButton } from './ConceptTopToolbar.tsx';"));
  assert.ok(custom.includes('<TopToolButton'));
  assert.ok(custom.includes('item={item}'));
});

test('active rows have a visible style and no brand or developer copy leaked in', async () => {
  const fx = await fixture();
  const css = await readCss();
  for (const selector of ['.concept-topbar__button.is-active', '.concept-tool.is-active']) {
    const body = rule(css, selector);
    assert.match(body, new RegExp(`background:\\s*${fx.activeStyle.background}`));
    assert.match(body, new RegExp(`border-color:\\s*${fx.activeStyle.borderColor}`));
    assert.match(body, new RegExp(`color:\\s*${fx.activeStyle.color}`));
  }
  const custom = await readModule('domains/concept/ConceptCustomToolbars.tsx');
  assert.ok(custom.includes('className="concept-topbar concept-custom-toolbar"'));

  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort(), 'catalog key sets match');
  // The feedback feature adds no new copy: every tooltip is an existing tool
  // label/hint plus the key text. Check the rows it renders stay neutral.
  for (const item of ALL_ITEMS) {
    for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.doesNotMatch(
        catalog[item.labelKey] ?? '',
        BANNED,
        `${locale} ${item.labelKey} carries brand or developer wording`,
      );
      if (item.hintKey) {
        assert.doesNotMatch(
          catalog[item.hintKey] ?? '',
          BANNED,
          `${locale} ${item.hintKey} carries brand or developer wording`,
        );
      }
    }
  }

  const sources = await Promise.all([
    readModule('domains/concept/ConceptTopToolbar.tsx'),
    readModule('domains/ui/DomainToolbar.tsx'),
    readModule('domains/concept/toolbar.ts'),
    readModule('domains/concept/shortcut-overrides.ts'),
  ]);
  for (const source of sources) {
    const code = codeOnly(source);
    assert.doesNotMatch(code, BANNED, 'toolbar feedback code carries brand or developer wording');
  }
  for (const tip of Object.values(fx.defaultTooltips)) {
    assert.doesNotMatch(tip, BANNED);
  }
});
