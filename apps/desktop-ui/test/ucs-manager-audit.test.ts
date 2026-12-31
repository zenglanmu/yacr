// UCS Manager dialog hardening audit.
//
// Reads the dialog, the read-only Details dialog, the pure model (including
// its split sibling), and the stylesheet as text, and exercises the pure model
// builders. Pins:
//
//   * the real row/current/unnamed rules and the exact host lines
//     (`UCS SAVE`, `UCSMAN RESTORE`, `UCSMAN DELETE`, `UCS WORLD`, the six
//     orthographic `UCS 3POINT` presets, `UCSICON ON|OFF`) with local name
//     validation that never invents a rename command;
//   * distinct empty / no-document / loading / error / busy states, with
//     loading and no-document both disabling actions and the host refusal kept
//     verbatim;
//   * one busy close lock behind Escape, backdrop, Close and footer OK/Cancel,
//     plus title/aria/disabled wiring on every action and long-name ellipsis
//     with full-text titles;
//   * initial focus, focus restoration, Tab containment, IME guard and the
//     nested Details dialog owning Escape/Tab while open;
//   * catalog-key closure with no new keys, no CJK or product copy, no extra
//     I/O, no direct invoke and no status writes, and a fully scoped stylesheet
//     with >=22px touch targets, wrapping narrow-window layout and scrolling.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { isUcsArgument } from '../src/commands/argument-ucs-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_NAMED_MENU_IDS,
  UCS_NAMED_MENU_ORDER,
  UCS_ORTHO_DEPTH_PLACEHOLDER,
  UCS_ORTHO_MENU_IDS,
  UCS_ORTHO_MENU_ORDER,
  UCS_ORTHO_ROWS,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
  UCS_WORLD_PLANE,
  formatUcsVector,
  isUcsManagerDialogCommand,
  ucsCurrentNameKey,
  ucsDeleteCommand,
  ucsDetailsOf,
  ucsDialogRows,
  ucsIconCommand,
  ucsIconVisible,
  ucsIsUnnamed,
  ucsIsWorldName,
  ucsManagerRows,
  ucsNameErrorKey,
  ucsNamedContextMenu,
  ucsOrthoCurrentKey,
  ucsOrthoPlane,
  ucsOrthoRow,
  ucsOrthoSetCurrentCommand,
  ucsOrthographicContextMenu,
  ucsRestoreCommand,
  ucsRowIsCurrent,
  ucsSaveCommand,
  ucsSetCurrentCommand,
  ucsWorldCommand,
} from '../src/cad/ucs-manager.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/UcsManagerDialog.tsx',
  details: 'components/UcsDetailsDialog.tsx',
  model: 'cad/ucs-manager.ts',
  css: 'components/ucs-manager.css',
};

