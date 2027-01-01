// The typed block-definition editor lines: `BEDIT <block-name>` /
// `-BEDIT <block-name>`, `BCLOSE SAVE|DISCARD` and `BSAVEAS <new-name>`. These
// pin the local grammar and admission only; the host owns block-name
// resolution and every `bedit.*`/`bclose.*`/`bsaveas.*` refusal.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  BLOCK_EDIT_ARGUMENT_COMMANDS, isBCloseArgument, isBSaveAsNameArgument, isBEditNameArgument,
} from '../src/commands/argument-block-edit-grammar.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true,
  gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, canSave: true,
  canPlot: true, canFit: true,
};

/** The exact line `commandTextForHost` would send for `typed`. */
function sent(typed: string): string {
  return commandTextForHost(splitCommandText(typed), typed);
}

test('BEDIT/-BEDIT keep the block name spelling and BCLOSE normalizes its option', () => {
  assert.equal(sent('bedit Door-A'), 'BEDIT Door-A');
  assert.equal(sent('-bedit Door-A'), '-BEDIT Door-A');
  assert.equal(sent('BEDIT  Hall Door '), 'BEDIT  Hall Door');
  assert.equal(sent('bclose save'), 'BCLOSE SAVE');
  assert.equal(sent('BCLOSE discard'), 'BCLOSE DISCARD');
  assert.equal(sent('bsaveas Door-Copy'), 'BSAVEAS Door-Copy');
  assert.equal(sent('BSAVEAS  Hall Door '), 'BSAVEAS  Hall Door');
  // The rows sit right after WBLOCK/-WBLOCK in the shared table; BSAVEAS
  // follows BCLOSE (before SPLINEDIT).
  const keys = Object.keys(ARGUMENT_COMMANDS);
  const at = keys.indexOf('-WBLOCK');
  assert.deepEqual(keys.slice(at, at + 7), ['-WBLOCK', 'BEDIT', '-BEDIT', 'BCLOSE', 'BSAVEAS', 'SPLINEDIT', 'GEOGRAPHICLOCATION']);
  assert.deepEqual(Object.keys(BLOCK_EDIT_ARGUMENT_COMMANDS), ['BEDIT', '-BEDIT', 'BCLOSE', 'BSAVEAS']);
});

test('the local predicate mirrors the host grammar shape', () => {
  assert.equal(isBEditNameArgument('Door A'), true);
  assert.equal(isBEditNameArgument('  Door-A  '), true);
  for (const refused of ['', '   ', 'Door\nA', 'Door\rA']) {
    assert.equal(isBEditNameArgument(refused), false, JSON.stringify(refused));
  }
  for (const admitted of ['SAVE', 'save', 'DISCARD', 'discard', ' discard ']) {
    assert.equal(isBCloseArgument(admitted), true, admitted);
  }
  for (const refused of ['', 'CANCEL', 'SAVE DISCARD', 'SAVED']) {
    assert.equal(isBCloseArgument(refused), false, JSON.stringify(refused));
  }
  assert.equal(isBSaveAsNameArgument('Door Copy'), true);
  assert.equal(isBSaveAsNameArgument('  Door-Copy  '), true);
  for (const refused of ['', '   ', 'Door\nA', 'Door\rA']) {
    assert.equal(isBSaveAsNameArgument(refused), false, JSON.stringify(refused));
  }
});

test('admission forwards the typed block-editor lines and refuses malformed tails locally', () => {
  assert.deepEqual(admitCommandText('BEDIT Door-A', { status: loaded }), {
    kind: 'admitted', command: 'BEDIT Door-A', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('-BEDIT Door-A', { status: loaded }), {
    kind: 'admitted', command: '-BEDIT Door-A', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('BCLOSE SAVE', { status: loaded }), {
    kind: 'admitted', command: 'BCLOSE SAVE', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('BSAVEAS Door-Copy', { status: loaded }), {
    kind: 'admitted', command: 'BSAVEAS Door-Copy', reasonKey: null,
  });
  // Bare spellings are admitted by name so the host answers the named
  // `bedit.needs_block` / `bclose.needs_option` refusals.
  assert.deepEqual(admitCommandText('BEDIT', { status: loaded }), {
    kind: 'admitted', command: 'BEDIT', reasonKey: null,
  });
  assert.deepEqual(admitCommandText('BCLOSE', { status: loaded }), {
    kind: 'admitted', command: 'BCLOSE', reasonKey: null,
  });
  // A bare BSAVEAS is admitted by name so the host answers `bsaveas.needs_name`.
  assert.deepEqual(admitCommandText('BSAVEAS', { status: loaded }), {
    kind: 'admitted', command: 'BSAVEAS', reasonKey: null,
  });
  assert.equal(admitCommandText('BCLOSE CANCEL', { status: loaded }).kind, 'unsupported');
  assert.equal(admitCommandText('BEDIT Door\nOther', { status: loaded }).kind, 'unsupported');
  assert.equal(admitCommandText('BSAVEAS Door\nOther', { status: loaded }).kind, 'unsupported');
  // No drawing open: the block editor is document-scoped.
  assert.equal(
    admitCommandText('BEDIT Door-A', { status: { documentLabel: null, loading: false } }).kind,
    'unavailable',
  );
});
