// Split out of `purge-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { CANDIDATES, CJK, PURGEABLE_KEYS, en, zh };
