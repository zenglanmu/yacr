// Contract test for the CAD shortcut menu (right-click inside the partition).
//
// The model, the navigation and the placement rule are executed here, because
// they are pure. The wiring that only exists as source — App mounts the overlay,
// dispatch goes through the shared command funnel, Escape closes — is checked as
// source strings, the same style `defaults.test.mjs` and `ribbon.test.mjs` use.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CONTEXT_MENU_MARGIN,
  CONTEXT_MENU_RECENT_LIMIT,
  CONTEXT_MENU_SECTIONS,
  buildContextMenu,
  edgeEnabledIndex,
  menuItems,
  nextEnabledIndex,
  placeContextMenu,
  recentMenuCommands,
  selectionCount,
} from '../src/commands/context-menu.ts';
import { recentCommands } from '../src/commands/input-search-options.ts';
import { readAppSource, readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** Every gate satisfied: the only state in which every item is enabled. */
const READY = Object.freeze({
  selection: { count: 1 },
  tool: null,
  lastCommand: 'LINE',
  history: ['LINE'],
  canFit: true,
  hasDocument: true,
  cancelAvailable: true,
});

const enabledOf = menu => Object.fromEntries(menuItems(menu).map(item => [item.id, item.enabled]));
const disabledIn = overrides => Object.entries(enabledOf(buildContextMenu({ ...READY, ...overrides })))
  .filter(([, enabled]) => !enabled)
  .map(([id]) => id);

test('sections in a fixed order, stable ids and i18n keys', () => {
  const menu = buildContextMenu(READY);
  // Idle: no capture section (there is nothing to confirm).
  assert.deepEqual(menu.sections.map(section => section.id), [
    'repeat', 'recent', 'clipboard', 'selection', 'visibility', 'view', 'history', 'cancel',
  ]);
  // `grip` and `capture` are the two contextual sections (a hot grip and a live
  // capture); neither appears in the idle menu, so the fixed order lists them
  // first and the idle menu starts after them.
  assert.deepEqual(CONTEXT_MENU_SECTIONS, ['grip', 'capture', ...menu.sections.map(section => section.id)]);
  assert.deepEqual(menu.sections.map(section => section.items.map(item => item.id)), [
    ['repeat.last'],
    ['recent.0'],
    ['clipboard.cut', 'clipboard.cutbase', 'clipboard.copy', 'clipboard.copybase', 'clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock'],
    ['selection.all', 'selection.similar', 'selection.quickselect', 'selection.move', 'selection.copy', 'selection.rotate', 'selection.scale', 'selection.erase', 'selection.properties', 'selection.quickproperties'],
    ['visibility.isolate', 'visibility.hide', 'visibility.unisolate'],
    ['view.fit', 'view.pan'],
    ['edit.undo', 'edit.redo'],
    ['cancel.command'],
  ]);
  assert.deepEqual(menuItems(menu).map(item => item.key), [
    'menu.repeat',
    'command.menu.recent_commands',
    'menu.clipboard.cut', 'menu.clipboard.cutbase', 'menu.clipboard.copy', 'menu.clipboard.copybase',
    'menu.clipboard.paste', 'menu.clipboard.pasteorig', 'menu.clipboard.pasteblock',
    'menu.selection.all', 'menu.selection.similar', 'menu.selection.quickselect', 'draw.kind.move', 'draw.kind.copy', 'draw.kind.rotate', 'draw.kind.scale', 'menu.selection.erase', 'menu.selection.properties', 'draw.kind.quickproperties',
    'draw.kind.isolateobjects', 'draw.kind.hideobjects', 'draw.kind.unisolateobjects',
    'menu.view.fit', 'menu.view.pan',
    'menu.edit.undo', 'menu.edit.redo',
    'tool.cancel',
  ]);
  assert.equal(menuItems(menu).length, 27);
  // The menu root names itself through an existing catalog label; no new key
  // is added to either locale for the accessible name.
  assert.equal(menu.ariaLabelKey, 'options.pending.user.field.shortcut_menus');
  assert.equal(typeof zh[menu.ariaLabelKey], 'string');
  assert.equal(typeof en[menu.ariaLabelKey], 'string');
});

test('every item carries the command the shared funnel would run', () => {
  const commands = Object.fromEntries(menuItems(buildContextMenu(READY)).map(item => [item.id, item.command]));
  assert.deepEqual(commands, {
    'repeat.last': 'LINE',
    'recent.0': 'LINE',
    'clipboard.cut': 'CUTCLIP',
    'clipboard.cutbase': 'CUTBASE',
    'clipboard.copy': 'COPYCLIP',
    'clipboard.copybase': 'COPYBASE',
    'clipboard.paste': 'PASTECLIP',
    'clipboard.pasteorig': 'PASTEORIG',
    'clipboard.pasteblock': 'PASTEBLOCK',
    'selection.all': 'SELECTALL',
    'selection.similar': 'SELECTSIMILAR',
    'selection.quickselect': 'QSELECT',
    'selection.move': 'MOVE',
    'selection.copy': 'COPY',
    'selection.rotate': 'ROTATE',
    'selection.scale': 'SCALE',
    'selection.erase': 'ERASE',
    // The chrome-local selectors: the app's run path intercepts them exactly
    // like a typed PROPERTIES/QUICKPROPERTIES; no router command is sent.
    'selection.properties': 'PROPERTIES',
    'selection.quickproperties': 'QUICKPROPERTIES',
    'visibility.isolate': 'ISOLATEOBJECTS',
    'visibility.hide': 'HIDEOBJECTS',
    'visibility.unisolate': 'UNISOLATEOBJECTS',
    'view.fit': 'FIT',
    'view.pan': 'PAN',
    'edit.undo': 'UNDO',
    'edit.redo': 'REDO',
    'cancel.command': 'CANCEL',
  });
  // The repeated command is normalized the way the command line stores it.
  const repeat = menuItems(buildContextMenu({ ...READY, lastCommand: '  line ' }))[0];
  assert.equal(repeat.command, 'LINE');
  // During a capture the contextual Confirm row is the same funnel command Enter
  // dispatches.
  const confirm = menuItems(buildContextMenu({ ...READY, tool: { key: 'LINE', step: 1 } }))[0];
  assert.equal(confirm.command, 'CONFIRM');
});

test('the shared model gains an optional icon field without changing the shortcut rows', async () => {
  const menu = buildContextMenu(READY);
  assert.ok(
    menuItems(menu).every(item => item.icon === undefined),
    'rows with no established glyph keep the plain text layout',
  );
  const source = await readModule('commands/context-menu.ts');
  assert.ok(source.includes('readonly icon?: IconName;'));
  assert.ok(source.includes("import type { IconName } from '../icons.tsx';"));
  assert.equal(
    /import\s+\{[^}]*Icon[^}]*\}\s+from\s+'\.\.\/icons\.tsx'/.test(source),
    false,
    'the pure model imports the icon name as a type only',
  );
  // Order, command and enabled facts are untouched by the new optional field.
  assert.deepEqual(menuItems(menu).map(item => [item.id, item.command, item.enabled]), [
    ['repeat.last', 'LINE', true],
    ['recent.0', 'LINE', true],
    ['clipboard.cut', 'CUTCLIP', true],
    ['clipboard.cutbase', 'CUTBASE', true],
    ['clipboard.copy', 'COPYCLIP', true],
    ['clipboard.copybase', 'COPYBASE', true],
    ['clipboard.paste', 'PASTECLIP', true],
    ['clipboard.pasteorig', 'PASTEORIG', true],
    ['clipboard.pasteblock', 'PASTEBLOCK', true],
    ['selection.all', 'SELECTALL', true],
    ['selection.similar', 'SELECTSIMILAR', true],
    ['selection.quickselect', 'QSELECT', true],
    ['selection.move', 'MOVE', true],
    ['selection.copy', 'COPY', true],
    ['selection.rotate', 'ROTATE', true],
    ['selection.scale', 'SCALE', true],
    ['selection.erase', 'ERASE', true],
    ['selection.properties', 'PROPERTIES', true],
    ['selection.quickproperties', 'QUICKPROPERTIES', true],
    ['visibility.isolate', 'ISOLATEOBJECTS', true],
    ['visibility.hide', 'HIDEOBJECTS', true],
    ['visibility.unisolate', 'UNISOLATEOBJECTS', true],
    ['view.fit', 'FIT', true],
    ['view.pan', 'PAN', true],
    ['edit.undo', 'UNDO', true],
    ['edit.redo', 'REDO', true],
    ['cancel.command', 'CANCEL', true],
  ]);
});

