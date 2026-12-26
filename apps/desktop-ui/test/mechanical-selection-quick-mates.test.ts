// Mechanical selection context toolbar Quick Mates control.
//
// The pure model, the existing command/action tables and the catalogs are
// imported and executed; the component, its stylesheet and the mount in the
// selection toolbar are read as text, like the existing toolbar contracts
// (there is no JSX loader in the Node test runner).
//
// The control adds no command, IPC channel or storage key: it lists the five
// existing `MATE COINCIDENT` / `MATE CONCENTRIC` / `MATE PARALLEL` /
// `MATE SYMMETRIC` / `MATE TANGENT` commands and the existing
// `SHELL_ACTIONS.assemblyMates` panel
// action, and dispatches through the shared shell. Its show/hide preference
// comes from the shared persisted `context-toolbar-store`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MATE_TYPE_COMMANDS } from '../src/domains/assembly/mate-types.ts';
import {
  QUICK_MATES_LABEL_KEY,
  SELECTION_QUICK_MATES_ENTRIES,
  quickMateEntryEnabled,
} from '../src/domains/mechanical/selection-quick-mates.ts';
import {
  QUICK_MATE_FLIP_ALIGNMENT_ENTRY,
  QUICK_MATE_LOCK_ROTATION_ENTRY,
  nextQuickMateFollowUp,
  quickMateFollowUps,
  quickMateKindOfCommand,
  quickMateSelectionIdentity,
} from '../src/domains/mechanical/selection-quick-mate-options.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tZh = createTranslator({ en, 'zh-CN': zh }, 'zh-CN');
const tEn = createTranslator({ en, 'zh-CN': zh }, 'en');

const MODEL = 'domains/mechanical/selection-quick-mates.ts';
const FOLLOW_UP_MODEL = 'domains/mechanical/selection-quick-mate-options.ts';
const COMPONENT = 'domains/mechanical/SelectionQuickMates.tsx';
const CSS = 'domains/mechanical/mechanical-selection-quick-mates.css';
const TOOLBAR = 'domains/mechanical/SelectionContextToolbar.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/\/\/[^\n]*/g, '');
}

function selectorsOf(css) {
  return css
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);
}

test('the menu has exactly six real rows: coincident, concentric, parallel, symmetric, tangent and more mates', () => {
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.id),
    [
      'mechanical.selection_toolbar.mate_coincident',
      'mechanical.selection_toolbar.mate_concentric',
      'mechanical.selection_toolbar.mate_parallel',
      'mechanical.selection_toolbar.mate_symmetric',
      'mechanical.selection_toolbar.mate_tangent',
      'mechanical.selection_toolbar.more_mates',
    ],
  );
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.icon),
    ['align', 'align', 'align', 'align', 'align', 'align'],
  );
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.labelKey),
    [
      'assembly.item.mate_coincident',
      'assembly.item.mate_concentric',
      'assembly.item.mate_parallel',
      'assembly.item.mate_symmetric',
      'assembly.item.mate_tangent',
      'assembly.item.more_mates',
    ],
  );
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.command ?? null),
    ['MATE COINCIDENT', 'MATE CONCENTRIC', 'MATE PARALLEL', 'MATE SYMMETRIC', 'MATE TANGENT', null],
  );
  assert.deepEqual(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.action ?? null),
    [null, null, null, null, null, SHELL_ACTIONS.assemblyMates],
  );
  assert.equal(new Set(SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.id)).size, 6);
  for (const entry of SELECTION_QUICK_MATES_ENTRIES) {
    const tokens = [entry.command ?? null, entry.action ?? null].filter(value => value !== null);
    assert.equal(tokens.length, 1, `${entry.id} must carry exactly one dispatch token`);
    for (const t of [tZh, tEn]) {
      assert.ok(t(entry.labelKey).length > 0);
      assert.notEqual(t(entry.labelKey), entry.labelKey, `${entry.id} label resolves`);
    }
  }
  // No unimplemented mate kind is invented in the Quick Mates list.
  const commands = SELECTION_QUICK_MATES_ENTRIES.map(entry => entry.command ?? '');
  for (const fabricated of ['DISTANCE', 'ANGLE', 'PERPENDICULAR', 'LOCK']) {
    assert.equal(
      commands.some(command => command.includes(fabricated)),
      false,
      `no ${fabricated} row in Quick Mates`,
    );
  }
});

