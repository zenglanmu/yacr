// Purge dialog contract (bare `PURGE`): the selector route, the pure model
// (two views, eight modelled categories with real host candidates, item-level
// selection and per-name `PURGE <KIND> <name>...` lines), the chrome surface
// wiring and the honest placeholders.
//
// The Rust `PURGE` command remains the authority for every removal and refusal;
// this suite pins the frontend's selector, its candidate read, its command lines
// (never bare `PURGE`) and its bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  PURGE_CANDIDATES_COMMAND,
  PURGE_MODELED_KINDS,
  PURGE_MODELED_ROWS,
  PURGE_OPTIONS_ROWS,
  PURGE_REASON_KEYS,
  PURGE_TABS,
  PURGE_TYPE_ROWS,
  PURGE_UNNAMED_ROWS,
  isPurgeDialogCommand,
  nonPurgeableCandidates,
  parsePurgeCandidatesAnswer,
  purgeAllAllowed,
  purgeAllCommands,
  purgeCandidateKey,
  purgeCheckedAllowed,
  purgeCheckedCommands,
  purgeCheckedCount,
  purgeCheckedItems,
  purgeKindCandidates,
  purgeKindCheckState,
  purgeNameToken,
  purgeReasonCodes,
  purgeReasonKey,
  purgeRootCheckState,
  purgeSelectionKeys,
  purgeableCandidates,
  readPurgeCandidates,
} from '../src/commands/purge-dialog.ts';
import type { PurgeCandidate } from '../src/commands/purge-dialog.ts';
import {
  chromeSurfaceSnapshot,
  closePurge,
  openLayerWalk,
  openPurge,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { CANDIDATES, CJK, PURGEABLE_KEYS, en, zh } from "./bare-selector-typed.ts";

test('the dialog mounts through the shared surface with candidate rows, selection and reasons', async () => {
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
  assert.ok(dialog.includes('purgeCheckedCommands(candidates, checked)'));
  assert.ok(dialog.includes('purgeAllCommands()'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('for (const line of lines)'));
  assert.ok(dialog.includes('readPurgeCandidates(invoke)'));
  assert.ok(dialog.includes('purge.no_document'));
  assert.ok(dialog.includes('purge.checked'));
  assert.ok(dialog.includes('purge.all'));
  assert.ok(dialog.includes('purge.close'));
  assert.ok(dialog.includes("t('purge.unavailable')"));
  assert.equal(dialog.includes('purge.help_pending'), false);
  assert.equal(dialog.includes('purge.check_all'), false, 'no Check All button');
  assert.equal(dialog.includes('purge.clear_all'), false, 'no Clear All button');
  assert.equal(dialog.includes('purge-dialog__pane-actions'), false, 'no tree header action links');
  assert.equal(dialog.includes('purge.tree.hint'), false, 'no tree hint paragraph');
  assert.equal(dialog.includes('purge.unmodeled'), false, 'no per-type Not-modelled tag');
  assert.ok(dialog.includes('purge.loading'));
  assert.ok(dialog.includes('purge.retry'));
  assert.ok(dialog.includes('purgeCandidateKey(candidate.kind, candidate.name)'));
  assert.ok(dialog.includes('toggleCandidate(candidate)'));
  assert.ok(dialog.includes('reasonLabel(candidate.reason)'));
  assert.ok(dialog.includes('purge.candidates_error'));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(dialog.includes('AutoCAD'), false, 'no vendor copy');
  assert.equal(dialog.includes('2024'), false, 'no year copy');

  // The only submitted lines come from the model (never a literal bare PURGE).
  assert.equal(/submitCommand\(\s*['"`]PURGE['"`]\s*\)/.test(dialog), false);
  assert.equal(/submitCommand\(\s*['"`]PURGE\s/.test(dialog), false);

  // Options holds the two option rows and nests Purge Unnamed Objects as a
  // subgroup; every row is a disabled placeholder with no click.
  const optionsIndex = dialog.indexOf('purge-options-heading');
  const unnamedIndex = dialog.indexOf('purge-unnamed-heading');
  const nonPurgeablePanelIndex = dialog.indexOf('purge-panel-nonPurgeable');
  assert.ok(optionsIndex > 0 && unnamedIndex > optionsIndex, 'unnamed subgroup sits in Options');
  assert.ok(nonPurgeablePanelIndex > unnamedIndex);
  const optionsBlock = dialog.slice(optionsIndex, nonPurgeablePanelIndex);
  assert.ok(optionsBlock.includes("title={t('purge.unavailable')}"));
  assert.ok(optionsBlock.includes('disabled'));
  assert.equal(optionsBlock.includes('onClick'), false, 'Options placeholders are not clickable');
  assert.ok(optionsBlock.includes('purge-dialog__subgroup'));
  assert.ok(optionsBlock.includes('PURGE_OPTIONS_ROWS.map'));
  assert.ok(optionsBlock.includes('PURGE_UNNAMED_ROWS.map'));
  assert.ok(optionsBlock.includes('purge.unnamed.title'));
  assert.equal(
    dialog.split("t('purge.unnamed.title')").length - 1,
    1,
    'the unnamed-object group appears once, inside Options',
  );
  assert.equal(optionsBlock.includes('purge.options.pending'), false);
  assert.equal(optionsBlock.includes('purge.unnamed.pending'), false);

  // The Find Non-Purgeable view lists the host reasons read-only (no submit path).
  const nonPurgeableBlock = dialog.slice(
    dialog.indexOf('purge-panel-nonPurgeable'),
    dialog.indexOf('purge-dialog__messages'),
  );
  assert.ok(nonPurgeableBlock.includes('purge.tree.named_in_use'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.empty'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.reasons'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.reasons_pending'));
  assert.ok(nonPurgeableBlock.includes('purge.nonpurgeable.details'));
  assert.ok(nonPurgeableBlock.includes('reasonLabel(candidate.reason)'));
  assert.ok(nonPurgeableBlock.includes('disabled'));
  assert.equal(nonPurgeableBlock.includes('submitCommand'), false);

  // Unmodelled tree rows render a disabled checkbox with a neutral unavailable
  // tooltip (no per-type tag); the modeled rows list real candidates.
  const treeBlock = dialog.slice(
    dialog.indexOf('purge.tree.named_not_used'),
    dialog.indexOf('purge-preview-heading'),
  );
  assert.ok(treeBlock.includes("title={t('purge.unavailable')}"));
  assert.equal(treeBlock.includes('purge-dialog__tag'), false, 'no Not-modelled tag');
  assert.equal(treeBlock.includes('purge-dialog__tree-hint'), false, 'no tree hint');
  assert.ok(treeBlock.includes('<input type="checkbox" disabled aria-label={t(row.labelKey)} />'));
  assert.ok(treeBlock.includes('purgeKindCandidates(candidates, candidateKind)'));
  assert.ok(treeBlock.includes('purgeKindCheckState(candidates, candidateKind, checked)'));
  assert.ok(treeBlock.includes('className="purge-dialog__tree-row is-item"'));
  assert.ok(treeBlock.includes('purgeCandidateKey(candidate.kind, candidate.name)'));

  // Help is disabled with the neutral unavailable title; footer actions gate on
  // the model.
  assert.match(
    dialog,
    /<Button\s+size="xs"\s+disabled\s+title=\{t\('purge\.unavailable'\)\}>\s*\{t\('purge\.help'\)\}\s*<\/Button>/,
  );
  assert.ok(dialog.includes('disabled={!canChecked}'));
  assert.ok(dialog.includes('disabled={!canAll}'));
  assert.ok(dialog.includes('purgeCheckedAllowed(candidates, checked, documentOpen, busy)'));
  assert.ok(dialog.includes('purgeAllAllowed(documentOpen, busy)'));
  assert.ok(dialog.includes('view === \'purgeable\' && readyToCheck'));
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
  assert.ok(css.includes('.purge-dialog__tree-row.is-item'));
  assert.ok(css.includes('.purge-dialog__reason'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
  assert.equal(css.includes('AutoCAD'), false, 'no vendor copy in the stylesheet');
  assert.equal(css.includes('2024'), false, 'no year copy in the stylesheet');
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

test('the Purge catalog keys exist in both languages with matching placeholders and no vendor copy', () => {
  const keys = [
    'purge.title', 'purge.tabs_label', 'purge.tab.purgeable', 'purge.tab.non_purgeable',
    'purge.tree.named_not_used', 'purge.tree.named_in_use', 'purge.tree.all_items',
    'purge.loading', 'purge.retry',
    'purge.candidates_error', 'purge.item_invalid_name', 'purge.nonpurgeable.empty',
    'purge.type.blocks', 'purge.type.detail_view_style', 'purge.type.dimension_styles',
    'purge.type.groups', 'purge.type.layers', 'purge.type.linetypes', 'purge.type.materials',
    'purge.type.mline_styles', 'purge.type.multileader_styles', 'purge.type.plot_styles',
    'purge.type.section_view_style', 'purge.type.shapes', 'purge.type.table_styles',
    'purge.type.text_styles', 'purge.type.visual_styles',
    'purge.type.command_hint',
    'purge.preview.title', 'purge.preview.placeholder',
    'purge.options.title', 'purge.options.confirm_each', 'purge.options.nested',
    'purge.unnamed.title', 'purge.unnamed.zero_length', 'purge.unnamed.empty_text',
    'purge.unnamed.orphaned',
    'purge.nonpurgeable.reasons',
    'purge.nonpurgeable.reasons_pending', 'purge.nonpurgeable.details',
    'purge.nonpurgeable.named_item', 'purge.nonpurgeable.size',
    'purge.nonpurgeable.usage_count', 'purge.nonpurgeable.select_objects',
    'purge.unavailable',
    'purge.reason.layer_default_undeletable', 'purge.reason.layer_in_use',
    'purge.reason.block_in_use', 'purge.reason.style_standard_undeletable',
    'purge.reason.style_in_use', 'purge.reason.linetype_continuous_undeletable',
    'purge.reason.style_current_undeletable', 'purge.reason.group_in_use',
    'purge.reason.linetype_in_use',
    'purge.reason.dimstyle_standard_undeletable', 'purge.reason.dimstyle_in_use',
    'purge.reason.dimstyle_current_undeletable',
    'purge.reason.mleaderstyle_standard_undeletable',
    'purge.reason.mleaderstyle_in_use',
    'purge.reason.mleaderstyle_current_undeletable',
    'purge.reason.material_in_use', 'purge.reason.unknown',
    'purge.no_document', 'purge.checked', 'purge.all', 'purge.close', 'purge.help',
    'purge.checked_none', 'purge.submitted',
    'purge.submitted_hint', 'purge.error.failed',
  ];
  assert.equal(keys.length, 71);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  for (const key of Object.keys(zh).filter(name => name.startsWith('purge.'))) {
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `zh-CN ${key}`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `en ${key}`);
  }
  // Shared English labels.
  assert.equal(en['purge.title'], 'Purge');
  assert.equal(en['purge.tab.purgeable'], 'Purgeable Items');
  assert.equal(en['purge.tab.non_purgeable'], 'Find Non-Purgeable Items');
  assert.equal(en['purge.tree.named_not_used'], 'Named Items Not Used');
  assert.equal(en['purge.tree.named_in_use'], 'Named Items In Use');
  assert.equal(en['purge.tree.all_items'], 'All Items');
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
  assert.equal(en['purge.preview.placeholder'], 'No preview');
  assert.equal(en['purge.unavailable'], 'Currently unavailable');
  assert.equal(en['purge.nonpurgeable.reasons'], 'Possible Reasons');
  assert.equal(en['purge.nonpurgeable.details'], 'Details');
  assert.equal(en['purge.nonpurgeable.select_objects'], 'Select Objects');
});