test('every menu key and pending reason resolves in both catalogs', () => {
  const menus = [
    buildContextMenu(READY),
    buildContextMenu({ ...READY, selection: null, cancelAvailable: false, clipboardHasContent: false, lastCommand: null, history: [] }),
    buildContextMenu({ ...READY, hasDocument: false }),
    buildContextMenu({ ...READY, tool: { key: 'LINE', step: 1 } }),
    buildContextMenu({ ...READY, canFit: false }),
  ];
  for (const menu of menus) {
    for (const item of menuItems(menu)) {
      assert.equal(typeof zh[item.key], 'string', `zh-CN missing ${item.key}`);
      assert.equal(typeof en[item.key], 'string', `en missing ${item.key}`);
      assert.ok(zh[item.key].trim().length > 0, `${item.key} is empty in zh-CN`);
      assert.ok(en[item.key].trim().length > 0, `${item.key} is empty in en`);
      if (item.enabled !== true) {
        assert.equal(typeof item.pendingKey, 'string', `${item.id} is disabled without a pending reason`);
        assert.equal(typeof zh[item.pendingKey], 'string', `zh-CN missing ${item.pendingKey}`);
        assert.equal(typeof en[item.pendingKey], 'string', `en missing ${item.pendingKey}`);
        assert.ok(zh[item.pendingKey].trim().length > 0, `${item.pendingKey} is empty in zh-CN`);
        assert.ok(en[item.pendingKey].trim().length > 0, `${item.pendingKey} is empty in en`);
      }
    }
  }
});