test('the command rows are existing MATE selectors and the action is the existing mates panel', () => {
  const ids = new Set(COMMAND_CATALOG.map(command => command.id));
  assert.ok(ids.has('MATE'), 'MATE is the existing catalog command');
  assert.equal(ARGUMENT_COMMANDS.MATE.parse('COINCIDENT'), true);
  assert.equal(ARGUMENT_COMMANDS.MATE.parse('CONCENTRIC'), true);
  assert.equal(ARGUMENT_COMMANDS.MATE.parse('PARALLEL'), true);
  assert.equal(ARGUMENT_COMMANDS.MATE.parse('TANGENT'), true);
  assert.equal(ARGUMENT_COMMANDS.MATE.parse('SYMMETRIC'), true);
  const coincident = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.command === 'MATE COINCIDENT',
  );
  const concentric = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.command === 'MATE CONCENTRIC',
  );
  const parallel = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.command === 'MATE PARALLEL',
  );
  const symmetric = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.command === 'MATE SYMMETRIC',
  );
  const tangent = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.command === 'MATE TANGENT',
  );
  assert.ok(coincident, 'the coincident row exists');
  assert.ok(concentric, 'the concentric row exists');
  assert.ok(parallel, 'the parallel row exists');
  assert.ok(symmetric, 'the symmetric row exists');
  assert.ok(tangent, 'the tangent row exists');
  assert.equal(coincident.action, undefined);
  assert.equal(concentric.action, undefined);
  assert.equal(parallel.action, undefined);
  assert.equal(symmetric.action, undefined);
  assert.equal(tangent.action, undefined);
  for (const [row, sharedId] of [
    [concentric, 'concentric'],
    [symmetric, 'symmetric'],
    [tangent, 'tangent'],
  ] as const) {
    const shared = MATE_TYPE_COMMANDS.find(command => command.id === sharedId);
    assert.ok(shared, `${sharedId} is an existing mate-type command`);
    assert.equal(row.labelKey, shared.labelKey);
    assert.equal(row.command, shared.command);
    assert.equal(row.icon, 'align');
  }
  const more = SELECTION_QUICK_MATES_ENTRIES.find(
    entry => entry.id === 'mechanical.selection_toolbar.more_mates',
  );
  assert.ok(more, 'the more mates row exists');
  assert.equal(more.command, undefined);
  assert.equal(more.action, SHELL_ACTIONS.assemblyMates);
  assert.ok(Object.values(SHELL_ACTIONS).includes(more.action));
  // Every row is the existing assembly ribbon row verbatim: same labels, icons
  // and dispatch tokens (no second table to drift).
  const ribbonRows = new Map(
    MECHANICAL_RIBBON_TABS
      .flatMap(tab => tab.panels)
      .flatMap(panel => panel.items)
      .map(item => [item.id, item]),
  );
  for (const [rowId, sharedId] of [
    ['mechanical.selection_toolbar.mate_coincident', 'mechanical.mate_coincident'],
    ['mechanical.selection_toolbar.mate_parallel', 'mechanical.mate_parallel'],
    ['mechanical.selection_toolbar.more_mates', 'mechanical.more_mates'],
  ]) {
    const row = SELECTION_QUICK_MATES_ENTRIES.find(entry => entry.id === rowId);
    const shared = ribbonRows.get(sharedId);
    assert.ok(row, `${rowId} exists`);
    assert.ok(shared, `${sharedId} is the existing assembly ribbon row`);
    assert.equal(row.labelKey, shared.labelKey);
    assert.equal(row.icon, shared.icon);
    assert.equal(row.command, shared.command);
    assert.equal(row.action, shared.action);
  }
});

