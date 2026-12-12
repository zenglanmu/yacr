'use strict';

/*
 * Shared result/evidence helpers for one conformance check.
 *
 * Every check returns the same shape: `{ status, expected, observed, evidence }`.
 * Keeping the constructors and the evidence path here lets the check file stay
 * focused on behaviour.
 */

const path = require('node:path');

function evidencePath(ctx, name) {
  if (!ctx.evidenceDir) return null;
  return path.join(ctx.evidenceDir, `${ctx.commandId}-${name}.png`);
}

function pass(expected, observed, evidence = null) {
  return { status: 'pass', expected, observed, evidence };
}

function fail(expected, observed, evidence = null) {
  return { status: 'fail', expected, observed, evidence };
}

function commandEntryFailure(command, entry) {
  return fail(
    { commandOffered: true },
    {
      command,
      mode: 'command-line-entry',
      submitted: false,
      completionRows: entry.rows,
      note: 'the command line has no exact completion row for this name; Enter would submit a different command',
    },
  );
}

module.exports = { evidencePath, pass, fail, commandEntryFailure };