test('recent input rows mirror the command line history newest first, deduped and capped', () => {
  // Same rule as the command line's own Recent Commands list.
  const entries = [
    { kind: 'command', text: 'LINE' },
    { kind: 'command', text: 'CIRCLE' },
    { kind: 'command', text: 'line' },
    { kind: 'command', text: 'TEXT' },
    { kind: 'command', text: 'ERASE' },
    { kind: 'command', text: 'CIRCLE' },
  ];
  const history = entries.map(entry => entry.text);
  assert.deepEqual(recentMenuCommands(history), recentCommands(entries));
  assert.deepEqual(recentMenuCommands(history), ['CIRCLE', 'ERASE', 'TEXT', 'line']);

  const section = buildContextMenu({ ...READY, lastCommand: null, history }).sections
    .find(candidate => candidate.id === 'recent');
  assert.ok(section, 'the recent section exists');
  assert.deepEqual(section.items.map(item => [item.id, item.label, item.command, item.enabled]), [
    ['recent.0', 'CIRCLE', 'CIRCLE', true],
    ['recent.1', 'ERASE', 'ERASE', true],
    ['recent.2', 'TEXT', 'TEXT', true],
    ['recent.3', 'line', 'line', true],
  ]);
  // Each row carries the command text verbatim as its label and its command;
  // the catalog key is only the shared section label, so no new catalog key is
  // needed for user input.
  for (const item of section.items) {
    assert.equal(item.key, 'command.menu.recent_commands');
    assert.equal(item.label, item.command);
    assert.equal(zh[item.key].trim().length > 0, true);
    assert.equal(en[item.key].trim().length > 0, true);
  }
  // The repeat row falls back to the newest history entry when the direct
  // caller supplied no `lastCommand`.
  const repeat = menuItems(buildContextMenu({ ...READY, lastCommand: null, history }))[0];
  assert.equal(repeat.command, 'CIRCLE');

  // Blank rows are skipped, the list is capped, and an empty history produces
  // one disabled row with a truthful title instead of a fake command.
  const many = Array.from({ length: CONTEXT_MENU_RECENT_LIMIT + 5 }, (_, index) => `CMD${index}`);
  assert.deepEqual(
    recentMenuCommands([`  `, ...many], 1000).slice(0, CONTEXT_MENU_RECENT_LIMIT),
    many.slice().reverse().slice(0, CONTEXT_MENU_RECENT_LIMIT),
  );
  assert.equal(recentMenuCommands(many).length, CONTEXT_MENU_RECENT_LIMIT);
  assert.deepEqual(recentMenuCommands(many), many.slice().reverse().slice(0, CONTEXT_MENU_RECENT_LIMIT));
  assert.deepEqual(recentMenuCommands([]), []);
  assert.deepEqual(recentMenuCommands(null), []);
  assert.deepEqual(recentMenuCommands(many, 0), []);
  const empty = buildContextMenu({ ...READY, lastCommand: null, history: [] });
  assert.deepEqual(empty.sections.find(candidate => candidate.id === 'recent').items, [{
    id: 'recent.empty',
    key: 'command.menu.recent_empty',
    command: null,
    enabled: false,
    pendingKey: 'command.menu.recent_empty',
  }]);
});

