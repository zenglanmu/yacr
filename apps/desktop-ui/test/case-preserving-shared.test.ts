// Round 215: the shared-base typed lines round 214 admitted carry user data in
// their tail (`ACADINFO <path.json>`, `HATCH PATTERNFILE <path.pat> [<name>]`,
// `MLEADER` style/block names and annotation text, `TEXT3D` font/text, `SHAPE`
// name, `MINSERT` block name, `VPLAYER` layer names). `commandTextForHost`
// forwards the tail byte for byte for those selectors while the selector stays
// upper-cased; `splitCommandText` keeps the shared upper-case normal form.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 2 },
};

/** The exact line `commandTextForHost` would send for `typed`. */
function sent(typed) {
  return commandTextForHost(splitCommandText(typed), typed);
}

test('splitCommandText keeps the shared upper-case normal form for these selectors', () => {
  assert.deepEqual(splitCommandText('acadinfo Report.Json'), {
    name: 'ACADINFO',
    argument: 'REPORT.JSON',
    text: 'ACADINFO REPORT.JSON',
  });
  assert.deepEqual(splitCommandText('minsert MyBlock 2 2 10 10 0 0'), {
    name: 'MINSERT',
    argument: 'MYBLOCK 2 2 10 10 0 0',
    text: 'MINSERT MYBLOCK 2 2 10 10 0 0',
  });
});

test('ACADINFO preserves the whole destination path', () => {
  assert.equal(sent('acadinfo Report.Json'), 'ACADINFO Report.Json');
  assert.equal(sent('acadinfo  Dir/Report File.json'), 'ACADINFO  Dir/Report File.json');
  assert.equal(sent('ACADINFO C:\\Work\\Plan.JSON'), 'ACADINFO C:\\Work\\Plan.JSON');
});

test('HATCH and -HATCH preserve PATTERNFILE path/name but normalize PATTERN', () => {
  assert.equal(sent('hatch patternfile My.Pat Name'), 'HATCH patternfile My.Pat Name');
  assert.equal(sent('-hatch PATTERNFILE C:\\Temp\\My.Pat'), '-HATCH PATTERNFILE C:\\Temp\\My.Pat');
  assert.equal(
    sent('hatch PATTERNFILE C:/Data/AcadIso.pat ladder'),
    'HATCH PATTERNFILE C:/Data/AcadIso.pat ladder',
  );
  assert.equal(sent('hatch pattern ansi31'), 'HATCH PATTERN ANSI31');
  assert.equal(sent('-hatch pattern ansi32'), '-HATCH PATTERN ANSI32');
});

test('MLEADER preserves style/block names and the annotation text', () => {
  assert.equal(
    sent('mleader STYLE Standard CONTENT MTEXT 0 0 1 1 Hello World'),
    'MLEADER STYLE Standard CONTENT MTEXT 0 0 1 1 Hello World',
  );
  assert.equal(
    sent('mleader CONTENT BLOCK MyBlock 0 0 1 1'),
    'MLEADER CONTENT BLOCK MyBlock 0 0 1 1',
  );
  assert.equal(
    sent('mleader 0 0 1 1 Two  Spaces'),
    'MLEADER 0 0 1 1 Two  Spaces',
  );
});

test('TEXT3D preserves the font token and text remainder', () => {
  assert.equal(sent('text3d 0 0 0 10 0 Arial Hello'), 'TEXT3D 0 0 0 10 0 Arial Hello');
  assert.equal(
    sent('TEXT3D 1 2 3 4 5 - Mixed Case Text'),
    'TEXT3D 1 2 3 4 5 - Mixed Case Text',
  );
});

test('SHAPE preserves the shape name and MINSERT preserves the block name', () => {
  assert.equal(sent('shape MyShape 1 2'), 'SHAPE MyShape 1 2');
  assert.equal(sent('shape MyShape 1 2 5 45'), 'SHAPE MyShape 1 2 5 45');
  assert.equal(sent('minsert MyBlock 2 2 10 10 0 0'), 'MINSERT MyBlock 2 2 10 10 0 0');
});

test('VPLAYER preserves the layer names and operation spelling', () => {
  assert.equal(sent('vplayer freeze LayerOne'), 'VPLAYER freeze LayerOne');
  assert.equal(
    sent('vplayer REMOVEOVERRIDES ALL'),
    'VPLAYER REMOVEOVERRIDES ALL',
  );
  assert.equal(sent('vplayer ?'), 'VPLAYER ?');
  assert.equal(sent('vplayer'), 'VPLAYER');
});

test('shared commands without stored text keep the shared normal form', () => {
  assert.equal(sent('array rect 2 2 10 10'), 'ARRAY RECT 2 2 10 10');
  assert.equal(sent('audit yes'), 'AUDIT YES');
  assert.equal(sent('mirror text 1'), 'MIRROR TEXT 1');
  assert.equal(sent('julian 2024-02-29'), 'JULIAN 2024-02-29');
  assert.equal(sent('vplayer ?'), 'VPLAYER ?');
});

test('the case-preserving shared lines keep local admission unchanged', () => {
  const shared = [
    ['acadinfo Report.Json', 'ACADINFO Report.Json'],
    ['hatch patternfile My.Pat Name', 'HATCH patternfile My.Pat Name'],
    ['-hatch PATTERNFILE C:\\Temp\\My.Pat', '-HATCH PATTERNFILE C:\\Temp\\My.Pat'],
    ['mleader STYLE Standard CONTENT MTEXT 0 0 1 1 Hello World',
      'MLEADER STYLE Standard CONTENT MTEXT 0 0 1 1 Hello World'],
    ['mleader CONTENT BLOCK MyBlock 0 0 1 1',
      'MLEADER CONTENT BLOCK MyBlock 0 0 1 1'],
    ['shape MyShape 1 2', 'SHAPE MyShape 1 2'],
    ['minsert MyBlock 2 2 10 10 0 0', 'MINSERT MyBlock 2 2 10 10 0 0'],
    ['vplayer freeze LayerOne', 'VPLAYER freeze LayerOne'],
  ];
  for (const domain of ['mechanical', 'cad2d']) {
    for (const [typed, expected] of shared) {
      const admission = admitCommandText(typed, { status: loaded, domain });
      assert.equal(admission.kind, 'admitted', `${typed} in ${domain}`);
      assert.equal(admission.command, expected, `${typed} in ${domain}`);
    }
  }
  // TEXT3D is concept-owned (r214 domain split), so it is admitted there.
  const text3d = admitCommandText('text3d 0 0 0 10 0 Arial Hello', {
    status: loaded,
    domain: 'concept',
  });
  assert.equal(text3d.kind, 'admitted');
  assert.equal(text3d.command, 'TEXT3D 0 0 0 10 0 Arial Hello');
});