const named = {
  name: 'Wall',
  origin: [0, 0, 0],
  xAxis: [0.8660254, 0.5, 0],
  yAxis: [-0.5, 0.8660254, 0],
  zAxis: [0, 0, 1],
};
const worldUcs = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: true,
};
const unnamedUcs = {
  name: '*UNNAMED*',
  origin: [5, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: false,
};

function status(overrides = {}) {
  return {
    documentLabel: 'plan.dwg',
    loading: false,
    entityCount: 1,
    ucs: worldUcs,
    ucsNamed: [named],
    ...overrides,
  };
}

function planeOf(row) {
  return {
    name: row.key,
    origin: [...row.origin],
    xAxis: [...row.xAxis],
    yAxis: [...row.yAxis],
    zAxis: [...row.zAxis],
    iconVisible: true,
  };
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = stripComments(css);
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function buttonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<Button', textIndex);
  const end = source.indexOf('</Button>', textIndex);
  return source.slice(start, end);
}

function iconButtonSliceAt(source, textIndex) {
  const start = source.lastIndexOf('<IconButton', textIndex);
  const end = source.indexOf('/>', textIndex) + 2;
  return source.slice(start, end);
}

function functionSlice(source, name) {
  const start = source.indexOf(`function ${name}(`);
  assert.ok(start >= 0, `function ${name} exists`);
  const end = source.indexOf('\n  }', start);
  assert.ok(end > start, `function ${name} closes`);
  return source.slice(start, end);
}

const PLACEHOLDER = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
function placeholders(text) {
  return [...String(text).matchAll(PLACEHOLDER)].map(match => match[1]).sort();
}

test('rows, current row and unnamed current plane follow the host status', () => {
  assert.deepEqual(ucsManagerRows(status()), [named]);
  assert.deepEqual(ucsManagerRows(status({ ucsNamed: null })), []);
  assert.deepEqual(ucsManagerRows({}), []);
  assert.deepEqual(ucsManagerRows(null), []);
  assert.equal(UCS_WORLD_PLANE.name, 'World');
  assert.deepEqual([...UCS_WORLD_PLANE.origin], [0, 0, 0]);

  const worldRows = ucsDialogRows(status());
  assert.deepEqual(worldRows.map(row => row.name), ['World', 'Wall']);
  assert.deepEqual(worldRows.map(row => row.kind), ['world', 'named']);
  assert.equal(ucsRowIsCurrent(worldRows[0], 'World'), true);
  assert.equal(ucsRowIsCurrent(worldRows[1], 'World'), false);
  assert.equal(ucsRowIsCurrent(worldRows[1], ' wall '), true);

  const unnamedRows = ucsDialogRows(status({ ucs: unnamedUcs }));
  assert.deepEqual(unnamedRows.map(row => row.name), ['World', 'Wall', '*UNNAMED*']);
  assert.deepEqual(unnamedRows.map(row => row.kind), ['world', 'named', 'unnamed']);
  assert.deepEqual([...unnamedRows[2].origin], [5, 0, 0]);
  assert.equal(ucsRowIsCurrent(unnamedRows[2], '*UNNAMED*'), true);
  assert.equal(ucsRowIsCurrent(unnamedRows[0], '*UNNAMED*'), false);

  // An empty active name still renders the real unnamed plane under the host token.
  const emptyNameRows = ucsDialogRows(status({
    ucs: { ...worldUcs, name: '' },
    ucsNamed: [],
  }));
  assert.deepEqual(emptyNameRows.map(row => row.kind), ['world', 'unnamed']);
  assert.equal(emptyNameRows[1].name, '*UNNAMED*');

  assert.deepEqual(ucsDialogRows(null).map(row => row.kind), ['world']);
  assert.deepEqual(ucsDialogRows({}).map(row => row.kind), ['world']);
  assert.deepEqual(ucsDialogRows({ ucs: worldUcs }).map(row => row.kind), ['world']);
  // An empty named table still lists World (the empty-list notice is the
  // dialog's job), and an unnamed active plane is appended without fabricating
  // any saved row.
  assert.deepEqual(ucsDialogRows(status({ ucsNamed: [] })).map(row => row.kind), ['world']);
  assert.deepEqual(
    ucsDialogRows(status({ ucs: { ...worldUcs, name: '*UNNAMED*' }, ucsNamed: [] })).map(row => row.kind),
    ['world', 'unnamed'],
  );

  assert.equal(ucsIsWorldName('World'), true);
  assert.equal(ucsIsWorldName(' world '), true);
  assert.equal(ucsIsWorldName('Wall'), false);
  assert.equal(ucsIsUnnamed(''), true);
  assert.equal(ucsIsUnnamed('unnamed'), true);
  assert.equal(ucsIsUnnamed('*UNNAMED*'), true);
  assert.equal(ucsIsUnnamed('Wall'), false);
  assert.equal(ucsCurrentNameKey('World'), 'ucs_manager.world');
  assert.equal(ucsCurrentNameKey('*UNNAMED*'), 'ucs_manager.unnamed');
  assert.equal(ucsCurrentNameKey('Wall'), null);

  assert.equal(isUcsManagerDialogCommand('UCSMAN'), true);
  assert.equal(isUcsManagerDialogCommand(' ucsman '), true);
  assert.equal(isUcsManagerDialogCommand('UCSMAN RESTORE Wall'), false);
  assert.equal(isUcsManagerDialogCommand('UCS'), false);
});

test('name validation and exact host command lines are pinned', () => {
  assert.equal(ucsNameErrorKey(''), 'ucs_manager.error.required');
  assert.equal(ucsNameErrorKey('   '), 'ucs_manager.error.required');
  assert.equal(ucsNameErrorKey('a"b'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('a\nb'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('a\tb'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('a\u0000b'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('a\u007fb'), 'ucs_manager.error.invalid_name');
  assert.equal(ucsNameErrorKey('Wall Plane'), null);
  assert.equal(ucsNameErrorKey('  Wall  '), null);
  assert.equal(ucsNameErrorKey('墙体'), null);

  assert.equal(ucsSaveCommand('Wall Plane'), 'UCS SAVE Wall Plane');
  assert.equal(ucsSaveCommand('  Wall Plane  '), 'UCS SAVE Wall Plane');
  assert.equal(ucsRestoreCommand('Wall Plane'), 'UCSMAN RESTORE Wall Plane');
  assert.equal(ucsDeleteCommand('Wall Plane'), 'UCSMAN DELETE Wall Plane');
  for (const bad of ['', '  ', 'a"b', 'a\nb']) {
    assert.equal(ucsSaveCommand(bad), null, JSON.stringify(bad));
    assert.equal(ucsRestoreCommand(bad), null, JSON.stringify(bad));
    assert.equal(ucsDeleteCommand(bad), null, JSON.stringify(bad));
  }
  assert.equal(ucsWorldCommand(), 'UCS WORLD');

  // Saved rows restore/delete with their typed case; World uses UCS WORLD.
  assert.equal(ucsSetCurrentCommand('World'), 'UCS WORLD');
  assert.equal(ucsSetCurrentCommand(' wall '), 'UCSMAN RESTORE wall');
  assert.equal(ucsSetCurrentCommand('Wall Plane'), 'UCSMAN RESTORE Wall Plane');
  assert.equal(ucsSetCurrentCommand('*UNNAMED*'), null);
  assert.equal(ucsSetCurrentCommand(''), null);
  assert.equal(ucsSetCurrentCommand('a"b'), null);

  for (const line of [
    'UCS SAVE Wall Plane',
    'UCSMAN RESTORE Wall Plane',
    'UCSMAN DELETE Wall Plane',
    'UCS WORLD',
  ]) {
    const split = splitCommandText(line);
    assert.equal(commandTextForHost(split, line), line, line);
  }

  // Details fields are the real plane basis; a missing/NaN vector is an em dash.
  assert.deepEqual(ucsDetailsOf(named), {
    name: 'Wall',
    nameKey: null,
    origin: '0.000000, 0.000000, 0.000000',
    xAxis: '0.866025, 0.500000, 0.000000',
    yAxis: '-0.500000, 0.866025, 0.000000',
    zAxis: '0.000000, 0.000000, 1.000000',
    relativeToKey: 'ucs_manager.world',
  });
  assert.equal(ucsDetailsOf(UCS_WORLD_PLANE).nameKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf(unnamedUcs).nameKey, 'ucs_manager.unnamed');
  assert.equal(ucsDetailsOf(unnamedUcs).relativeToKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf(null), null);
  assert.equal(ucsDetailsOf(undefined), null);
  assert.equal(formatUcsVector([0, 0.5, -0]), '0.000000, 0.500000, 0.000000');
  assert.equal(formatUcsVector(null), '—');
  assert.equal(formatUcsVector(undefined), '—');
  assert.equal(formatUcsVector([0, 0]), '—');
  assert.equal(formatUcsVector([0, Number.NaN, 1]), '—');

  const parsed = splitCommandText(ucsSaveCommand('Wall Plane'));
  assert.equal(parsed.name, 'UCS');
  assert.equal(isUcsArgument(parsed.argument), true);
});

test('orthographic presets, icon switch and context menus use the real host lines', () => {
  const presets = {
    top: 'UCS WORLD',
    bottom: 'UCS 3POINT 0 0 0 -1 0 0 0 1 0',
    front: 'UCS 3POINT 0 0 0 1 0 0 0 0 1',
    back: 'UCS 3POINT 0 0 0 -1 0 0 0 0 1',
    left: 'UCS 3POINT 0 0 0 0 -1 0 0 0 1',
    right: 'UCS 3POINT 0 0 0 0 1 0 0 0 1',
  };
  assert.deepEqual([...UCS_ORTHO_ROWS.map(row => row.key)], [
    'top', 'bottom', 'front', 'back', 'left', 'right',
  ]);
  for (const row of UCS_ORTHO_ROWS) {
    assert.equal(row.command, presets[row.key], row.key);
    assert.equal(row.depth, UCS_ORTHO_DEPTH_PLACEHOLDER, row.key);
    assert.equal(ucsOrthoSetCurrentCommand(row.key), presets[row.key], row.key);
    assert.deepEqual(ucsOrthoRow(row.key), row, row.key);
    const split = splitCommandText(row.command);
    assert.equal(split.name, 'UCS', row.key);
    assert.equal(isUcsArgument(split.argument), true, row.key);
    assert.equal(commandTextForHost(split, row.command), row.command, row.key);
  }
  assert.equal(ucsOrthoRow('nope'), null);
  assert.equal(ucsOrthoRow(''), null);
  assert.equal(ucsOrthoRow(null), null);
  assert.equal(ucsOrthoSetCurrentCommand('nope'), null);
  assert.equal(ucsOrthoSetCurrentCommand(''), null);
  assert.deepEqual(ucsOrthoPlane(UCS_ORTHO_ROWS[2]), {
    name: 'front',
    origin: [0, 0, 0],
    xAxis: [1, 0, 0],
    yAxis: [0, 0, 1],
    zAxis: [0, -1, 0],
  });

  assert.equal(ucsOrthoCurrentKey(status()), 'top');
  for (const row of UCS_ORTHO_ROWS) {
    assert.equal(ucsOrthoCurrentKey(status({ ucs: planeOf(row) })), row.key, row.key);
  }
  assert.equal(ucsOrthoCurrentKey(status({ ucs: { ...worldUcs, origin: [0, 0, 5] } })), null);
  assert.equal(ucsOrthoCurrentKey(status({ ucs: named })), null);
  assert.equal(ucsOrthoCurrentKey(null), null);
  assert.equal(ucsOrthoCurrentKey({}), null);
  assert.equal(ucsOrthoCurrentKey({ documentLabel: 'x.dwg' }), null);

  assert.equal(ucsIconVisible(status()), true);
  assert.equal(ucsIconVisible(status({ ucs: unnamedUcs })), false);
  assert.equal(ucsIconVisible({}), null);
  assert.equal(ucsIconVisible(null), null);
  assert.equal(ucsIconVisible({ ucs: { ...worldUcs, iconVisible: 'yes' } }), null);
  assert.equal(ucsIconCommand(true), 'UCSICON ON');
  assert.equal(ucsIconCommand(false), 'UCSICON OFF');

  assert.deepEqual([...UCS_TABS.map(tab => tab.id)], ['named', 'orthographic', 'settings']);
  assert.deepEqual([...UCS_NAMED_MENU_ORDER], [
    UCS_NAMED_MENU_IDS.setCurrent, UCS_NAMED_MENU_IDS.rename, UCS_NAMED_MENU_IDS.delete,
  ]);
  assert.deepEqual([...UCS_ORTHO_MENU_ORDER], [UCS_ORTHO_MENU_IDS.reset, UCS_ORTHO_MENU_IDS.depth]);
  assert.deepEqual([...UCS_ICON_SETTINGS_ROWS.map(row => row.wired)], [true, false, false, false]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.wired)], [false, false]);

  const itemsOf = model => Object.fromEntries(
    model.sections.flatMap(section => section.items).map(item => [item.id, item]),
  );
  const namedMenu = itemsOf(ucsNamedContextMenu({ rowName: 'Wall', rowKind: 'named', ready: true }));
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.setCurrent].enabled, true);
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.setCurrent].command, 'UCSMAN RESTORE Wall');
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.rename].enabled, false);
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.rename].command, null);
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.rename].pendingKey, 'ucs_manager.pending.rename');
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.delete].enabled, true);
  assert.equal(namedMenu[UCS_NAMED_MENU_IDS.delete].command, 'UCSMAN DELETE Wall');

  const worldMenu = itemsOf(ucsNamedContextMenu({ rowName: 'World', rowKind: 'world', ready: true }));
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.setCurrent].command, 'UCS WORLD');
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.delete].enabled, false);
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.delete].pendingKey, 'ucs_manager.pending.world_protected');
  const unnamedMenu = itemsOf(ucsNamedContextMenu({ rowName: '*UNNAMED*', rowKind: 'unnamed', ready: true }));
  for (const id of UCS_NAMED_MENU_ORDER) {
    assert.equal(unnamedMenu[id].enabled, false, id);
    assert.equal(unnamedMenu[id].command, null, id);
    assert.equal(unnamedMenu[id].pendingKey, 'ucs_manager.pending.unnamed_current', id);
  }
  for (const context of [
    { rowName: 'Wall', rowKind: 'named', ready: false },
    { rowName: 'Wall', rowKind: 'named', ready: true, busy: true },
    { rowName: '', rowKind: 'named', ready: true },
  ]) {
    const menu = itemsOf(ucsNamedContextMenu(context));
    for (const id of UCS_NAMED_MENU_ORDER) {
      assert.equal(menu[id].enabled, false, `${id} ${JSON.stringify(context)}`);
      assert.equal(menu[id].command, null, `${id} ${JSON.stringify(context)}`);
    }
  }
  const orthoMenu = itemsOf(ucsOrthographicContextMenu());
  for (const id of UCS_ORTHO_MENU_ORDER) {
    assert.equal(orthoMenu[id].enabled, false, id);
    assert.equal(orthoMenu[id].command, null, id);
    assert.equal(orthoMenu[id].pendingKey, 'ucs_manager.pending.ortho_menu', id);
  }
});

