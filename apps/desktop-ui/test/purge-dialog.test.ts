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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

const CANDIDATES: readonly PurgeCandidate[] = [
  { kind: 'block', name: 'UNUSED', purgeable: true, reason: null },
  { kind: 'block', name: 'USED', purgeable: false, reason: 'block.in_use' },
  { kind: 'dimstyle', name: 'ISO', purgeable: true, reason: null },
  { kind: 'dimstyle', name: 'Standard', purgeable: false, reason: 'dimstyle.standard_undeletable' },
  { kind: 'group', name: 'EMPTY_GRP', purgeable: true, reason: null },
  { kind: 'group', name: 'USED_GRP', purgeable: false, reason: 'group.in_use' },
  { kind: 'layer', name: 'My Layer', purgeable: true, reason: null },
  { kind: 'layer', name: 'DOORS', purgeable: true, reason: null },
  { kind: 'layer', name: '0', purgeable: false, reason: 'layer.default_undeletable' },
  { kind: 'linetype', name: 'DASHED', purgeable: true, reason: null },
  { kind: 'material', name: 'Blue', purgeable: true, reason: null },
  { kind: 'material', name: 'Red', purgeable: false, reason: 'material.in_use' },
  { kind: 'mleaderstyle', name: 'LDR', purgeable: true, reason: null },
  { kind: 'mleaderstyle', name: 'Standard', purgeable: false, reason: 'mleaderstyle.standard_undeletable' },
  { kind: 'style', name: 'NOTES', purgeable: true, reason: null },
  { kind: 'style', name: 'CURRENT', purgeable: false, reason: 'style.current_undeletable' },
];

const PURGEABLE_KEYS = [
  purgeCandidateKey('block', 'UNUSED'),
  purgeCandidateKey('dimstyle', 'ISO'),
  purgeCandidateKey('group', 'EMPTY_GRP'),
  purgeCandidateKey('layer', 'My Layer'),
  purgeCandidateKey('layer', 'DOORS'),
  purgeCandidateKey('linetype', 'DASHED'),
  purgeCandidateKey('material', 'Blue'),
  purgeCandidateKey('mleaderstyle', 'LDR'),
  purgeCandidateKey('style', 'NOTES'),
];

test('bare PURGE is the dialog selector while typed PURGE <KIND> [<name>...] stays the host command', () => {
  assert.equal(isPurgeDialogCommand('PURGE'), true);
  assert.equal(isPurgeDialogCommand(' purge '), true);
  assert.equal(isPurgeDialogCommand('PURGE LAYER'), false);
  assert.equal(isPurgeDialogCommand('PURGE BLOCK'), false);
  assert.equal(isPurgeDialogCommand('PURGE LAYER "My Layer"'), false);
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
  assert.equal(localSelectorFor('PURGE GROUP', 'desktop'), null);
  assert.equal(localSelectorFor('PURGE LAYER "My Layer"', 'desktop'), null);
  assert.equal(localSelectorFor('PURGEAECDATA', 'desktop'), null);
  assert.equal(localSelectorFor('-PURGE', 'desktop'), null);

  // PURGE is an argument command with the eight host kinds, whole-category and
  // per-name forms; an unknown kind, empty name or unbalanced quote is refused.
  for (const kind of ['LAYER', 'BLOCK', 'STYLE', 'LINETYPE', 'DIMSTYLE', 'MLEADERSTYLE', 'MATERIAL', 'GROUP']) {
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(kind), true, kind);
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(` ${kind.toLowerCase()} `), true, kind);
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(`${kind} EXTRA`), true, `${kind} name`);
    assert.equal(ARGUMENT_COMMANDS.PURGE.parse(`${kind} "My Layer" OTHER`), true, `${kind} quoted`);
  }
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('ALL'), false);
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('WIDGET X'), false);
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('LAYER ""'), false);
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('LAYER "unterminated'), false);

  // Per-name objects are stored case-sensitively: the typed tail is forwarded
  // unchanged while the selector itself is upper-cased.
  assert.equal(ARGUMENT_COMMANDS.PURGE.parse('LAYER MixedCase'), true);
  const typed = 'purge layer "My Layer" DOORS';
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    'PURGE layer "My Layer" DOORS',
  );
  assert.equal(
    commandTextForHost(splitCommandText('PURGE LAYER'), 'PURGE LAYER'),
    'PURGE LAYER',
  );
});

