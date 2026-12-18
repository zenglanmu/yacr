// AutoCAD 2024 Purge dialog contract (bare `PURGE`): the selector route, the
// pure model (official tabs/types, four modelled categories, per-category
// `PURGE <KIND>` lines), the chrome surface wiring and the honest placeholders.
//
// The Rust `PURGE` command remains the authority for every removal and refusal;
// this suite pins the frontend's selector, its command list (never bare `PURGE`)
// and its bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  PURGE_MODELED_KINDS,
  PURGE_MODELED_ROWS,
  PURGE_OPTIONS_ROWS,
  PURGE_TABS,
  PURGE_TYPE_ROWS,
  PURGE_UNNAMED_ROWS,
  isPurgeDialogCommand,
  purgeAllAllowed,
  purgeAllCommands,
  purgeCheckedAllowed,
  purgeCheckedCommands,
  purgeCheckedCount,
  purgeRootCheckState,
} from '../src/commands/purge-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closePurge,
  openLayerWalk,
  openPurge,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

test('bare PURGE is the dialog selector while typed PURGE <KIND> stays the host command', () => {
  assert.equal(isPurgeDialogCommand('PURGE'), true);
  assert.equal(isPurgeDialogCommand(' purge '), true);
  assert.equal(isPurgeDialogCommand('PURGE LAYER'), false);
  assert.equal(isPurgeDialogCommand('PURGE BLOCK'), false);
  assert.equal(isPurgeDialogCommand('PURGEAECDATA'), false);
  assert.equal(isPurgeDialogCommand('-PURGE'), false);
  assert.equal(isPurgeDialogCommand(''), false);

  assert.deepEqual(localSelectorFor('PURGE', 'desktop'), { kind: 'purge' });
  assert.deepEqual(localSelectorFor(' purge ', 'mobile'), { kind: 'purge' });
  // Typed argument forms and near names stay router lines.
  assert.equal(localSelectorFor('PURGE LAYER', 'desktop'), null);
  assert.equal(localSelectorFor('PURGE BLOCK', 'desktop'), null);
  assert.equal(localSelectorFor('PURGE STYLE', 'desktop'), null);
  assert.equal(localSelectorFor('PURGE LINETYPE', 'desktop'), null);
  assert.equal(localSelectorFor('PURGEAECDATA', 'desktop'), null);
  assert.equal(localSelectorFor('-PURGE', 'desktop'), null);

  // PURGE remains an argument command with the four host kinds.
  for (const kind of ['LAYER', 'BLOCK', 'STYLE', 'LINETYPE']) {
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(kind), true, kind);
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(` ${kind.toLowerCase()} `), true, kind);
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(`${kind} EXTRA`), false, kind);
  }
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('ALL'), false);
});

test('the two views and the official 2024 tree order are pinned', () => {
  assert.deepEqual(PURGE_TABS.map(tab => tab.id), ['purgeable', 'nonPurgeable']);
  assert.deepEqual(PURGE_TABS.map(tab => tab.labelKey), [
    'purge.tab.purgeable', 'purge.tab.non_purgeable',
  ]);

  // AutoCAD 2024 `Named Items Not Used` order (r2 screenshot): 15 types.
  assert.deepEqual(PURGE_TYPE_ROWS.map(row => row.key), [
    'blocks', 'detail_view_style', 'dimension_styles', 'groups', 'layers',
    'linetypes', 'materials', 'mline_styles', 'multileader_styles', 'plot_styles',
    'section_view_style', 'shapes', 'table_styles', 'text_styles', 'visual_styles',
  ]);
  assert.deepEqual(PURGE_TYPE_ROWS.map(row => row.labelKey), [
    'purge.type.blocks', 'purge.type.detail_view_style', 'purge.type.dimension_styles',
    'purge.type.groups', 'purge.type.layers', 'purge.type.linetypes',
    'purge.type.materials', 'purge.type.mline_styles', 'purge.type.multileader_styles',
    'purge.type.plot_styles', 'purge.type.section_view_style', 'purge.type.shapes',
    'purge.type.table_styles', 'purge.type.text_styles', 'purge.type.visual_styles',
  ]);

  // Exactly four modelled, checkable categories, in tree order.
  assert.deepEqual(PURGE_MODELED_ROWS.map(row => row.key), [
    'blocks', 'layers', 'linetypes', 'text_styles',
  ]);
  assert.deepEqual(PURGE_MODELED_KINDS, ['BLOCK', 'LAYER', 'LINETYPE', 'STYLE']);
  assert.deepEqual(PURGE_MODELED_ROWS.map(row => row.kind), ['BLOCK', 'LAYER', 'LINETYPE', 'STYLE']);
  assert.equal(PURGE_TYPE_ROWS.filter(row => row.kind === null).length, 11);
  for (const row of PURGE_TYPE_ROWS) {
    assert.equal(row.status, row.kind === null ? 'unmodeled' : 'modeled', row.key);
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.equal(typeof zh[row.labelKey], 'string', `zh ${row.labelKey}`);
    assert.ok(en[row.labelKey].trim() && zh[row.labelKey].trim(), row.labelKey);
  }

  // Options (2 rows) and Purge Unnamed Objects (3 rows) are all placeholders.
  assert.deepEqual(PURGE_OPTIONS_ROWS.map(row => row.key), ['confirm_each', 'nested']);
  assert.deepEqual(PURGE_UNNAMED_ROWS.map(row => row.key), ['zero_length', 'empty_text', 'orphaned']);
  assert.equal(PURGE_OPTIONS_ROWS.length, 2);
  assert.equal(PURGE_UNNAMED_ROWS.length, 3);
  for (const row of [...PURGE_OPTIONS_ROWS, ...PURGE_UNNAMED_ROWS]) {
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.equal(typeof zh[row.labelKey], 'string', `zh ${row.labelKey}`);
    assert.ok(en[row.labelKey].trim() && zh[row.labelKey].trim(), row.labelKey);
  }
});

