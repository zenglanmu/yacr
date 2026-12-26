// Round 132: the frontend selection gate distinguishes `LOFT CLOSED` (three
// closed sections) from bare `LOFT` (two).
//
// `LOFT CLOSED` is the argument form of the shared-base `LOFT` command; the host
// owns the semantics (`loft.closed_sections`) and the selected-profile rules.
// The frontend gate only stops an affordance that can only fail. The full
// command text is looked up first (case-insensitive, internal whitespace
// folded), then the bare-name table; invalid arguments stay refused by the
// argument grammar before any selection gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  admitCommandText, selectionRequirement, selectionRequirementMet,
  setCommandCatalog, unavailableReasonKey,
} from '../src/commands/commands.ts';
import { SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import { SELECTION_REQUIREMENTS_BY_TEXT } from '../src/commands/gating-selection.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { HOST_NAMES, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOFT_HINT = 'draw.kind.loft.hint';
const DOC = { documentLabel: 'fixture.dwg', loading: false };
const NO_DOCUMENT = { documentLabel: null, loading: false, selection: { count: 3 } };
const selected = count => ({ ...DOC, selection: { count } });

test('LOFT CLOSED has its own three-object row; bare LOFT keeps two', () => {
  assert.deepEqual({ ...SELECTION_REQUIREMENTS_BY_TEXT['LOFT CLOSED'] }, {
    count: 3,
    reasonKey: LOFT_HINT,
  });
  assert.ok(Object.isFrozen(SELECTION_REQUIREMENTS_BY_TEXT), 'the text table is frozen');
  assert.ok(Object.isFrozen(SELECTION_REQUIREMENTS_BY_TEXT['LOFT CLOSED']), 'the closed-loft row is frozen');
  assert.deepEqual(Object.keys(SELECTION_REQUIREMENTS_BY_TEXT), ['LOFT CLOSED']);
  assert.deepEqual({ ...SELECTION_REQUIREMENTS['LOFT'] }, { count: 2, reasonKey: LOFT_HINT });
  assert.equal(
    SELECTION_REQUIREMENTS['LOFT CLOSED'],
    undefined,
    'the bare-name table stays keyed by catalog command ids only',
  );
  for (const typed of ['LOFT CLOSED', 'loft closed', '  Loft   Closed  ', 'LOFT\tCLOSED']) {
    assert.deepEqual({ ...selectionRequirement(typed) }, { count: 3, reasonKey: LOFT_HINT }, typed);
  }
  for (const typed of ['LOFT', 'loft', '  LOFT  ']) {
    assert.deepEqual({ ...selectionRequirement(typed) }, { count: 2, reasonKey: LOFT_HINT }, typed);
  }
  assert.equal(
    selectionRequirement('LOFT OPEN'),
    null,
    'an invalid argument is refused by the grammar, not given a threshold',
  );
});

test('LOFT CLOSED needs three selected sections; bare LOFT still needs two', () => {
  assert.equal(selectionRequirementMet('LOFT CLOSED', selected(1)), false);
  assert.equal(selectionRequirementMet('LOFT CLOSED', selected(2)), false);
  assert.equal(selectionRequirementMet('LOFT CLOSED', selected(3)), true);
  assert.equal(selectionRequirementMet('LOFT CLOSED', selected(4)), true);
  assert.equal(selectionRequirementMet('loft   closed', selected(2)), false);
  assert.equal(selectionRequirementMet('loft   closed', selected(3)), true);
  assert.equal(selectionRequirementMet('LOFT CLOSED', NO_DOCUMENT), false);
  assert.equal(
    selectionRequirementMet('LOFT CLOSED', null),
    true,
    'no status is not evidence of an empty selection',
  );
  assert.equal(selectionRequirementMet('LOFT', selected(1)), false);
  assert.equal(selectionRequirementMet('LOFT', selected(2)), true);
});

test('the disabled-button hint resolves the full command text', () => {
  assert.equal(unavailableReasonKey('LOFT CLOSED', { status: selected(2) }), LOFT_HINT);
  assert.equal(unavailableReasonKey('loft   closed', { status: selected(2) }), LOFT_HINT);
  assert.equal(unavailableReasonKey('LOFT CLOSED', { status: selected(3) }), 'command.unsupported');
  assert.equal(unavailableReasonKey('LOFT CLOSED', { status: NO_DOCUMENT }), 'plot.no_document');
  assert.equal(unavailableReasonKey('LOFT', { status: selected(1) }), LOFT_HINT);
  assert.equal(unavailableReasonKey('LOFT', { status: selected(2) }), 'command.unsupported');
  assert.equal(unavailableReasonKey('LOFT OPEN', { status: selected(2) }), 'command.unsupported');
});

test('typed LOFT CLOSED is refused with two selected and admitted with three', () => {
  for (const typed of ['LOFT CLOSED', 'loft closed', '  LOFT CLOSED  ', 'LOFT  CLOSED', 'LOFT\tCLOSED']) {
    const refused = admitCommandText(typed, { status: selected(2), domain: 'mechanical' });
    assert.equal(refused.kind, 'unavailable', typed);
    assert.equal(refused.reasonKey, LOFT_HINT, typed);
    const admitted = admitCommandText(typed, { status: selected(3), domain: 'mechanical' });
    assert.equal(admitted.kind, 'admitted', typed);
    assert.equal(admitted.reasonKey, null, typed);
  }
  assert.equal(
    admitCommandText('LOFT CLOSED', { status: selected(3), domain: 'mechanical' }).command,
    'LOFT CLOSED',
  );
  assert.equal(
    admitCommandText('LOFT  CLOSED', { status: selected(3), domain: 'mechanical' }).command,
    'LOFT  CLOSED',
    'the host wire text keeps the typed spacing',
  );
  assert.deepEqual(admitCommandText('LOFT', { status: selected(2), domain: 'mechanical' }), {
    kind: 'admitted',
    command: 'LOFT',
    reasonKey: null,
  });
  assert.equal(admitCommandText('LOFT', { status: selected(1), domain: 'mechanical' }).reasonKey, LOFT_HINT);
  assert.equal(
    admitCommandText('LOFT CLOSED', { status: NO_DOCUMENT, domain: 'mechanical' }).reasonKey,
    'plot.no_document',
  );
  for (const typed of ['LOFT OPEN', 'LOFT CLOSED X', 'LOFT FOO']) {
    assert.deepEqual(admitCommandText(typed, { status: selected(3), domain: 'mechanical' }), {
      kind: 'unsupported',
      command: typed,
      reasonKey: 'command.unsupported',
    });
  }
});

test('the ribbon and menu rows dispatch the full text through the same gate', async () => {
  const features = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.features');
  assert.ok(features, 'the Features tab exists');
  const featurePanel = features.panels.find(panel => panel.id === 'mechanical.feature.base');
  assert.ok(featurePanel, 'the feature base panel exists');
  const row = featurePanel.items.find(item => item.id === 'mechanical.loft_closed');
  assert.ok(row, 'the Closed Loft ribbon row exists');
  assert.equal(row.command, 'LOFT CLOSED');
  assert.equal(row.hintKey, LOFT_HINT);

  const insert = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.insert');
  assert.ok(insert, 'the Insert menu exists');
  const menuPanel = insert.panels.find(panel => panel.id === 'mechanical.menu.insert_feature');
  assert.ok(menuPanel, 'the Insert > Feature panel exists');
  const menuRow = menuPanel.items.find(item => item.id === 'mechanical.menu.loft_closed');
  assert.ok(menuRow, 'the Closed Loft menu row exists');
  assert.equal(menuRow.command, 'LOFT CLOSED');
  assert.equal(menuRow.hintKey, LOFT_HINT);

  // `itemEnabled` uses `shell.canCommand(item.command)` and the disabled text
  // uses `unavailableReasonKey(item.command, ...)` — both receive this full text.
  for (const command of [row.command, menuRow.command]) {
    assert.equal(
      admitCommandText(command, { status: selected(2), domain: 'mechanical' }).kind,
      'unavailable',
    );
    assert.equal(
      admitCommandText(command, { status: selected(3), domain: 'mechanical' }).kind,
      'admitted',
    );
    assert.equal(unavailableReasonKey(command, { status: selected(2) }), LOFT_HINT);
  }
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(
    ribbon.includes(': item.command ? shell.canCommand(item.command)'),
    'a ribbon command row is enabled only through the shared admission of its full text',
  );
  assert.ok(
    ribbon.includes('unavailableReasonKey(item.command, { status: shell.status, pending: shell.pending })'),
    'the disabled hint resolves the full command text',
  );
  const commandLine = await readModule('components/CommandLine.tsx');
  assert.ok(
    commandLine.includes('void shell.submitCommand(command);'),
    'the typed command line submits the whole typed line',
  );
});
