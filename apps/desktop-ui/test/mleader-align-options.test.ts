// R63: the bounded `MLEADERALIGN DISTRIBUTE` / `COLUMN` argument shapes.
//
// The predicate mirrors the host parser in
// `crates/cad-ui-core/src/session/commands/mledit_selector.rs`: the three
// existing modes keep their `[positive pitch]`, and the two R63 options add
// `DISTRIBUTE|D [positive pitch]` and `COLUMN|COL <positive count> <positive
// pitch>`, all mutually exclusive (one mode per invocation). Nothing semantic
// is decided here: the selected leaders, the column-count range, the pitch and
// the `mleaderalign.*` refusals stay the host's.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { readCatalog } from './helpers.ts';

const parse = ARGUMENT_COMMANDS.MLEADERALIGN.parse;

test('MLEADERALIGN admits the R63 DISTRIBUTE and COLUMN shapes and nothing else', () => {
  for (const admitted of [
    'LEFT', 'RIGHT', 'CENTER', 'L', 'R', 'C',
    'LEFT 2.5', 'DISTRIBUTE', 'D', 'DISTRIBUTE 7', 'd 0.5',
    'COLUMN 1 5', 'col 2 10', 'COLUMN 12 0.25',
  ]) {
    assert.equal(parse(admitted), true, admitted);
  }
  for (const refused of [
    '', 'TOP',
    'DISTRIBUTE 0', 'DISTRIBUTE -1', 'DISTRIBUTE +2', 'DISTRIBUTE 1e2',
    'DISTRIBUTE 2 3', 'DISTRIBUTE LEFT', 'DISTRIBUTE DISTRIBUTE',
    'COLUMN', 'COLUMN 2', 'COLUMN 0 10', 'COLUMN -2 10', 'COLUMN +2 10',
    'COLUMN 2.5 10', 'COLUMN two 10', 'COLUMN 2 0', 'COLUMN 2 -10',
    'COLUMN 2 +10', 'COLUMN 2 1e2', 'COLUMN 2 10 20', 'COLUMN 2 10 LEFT',
    'COLUMN 2 10 COLUMN 2 10', 'LEFT DISTRIBUTE', 'LEFT COLUMN 2 10',
    'COLUMN 184467440737095516160 10',
  ]) {
    assert.equal(parse(refused), false, refused);
  }
});

test('both locales name the DISTRIBUTE and COLUMN options in the MLEADERALIGN hint', async () => {
  for (const locale of ['en', 'zh-CN']) {
    const catalog = await readCatalog(locale);
    const hint = catalog['draw.kind.mleaderalign.hint'];
    assert.equal(typeof hint, 'string', locale);
    assert.match(hint, /DISTRIBUTE/);
    assert.match(hint, /COLUMN/);
  }
});