test('checked categories build the exact per-category PURGE lines and never bare PURGE', () => {
  assert.deepEqual(purgeCheckedCommands(['STYLE']), ['PURGE STYLE']);
  assert.deepEqual(purgeCheckedCommands(new Set(['LAYER'])), ['PURGE LAYER']);
  assert.deepEqual(purgeCheckedCommands(['LAYER', 'BLOCK']), ['PURGE BLOCK', 'PURGE LAYER']);
  assert.deepEqual(purgeCheckedCommands(['BLOCK', 'LAYER', 'LINETYPE', 'STYLE']), [
    'PURGE BLOCK', 'PURGE LAYER', 'PURGE LINETYPE', 'PURGE STYLE',
  ]);
  assert.deepEqual(purgeCheckedCommands(PURGE_MODELED_KINDS), [
    'PURGE BLOCK', 'PURGE LAYER', 'PURGE LINETYPE', 'PURGE STYLE',
  ]);
  assert.deepEqual(purgeCheckedCommands([]), []);
  assert.deepEqual(purgeCheckedCommands(null), []);
  assert.deepEqual(purgeCheckedCommands(undefined), []);
  assert.deepEqual(purgeCheckedCommands(['GONE', 'ALL']), []);

  assert.deepEqual(purgeAllCommands(), [
    'PURGE BLOCK', 'PURGE LAYER', 'PURGE LINETYPE', 'PURGE STYLE',
  ]);
  for (const line of [...purgeAllCommands(), ...purgeCheckedCommands(PURGE_MODELED_KINDS)]) {
    assert.match(line, /^PURGE (BLOCK|LAYER|LINETYPE|STYLE)$/);
  }
  assert.equal(purgeAllCommands().includes('PURGE'), false, 'Purge All never submits the bare dialog word');
  assert.equal(purgeCheckedCommands(PURGE_MODELED_KINDS).includes('PURGE'), false);
});

test('the root checkbox and footer buttons follow checked state, document and busy', () => {
  assert.equal(purgeCheckedCount(new Set(['STYLE', 'STYLE'])), 1);
  assert.equal(purgeCheckedCount([]), 0);
  assert.equal(purgeRootCheckState([]), 'none');
  assert.equal(purgeRootCheckState(['BLOCK']), 'partial');
  assert.equal(purgeRootCheckState(['BLOCK', 'STYLE']), 'partial');
  assert.equal(purgeRootCheckState(PURGE_MODELED_KINDS), 'all');

  assert.equal(purgeCheckedAllowed(['LAYER'], true, false), true);
  assert.equal(purgeCheckedAllowed([], true, false), false);
  assert.equal(purgeCheckedAllowed(['LAYER'], false, false), false, 'needs an open drawing');
  assert.equal(purgeCheckedAllowed(['LAYER'], true, true), false, 'busy blocks re-entry');
  assert.equal(purgeAllAllowed(true, false), true);
  assert.equal(purgeAllAllowed(false, false), false, 'needs an open drawing');
  assert.equal(purgeAllAllowed(true, true), false, 'busy blocks re-entry');
});