test('the recent section keeps the menu flat and the selected row runs through the shared funnel', async () => {
  // No submenu is introduced: the recent rows are ordinary menuitems in the
  // same flat overlay, so keyboard navigation and activation already cover them.
  const component = await readModule('components/ContextMenu.tsx');
  assert.equal(component.includes('submenu'), false);
  assert.equal(component.includes('aria-haspopup'), false);
  const commandLine = await readModule('shell/ShellChrome.tsx');
  assert.match(commandLine, /if \(item\.command\) shell\.runCommand\(item\.command\);/);
  // The menu carries an accessible name from the model's key, not a hardcoded
  // literal; the shared flat overlay still has one root menu.
  assert.match(component, /role="menu"/);
  assert.match(component, /aria-label=\{menu\?\.ariaLabelKey \? t\(menu\.ariaLabelKey\) : undefined\}/);
  // Escape/Tab close passes `restoreFocus` and the shell hands focus back to
  // the drawing area; a press outside leaves focus where the press landed.
  assert.match(commandLine, /onDismiss=\{\(\{ restoreFocus \} = \{\}\) => \{/);
  assert.match(commandLine, /if \(restoreFocus\) surfaceNodeRef\.current\?\.focus\?\.\(\{ preventScroll: true \}\);/);
});

test('nothing is hidden: each unavailable item is present and disabled', () => {
  const all = enabledOf(buildContextMenu(READY));
  assert.deepEqual(Object.values(all).every(Boolean), true, 'the ready state enables every item');

  // No selection (absent and count 0 are the same fact). Every copy/cut variant
  // needs one, including the base-point pair; isolate/hide need one too.
  const noSelection = [
    'clipboard.cut', 'clipboard.cutbase', 'clipboard.copy', 'clipboard.copybase',
    'selection.similar', 'selection.move', 'selection.copy', 'selection.rotate', 'selection.scale', 'selection.erase',
    'visibility.isolate', 'visibility.hide',
  ];
  assert.deepEqual(disabledIn({ selection: null }), noSelection);
  assert.deepEqual(disabledIn({ selection: { count: 0 } }), noSelection);
  // No document disables every document action, including paste and unhide.
  assert.deepEqual(disabledIn({ hasDocument: false }), [
    'clipboard.cut', 'clipboard.cutbase', 'clipboard.copy', 'clipboard.copybase',
    'clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock',
    'selection.similar', 'selection.move', 'selection.copy', 'selection.rotate', 'selection.scale', 'selection.erase',
    'visibility.isolate', 'visibility.hide', 'visibility.unisolate',
    'view.fit',
  ]);
  // No document and the host reporting it cannot fit.
  assert.deepEqual(disabledIn({ canFit: false }), ['view.fit']);
  // No previous command: repeat and the empty recent row are both disabled.
  assert.deepEqual(disabledIn({ lastCommand: null, history: [] }), ['repeat.last', 'recent.empty']);
  assert.deepEqual(disabledIn({ lastCommand: '   ', history: [] }), ['repeat.last', 'recent.empty']);
  // A capturing tool blocks the clipboard and the destructive/visibility items.
  assert.deepEqual(
    disabledIn({ tool: { key: 'LINE', step: 1 } }),
    [
      'clipboard.cut', 'clipboard.cutbase', 'clipboard.copy', 'clipboard.copybase',
      'clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock',
      'selection.similar', 'selection.move', 'selection.copy', 'selection.rotate', 'selection.scale', 'selection.erase',
      'visibility.isolate', 'visibility.hide', 'visibility.unisolate',
    ],
  );
  // Cancel has something to cancel only while an input owner is live.
  assert.deepEqual(disabledIn({ cancelAvailable: false }), ['cancel.command']);
  // A published empty clipboard disables all three pastes.
  assert.deepEqual(
    disabledIn({ clipboardHasContent: false }),
    ['clipboard.paste', 'clipboard.pasteorig', 'clipboard.pasteblock'],
  );
  // A published non-empty clipboard enables every row again.
  assert.deepEqual(disabledIn({ clipboardHasContent: true }), []);
});

test('the new rows map to real actions with truthful disabled reasons', () => {
  const ready = Object.fromEntries(menuItems(buildContextMenu(READY)).map(item => [item.id, item]));
  assert.deepEqual(
    ['selection.quickproperties', 'visibility.isolate', 'visibility.hide', 'visibility.unisolate', 'cancel.command']
      .map(id => [id, ready[id].key, ready[id].command, ready[id].enabled]),
    [
      ['selection.quickproperties', 'draw.kind.quickproperties', 'QUICKPROPERTIES', true],
      ['visibility.isolate', 'draw.kind.isolateobjects', 'ISOLATEOBJECTS', true],
      ['visibility.hide', 'draw.kind.hideobjects', 'HIDEOBJECTS', true],
      ['visibility.unisolate', 'draw.kind.unisolateobjects', 'UNISOLATEOBJECTS', true],
      ['cancel.command', 'tool.cancel', 'CANCEL', true],
    ],
  );

  const noSelection = Object.fromEntries(menuItems(buildContextMenu({ ...READY, selection: null })).map(item => [item.id, item]));
  assert.equal(noSelection['visibility.isolate'].pendingKey, 'draw.kind.isolateobjects.hint');
  assert.equal(noSelection['visibility.hide'].pendingKey, 'draw.kind.hideobjects.hint');
  assert.equal(noSelection['visibility.unisolate'].enabled, true, 'Unhide All needs no selection');

  const capturing = Object.fromEntries(menuItems(buildContextMenu({ ...READY, tool: { key: 'LINE', step: 1 } })).map(item => [item.id, item]));
  assert.equal(capturing['visibility.isolate'].pendingKey, 'linux.busy');
  assert.equal(capturing['visibility.hide'].pendingKey, 'linux.busy');
  assert.equal(capturing['visibility.unisolate'].pendingKey, 'linux.busy');
  assert.equal(capturing['clipboard.paste'].pendingKey, 'linux.busy');
  assert.equal(capturing['cancel.command'].enabled, true, 'Cancel is available while a tool owns input');

  const idle = Object.fromEntries(menuItems(buildContextMenu({ ...READY, cancelAvailable: false })).map(item => [item.id, item]));
  assert.equal(idle['cancel.command'].enabled, false);
  assert.equal(typeof idle['cancel.command'].pendingKey, 'string');
  assert.equal(zh[idle['cancel.command'].pendingKey].trim().length > 0, true);

  const noDocument = Object.fromEntries(menuItems(buildContextMenu({ ...READY, hasDocument: false })).map(item => [item.id, item]));
  assert.equal(noDocument['view.fit'].pendingKey, 'plot.no_document');
  assert.equal(noDocument['visibility.unisolate'].pendingKey, 'plot.no_document');
  assert.equal(noDocument['clipboard.paste'].pendingKey, 'plot.no_document');

  const emptyClipboard = Object.fromEntries(menuItems(buildContextMenu({ ...READY, clipboardHasContent: false })).map(item => [item.id, item]));
  assert.equal(emptyClipboard['clipboard.paste'].enabled, false);
  assert.equal(emptyClipboard['clipboard.paste'].pendingKey, 'draw.error.clipboard_empty');
  assert.equal(emptyClipboard['clipboard.pasteorig'].pendingKey, 'draw.error.clipboard_empty');
  assert.equal(emptyClipboard['clipboard.pasteblock'].pendingKey, 'draw.error.clipboard_empty');
  assert.equal(emptyClipboard['clipboard.copy'].enabled, true, 'copy still needs only a selection');

  const cannotFit = Object.fromEntries(menuItems(buildContextMenu({ ...READY, canFit: false })).map(item => [item.id, item]));
  assert.equal(cannotFit['view.fit'].enabled, false);
  assert.equal(typeof cannotFit['view.fit'].pendingKey, 'string');
});

test('the clipboard section offers both base-point variants and all three pastes', () => {
  const section = buildContextMenu(READY).sections.find(candidate => candidate.id === 'clipboard');
  assert.ok(section, 'the clipboard section exists');
  const items = section.items;
  assert.deepEqual(items.map(item => [item.id, item.command, item.key]), [
    ['clipboard.cut', 'CUTCLIP', 'menu.clipboard.cut'],
    // Each base-point variant sits beside its plain sibling: the selection rule is
    // the same, what changes is that the paste that follows is relative to a pick.
    ['clipboard.cutbase', 'CUTBASE', 'menu.clipboard.cutbase'],
    ['clipboard.copy', 'COPYCLIP', 'menu.clipboard.copy'],
    ['clipboard.copybase', 'COPYBASE', 'menu.clipboard.copybase'],
    ['clipboard.paste', 'PASTECLIP', 'menu.clipboard.paste'],
    ['clipboard.pasteorig', 'PASTEORIG', 'menu.clipboard.pasteorig'],
    // PASTEBLOCK is the third paste shape: an insertion point, and the host makes
    // an auto-named block plus a reference there (the clipboard is kept).
    ['clipboard.pasteblock', 'PASTEBLOCK', 'menu.clipboard.pasteblock'],
  ]);
  // All three pastes need "a document and no capture"; the carrier may also
  // publish the clipboard fact, which disables them when empty (covered below).
  for (const capturing of [false, true]) {
    const enabled = Object.fromEntries(
      buildContextMenu({ ...READY, tool: capturing ? { key: 'LINE', step: 1 } : null }).sections
        .find(candidate => candidate.id === 'clipboard').items
        .map(item => [item.id, item.enabled]),
    );
    assert.equal(enabled['clipboard.paste'], !capturing);
    assert.equal(enabled['clipboard.pasteorig'], !capturing);
    assert.equal(enabled['clipboard.pasteblock'], !capturing);
  }
  // The menu names a paste that asks for an insertion point, one that puts the
  // geometry back where it came from, and one that produces a block: the three are
  // not the same claim.
  assert.notEqual(zh['menu.clipboard.paste'], zh['menu.clipboard.pasteorig']);
  assert.notEqual(en['menu.clipboard.paste'], en['menu.clipboard.pasteorig']);
  assert.match(en['menu.clipboard.pasteorig'], /original coordinates/i);
  assert.match(zh['menu.clipboard.pasteorig'], /原坐标/);
  assert.match(en['menu.clipboard.pasteblock'], /block/i);
  assert.match(zh['menu.clipboard.pasteblock'], /块/);
  assert.notEqual(en['menu.clipboard.pasteblock'], en['menu.clipboard.paste']);
  assert.notEqual(zh['menu.clipboard.pasteblock'], zh['menu.clipboard.paste']);
});

test('a capturing tool gains the contextual Confirm row (same as Enter); blocked items stay disabled', () => {
  const idle = buildContextMenu(READY);
  const capturing = buildContextMenu({ ...READY, tool: { key: 'DIST', step: 2 } });
  assert.deepEqual(
    capturing.sections.map(section => section.id),
    ['capture', ...idle.sections.map(section => section.id)],
  );
  // The contextual capture section is one Confirm row that dispatches the very
  // same `CONFIRM` command Enter sends; its label resolves in both catalogs.
  const confirm = capturing.sections[0].items[0];
  assert.deepEqual(confirm, {
    id: 'capture.confirm',
    key: 'menu.capture.confirm',
    command: 'CONFIRM',
    enabled: true,
  });
  assert.equal(typeof zh[confirm.key], 'string');
  assert.equal(typeof en[confirm.key], 'string');
  assert.match(en[confirm.key], /Enter/);
  assert.match(zh[confirm.key], /Enter/);
  // The remaining rows keep their order and command; only their enabled state
  // changes while a tool owns the picks.
  assert.deepEqual(
    menuItems(capturing).filter(item => item.id !== 'capture.confirm').map(item => [item.id, item.key, item.command]),
    menuItems(idle).map(item => [item.id, item.key, item.command]),
  );
  // The trailing Cancel row mirrors the same CANCEL selector Escape sends while
  // the tool owns input; it is not a second router command.
  const cancel = menuItems(capturing).find(item => item.id === 'cancel.command');
  assert.ok(cancel);
  assert.equal(cancel.command, 'CANCEL');
  assert.equal(cancel.enabled, true);

  const enabled = enabledOf(capturing);
  for (const id of ['capture.confirm', 'repeat.last', 'selection.all', 'selection.properties', 'selection.quickproperties', 'view.fit', 'view.pan', 'edit.undo', 'edit.redo', 'cancel.command']) {
    assert.equal(enabled[id], true, `${id} stays available while the tool captures`);
  }
});

test('selectionCount only accepts a positive integer count', () => {
  assert.equal(selectionCount({ count: 3 }), 3);
  assert.equal(selectionCount({ count: 0 }), 0);
  assert.equal(selectionCount(null), 0);
  assert.equal(selectionCount({ count: '2' }), 0);
  assert.equal(selectionCount({ count: true }), 0);
  assert.equal(selectionCount({ count: 1.5 }), 0);
  assert.equal(selectionCount({ count: -1 }), 0);
});

test('ids are unique and the output is deterministic', async () => {
  const ids = menuItems(buildContextMenu(READY)).map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'no duplicate item id');
  assert.deepEqual(buildContextMenu(READY), buildContextMenu({ ...READY }));
  // No clock, no randomness: the same input always renders the same menu.
  const source = await readModule('commands/context-menu.ts');
  assert.doesNotMatch(source, /Math\.random|Date\.now|new Date\(/);
});

test('arrow/Home/End navigation lands on enabled items only, wrapping at the ends', () => {
  const items = [
    { id: 'a', enabled: true },
    { id: 'b', enabled: false },
    { id: 'c', enabled: true },
    { id: 'd', enabled: false },
  ];
  assert.equal(nextEnabledIndex(items, -1, 1), 0, 'Down from nothing starts at the first');
  assert.equal(nextEnabledIndex(items, -1, -1), 2, 'Up from nothing starts at the last');
  assert.equal(nextEnabledIndex(items, 0, 1), 2, 'a disabled item is skipped');
  assert.equal(nextEnabledIndex(items, 2, 1), 0, 'Down wraps');
  assert.equal(nextEnabledIndex(items, 0, -1), 2, 'Up wraps');
  assert.equal(edgeEnabledIndex(items, 'first'), 0);
  assert.equal(edgeEnabledIndex(items, 'last'), 2);
  assert.equal(nextEnabledIndex([{ enabled: false }], -1, 1), -1, 'nothing enabled: no focus');
  assert.equal(nextEnabledIndex([], 0, 1), -1);
  assert.equal(nextEnabledIndex(items, 0, 0), -1);

  // The shipped menu's own order: with a selection and no tool the first Down
  // lands on repeat, and a menu with no selection still reaches every enabled row.
  const flat = menuItems(buildContextMenu({ ...READY, selection: null }));
  const first = nextEnabledIndex(flat, -1, 1);
  assert.equal(flat[first].id, 'repeat.last');
  const visited = new Set();
  let index = -1;
  for (let step = 0; step < flat.length; step += 1) {
    index = nextEnabledIndex(flat, index, 1);
    visited.add(flat[index].id);
  }
  assert.deepEqual(
    [...visited].sort(),
    flat.filter(item => item.enabled).map(item => item.id).sort(),
    'every enabled item is reachable, no disabled one is',
  );
});

test('placement opens down-right, flips near an edge and clamps inside the window', () => {
  const viewport = { width: 800, height: 600 };
  const size = { width: 208, height: 260 };
  assert.deepEqual(placeContextMenu({ anchor: { x: 100, y: 100 }, size, viewport }), { left: 100, top: 100 });
  // Right edge: flips to the left of the press.
  assert.deepEqual(placeContextMenu({ anchor: { x: 700, y: 100 }, size, viewport }), { left: 492, top: 100 });
  // Bottom edge: flips above the press.
  assert.deepEqual(placeContextMenu({ anchor: { x: 100, y: 500 }, size, viewport }), { left: 100, top: 240 });
  // Both edges at once.
  assert.deepEqual(placeContextMenu({ anchor: { x: 790, y: 590 }, size, viewport }), { left: 582, top: 330 });
  // A window smaller than the menu pins it to the margin instead of going off-screen.
  assert.deepEqual(
    placeContextMenu({ anchor: { x: 300, y: 300 }, size, viewport: { width: 200, height: 200 } }),
    { left: CONTEXT_MENU_MARGIN, top: CONTEXT_MENU_MARGIN },
  );
  // A missing viewport still yields a usable position, never NaN.
  assert.deepEqual(placeContextMenu({ anchor: { x: 10, y: 10 }, size }), { left: 8, top: 8 });
});

test('App mounts the overlay, dispatches through the shared funnel and closes on Escape', async () => {
  const app = await readAppSource();
  // The overlay is mounted by the rendered chrome (`shell/ShellChrome.tsx`).
  assert.ok(app.includes("import { ContextMenu } from '../components/ContextMenu.tsx';"));
  assert.match(app, /<ContextMenu\b/);
  // One dispatch path: the same `runCommand` the ribbon and command line use.
  assert.match(app, /if \(item\.command\) shell\.runCommand\(item\.command\);/);
  // `PROPERTIES` is not re-implemented in the menu: the intercept stays in the
  // one submit path (the local-selector table is imported once by App).
  const appModule = await readModule('App.tsx');
  const selectors = await readModule('commands/local-selectors.ts');
  assert.equal((appModule.match(/useLocalSelectors\(/g) ?? []).length, 1, 'the local selector is reused, not duplicated');
  assert.equal((selectors.match(/isPropertiesCommand\(/g) ?? []).length, 1, 'one selector rule, one table');
  // Repeat reads the command line's own history — there is no second history.
  // The detail→overlay conversion (partition rect, `repeat`, `canFit`) lives in
  // `defaults.ts` beside the menu model; the app only supplies the live facts.
  assert.match(app, /lastCommand: history\.at\(-1\) \?\? null/);
  assert.match(app, /cadContextMenuState\(detail, \{/);
  // The state is still the one hook from `defaults.mjs`.
  assert.match(app, /onContextMenu: detail => \{/);
  assert.match(app, /cadContextMenuRequest\(\{/);

  const component = await readModule('components/ContextMenu.tsx');
  assert.match(component, /role="menu"/);
  assert.match(component, /item\.checked === undefined \? 'menuitem' : 'menuitemcheckbox'/);
  assert.match(component, /context-menu__check/);
  assert.match(component, /role="separator"/);
  assert.match(component, /aria-disabled/);
  assert.match(component, /key === 'Escape'/);
  assert.match(component, /onDismiss\(\{ restoreFocus: true \}\)/);
  // Capture phase: the menu owns Escape, so the shell's tool cancel never fires
  // for the same press.
  assert.match(component, /addEventListener\('keydown', onKeyDown, true\)/);
  // A long menu scrolls inside itself; only a scroll elsewhere dismisses it.
  // Same press-through dismissal; only the handler's parameter annotation is new.
  assert.match(component, /const onScroll = \(event(?:: [\w.]+)?\) => \{ if \(!contains\(event\.target\)\) dismiss\(\);/);
  // No second window, no IPC of its own: this is an overlay in the same tree.
  assert.doesNotMatch(component, /WebviewWindow|createPortal/);
  assert.doesNotMatch(component, /@tauri-apps\/api/);
});

test('the right-click gesture module stays DOM-free, deterministic and free of product copy', async () => {
  const source = await readModule('cad/right-click-gesture.ts');
  const code = source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|SketchUp|2024)\b/i);
  assert.doesNotMatch(source, /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\binvoke\s*\(/);
  assert.doesNotMatch(source, /Math\.random|Date\.now|new Date\(/);
  assert.doesNotMatch(code, /\b(?:document|window)\b/, 'the guard model reads no DOM global');
  assert.doesNotMatch(code, /\b(?:setStatus|queueCadCommand|setContextMenu|runCommand)\b|\bshell\s*\./, 'no shell writes');
});

test('the shared overlay renders an icon only when the item carries one', async () => {
  const component = await readModule('components/ContextMenu.tsx');
  assert.ok(component.includes("import { Icon } from '../icons.tsx';"));
  assert.ok(
    component.includes(
      '<Icon name={item.icon} size={14} className="context-menu__icon" />',
    ),
    'icon rows use the shared glyph at menu size',
  );
  assert.ok(
    /\{item\.icon \? <Icon name=\{item\.icon\} size=\{14\} className="context-menu__icon" \/> : null\}/.test(component),
    'the icon is conditional, never an empty placeholder cell',
  );
  // The text label renders for every row, with or without an icon.
  assert.ok(component.includes('<span className="context-menu__label">{item.label ?? t(item.key)}</span>'));
  // Check cell, then optional icon, then label: existing row alignment is kept.
  const checkAt = component.indexOf('context-menu__check');
  const iconAt = component.indexOf('<Icon name={item.icon}');
  const labelAt = component.indexOf('context-menu__label');
  assert.ok(checkAt >= 0 && iconAt > checkAt && labelAt > iconAt);
  // Disabled/hover/focus wiring is untouched.
  assert.ok(component.includes('aria-disabled={disabled ? \'true\' : undefined}'));
  assert.ok(component.includes('className={[') && component.includes("disabled ? 'is-disabled' : ''"));
  assert.ok(component.includes("index === activeIndex ? 'is-active' : ''"));
  assert.equal(
    /[\u3400-\u9fff\uf900-\ufaff]/.test(component),
    false,
    'no hardcoded CJK in the shared menu',
  );
});

test('the overlay is a fixed, quiet surface in the existing chrome tokens', async () => {
  const css = await readCss();
  const rule = css.match(/\.context-menu\s*\{[^}]*\}/);
  assert.ok(rule, 'the .context-menu rule exists');
  assert.match(rule[0], /position:\s*fixed/);
  assert.match(rule[0], /background:\s*var\(--chrome-2\)/);
  assert.match(rule[0], /border-radius:\s*var\(--radius\)/);
  // Above the ribbon popover (20), below the modal popup layer (60).
  const z = Number(rule[0].match(/z-index:\s*(\d+)/)?.[1]);
  assert.ok(z > 20 && z < 60, `unexpected z-index ${z}`);
  // Disabled items read as disabled, never hidden.
  assert.match(css, /\.context-menu__item\[aria-disabled="true"\]/);
  // The optional icon gets a fixed, non-shrinking cell; the label still fills
  // the remaining width and ellipsizes, so text stays readable beside a glyph.
  const iconRule = css.match(/\.context-menu__icon\s*\{[^}]*\}/);
  assert.ok(iconRule, 'the .context-menu__icon rule exists');
  assert.match(iconRule[0], /flex:\s*0 0 14px/);
  assert.match(iconRule[0], /width:\s*14px/);
  assert.match(iconRule[0], /height:\s*14px/);
  const labelRule = css.match(/\.context-menu__label\s*\{[^}]*\}/);
  assert.ok(labelRule, 'the .context-menu__label rule exists');
  assert.match(labelRule[0], /flex:\s*1 1 auto/);
  assert.match(labelRule[0], /min-width:\s*0/);
  assert.match(labelRule[0], /text-overflow:\s*ellipsis/);
  // No backdrop: the overlay must not intercept presses meant for the CAD
  // partition, so nothing spans the viewport behind the menu.
  assert.doesNotMatch(css, /\.context-menu-backdrop/);
});