test('the two views and the fifteen-type tree order are pinned with eight modelled categories', () => {
  assert.deepEqual(PURGE_TABS.map(tab => tab.id), ['purgeable', 'nonPurgeable']);
  assert.deepEqual(PURGE_TABS.map(tab => tab.labelKey), [
    'purge.tab.purgeable', 'purge.tab.non_purgeable',
  ]);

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

  // Exactly eight modelled, checkable categories, in tree order.
  assert.deepEqual(PURGE_MODELED_ROWS.map(row => row.key), [
    'blocks', 'dimension_styles', 'groups', 'layers', 'linetypes', 'materials',
    'multileader_styles', 'text_styles',
  ]);
  assert.deepEqual(PURGE_MODELED_KINDS, [
    'BLOCK', 'DIMSTYLE', 'GROUP', 'LAYER', 'LINETYPE', 'MATERIAL', 'MLEADERSTYLE', 'STYLE',
  ]);
  assert.deepEqual(PURGE_MODELED_ROWS.map(row => row.kind), [
    'BLOCK', 'DIMSTYLE', 'GROUP', 'LAYER', 'LINETYPE', 'MATERIAL', 'MLEADERSTYLE', 'STYLE',
  ]);
  assert.deepEqual(PURGE_MODELED_ROWS.map(row => row.candidateKind), [
    'block', 'dimstyle', 'group', 'layer', 'linetype', 'material', 'mleaderstyle', 'style',
  ]);
  assert.equal(PURGE_TYPE_ROWS.filter(row => row.kind === null).length, 7);
  for (const row of PURGE_TYPE_ROWS) {
    assert.equal(row.status, row.kind === null ? 'unmodeled' : 'modeled', row.key);
    assert.equal(row.candidateKind === null, row.kind === null, row.key);
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.equal(typeof zh[row.labelKey], 'string', `zh ${row.labelKey}`);
    assert.ok(en[row.labelKey].trim() && zh[row.labelKey].trim(), row.labelKey);
  }

  // Options (2 rows) and Purge Unnamed Objects (3 rows) stay placeholders.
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

test('the candidate read normalises real rows, drops malformed kinds and keeps the host order', async () => {
  assert.equal(PURGE_CANDIDATES_COMMAND, 'cad_purge_candidates');
  const parsed = parsePurgeCandidatesAnswer({
    revision: 12,
    candidates: [
      { kind: 'block', name: 'UNUSED', purgeable: true, reason: null },
      { kind: 'layer', name: 'WALLS', purgeable: false, reason: 'layer.in_use' },
      { kind: 'group', name: 'EMPTY', purgeable: true, reason: null },
      { kind: 'table', name: 'NOT_A_KIND', purgeable: true, reason: null },
      { kind: 'dimstyle', name: 'ISO', purgeable: true, reason: null },
      { kind: 'material', name: 'Blue', purgeable: true, reason: null },
      { kind: 'mleaderstyle', name: 'LDR', purgeable: true, reason: null },
      { kind: 'style', name: '', purgeable: true, reason: null },
      { kind: 'style', name: 'NOTES', purgeable: 'yes', reason: 5 },
      { kind: 'block', name: 'UNUSED', purgeable: true, reason: null },
    ],
  });
  assert.equal(parsed.revision, 12);
  assert.deepEqual(parsed.candidates, [
    { kind: 'block', name: 'UNUSED', purgeable: true, reason: null },
    { kind: 'layer', name: 'WALLS', purgeable: false, reason: 'layer.in_use' },
    { kind: 'group', name: 'EMPTY', purgeable: true, reason: null },
    { kind: 'dimstyle', name: 'ISO', purgeable: true, reason: null },
    { kind: 'material', name: 'Blue', purgeable: true, reason: null },
    { kind: 'mleaderstyle', name: 'LDR', purgeable: true, reason: null },
    { kind: 'style', name: 'NOTES', purgeable: false, reason: null },
  ]);
  assert.deepEqual(parsePurgeCandidatesAnswer(null), { revision: 0, candidates: [] });
  assert.deepEqual(parsePurgeCandidatesAnswer({ revision: -1, candidates: 'no' }), {
    revision: 0,
    candidates: [],
  });

  const source = await readModule('commands/purge-dialog.ts');
  assert.ok(source.includes('await invoke(PURGE_CANDIDATES_COMMAND)'));
  let seen: unknown = null;
  const fakeInvoke = async (command: string, args?: unknown) => {
    seen = { command, args };
    return {
      revision: 3,
      candidates: [{ kind: 'layer', name: 'DOORS', purgeable: true }],
    };
  };
  const result = await readPurgeCandidates(fakeInvoke as never);
  assert.deepEqual(seen, { command: 'cad_purge_candidates', args: undefined });
  assert.deepEqual(result, {
    revision: 3,
    candidates: [{ kind: 'layer', name: 'DOORS', purgeable: true, reason: null }],
  });
});

test('selection helpers split purgeable and non-purgeable rows and build per-name lines', () => {
  const purgeable = purgeableCandidates(CANDIDATES);
  assert.deepEqual(purgeable.map(candidate => candidate.name), [
    'UNUSED', 'ISO', 'EMPTY_GRP', 'My Layer', 'DOORS', 'DASHED', 'Blue', 'LDR', 'NOTES',
  ]);
  assert.deepEqual(
    nonPurgeableCandidates(CANDIDATES).map(candidate => candidate.name),
    ['USED', 'Standard', 'USED_GRP', '0', 'Red', 'Standard', 'CURRENT'],
  );
  assert.deepEqual(
    purgeKindCandidates(CANDIDATES, 'layer').map(candidate => candidate.name),
    ['My Layer', 'DOORS'],
  );
  assert.deepEqual(purgeSelectionKeys(CANDIDATES), PURGEABLE_KEYS);

  // Select part of the eight real categories: one line per category with checked
  // items, in tree order; non-purgeable rows and unknown selections are ignored.
  assert.deepEqual(
    purgeCheckedCommands(CANDIDATES, [
      purgeCandidateKey('style', 'NOTES'),
      purgeCandidateKey('material', 'Blue'),
      purgeCandidateKey('dimstyle', 'ISO'),
      purgeCandidateKey('group', 'EMPTY_GRP'),
      purgeCandidateKey('mleaderstyle', 'LDR'),
      purgeCandidateKey('layer', 'My Layer'),
      purgeCandidateKey('block', 'USED'),
      purgeCandidateKey('block', 'UNUSED'),
      'gone\u0000X',
    ]),
    [
      'PURGE BLOCK UNUSED',
      'PURGE DIMSTYLE ISO',
      'PURGE GROUP EMPTY_GRP',
      'PURGE LAYER "My Layer"',
      'PURGE MATERIAL Blue',
      'PURGE MLEADERSTYLE LDR',
      'PURGE STYLE NOTES',
    ],
  );
  assert.deepEqual(purgeCheckedCommands(CANDIDATES, []), []);
  assert.deepEqual(purgeCheckedCommands(CANDIDATES, null), []);
  const invalid: readonly PurgeCandidate[] = [
    ...CANDIDATES,
    { kind: 'block', name: 'bad"name', purgeable: true, reason: null },
  ];
  assert.equal(
    purgeCheckedCommands(invalid, [purgeCandidateKey('block', 'bad"name')]),
    null,
    'an untokenizable checked name disables submit instead of dropping it',
  );
  assert.equal(purgeNameToken('My Layer'), '"My Layer"');
  assert.equal(purgeNameToken('PLAIN'), 'PLAIN');
  assert.equal(purgeNameToken(' bad'), '" bad"');
  assert.equal(purgeNameToken('bad"name'), null);
  assert.equal(purgeNameToken('bad\nname'), null);
  assert.equal(purgeNameToken('   '), null);
  assert.equal(purgeNameToken(7), null);

  assert.deepEqual(purgeAllCommands(), [
    'PURGE BLOCK', 'PURGE DIMSTYLE', 'PURGE GROUP', 'PURGE LAYER',
    'PURGE LINETYPE', 'PURGE MATERIAL', 'PURGE MLEADERSTYLE', 'PURGE STYLE',
  ]);
  for (const line of [...purgeAllCommands(), ...(purgeCheckedCommands(CANDIDATES, PURGEABLE_KEYS) ?? [])]) {
    assert.match(line, /^PURGE (BLOCK|DIMSTYLE|GROUP|LAYER|LINETYPE|MATERIAL|MLEADERSTYLE|STYLE)/);
    assert.equal(line, line.trim(), 'no trailing whitespace');
    assert.notEqual(line, 'PURGE');
  }
  assert.equal(purgeAllCommands().includes('PURGE'), false);
});

test('checked state and footer gates follow candidates, document and busy', () => {
  assert.equal(purgeCheckedCount(CANDIDATES, PURGEABLE_KEYS), 9);
  assert.equal(purgeCheckedItems(CANDIDATES, PURGEABLE_KEYS).length, 9);
  assert.equal(purgeRootCheckState(CANDIDATES, []), 'none');
  assert.equal(purgeRootCheckState(CANDIDATES, ['BLOCK']), 'none');
  assert.equal(purgeRootCheckState(CANDIDATES, [purgeCandidateKey('block', 'UNUSED')]), 'partial');
  assert.equal(purgeRootCheckState(CANDIDATES, PURGEABLE_KEYS), 'all');
  assert.equal(purgeRootCheckState(CANDIDATES, purgeSelectionKeys(purgeableCandidates(CANDIDATES))), 'all');
  assert.equal(purgeKindCheckState(CANDIDATES, 'layer', []), 'none');
  assert.equal(purgeKindCheckState(CANDIDATES, 'layer', [purgeCandidateKey('layer', 'DOORS')]), 'partial');
  assert.equal(
    purgeKindCheckState(CANDIDATES, 'layer', [
      purgeCandidateKey('layer', 'DOORS'),
      purgeCandidateKey('layer', 'My Layer'),
    ]),
    'all',
  );
  assert.equal(purgeKindCheckState(CANDIDATES, 'style', []), 'none');
  assert.equal(purgeKindCheckState(CANDIDATES, 'group', [purgeCandidateKey('group', 'EMPTY_GRP')]), 'all');

  assert.equal(purgeCheckedAllowed(CANDIDATES, PURGEABLE_KEYS, true, false), true);
  assert.equal(purgeCheckedAllowed(CANDIDATES, [], true, false), false);
  assert.equal(purgeCheckedAllowed(CANDIDATES, PURGEABLE_KEYS, false, false), false, 'needs an open drawing');
  assert.equal(purgeCheckedAllowed(CANDIDATES, PURGEABLE_KEYS, true, true), false, 'busy blocks re-entry');
  assert.equal(
    purgeCheckedAllowed(
      [...CANDIDATES, { kind: 'block', name: 'bad"name', purgeable: true, reason: null }],
      [purgeCandidateKey('block', 'bad"name')],
      true,
      false,
    ),
    false,
    'an untokenizable name disables submit',
  );
  assert.equal(purgeAllAllowed(true, false), true);
  assert.equal(purgeAllAllowed(false, false), false);
  assert.equal(purgeAllAllowed(true, true), false);
});

test('non-purgeable rows expose stable reason codes and catalog explanations', () => {
  assert.equal(purgeReasonKey('layer.default_undeletable'), 'purge.reason.layer_default_undeletable');
  assert.equal(purgeReasonKey('layer.in_use'), 'purge.reason.layer_in_use');
  assert.equal(purgeReasonKey('block.in_use'), 'purge.reason.block_in_use');
  assert.equal(purgeReasonKey('style.standard_undeletable'), 'purge.reason.style_standard_undeletable');
  assert.equal(purgeReasonKey('style.in_use'), 'purge.reason.style_in_use');
  assert.equal(purgeReasonKey('style.current_undeletable'), 'purge.reason.style_current_undeletable');
  assert.equal(purgeReasonKey('linetype.continuous_undeletable'), 'purge.reason.linetype_continuous_undeletable');
  assert.equal(purgeReasonKey('linetype.in_use'), 'purge.reason.linetype_in_use');
  assert.equal(purgeReasonKey('dimstyle.standard_undeletable'), 'purge.reason.dimstyle_standard_undeletable');
  assert.equal(purgeReasonKey('dimstyle.in_use'), 'purge.reason.dimstyle_in_use');
  assert.equal(purgeReasonKey('dimstyle.current_undeletable'), 'purge.reason.dimstyle_current_undeletable');
  assert.equal(purgeReasonKey('mleaderstyle.standard_undeletable'), 'purge.reason.mleaderstyle_standard_undeletable');
  assert.equal(purgeReasonKey('mleaderstyle.in_use'), 'purge.reason.mleaderstyle_in_use');
  assert.equal(purgeReasonKey('mleaderstyle.current_undeletable'), 'purge.reason.mleaderstyle_current_undeletable');
  assert.equal(purgeReasonKey('material.in_use'), 'purge.reason.material_in_use');
  assert.equal(purgeReasonKey('group.in_use'), 'purge.reason.group_in_use');
  assert.equal(purgeReasonKey('other.code'), 'purge.reason.unknown');
  assert.equal(purgeReasonKey(null), 'purge.reason.unknown');
  assert.deepEqual(purgeReasonCodes(CANDIDATES), [
    'block.in_use', 'dimstyle.standard_undeletable', 'group.in_use',
    'layer.default_undeletable', 'material.in_use',
    'mleaderstyle.standard_undeletable', 'style.current_undeletable',
  ]);
  for (const [code, key] of Object.entries(PURGE_REASON_KEYS)) {
    assert.equal(typeof en[key], 'string', `en ${code} -> ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${code} -> ${key}`);
    assert.ok(en[key].trim() && zh[key].trim(), key);
  }
  assert.equal(typeof en['purge.reason.unknown'], 'string');
  assert.equal(typeof zh['purge.reason.unknown'], 'string');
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