test('the chrome surface store opens and closes purge idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().purge, false);
  openPurge();
  assert.equal(chromeSurfaceSnapshot().purge, true);
  // One chrome float at a time: opening another surface closes this dialog.
  openLayerWalk();
  assert.equal(chromeSurfaceSnapshot().purge, false);
  openPurge();
  closePurge();
  assert.equal(chromeSurfaceSnapshot().purge, false);
  closePurge();
  assert.equal(chromeSurfaceSnapshot().purge, false, 'a repeat close is a success');
  resetChromeSurfaces();
});

test('the dialog mounts through the shared surface with portal, modal and tab conventions', async () => {
  const dialog = await readModule('components/PurgeDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="purge-dialog-heading"'));
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(dialog.includes('role="tabpanel"'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("import './purge-dialog.css'"));
  assert.ok(dialog.includes('purgeCheckedCommands(checked)'));
  assert.ok(dialog.includes('purgeAllCommands()'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('for (const line of lines)'));
  assert.ok(dialog.includes('purge.no_document'));
  assert.ok(dialog.includes('purge.checked'));
  assert.ok(dialog.includes('purge.all'));
  assert.ok(dialog.includes('purge.close'));
  assert.ok(dialog.includes('purge.help_pending'));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');

  // The only submitted lines come from the model (never a literal bare PURGE).
  assert.equal(/submitCommand\(\s*['"`]PURGE['"`]\s*\)/.test(dialog), false);
  assert.equal(/submitCommand\(\s*['"`]PURGE\s/.test(dialog), false);

  // Options and Purge Unnamed Objects rows are disabled placeholders with no click.
  const optionsBlock = dialog.slice(
    dialog.indexOf('purge-options-heading'),
    dialog.indexOf('purge-unnamed-heading'),
  );
  assert.ok(optionsBlock.includes('title={t(\'purge.options.pending\')}'));
  assert.ok(optionsBlock.includes('disabled'));
  assert.equal(optionsBlock.includes('onClick'), false, 'Options placeholders are not clickable');
  const unnamedBlock = dialog.slice(
    dialog.indexOf('purge-unnamed-heading'),
    dialog.indexOf('purge-dialog__messages'),
  );
  assert.ok(unnamedBlock.includes('title={t(\'purge.unnamed.pending\')}'));
  assert.ok(unnamedBlock.includes('disabled'));
  assert.equal(unnamedBlock.includes('onClick'), false, 'Unnamed-object placeholders are not clickable');

  // The Find Non-Purgeable view is a disabled placeholder (no submit path).
  const nonPurgeableBlock = dialog.slice(
    dialog.indexOf('purge-panel-nonPurgeable'),
    dialog.indexOf('purge-dialog__messages'),
  );
  assert.ok(nonPurgeableBlock.includes('purge.tree.named_in_use'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.pending'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.reasons'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.details'));
  assert.ok(nonPurgeableBlock.includes('disabled'));
  assert.equal(nonPurgeableBlock.includes('submitCommand'), false);

  // Unmodelled tree rows render a disabled checkbox and a Not-modelled tag.
  const treeBlock = dialog.slice(
    dialog.indexOf('purge.tree.named_not_used'),
    dialog.indexOf('purge-preview-heading'),
  );
  assert.ok(treeBlock.includes("row.kind === null ? 'is-unmodeled' : ''"));
  assert.ok(treeBlock.includes("t('purge.unmodeled')"));
  assert.ok(treeBlock.includes("t('purge.type.unmodeled_hint')"));
  assert.ok(treeBlock.includes('<input type="checkbox" disabled aria-label={t(row.labelKey)} />'));
  assert.equal(treeBlock.includes('onClick'), false, 'tree rows have no click handler; unmodelled rows are inert');

  // Help is disabled with its pending title; footer actions gate on the model.
  assert.match(
    dialog,
    /<Button\s+disabled\s+title=\{t\('purge\.help_pending'\)\}>\s*\{t\('purge\.help'\)\}\s*<\/Button>/,
  );
  assert.ok(dialog.includes('disabled={!canChecked}'));
  assert.ok(dialog.includes('disabled={!canAll}'));
  assert.ok(dialog.includes('purgeCheckedAllowed(checked, documentOpen, busy)'));
  assert.ok(dialog.includes('purgeAllAllowed(documentOpen, busy)'));
  assert.ok(dialog.includes('view === \'purgeable\' && purgeCheckedAllowed'));
  assert.ok(dialog.includes('view === \'purgeable\' && purgeAllAllowed'));
  assert.ok(dialog.includes('if (busy || !documentOpen || lines.length === 0) return;'));
  assert.ok(dialog.includes('setBusy(true)'));
  assert.ok(dialog.includes('setSubmitted(done.join'));
  assert.ok(dialog.includes("t('purge.error.failed', { reason: reasonText(reason) })"));
  assert.ok(dialog.includes("t('purge.submitted', { commands: submitted })"));

  const css = await readModule('components/purge-dialog.css');
  assert.ok(css.includes('.purge-dialog__backdrop'));
  assert.ok(css.includes('.purge-dialog__split[hidden]'));
  assert.ok(css.includes('.purge-dialog__footer'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the surface, App, ChromeSurfaces and selector table wire bare PURGE to the dialog', async () => {
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly purge: boolean'));
  assert.ok(surfaces.includes('purge: false,'));
  assert.ok(surfaces.includes('export function openPurge()'));
  assert.ok(surfaces.includes('export function closePurge()'));

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.purge ? <PurgeDialog onClose={closePurge} /> : null}'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPurge,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('readonly openPurge: () => void;'));
  assert.ok(selectors.includes("case 'purge': openPurge(); break;"));
  assert.ok(selectors.includes('if (isPurgeDialogCommand(text)) return { kind: \'purge\' };'));
});

test('the Purge catalog keys exist in both languages with matching placeholders', () => {
  const keys = [
    'purge.title', 'purge.tabs_label', 'purge.tab.purgeable', 'purge.tab.non_purgeable',
    'purge.tree.named_not_used', 'purge.tree.named_in_use', 'purge.tree.all_items',
    'purge.tree.hint',
    'purge.type.blocks', 'purge.type.detail_view_style', 'purge.type.dimension_styles',
    'purge.type.groups', 'purge.type.layers', 'purge.type.linetypes', 'purge.type.materials',
    'purge.type.mline_styles', 'purge.type.multileader_styles', 'purge.type.plot_styles',
    'purge.type.section_view_style', 'purge.type.shapes', 'purge.type.table_styles',
    'purge.type.text_styles', 'purge.type.visual_styles',
    'purge.unmodeled', 'purge.type.unmodeled_hint', 'purge.type.command_hint',
    'purge.preview.title', 'purge.preview.placeholder',
    'purge.options.title', 'purge.options.confirm_each', 'purge.options.nested',
    'purge.options.pending',
    'purge.unnamed.title', 'purge.unnamed.zero_length', 'purge.unnamed.empty_text',
    'purge.unnamed.orphaned', 'purge.unnamed.pending',
    'purge.nonpurgeable.pending', 'purge.nonpurgeable.reasons',
    'purge.nonpurgeable.reasons_pending', 'purge.nonpurgeable.details',
    'purge.nonpurgeable.named_item', 'purge.nonpurgeable.size',
    'purge.nonpurgeable.usage_count', 'purge.nonpurgeable.select_objects',
    'purge.no_document', 'purge.checked', 'purge.all', 'purge.close', 'purge.help',
    'purge.help_pending', 'purge.checked_none', 'purge.submitted',
    'purge.submitted_hint', 'purge.error.failed',
  ];
  assert.equal(keys.length, 55);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  // Official AutoCAD 2024 English labels.
  assert.equal(en['purge.title'], 'Purge');
  assert.equal(en['purge.tab.purgeable'], 'Purgeable Items');
  assert.equal(en['purge.tab.non_purgeable'], 'Find Non-Purgeable Items');
  assert.equal(en['purge.tree.named_not_used'], 'Named Items Not Used');
  assert.equal(en['purge.tree.named_in_use'], 'Named Items In Use');
  assert.equal(en['purge.tree.all_items'], 'All items');
  assert.equal(en['purge.options.confirm_each'], 'Confirm each item to be purged');
  assert.equal(en['purge.options.nested'], 'Purge nested items');
  assert.equal(en['purge.unnamed.title'], 'Purge Unnamed Objects');
  assert.equal(en['purge.unnamed.zero_length'], 'Zero-length geometry');
  assert.equal(en['purge.unnamed.empty_text'], 'Empty text objects');
  assert.equal(en['purge.unnamed.orphaned'], 'Orphaned data');
  assert.equal(en['purge.checked'], 'Purge Checked Items');
  assert.equal(en['purge.all'], 'Purge All');
  assert.equal(en['purge.close'], 'Close');
  assert.equal(en['purge.help'], 'Help');
  assert.equal(en['purge.nonpurgeable.reasons'], 'Possible Reasons');
  assert.equal(en['purge.nonpurgeable.details'], 'Details');
  assert.equal(en['purge.nonpurgeable.select_objects'], 'Select Objects');
});
