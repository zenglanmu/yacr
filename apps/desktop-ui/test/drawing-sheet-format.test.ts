// `MAKEDRAWING [A4|A3|A2|A1|A0]` / `NEWSHEET [A4|A3|A2|A1|A0]`: local syntax
// only. The host owns sheet creation, the paper frame and the payload refusal.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

test('MAKEDRAWING and NEWSHEET accept one optional A-series format', () => {
  for (const selector of ['MAKEDRAWING', 'NEWSHEET']) {
    const spec = ARGUMENT_COMMANDS[selector];
    assert.ok(spec, `${selector} has an argument row`);
    assert.equal(spec.requiresArgument, undefined, `${selector} keeps its bare command`);
    for (const token of ['A4', 'a4', 'A3', 'a2', 'A1', 'a0', '  A3  ']) {
      assert.equal(spec.parse(token), true, `${selector} ${token}`);
    }
    for (const argument of ['', 'A5', 'A4 X', 'A', 'A40', 'A4,A3']) {
      assert.equal(spec.parse(argument), false, `${selector} ${JSON.stringify(argument)}`);
    }
  }
});