test('enabled follows canCommand for commands and the action availability for the panel action', () => {
  const calls = [];
  const permissive = {
    canCommand(command) {
      calls.push(command);
      return command === 'MATE PARALLEL';
    },
  };
  const enabled = Object.fromEntries(
    SELECTION_QUICK_MATES_ENTRIES.map(entry => [
      entry.id,
      quickMateEntryEnabled(entry, permissive),
    ]),
  );
  assert.deepEqual(calls, [
    'MATE COINCIDENT',
    'MATE CONCENTRIC',
    'MATE PARALLEL',
    'MATE SYMMETRIC',
    'MATE TANGENT',
  ]);
  assert.equal(enabled['mechanical.selection_toolbar.mate_coincident'], false);
  assert.equal(enabled['mechanical.selection_toolbar.mate_concentric'], false);
  assert.equal(enabled['mechanical.selection_toolbar.mate_parallel'], true);
  assert.equal(enabled['mechanical.selection_toolbar.mate_symmetric'], false);
  assert.equal(enabled['mechanical.selection_toolbar.mate_tangent'], false);
  assert.equal(enabled['mechanical.selection_toolbar.more_mates'], true);

  const actionCalls = [];
  const actionOnly = SELECTION_QUICK_MATES_ENTRIES.find(entry => entry.action !== undefined);
  assert.ok(actionOnly, 'the action row exists');
  assert.equal(
    quickMateEntryEnabled(actionOnly, {
      canCommand(command) {
        actionCalls.push(command);
        return false;
      },
    }),
    true,
    'the panel action does not read command admission',
  );
  assert.deepEqual(actionCalls, [], 'the action never reaches canCommand');

  for (const entry of SELECTION_QUICK_MATES_ENTRIES) {
    assert.equal(
      quickMateEntryEnabled(entry, { canCommand: () => false }),
      entry.action !== undefined,
      `${entry.id} follows its real admission`,
    );
  }
  // A row with no dispatch token is never enabled.
  assert.equal(quickMateEntryEnabled({ id: 'empty', icon: 'align', labelKey: 'x' }, { canCommand: () => true }), false);
});

test('the component reads showQuickMates and renders no button or menu while false', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes("contextToolbarSnapshot,"));
  assert.ok(component.includes("subscribeContextToolbar,"));
  assert.ok(component.includes("from './context-toolbar-store.ts';"));
  assert.match(
    component,
    /useSyncExternalStore\(\s*subscribeContextToolbar,\s*contextToolbarSnapshot,\s*contextToolbarSnapshot,?\s*\)/,
    'subscribes to the shared preference store with a stable default snapshot',
  );
  assert.ok(
    component.includes('const { showQuickMates } = useSyncExternalStore('),
    'the control reads the real preference',
  );
  assert.ok(component.includes('if (!showQuickMates) {'), 'hiding closes any open menu');
  assert.ok(component.includes('if (!showQuickMates) return null;'), 'hidden renders no button or menu');
  const gateAt = component.indexOf('if (!showQuickMates) return null;');
  assert.ok(gateAt > component.lastIndexOf('useEffect('), 'every effect hook runs before the bailout');
  assert.ok(gateAt > component.indexOf('useLayoutEffect('), 'the layout effect runs before the bailout');
  // Hidden branch clears the anchor/placement and does no host read.
  assert.equal(component.includes('invoke('), false, 'the component performs no host read');
  assert.equal(component.includes('cad_param_list'), false);
  assert.equal(component.includes('PARAM_LIST_COMMAND'), false);
});

