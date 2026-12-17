// `POINTCLOUDATTACH <path> [<x> <y> <z> [<scale>]]` admission on the command
// line. The host owns the file read/decode/UCS placement; the chrome only
// checks the documented shape and preserves the path's spelling.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog, splitCommandText } from '../src/commands/commands.ts';
import { commandTextForHost } from '../src/commands/command-text.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { isPointCloudAttachArgument } from '../src/commands/argument-pointcloud-grammar.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

test('POINTCLOUDATTACH admits a path and optional UCS-local origin/scale', () => {
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz'), true);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz 10 -2.5 3'), true);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz 10 -2.5 3 0.001'), true);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz 10 20'), false);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz 10 20 30 1 2'), false);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz x 20 30'), false);
  assert.equal(isPointCloudAttachArgument('clouds/Survey.xyz 1 2 3 0'), true);
});

test('the command line admits both spellings and keeps a mixed-case path', () => {
  for (const id of ['POINTCLOUDATTACH', '-POINTCLOUDATTACH']) {
    assert.ok(HOST_NAMES.includes(id), id);
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(id), id);
    assert.deepEqual(
      admitCommandText(`${id} C:\\Scans\\Site.PTS 1 2 3 0.5`, { status: DOC }),
      { kind: 'admitted', command: `${id} C:\\Scans\\Site.PTS 1 2 3 0.5`, reasonKey: null },
      id,
    );
    assert.equal(
      admitCommandText(`${id} C:\\Scans\\Site.PTS`, { status: NO_DOC }).reasonKey,
      'plot.no_document',
      id,
    );
    assert.equal(
      admitCommandText(`${id} C:\\Scans\\Site.PTS 1 2`, { status: DOC }).kind,
      'unsupported',
      id,
    );
  }
});

test('the case-preserving host text keeps the path spelling', () => {
  const split = splitCommandText('pointcloudattach Clouds/Survey.xyz 1 2 3');
  assert.equal(
    commandTextForHost(split, 'pointcloudattach Clouds/Survey.xyz 1 2 3'),
    'POINTCLOUDATTACH Clouds/Survey.xyz 1 2 3',
  );
});
