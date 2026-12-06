// `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the typed block-attribute file lanes.
//
// The host owns the file access and the semantic refusals (`attout.path` /
// `attin.path`, `attout.no_selection`, `attin.header`, `unsupported-runtime:
// attout` / `attin`). This suite pins only the local admission shape: the path is
// the whole trimmed remainder with a case-insensitive `.csv` extension, a bare
// selector is not a command, and a malformed path never reaches IPC.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { isAttributeFilePathArgument } from '../src/commands/argument-attribute-grammar.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const UNSUPPORTED = 'command.unsupported';

test('ATTOUT and ATTIN admit one typed .csv path', () => {
  for (const line of ['ATTOUT block-attributes.csv', 'ATTIN block-attributes.csv']) {
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'admitted', `${line}: ${JSON.stringify(admission)}`);
    assert.equal(admission.command, line);
  }
});

test('the path may contain spaces and the extension is case-insensitive', () => {
  for (const line of ['ATTOUT /tmp/Quarterly Report.CSV', 'attin /tmp/Quarterly Report.CSV']) {
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'admitted', `${line}: ${JSON.stringify(admission)}`);
  }
  // The typed path survives normalization; only the selector is upper-cased.
  assert.equal(
    admitCommandText('attout /tmp/Quarterly Report.CSV', { status: DOC }).command,
    'ATTOUT /tmp/Quarterly Report.CSV',
  );
  assert.equal(isAttributeFilePathArgument('  C:\\Temp\\My File.CsV  '), true);
});

test('a bare ATTOUT/ATTIN is not a command', () => {
  for (const id of ['ATTOUT', 'ATTIN']) {
    const admission = admitCommandText(id, { status: DOC });
    assert.equal(admission.kind, 'unsupported', id);
    assert.equal(admission.reasonKey, UNSUPPORTED, id);
  }
});

test('a path outside the grammar is refused before IPC', () => {
  for (const line of [
    'ATTOUT block-attributes.txt',
    'ATTIN block-attributes.txt',
    'ATTOUT ',
    'ATTIN ',
    'ATTOUT bad\0.csv',
    'ATTIN bad\0.csv',
  ]) {
    const admission = admitCommandText(line, { status: DOC });
    assert.equal(admission.kind, 'unsupported', `${JSON.stringify(line)}: ${JSON.stringify(admission)}`);
    assert.equal(admission.reasonKey, UNSUPPORTED, JSON.stringify(line));
  }
  for (const path of ['', '   ', 'plan.txt', 'plan', '\0.csv']) {
    assert.equal(isAttributeFilePathArgument(path), false, JSON.stringify(path));
  }
  assert.equal(isAttributeFilePathArgument('plan.csv'), true);
});