test('the button opens the shared context menu with the six real rows and shared dispatch', async () => {
  const component = stripComments(await readModule(COMPONENT));
  assert.ok(component.includes("import { createPortal } from 'react-dom';"));
  assert.ok(component.includes("import { placeContextMenu } from '../../commands/context-menu.ts';"));
  assert.ok(component.includes("<Icon name=\"align\" size={16} />"));
  assert.ok(component.includes('data-selection-quick-mates=""'));
  assert.ok(component.includes('data-selection-quick-mates-menu=""'));
  assert.ok(component.includes('data-context-menu-child=""'));
  assert.ok(component.includes('role="menu"'));
  assert.ok(component.includes('role="menuitem"'));
  assert.ok(component.includes('aria-haspopup="menu"'));
  assert.ok(component.includes('aria-expanded={anchor !== null}'));
  assert.ok(component.includes('SELECTION_QUICK_MATES_ENTRIES.map'));
  assert.ok(component.includes('data-quick-mate={entry.id}'));
  // Per-row admission uses the shared shell; a disabled row never dispatches.
  assert.ok(component.includes('const enabled = quickMateEntryEnabled(entry, shell);'));
  assert.ok(component.includes('aria-disabled={enabled ? undefined : \'true\'}'));
  assert.ok(component.includes('if (!enabled) return;'));
  // Picking closes the menu and dispatches the real command or action through
  // the shared shell; nothing is mirrored or fabricated locally.
  assert.ok(component.includes('closeMenu();'));
  assert.ok(component.includes('if (entry.command !== undefined) shell.runCommand(entry.command);'));
  assert.ok(component.includes('else if (entry.action !== undefined) shell.runAction(entry.action);'));
  assert.ok(component.includes('quickMateEntryEnabled(entry, shell)'));
  // Opening anchors under the button through the shared placement helper.
  assert.ok(component.includes('setAnchor({ x: rect.left, y: rect.bottom });'));
  assert.ok(component.includes('placeContextMenu({'));
  // Escape and an outside press dismiss, like the shared context menu.
  assert.ok(component.includes("document.addEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(component.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(component.includes("document.removeEventListener('pointerdown', dismissOutside, true);"));
  assert.ok(component.includes("window.removeEventListener('keydown', onKeyDown, true);"));
  // The menu is only rendered for the default surface when open.
  assert.equal(component.split('createPortal(').length - 1, 1);
});

test('after a quick mate the follow-up model offers the two real commands in the official order', () => {
  const parallel = quickMateFollowUps('parallel');
  assert.deepEqual(
    parallel.map(entry => entry.id),
    [
      'mechanical.selection_toolbar.flip_alignment',
      'mechanical.selection_toolbar.lock_rotation',
    ],
    'Flip Alignment first, Lock Rotation second',
  );
  assert.deepEqual(
    parallel.map(entry => entry.command),
    ['MATEFLIP', 'MATE LOCKROTATION'],
  );
  assert.deepEqual(
    parallel.map(entry => entry.icon),
    ['align', 'lock'],
    'the follow-up icons are existing icon names',
  );
  assert.deepEqual(
    parallel.map(entry => entry.labelKey),
    [
      'mechanical.context_toolbar.flip_alignment',
      'mechanical.context_toolbar.lock_rotation',
    ],
  );
  assert.deepEqual(
    quickMateFollowUps('coincident').map(entry => entry.id),
    ['mechanical.selection_toolbar.lock_rotation'],
    'a coincident quick mate has no alignment to flip',
  );
  assert.deepEqual(
    quickMateFollowUps('concentric').map(entry => entry.id),
    ['mechanical.selection_toolbar.lock_rotation'],
    'a concentric quick mate locks rotation but has no alignment to flip',
  );
  assert.deepEqual(
    quickMateFollowUps('concentric').map(entry => entry.command),
    ['MATE LOCKROTATION'],
  );
  assert.deepEqual(
    quickMateFollowUps('tangent'),
    [],
    'a tangent quick mate has no flip alignment and no lock rotation',
  );
  assert.deepEqual(
    quickMateFollowUps('symmetric'),
    [],
    'a symmetric quick mate has no flip alignment and no lock rotation',
  );
  assert.equal(QUICK_MATE_FLIP_ALIGNMENT_ENTRY.command, 'MATEFLIP');
  assert.equal(QUICK_MATE_LOCK_ROTATION_ENTRY.command, 'MATE LOCKROTATION');
  assert.equal(quickMateKindOfCommand('MATE COINCIDENT'), 'coincident');
  assert.equal(quickMateKindOfCommand('MATE CONCENTRIC'), 'concentric');
  assert.equal(quickMateKindOfCommand('MATE PARALLEL'), 'parallel');
  assert.equal(quickMateKindOfCommand('MATE SYMMETRIC'), 'symmetric');
  assert.equal(quickMateKindOfCommand('MATE TANGENT'), 'tangent');
  assert.equal(quickMateKindOfCommand('MAKE INDEPENDENT'), null);

  const calls = [];
  const shell = {
    canCommand(command) {
      calls.push(command);
      return command === 'MATE LOCKROTATION';
    },
  };
  assert.equal(quickMateEntryEnabled(QUICK_MATE_FLIP_ALIGNMENT_ENTRY, shell), false);
  assert.equal(quickMateEntryEnabled(QUICK_MATE_LOCK_ROTATION_ENTRY, shell), true);
  assert.deepEqual(calls, ['MATEFLIP', 'MATE LOCKROTATION']);

  for (const entry of [
    ...parallel,
    ...quickMateFollowUps('coincident'),
    ...quickMateFollowUps('concentric'),
    ...quickMateFollowUps('symmetric'),
    ...quickMateFollowUps('tangent'),
  ]) {
    for (const t of [tZh, tEn]) {
      assert.ok(t(entry.labelKey).length > 0);
      assert.notEqual(t(entry.labelKey), entry.labelKey, `${entry.id} label resolves`);
    }
  }
  assert.deepEqual(
    nextQuickMateFollowUp(null, 'AcDbLine\u00007', 'parallel'),
    { kind: 'parallel', selectionIdentity: 'AcDbLine\u00007' },
  );
  assert.equal(
    nextQuickMateFollowUp({ kind: 'parallel', selectionIdentity: 'AcDbLine\u00007' }, 'AcDbCircle\u00007', null),
    null,
    'a changed selection clears the follow-up',
  );
  assert.equal(
    quickMateSelectionIdentity({ count: 1, rows: [{ key: 'id', value: '7' }, { key: 'type', value: 'AcDbLine' }] }),
    'AcDbLine\u00007',
  );
});

test('the follow-up buttons honor the preference, selection identity and shared shell admission', async () => {
  const component = stripComments(await readModule(COMPONENT));
  const followUpModel = stripComments(await readModule(FOLLOW_UP_MODEL));
  assert.ok(component.includes("from './selection-quick-mate-options.ts';"));
  assert.ok(component.includes('selectShowFlipAlignmentLockRotation'));
  assert.ok(component.includes('const showFlipAlignmentLockRotation = useSyncExternalStore('));
  assert.ok(component.includes('const selection = (shell.status?.selection ?? null) as BreadcrumbSelectionSlice | null;'));
  assert.ok(component.includes('const selectionIdentity = quickMateSelectionIdentity(selection);'));
  assert.ok(component.includes('const followUp = showFlipAlignmentLockRotation'));
  assert.ok(component.includes('? nextQuickMateFollowUp(lastQuickMate, selectionIdentity, null)'));
  assert.ok(component.includes('quickMateFollowUps(followUp.kind)'));
  assert.ok(component.includes('data-quick-mate-follow-up={entry.id}'));
  assert.ok(component.includes('if (!enabled || entry.command === undefined) return;'));
  assert.equal(
    component.split('shell.runCommand(').length - 1,
    2,
    'the menu rows and the follow-ups each dispatch through the one shared funnel',
  );
  assert.ok(component.includes('if (entry.command !== undefined && showFlipAlignmentLockRotation) {'));
  assert.ok(component.includes('setLastQuickMate(previous => nextQuickMateFollowUp(previous, selectionIdentity, kind));'));
  assert.ok(component.includes('if (!showFlipAlignmentLockRotation) setLastQuickMate(null);'));
  assert.ok(component.includes('setLastQuickMate(previous => nextQuickMateFollowUp(previous, selectionIdentity, null));'));
  assert.ok(component.includes('}, [selectionIdentity]);'));
  assert.ok(component.includes('setLastQuickMate(null);'), 'hiding the toolbar or preference clears the follow-up state');
  assert.equal(component.includes(' disabled='), false, 'disabled follow-ups use aria-disabled and never dispatch');
  assert.ok(component.includes('if (!showQuickMates) return null;'));
  assert.ok(component.includes('SELECTION_QUICK_MATES_ENTRIES.map'));
  for (const banned of [
    '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
    'invoke(', 'cad_',
  ]) {
    assert.equal(followUpModel.includes(banned), false, `the follow-up model must not add ${banned}`);
  }
});

test('the component adds no command, IPC, storage or network path and reuses existing labels/icons', async () => {
  const component = stripComments(await readModule(COMPONENT));
  const model = stripComments(await readModule(MODEL));
  for (const [name, source] of [['component', component], ['model', model]]) {
    for (const banned of [
      '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', 'XMLHttpRequest',
    ]) {
      assert.equal(source.includes(banned), false, `${name} must not add ${banned}`);
    }
    assert.doesNotMatch(source, /'cad_[a-z_]+'/);
    assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/, `${name} has no hardcoded CJK`);
  }
  assert.equal(model.includes('invoke'), false, 'the model performs no IPC');
  assert.equal(model.includes('runCommand'), false, 'the model dispatches nothing');
  assert.equal(component.includes('cad_command'), false, 'no second write path');
  assert.ok(component.includes('t(QUICK_MATES_LABEL_KEY)'));
  assert.equal(QUICK_MATES_LABEL_KEY, 'mechanical.context_toolbar.quick_mates');
  const keys = [...component.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(keys, [], 'the component reads its label through the model key constant');
  // The mount is in the shared selection toolbar after Quick Configurations.
  const toolbar = await readModule(TOOLBAR);
  assert.ok(toolbar.includes("import { SelectionQuickMates } from './SelectionQuickMates.tsx';"));
  assert.equal(toolbar.split('<SelectionQuickMates').length - 1, 1);
  assert.ok(
    toolbar.indexOf('<SelectionQuickMates') > toolbar.indexOf('<SelectionQuickConfigurations'),
    'Quick Mates follows Quick Configurations near the entries',
  );
});

test('the new label exists in both catalogs with the requested copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh[QUICK_MATES_LABEL_KEY], '快速配合');
  assert.equal(en[QUICK_MATES_LABEL_KEY], 'Quick Mates');
  assert.equal(zh['mechanical.context_toolbar.show_quick_mates'], '显示快速配合');
  assert.equal(en['mechanical.context_toolbar.show_quick_mates'], 'Show quick mates');
  for (const t of [tZh, tEn]) {
    assert.notEqual(t(QUICK_MATES_LABEL_KEY), QUICK_MATES_LABEL_KEY);
  }
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(name => name.startsWith('mechanical.context_toolbar.')).sort(),
      [
        'mechanical.context_toolbar.flip_alignment',
        'mechanical.context_toolbar.lock_rotation',
        'mechanical.context_toolbar.more',
        'mechanical.context_toolbar.quick_configurations',
        'mechanical.context_toolbar.quick_mates',
        'mechanical.context_toolbar.section',
        'mechanical.context_toolbar.show_flip_alignment_lock_rotation',
        'mechanical.context_toolbar.show_in_shortcut_menu',
        'mechanical.context_toolbar.show_on_selection',
        'mechanical.context_toolbar.show_quick_configurations',
        'mechanical.context_toolbar.show_quick_mates',
      ],
    );
  }
});

test('the stylesheet is mechanical-scoped, self-contained and keeps the wrapper pointer-transparent', async () => {
  const css = await readModule(CSS);
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import './mechanical-selection-quick-mates.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 2);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  assert.ok(selectors.some(selector => selector.includes('.sw-breadcrumbs__quick-mates')));
  assert.ok(clean.includes('pointer-events: none;'));
  assert.ok(clean.includes('pointer-events: auto;'));
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the new files and this suite stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['selection-quick-mates.ts', await readModule(MODEL)],
    ['selection-quick-mate-options.ts', await readModule(FOLLOW_UP_MODEL)],
    ['SelectionQuickMates.tsx', await readModule(COMPONENT)],
    ['mechanical-selection-quick-mates.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