test('empty, loading, error and busy states stay distinct and validation is wired', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes('const shellBusy = busy || shell.pending;'));
  assert.ok(dialog.includes('const disabled = shellBusy || !hasDocument;'));
  assert.ok(dialog.includes("const busyTitle = busy ? t('linux.busy') : undefined;"));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'ucs_manager.no_document')"));
  assert.equal(
    (dialog.match(/t\(loading \? 'field\.loading' : 'ucs_manager\.no_document'\)/g) ?? []).length,
    4,
    'the disabled title and all three tab notices distinguish loading from no document',
  );
  assert.ok(dialog.includes('id="ucs-named-notice"'));
  assert.ok(dialog.includes('id="ucs-ortho-notice"'));
  assert.ok(dialog.includes('id="ucs-settings-notice"'));
  assert.equal((dialog.match(/role="status"/g) ?? []).length, 3);
  assert.ok(dialog.includes('!hasSavedRow'));
  assert.ok(dialog.includes('className="ucs-manager__empty"'));
  assert.ok(dialog.includes("t('ucs_manager.empty')"));
  assert.ok(dialog.includes('id="ucs-manager-error"'));
  assert.ok(dialog.includes('<p id="ucs-manager-error" className="ucs-manager__error" role="alert">{error}</p>'));
  assert.ok(dialog.includes('aria-busy={shellBusy || undefined}'));
  assert.ok(dialog.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(dialog.includes("const noticeId = tab === 'named'"));
  assert.ok(dialog.includes(": 'ucs-settings-notice';"));
  assert.ok(dialog.includes("error !== null ? 'ucs-manager-error' : null"));

  const run = functionSlice(dialog, 'run');
  assert.ok(run.includes('if (line === null)'));
  assert.ok(run.includes("setError(t('ucs_manager.error.invalid_name'));"));
  assert.ok(run.includes('if (shellBusy) return false;'));
  assert.ok(run.includes('setBusy(true);'));
  assert.ok(run.includes('setError(null);'));
  assert.ok(run.includes('await shell.submitCommand(line);'));
  assert.ok(run.includes('setError(t(\'ucs_manager.error.failed\', { reason: reasonText(reason) }));'));
  assert.ok(run.includes('setBusy(false);'));
  assert.ok(run.indexOf('if (shellBusy) return false;') < run.indexOf('await shell.submitCommand(line);'));
  assert.ok(run.indexOf('await shell.submitCommand(line);') < run.indexOf('setBusy(false);'));

  const save = functionSlice(dialog, 'saveCurrent');
  assert.ok(save.includes('event.preventDefault();'));
  assert.ok(save.includes('if (disabled) return;'));
  assert.ok(save.includes('ucsNameErrorKey(saveName)'));
  assert.ok(save.includes('setError(t(errorKey));'));
  assert.ok(save.includes('ucsSaveCommand(name)'));
  assert.ok(save.includes("setSaveName('')"));
  assert.ok(dialog.includes('aria-invalid={(saveName.length > 0 && ucsNameErrorKey(saveName) !== null) || undefined}'));

  const deleteSelected = functionSlice(dialog, 'deleteSelected');
  assert.ok(deleteSelected.includes('if (confirmDelete === null || shellBusy) return;'));
  assert.ok(deleteSelected.includes('ucsDeleteCommand(target)'));
  const requestDelete = functionSlice(dialog, 'requestDelete');
  assert.ok(requestDelete.includes("row.kind !== 'named' || disabled"));
  assert.ok(requestDelete.includes('setConfirmDelete(row.name);'));
  assert.ok(requestDelete.includes('setError(null);'));

  // Stale host messages clear when the draft, row, preset or tab changes.
  assert.ok(dialog.includes('setSaveName(event.target.value); setError(null);'));
  assert.ok(dialog.includes('onClick={() => { setSelected(row.name); setError(null); }}'));
  assert.ok(dialog.includes('onClick={() => { setOrthoSelected(row.key); setError(null); }}'));
  assert.ok(functionSlice(dialog, 'selectTab').includes('setError(null);'));
  assert.ok(dialog.includes('setConfirmDelete(null);'));
  assert.ok(dialog.includes('pendingRef.current = pendingName;'));
  assert.ok(dialog.includes('if (pendingRow) {'));

  // Guarded interactions while busy: menus, details and the icon switch do not
  // open or submit behind a pending command.
  for (const [name, needle] of [
    ['openNamedMenu', 'if (disabled) return;'],
    ['openOrthoMenu', 'if (disabled) return;'],
    ['openMenuFromKeyboard', 'if (disabled) return;'],
    ['runMenu', 'if (shellBusy) return;'],
    ['openDetails', 'if (row === null || !hasDocument || shellBusy) return;'],
    ['openOrthoDetails', 'if (row === null || !hasDocument || shellBusy) return;'],
  ]) {
    assert.ok(functionSlice(dialog, name).includes(needle), `${name} guards busy/no-document`);
  }
  assert.ok(dialog.includes('busy: shellBusy,'));
  const orthoSetCurrent = functionSlice(dialog, 'setCurrentOrtho');
  assert.ok(orthoSetCurrent.includes('if (line === null || disabled || orthoIsCurrent) return;'));
  const iconSet = functionSlice(dialog, 'setIconVisible');
  assert.ok(iconSet.includes('if (disabled || iconVisible === null) return;'));
  assert.ok(iconSet.includes('ucsIconCommand(visible)'));
});

