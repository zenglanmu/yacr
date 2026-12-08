// Contract tests for what the SQL console's Run press executes.
//
// The rule lives in `src/sql/selection.ts` so it can be pinned without a DOM:
// a non-blank selection wins, everything else falls back to the whole script.
import test from 'node:test';
import assert from 'node:assert/strict';
import { selectedStatement } from '../src/sql/selection.ts';
import { readCss, readModule } from './helpers.ts';

const SCRIPT = 'SELECT 1;\nSELECT 2;\n';

test('a non-blank selection runs instead of the whole script', () => {
  assert.equal(selectedStatement(SCRIPT, 0, 9), 'SELECT 1;');
  assert.equal(selectedStatement(SCRIPT, 10, 19), 'SELECT 2;');
});

test('a missing, blank or reversed selection falls back to the whole script', () => {
  assert.equal(selectedStatement(SCRIPT, 4, 4), SCRIPT, 'a caret is not a selection');
  assert.equal(selectedStatement(SCRIPT, 10, 0), 'SELECT 1;\n', 'a reversed range is normalised');
  assert.equal(selectedStatement(SCRIPT, 9, 10), SCRIPT, 'a whitespace-only selection runs everything');
  assert.equal(selectedStatement(SCRIPT, -5, 8), 'SELECT 1', 'out-of-range offsets are clamped');
  assert.equal(selectedStatement(SCRIPT, Number.NaN, 4), SCRIPT);
});

test('Run and Ctrl+Enter both take the selection path', async () => {
  const source = await readModule('sql/SqlConsole.tsx');
  assert.ok(source.includes("import { selectedStatement } from './selection.ts';"));
  assert.ok(source.includes('selectedStatement(node.value, node.selectionStart, node.selectionEnd)'));
  const occurrences = source.match(/void execute\(statementToRun\(\)\)/g) ?? [];
  assert.equal(occurrences.length, 2, 'the click and Ctrl+Enter share the same target');
});

test('the running state spins and keeps Run disabled', async () => {
  const source = await readModule('sql/SqlConsole.tsx');
  assert.ok(source.includes('disabled={busy || text.trim().length === 0}'));
  assert.ok(source.includes('aria-busy={busy}'));
  assert.ok(source.includes('<Icon name="spinner" size={14} className="spin" />'));
  assert.ok(source.includes("t('sql.running')"));
  const css = await readCss();
  assert.match(css, /\.sql-console__actions button \{[^}]*display: inline-flex/);
});