test('busy close lock, titles, aria and button state are wired without a second close path', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const requestStart = dialog.indexOf('const requestClose = useCallback(');
  assert.ok(requestStart >= 0);
  const requestSlice = dialog.slice(requestStart, dialog.indexOf('}, [busy, onClose]);', requestStart));
  assert.ok(requestSlice.includes('if (busy) return;'));
  assert.ok(requestSlice.includes('onClose();'));
  assert.ok(dialog.includes('}, [busy, onClose]);'));

  // Escape, backdrop, header Close and footer OK/Cancel all share requestClose.
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.equal(dialog.includes('onClose();\n        return;'), false, 'Escape does not call onClose directly');
  const escapeAt = dialog.indexOf("if (event.key === 'Escape')");
  assert.ok(escapeAt >= 0);
  const escapeSlice = dialog.slice(escapeAt, dialog.indexOf("if (event.key !== 'Tab') return;", escapeAt));
  assert.ok(escapeSlice.includes('event.preventDefault();'));
  assert.ok(escapeSlice.includes('event.stopPropagation();'));
  assert.ok(escapeSlice.includes('requestClose();'));
  assert.ok(dialog.includes('}, [details, menu, requestClose]);'));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  const closeSlice = iconButtonSliceAt(dialog, closeIndex);
  assert.ok(closeSlice.includes("label={t('dialog.options.close')}"));
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));

  const okIndex = dialog.indexOf("t('dialog.options.ok')");
  const okSlice = buttonSliceAt(dialog, okIndex);
  assert.ok(okSlice.includes('disabled={busy}'));
  assert.ok(okSlice.includes('title={busyTitle}'));
  assert.ok(okSlice.includes('onClick={requestClose}'));
  const cancelIndex = dialog.lastIndexOf("t('dialog.options.cancel')");
  const cancelSlice = buttonSliceAt(dialog, cancelIndex);
  assert.ok(cancelSlice.includes('disabled={busy}'));
  assert.ok(cancelSlice.includes('title={busyTitle}'));
  assert.ok(cancelSlice.includes('onClick={requestClose}'));

  const helpIndex = dialog.indexOf("t('dialog.options.help')");
  const helpSlice = buttonSliceAt(dialog, helpIndex);
  assert.ok(helpSlice.includes('disabled'));
  assert.ok(helpSlice.includes('data-pending="true"'));
  assert.ok(helpSlice.includes("title={t('dialog.options.help_pending')}"));
  assert.ok(helpSlice.includes('aria-describedby="ucs-help-pending"'));

  // Root advertises the modal, busy state and described messages.
  const rootStart = dialog.indexOf('className="ucs-manager"');
  const rootSlice = dialog.slice(
    dialog.lastIndexOf('<div', rootStart),
    dialog.indexOf('data-testid="ucs-manager"', rootStart),
  );
  assert.ok(rootSlice.includes('role="dialog"'));
  assert.ok(rootSlice.includes('aria-modal="true"'));
  assert.ok(rootSlice.includes('aria-labelledby="ucs-manager-heading"'));
  assert.ok(rootSlice.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(rootSlice.includes('aria-busy={shellBusy || undefined}'));
  assert.ok(rootSlice.includes('tabIndex={-1}'));

  // Named actions: titles carry busy/unnamed/World reasons and never lose the
  // disabled rule.
  const saveIndex = dialog.indexOf("t('ucs_manager.save')");
  const saveSlice = buttonSliceAt(dialog, saveIndex);
  assert.ok(saveSlice.includes('type="submit"'));
  assert.ok(saveSlice.includes('disabled={disabled}'));
  assert.ok(saveSlice.includes('title={disabledTitle}'));

  const setCurrentIndex = dialog.indexOf("t('ucs_manager.set_current')");
  const setCurrentSlice = buttonSliceAt(dialog, setCurrentIndex);
  assert.ok(setCurrentSlice.includes('disabled={disabled || selectedRow === null || selectedRow.kind === \'unnamed\'}'));
  assert.ok(setCurrentSlice.includes('title={shellBusy'));
  assert.ok(setCurrentSlice.includes("t('ucs_manager.pending.unnamed_current')"));
  assert.ok(setCurrentSlice.includes('onClick={() => { void setCurrentSelected(); }}'));

  const orthoCurrentIndex = dialog.indexOf('data-ortho-set-current="true"');
  const orthoCurrentSlice = buttonSliceAt(dialog, orthoCurrentIndex);
  assert.ok(orthoCurrentSlice.includes('disabled={disabled || orthoSelectedKey === null || orthoIsCurrent}'));
  assert.ok(orthoCurrentSlice.includes('title={shellBusy'));
  assert.ok(orthoCurrentSlice.includes("t('ucs_manager.ortho_already_current')"));
  assert.ok(orthoCurrentSlice.includes('onClick={() => { void setCurrentOrtho(); }}'));

  const detailsIndex = dialog.indexOf('onClick={() => openDetails(selectedRow)}');
  const detailsSlice = buttonSliceAt(dialog, detailsIndex);
  assert.ok(detailsSlice.includes('disabled={disabled || selectedRow === null}'));
  assert.ok(detailsSlice.includes('title={disabledTitle}'));
  const orthoDetailsIndex = dialog.indexOf('onClick={openOrthoDetails}');
  const orthoDetailsSlice = buttonSliceAt(dialog, orthoDetailsIndex);
  assert.ok(orthoDetailsSlice.includes('disabled={disabled || orthoSelectedRow === null}'));
  assert.ok(orthoDetailsSlice.includes('title={disabledTitle}'));
  assert.ok(orthoDetailsSlice.includes('data-ortho-details="true"'));

  const deleteIndex = dialog.indexOf('onClick={() => requestDelete(selectedRow)}');
  const deleteSlice = buttonSliceAt(dialog, deleteIndex);
  assert.ok(deleteSlice.includes('disabled={disabled || selectedRow === null || selectedRow.kind !== \'named\'}'));
  assert.ok(deleteSlice.includes('title={shellBusy'));
  assert.ok(deleteSlice.includes("t('ucs_manager.pending.world_protected')"));
  assert.ok(deleteSlice.includes("t('ucs_manager.pending.unnamed_current')"));

  const confirmDeleteIndex = dialog.indexOf('onClick={() => { void deleteSelected(); }}');
  const confirmDeleteSlice = buttonSliceAt(dialog, confirmDeleteIndex);
  assert.ok(confirmDeleteSlice.includes('disabled={disabled}'));
  assert.ok(confirmDeleteSlice.includes('title={disabledTitle}'));
  const confirmCancelIndex = dialog.indexOf('onClick={() => setConfirmDelete(null)}');
  const confirmCancelSlice = buttonSliceAt(dialog, confirmCancelIndex);
  assert.ok(confirmCancelSlice.includes('disabled={disabled}'));
  assert.ok(confirmCancelSlice.includes('title={disabledTitle}'));

  // Rows and orthographic presets expose full-name titles and busy reasons.
  assert.ok(dialog.includes('title={shellBusy ? t(\'linux.busy\') : undefined}'));
  assert.ok(dialog.includes('title={rowLabel(row)}'));
  assert.ok(dialog.includes('title={shellBusy ? t(\'linux.busy\') : t(row.labelKey)}'));
  assert.ok(dialog.includes('title={t(row.labelKey)}'));
  assert.ok(dialog.includes('className="ucs-manager__ortho-label"'));
  assert.ok(dialog.includes('title={shellBusy'));
  assert.ok(dialog.includes('title={shellBusy || !hasDocument'));
  assert.ok(dialog.includes("t('ucs_manager.settings.icon_unreadable')"));
  assert.ok(dialog.includes("t('ucs_manager.settings.icon_note')"));
  assert.ok(dialog.includes('checked={iconVisible === true}'));
  assert.ok(dialog.includes('disabled={disabled || iconVisible === null}'));
  assert.ok(dialog.includes('disabled={disabled || orthoSelectedKey === null || orthoIsCurrent}'));

  // No literal command line is submitted: every line comes from the model, and
  // no rename command is fabricated.
  assert.equal(/submitCommand\(\s*['"`]UCS/.test(dialog), false);
  assert.equal(/submitCommand\(\s*['"`]UCSICON/.test(dialog), false);
  assert.equal(/UCS RENAME|UCSMAN RENAME/.test(dialog), false);
  assert.equal((stripComments(dialog).match(/shell\.submitCommand\(line\)/g) ?? []).length, 1);
});

test('focus, Tab containment, Escape ownership and nested Details stay owned', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const details = await readModule(COMPONENTS.details);

  for (const selector of [
    "'button:not([disabled])'",
    "'[href]'",
    "'input:not([disabled])'",
    "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(dialog.includes(selector), `focusable ${selector}`);
  }
  assert.ok(dialog.includes('firstTabRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('document.contains(restore)'));
  assert.ok(dialog.includes('restore.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(dialog.includes('if (details !== null || menu !== null) return;'));
  assert.ok(dialog.includes('window.addEventListener(\'keydown\', onKeyDown);'));
  assert.ok(dialog.includes('window.removeEventListener(\'keydown\', onKeyDown);'));
  assert.ok(dialog.includes('event.shiftKey && (!inside || activeElement === first)'));
  assert.ok(dialog.includes('!event.shiftKey && (!inside || activeElement === last)'));
  assert.ok(dialog.includes('node.focus();'));
  assert.ok(dialog.includes('event.preventDefault();'));

  // Tab keyboard roving and ids.
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(dialog.includes('role="tabpanel"'));
  assert.ok(dialog.includes('aria-selected={tab === item.id}'));
  assert.ok(dialog.includes('aria-controls={`ucs-panel-${item.id}`}'));
  assert.ok(dialog.includes('id={`ucs-tab-${item.id}`}'));
  assert.ok(dialog.includes('id="ucs-panel-named"'));
  assert.ok(dialog.includes('id="ucs-panel-orthographic"'));
  assert.ok(dialog.includes('id="ucs-panel-settings"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-tab-named"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-tab-orthographic"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-tab-settings"'));
  for (const key of ['ArrowLeft', 'ArrowRight', 'Home', 'End']) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  assert.ok(dialog.includes('document.getElementById(`ucs-tab-${target.id}`)?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('aria-label={t(\'ucs_manager.tabs_label\')}'));
  assert.ok(dialog.includes('role="list"'));
  assert.ok(dialog.includes('aria-label={t(\'ucs_manager.names_list\')}'));
  assert.ok(dialog.includes('aria-label={t(\'ucs_manager.tab.orthographic\')}'));
  assert.ok(dialog.includes('aria-pressed={row.name === selected}'));
  assert.ok(dialog.includes('aria-pressed={chosen}'));
  assert.ok(dialog.includes('aria-current={current ? \'true\' : undefined}'));
  assert.ok(dialog.includes('data-ucs-name={row.name}'));
  assert.ok(dialog.includes('data-ucs-kind={row.kind}'));
  assert.ok(dialog.includes('data-ucs-ortho={row.key}'));
  assert.ok(dialog.includes('data-ortho-current={current ? \'true\' : undefined}'));

  // Context menu keyboard entry and focus restoration.
  assert.ok(dialog.includes('onContextMenu={event => openNamedMenu(event, row)}'));
  assert.ok(dialog.includes('onContextMenu={openOrthoMenu}'));
  assert.ok(dialog.includes("event.key !== 'ContextMenu' && !(event.shiftKey && event.key === 'F10')"));
  assert.ok(dialog.includes('trigger.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('onDismiss={options => closeMenu(options.restoreFocus === true)}'));
  assert.ok(dialog.includes('onRun={runMenu}'));
  assert.ok(dialog.includes('rememberMenuTrigger(event.currentTarget);'));

  // Details dialog: read-only, own focus/Escape/Tab, note described.
  assert.ok(details.includes('createPortal('));
  assert.ok(details.includes('role="dialog"'));
  assert.ok(details.includes('aria-modal="true"'));
  assert.ok(details.includes('aria-labelledby="ucs-details-heading"'));
  assert.ok(details.includes('aria-describedby="ucs-details-note"'));
  assert.ok(details.includes('id="ucs-details-note"'));
  assert.ok(details.includes('ucsDetailsOf(plane)'));
  assert.ok(details.includes('closeRef.current?.focus({ preventScroll: true });'));
  assert.ok(details.includes('restore.focus({ preventScroll: true });'));
  assert.ok(details.includes('event.stopImmediatePropagation()'));
  assert.ok(details.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(details.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(details.includes('event.key !== \'Tab\' || !node'));
  assert.ok(details.includes("noteKey = 'ucs_manager.details_relative_note'"));
  assert.ok(details.includes('t(details.relativeToKey)'));
  assert.equal(details.includes('submitCommand'), false, 'details dialog never edits state');
});

test('long names ellipsize with full-text titles and labels use real controls', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const details = await readModule(COMPONENTS.details);
  const css = await readModule(COMPONENTS.css);

  // Long names keep the full text in title attributes.
  assert.ok(dialog.includes('title={rowLabel(row)}'));
  assert.ok(dialog.includes('title={planeName}'));
  assert.ok(dialog.includes('title={currentLine}'));
  assert.ok(dialog.includes('title={origin}'));
  assert.ok(dialog.includes('title={xAxis}'));
  assert.ok(dialog.includes('title={yAxis}'));
  assert.ok(dialog.includes('title={zAxis}'));
  assert.ok(dialog.includes("<PlaneDetails label={t('ucs_manager.current_section')} plane={active} />"));
  assert.ok(dialog.includes("<PlaneDetails label={t('ucs_manager.selected_section')} plane={selectedRow} />"));
  assert.ok(dialog.includes("label={t('ucs_manager.ortho_preset_section')}"));
  assert.ok(dialog.includes('ucsOrthoPlane(orthoSelectedRow)'));

  // Labels and section names.
  assert.ok(dialog.includes('aria-labelledby="ucs-manager-heading"'));
  assert.ok(dialog.includes('<h2 id="ucs-manager-heading">'));
  assert.ok(dialog.includes('aria-labelledby="ucs-settings-icon-heading"'));
  assert.ok(dialog.includes('id="ucs-settings-icon-heading"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-settings-ucs-heading"'));
  assert.ok(dialog.includes('id="ucs-settings-ucs-heading"'));
  assert.ok(dialog.includes('id="ucs-ortho-pending"'));
  assert.ok(dialog.includes('aria-describedby="ucs-ortho-pending"'));
  assert.ok(dialog.includes('id="ucs-settings-pending"'));
  assert.ok(dialog.includes('id="ucs-settings-icon-note"'));
  assert.ok(dialog.includes('htmlFor={`ucs-setting-${row.key}`}'));
  assert.ok(dialog.includes('id={`ucs-setting-${row.key}`}'));
  assert.ok(dialog.includes('data-settings-key={row.key}'));
  assert.ok(dialog.includes('data-settings-live="true"'));
  assert.ok(dialog.includes('id="ucs-manager-name"'));
  assert.ok(dialog.includes('<label className="ucs-manager__save-field">'));
  assert.ok(details.includes('title={t(\'ucs_manager.details_title\')}'));
  assert.ok(details.includes("t('ucs_manager.name')"));
  assert.ok(details.includes("t('ucs_manager.origin')"));
  assert.ok(details.includes("t('ucs_manager.x_axis')"));
  assert.ok(details.includes("t('ucs_manager.y_axis')"));
  assert.ok(details.includes("t('ucs_manager.z_axis')"));
  assert.ok(details.includes("t('ucs_manager.relative_to')"));

  // CSS ellipsis declarations.
  for (const [selector, declarations] of [
    ['.ucs-manager__row-name', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-manager__plane-name', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-manager__current-line', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-manager__ortho-label', {
      'flex': '1 1 auto',
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-manager__head h2', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-details__head h2', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
    ['.ucs-details__fields dd', {
      'min-width': '0',
      overflow: 'hidden',
      'text-overflow': 'ellipsis',
      'white-space': 'nowrap',
    }],
  ]) {
    const found = declarationsFor(css, selector);
    for (const [property, value] of Object.entries(declarations)) {
      assert.equal(found[property], value, `${selector} ${property}`);
    }
  }
  assert.equal(declarationsFor(css, '.ucs-manager__confirm span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.ucs-manager__setting > span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.ucs-manager__notice')['overflow-wrap'], 'anywhere');
  // Details values ellipsize (r42 details hardening); the full value stays in
  // each row's title, so there is no wrap rule fighting the ellipsis.
  assert.equal(declarationsFor(css, '.ucs-details__fields dd')['overflow-wrap'], undefined);
  assert.equal(declarationsFor(css, '.ucs-details__note')['overflow-wrap'], 'anywhere');
  for (const needle of [
    '<dd title={nameText}>{nameText}</dd>',
    '<dd title={details.origin}>{details.origin}</dd>',
    '<dd title={details.xAxis}>{details.xAxis}</dd>',
    '<dd title={details.yAxis}>{details.yAxis}</dd>',
    '<dd title={details.zAxis}>{details.zAxis}</dd>',
    '<dd title={relativeTo}>{relativeTo}</dd>',
  ]) {
    assert.ok(details.includes(needle), `full value title ${needle}`);
  }
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const details = await readModule(COMPONENTS.details);
  const model = await readModule(COMPONENTS.model);
  const css = await readModule(COMPONENTS.css);

  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.details, details],
    [COMPONENTS.model, model],
    [COMPONENTS.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.details, details],
    [COMPONENTS.model, model],
  ]) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status write command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);

  // Every static catalog key referenced by the sources (plus option labels)
  // exists in both catalogs with the same placeholders; no key is invented.
  const keys = new Set();
  for (const source of [dialog, details, model]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      const key = match[1];
      if (key.startsWith('ucs_manager.') || key === 'field.loading'
        || key === 'linux.busy' || key.startsWith('dialog.options.')) keys.add(key);
    }
  }
  for (const tab of UCS_TABS) keys.add(tab.labelKey);
  for (const row of [...UCS_ICON_SETTINGS_ROWS, ...UCS_SETTINGS_ROWS]) keys.add(row.labelKey);
  for (const row of UCS_ORTHO_ROWS) keys.add(row.labelKey);
  assert.ok(keys.size > 50, 'the sources really reference the UCS catalog rows');

  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // No new UCS catalog key was introduced: every shipped `ucs_manager.*` row is
  // referenced by these sources except the two legacy alias rows.
  const legacy = new Set(['ucs_manager.named', 'ucs_manager.restore']);
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('ucs_manager.')) continue;
      assert.ok(keys.has(key) || legacy.has(key), `shipped key ${key} is known`);
    }
  }
  // Exit hint rows are unchanged.
  for (const key of ['draw.kind.ucsman.hint', 'draw.kind.ucs.hint']) {
    assert.equal(typeof en[key], 'string', key);
    assert.equal(typeof zh[key], 'string', key);
  }
});

test('stylesheet stays scoped, scrolls on narrow windows and keeps >=22px touch targets', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);
  assert.ok(dialog.includes("import './ucs-manager.css'"));
  assert.ok(dialog.includes('className="ucs-manager__backdrop"'));
  assert.ok(dialog.includes('className="ucs-manager"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.ucs-manager') || selector.startsWith('.ucs-details'),
      `scoped selector ${selector}`,
    );
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');

  // Viewport-bounded cards; bodies own scrolling.
  const backdrop = declarationsFor(css, '.ucs-manager__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.ucs-manager');
  assert.equal(card.width, 'min(660px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-width'], '0');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.ucs-manager__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const layout = declarationsFor(css, '.ucs-manager__layout');
  assert.equal(layout['min-width'], '0');
  // The desktop rule is the two-column grid; the media rule below overrides
  // only the columns, so pin the base rule text directly.
  assert.match(
    css,
    /\.ucs-manager__layout \{\s*display: grid;\s*grid-template-columns: minmax\(0, 1\.25fr\) minmax\(0, 1fr\);\s*gap: 10px;\s*min-width: 0;\s*min-height: 0;\s*\}/,
  );
  const tabs = declarationsFor(css, '.ucs-manager__tabs');
  assert.equal(tabs['flex-wrap'], 'wrap');
  assert.equal(tabs['min-width'], '0');
  const footer = declarationsFor(css, '.ucs-manager__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.equal(footer['min-width'], '0');
  const save = declarationsFor(css, '.ucs-manager__save');
  assert.equal(save['flex-wrap'], 'wrap');
  assert.equal(save['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__panels')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__panel')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__group')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__setting')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__ortho')['table-layout'], 'fixed');
  assert.equal(declarationsFor(css, '.ucs-manager__ortho-name')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__field select').width, '100%');
  assert.equal(declarationsFor(css, '.ucs-manager__field select')['min-width'], '0');
  assert.equal(declarationsFor(css, '.ucs-manager__save-field input').width, '100%');

  // Narrow windows stack the two columns instead of squeezing them.
  assert.match(
    css,
    /@media \(max-width: 620px\) \{\s*\.ucs-manager__layout \{ grid-template-columns: minmax\(0, 1fr\); \}\s*\}/,
  );

  // Details dialog also bounds and scrolls itself.
  const detailCard = declarationsFor(css, '.ucs-details');
  assert.equal(detailCard.width, 'min(380px, calc(100vw - 32px))');
  assert.equal(detailCard['max-height'], 'calc(100dvh - 32px)');
  assert.equal(detailCard['min-width'], '0');
  assert.equal(detailCard.overflow, 'hidden');
  const detailBody = declarationsFor(css, '.ucs-details__body');
  assert.equal(detailBody['min-width'], '0');
  assert.equal(detailBody['overflow-y'], 'auto');
  assert.equal(detailBody['overflow-x'], 'hidden');
  assert.equal(detailBody['overscroll-behavior'], 'contain');
  const detailFooter = declarationsFor(css, '.ucs-details__footer');
  assert.equal(detailFooter['flex-wrap'], 'wrap');
  assert.equal(detailFooter['min-width'], '0');

  // Touch targets: every button, icon button, tab, row, input, select and
  // checkbox label is >=22px in its smallest dimension.
  const touch = [
    ['.ucs-manager .ui-button', 'min-height'],
    ['.ucs-manager .ui-icon-button', 'min-width'],
    ['.ucs-manager .ui-icon-button', 'min-height'],
    ['.ucs-details .ui-button', 'min-height'],
    ['.ucs-details .ui-icon-button', 'min-width'],
    ['.ucs-details .ui-icon-button', 'min-height'],
    ['.ucs-manager__tab', 'height'],
    ['.ucs-manager__row', 'min-height'],
    ['.ucs-manager__ortho-name', 'min-height'],
    ['.ucs-manager__setting', 'min-height'],
    ['.ucs-manager__save-field input', 'min-height'],
    ['.ucs-manager__field select', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
