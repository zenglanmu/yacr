// Contract tests for the real XREF Attach action: availability, per-axis field
// validation, path-stem name default, the Uniform Scale link, the exact
// `-XREF ATTACH "<name>" "<path>" ...` line (one uniform SCALE, per-axis
// SCALE sx sy sz, two-dimension INSERT x y and three-dimension INSERT x y z),
// the `-XREF` ATTACH/A/BIND/B grammar, host-only success and refusal
// reporting, both panels' wiring, and the bilingual dialog copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CLASSIC_XREF_DISABLED_ACTIONS, REFERENCE_ACTIONS, REFERENCE_DISABLED_ACTIONS,
  referenceRows,
} from '../src/references/references.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  ATTACH_DEFAULT_PATH_TYPE, applyAttachScaleValue, applyAttachUniformScale,
  attachPathInfo,
  attachExistingNames, attachInputRefusals, attachNameRefusalKey, attachPathRefusalKey,
  attachXrefCommand, firstAttachInputRefusal, isAttachFiniteNumber, pathStemDefault,
  parseXrefPathType, statusRefPathType, xrefAttachRefusalKey, xrefAttachTransition,
  XREF_PATH_TYPES,
} from '../src/references/xref-attach.ts';
import { readCatalog, readModule } from './helpers.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const reference = (overrides = {}) => ({
  name: 'plan-base',
  path: 'C:\\projects\\base.dwg',
  resolvedPath: 'C:\\projects\\base.dwg',
  status: 'loaded',
  reason: null,
  overlay: false,
  depth: 0,
  ...overrides,
});

const status = overrides => ({ ...base, ...overrides });

const attachInput = (overrides = {}) => ({
  name: 'plan-base',
  path: 'C:\\projects\\base.dwg',
  pathType: 'relative',
  overlay: false,
  scaleX: '1',
  scaleY: '1',
  scaleZ: '1',
  uniformScale: false,
  rotation: '0',
  insertX: '0',
  insertY: '0',
  insertZ: '0',
  ...overrides,
});

test('Attach needs an open drawing and no busy command; every field is validated locally', () => {
  assert.equal(xrefAttachRefusalKey({ documentOpen: true }), null);
  assert.equal(xrefAttachRefusalKey({ documentOpen: true, busy: false }), null);
  assert.equal(xrefAttachRefusalKey({ documentOpen: true, busy: true }),
    'references.attach.refusal.busy');
  assert.equal(xrefAttachRefusalKey({ documentOpen: false }),
    'references.attach.refusal.no_document');
  assert.equal(xrefAttachRefusalKey({ documentOpen: false, busy: true }),
    'references.attach.refusal.no_document', 'the no-document reason comes first');

  assert.equal(attachNameRefusalKey(''), 'references.attach.refusal.name_required');
  assert.equal(attachNameRefusalKey('   '), 'references.attach.refusal.name_required');
  assert.equal(attachNameRefusalKey('bad\nname'), 'references.attach.refusal.name_control');
  assert.equal(attachNameRefusalKey('bad\u0000name'), 'references.attach.refusal.name_control');
  assert.equal(attachNameRefusalKey('bad"name'), 'references.attach.refusal.name_unquotable');
  assert.equal(attachNameRefusalKey('Base Plan'), null);
  assert.equal(attachNameRefusalKey('  Base Plan  '), null, 'outer whitespace is trimmed');

  assert.equal(attachPathRefusalKey(''), 'references.attach.refusal.path_required');
  assert.equal(attachPathRefusalKey('   '), 'references.attach.refusal.path_required');
  assert.equal(attachPathRefusalKey('refs/\tbase.dwg'), 'references.attach.refusal.path_control');
  assert.equal(attachPathRefusalKey('refs/\u007fbase.dwg'), 'references.attach.refusal.path_control');
  assert.equal(attachPathRefusalKey('refs/"base.dwg'), 'references.attach.refusal.path_unquotable');
  assert.equal(attachPathRefusalKey('refs/New Plan/Base.DWG'), null);

  for (const good of ['1', '2', '0.5', '-90', '+30', '.5', '5.', '1e3', '-0']) {
    assert.equal(isAttachFiniteNumber(good), true, `${good} is a finite number`);
  }
  for (const bad of [
    '', ' ', 'NaN', 'nan', 'Infinity', 'inf', '-inf', '0x10', '1,5', '1 2', 'abc', '--1', '1e',
    '1e999',
  ]) {
    assert.equal(isAttachFiniteNumber(bad), false, `${bad} is not a finite number`);
  }
  assert.equal(attachInputRefusals(attachInput()).name, null);
  assert.equal(firstAttachInputRefusal(attachInput()), null);
  assert.equal(firstAttachInputRefusal(attachInput({ name: '', path: '' })),
    'references.attach.refusal.name_required', 'the first invalid field in order wins');
  assert.equal(firstAttachInputRefusal(attachInput({ path: '  ' })),
    'references.attach.refusal.path_required');
  assert.equal(firstAttachInputRefusal(attachInput({ scaleX: 'NaN' })),
    'references.attach.refusal.scale_x_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ scaleY: 'NaN' })),
    'references.attach.refusal.scale_y_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ scaleZ: 'NaN' })),
    'references.attach.refusal.scale_z_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ scaleY: 'x', scaleZ: 'y' })),
    'references.attach.refusal.scale_y_invalid', 'scale axes are checked in X/Y/Z order');
  assert.equal(firstAttachInputRefusal(attachInput({ rotation: 'Infinity' })),
    'references.attach.refusal.rotation_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertX: 'x' })),
    'references.attach.refusal.insert_x_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertY: 'x' })),
    'references.attach.refusal.insert_y_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertZ: 'x' })),
    'references.attach.refusal.insert_z_invalid');
  assert.equal(firstAttachInputRefusal(attachInput({ insertY: 'x', insertZ: 'y' })),
    'references.attach.refusal.insert_y_invalid', 'insertion axes are checked in X/Y/Z order');
  assert.equal(firstAttachInputRefusal(attachInput({ scaleX: '-2' })), null,
    'the range (positive scale) is the host refusal, not a local one');
  assert.equal(firstAttachInputRefusal(attachInput({ rotation: '2000000' })), null,
    'the rotation bound is the host refusal, not a local one');
});

test('the reference name defaults to the path stem, keeping case and inner spaces', () => {
  assert.equal(pathStemDefault(''), '');
  assert.equal(pathStemDefault('   '), '');
  assert.equal(pathStemDefault('refs/Site Plan.DWG'), 'Site Plan');
  assert.equal(pathStemDefault('C:\\projects\\Base.v2.dxf'), 'Base.v2',
    'only the final extension is removed');
  assert.equal(pathStemDefault('/a/b/noext'), 'noext');
  assert.equal(pathStemDefault('refs/trailing/'), '');
  assert.equal(pathStemDefault('.hidden'), '.hidden');
});

test('Attach builds the exact quoted -XREF ATTACH host command for uniform, per-axis and Z insertion', () => {
  assert.equal(attachXrefCommand(attachInput({ name: 'Base Plan', path: 'refs/New Plan/Base.DWG' })),
    '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG" PATHTYPE RELATIVE',
    'name and path keep their letter case and inner spaces; defaults are omitted');
  assert.equal(attachXrefCommand(attachInput({
    name: '  Base Plan  ', path: '  refs/New Plan/Base.DWG  ',
  })), '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG" PATHTYPE RELATIVE',
  'outer whitespace is trimmed like the host token parser; inner spaces stay');
  assert.equal(attachXrefCommand(attachInput({ overlay: true })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" OVERLAY PATHTYPE RELATIVE');
  assert.equal(attachXrefCommand(attachInput({
    overlay: true, scaleX: '2', scaleY: '2', scaleZ: '2', rotation: '45',
    insertX: '1.5', insertY: '-2',
  })), '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" OVERLAY SCALE 2 ROTATE 45 INSERT 1.5 -2 PATHTYPE RELATIVE',
  'the original one-value SCALE and two-value INSERT spellings stay for uniform scale and Z = 0');
  assert.equal(attachXrefCommand(attachInput({
    scaleX: '2', scaleY: '2', scaleZ: '2', uniformScale: true, rotation: '30',
  })), '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" SCALE 2 ROTATE 30 PATHTYPE RELATIVE',
  'Uniform Scale (Y/Z follow X) sends the single-value SCALE form');
  assert.equal(attachXrefCommand(attachInput({
    scaleX: '2', scaleY: '3', scaleZ: '4', rotation: '45', insertX: '1', insertY: '2', insertZ: '3',
  })), '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" SCALE 2 3 4 ROTATE 45 INSERT 1 2 3 PATHTYPE RELATIVE',
  'unchecked axes send the per-axis SCALE triple and the Z insertion');
  assert.equal(attachXrefCommand(attachInput({ scaleX: '1', scaleY: '2', scaleZ: '1' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" SCALE 1 2 1 PATHTYPE RELATIVE',
    'any difference among the three axes uses the per-axis form');
  assert.equal(attachXrefCommand(attachInput({ insertX: '0', insertY: '0', insertZ: '5' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" INSERT 0 0 5 PATHTYPE RELATIVE');
  assert.equal(attachXrefCommand(attachInput({ insertX: '1', insertY: '2', insertZ: '0' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" INSERT 1 2 PATHTYPE RELATIVE',
    'Z = 0 keeps the original two-value INSERT form');
  assert.equal(attachXrefCommand(attachInput({ scaleX: '1.0', scaleY: '1.0', scaleZ: '1.0', rotation: '0.0', insertX: '0.0', insertY: '0.0', insertZ: '0.0' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" PATHTYPE RELATIVE',
    'numeric spellings equal to the host defaults are omitted');
  assert.equal(attachXrefCommand(attachInput({ rotation: '-90' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" ROTATE -90 PATHTYPE RELATIVE');
  assert.equal(attachXrefCommand(attachInput({ insertX: '0', insertY: '2' })),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" INSERT 0 2 PATHTYPE RELATIVE');
  assert.equal(attachXrefCommand(attachInput({ name: '' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: '' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: 'refs/"base.dwg' })), null);
  assert.equal(attachXrefCommand(attachInput({ path: 'refs/\nbase.dwg' })), null);
  assert.equal(attachXrefCommand(attachInput({ name: 'bad"name' })), null);
  assert.equal(attachXrefCommand(attachInput({ name: 'bad\nname' })), null);
  assert.equal(attachXrefCommand(attachInput({ scaleX: 'NaN' })), null);
  assert.equal(attachXrefCommand(attachInput({ scaleY: 'NaN' })), null);
  assert.equal(attachXrefCommand(attachInput({ scaleZ: 'NaN' })), null);
  assert.equal(attachXrefCommand(attachInput({ rotation: 'Infinity' })), null);
  assert.equal(attachXrefCommand(attachInput({ insertY: '1,5' })), null);
  assert.equal(attachXrefCommand(attachInput({ insertZ: '1,5' })), null);
});

test('path type options follow REFPATHTYPE and every choice is sent as PATHTYPE', () => {
  assert.deepEqual([...XREF_PATH_TYPES], ['full', 'relative', 'none']);
  assert.equal(ATTACH_DEFAULT_PATH_TYPE, 'relative');
  assert.equal(parseXrefPathType('full'), 'full');
  assert.equal(parseXrefPathType('relative'), 'relative');
  assert.equal(parseXrefPathType('none'), 'none');
  for (const bad of ['', 'Full', 'RELATIVE', 'no path', null, undefined, 1, {}]) {
    assert.equal(parseXrefPathType(bad), null, `${String(bad)} is not a path type`);
  }
  assert.equal(statusRefPathType(null), 'relative',
    'an older host without uiConfig defaults to relative');
  assert.equal(statusRefPathType(status({})), 'relative');
  assert.equal(statusRefPathType(status({ uiConfig: { refPathType: 'full' } })), 'full');
  assert.equal(statusRefPathType(status({ uiConfig: { refPathType: 'none' } })), 'none');
  assert.equal(statusRefPathType(status({ uiConfig: { refPathType: 'relative' } })), 'relative');
  assert.equal(statusRefPathType(status({ uiConfig: { refPathType: 'bogus' } })), 'relative',
    'an unknown token is never guessed');
  for (const [pathType, token] of [['full', 'FULL'], ['relative', 'RELATIVE'], ['none', 'NONE']]) {
    assert.equal(attachXrefCommand(attachInput({ pathType })),
      `-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" PATHTYPE ${token}`,
      `the ${pathType} choice is sent explicitly`);
  }
});

test('Found in and Saved path derive from the typed path and path type', () => {
  assert.deepEqual(attachPathInfo({ path: 'C:\\projects\\base.dwg', pathType: 'full' }),
    { foundIn: 'C:\\projects', savedPath: 'C:\\projects\\base.dwg' });
  assert.deepEqual(attachPathInfo({ path: 'refs/base.dwg', pathType: 'relative' }),
    { foundIn: 'refs', savedPath: 'refs/base.dwg' });
  assert.deepEqual(attachPathInfo({ path: 'refs/New Plan/Base.DWG', pathType: 'relative' }),
    { foundIn: 'refs/New Plan', savedPath: 'refs/New Plan/Base.DWG' });
  assert.deepEqual(attachPathInfo({ path: 'C:\\projects\\base.dwg', pathType: 'none' }),
    { foundIn: null, savedPath: null },
    'No path stores neither a folder nor a resolved path');
  assert.deepEqual(attachPathInfo({ path: 'base.dwg', pathType: 'full' }),
    { foundIn: null, savedPath: 'base.dwg' },
    'a path without a folder has no Found in value');
  assert.deepEqual(attachPathInfo({ path: '   ', pathType: 'relative' }),
    { foundIn: null, savedPath: null });
});

test('No path succeeds only from a new unloaded row carrying the path-type-none reason', () => {
  const existing = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = {
    status: existing, statusError: '', commandResult: null,
    existingNames: attachExistingNames(existing),
  };
  const accepted = {
    kind: 'accepted',
    command: '-XREF ATTACH "nopath" "refs/site.dxf" PATHTYPE NONE',
  };
  const noneRow = reference({
    name: 'nopath', path: 'refs/site.dxf', resolvedPath: null,
    status: 'unloaded', reason: 'xref.path_type_none',
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'nopath', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference(), noneRow] }),
      commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'a new unloaded row with the path-type-none reason is the No path success',
  );
  const otherUnloaded = reference({
    name: 'nopath', path: 'refs/site.dxf', resolvedPath: null,
    status: 'unloaded', reason: 'xref.manual',
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'nopath', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference(), otherUnloaded] }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'an unrelated unloaded row is not No path success',
  );
});

test('Uniform Scale links Y and Z to X and ignores dependent edits until unchecked', () => {
  const free = { scaleX: '2', scaleY: '3', scaleZ: '4', uniformScale: false };
  assert.deepEqual(applyAttachUniformScale(free, true),
    { scaleX: '2', scaleY: '2', scaleZ: '2', uniformScale: true },
    'checking copies X into Y and Z');
  assert.deepEqual(applyAttachUniformScale({ ...free, uniformScale: true }, false),
    { scaleX: '2', scaleY: '3', scaleZ: '4', uniformScale: false },
    'unchecking keeps the current Y/Z values');
  assert.deepEqual(applyAttachScaleValue(free, 'x', '5'),
    { scaleX: '5', scaleY: '3', scaleZ: '4', uniformScale: false },
    'unchecked axes are independent');
  const linked = { scaleX: '2', scaleY: '2', scaleZ: '2', uniformScale: true };
  assert.deepEqual(applyAttachScaleValue(linked, 'x', '6'),
    { scaleX: '6', scaleY: '6', scaleZ: '6', uniformScale: true },
    'editing X while checked copies the new value into Y and Z');
  assert.deepEqual(applyAttachScaleValue(linked, 'y', '9'), linked,
    'editing Y while checked is ignored');
  assert.deepEqual(applyAttachScaleValue(linked, 'z', '9'), linked,
    'editing Z while checked is ignored');
  const linkedInput = { ...attachInput({ scaleX: '3' }), ...applyAttachUniformScale(attachInput({ scaleX: '3' }), true) };
  assert.equal(linkedInput.scaleY, '3');
  assert.equal(linkedInput.scaleZ, '3');
  assert.equal(attachXrefCommand(linkedInput),
    '-XREF ATTACH "plan-base" "C:\\projects\\base.dwg" SCALE 3 PATHTYPE RELATIVE');
});

test('-XREF admits every action, per-axis scale and Z insertion; malformed forms stay refused', () => {
  const spec = ARGUMENT_COMMANDS['-XREF'];
  assert.ok(spec, '-XREF has a local argument grammar');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf"'), true);
  assert.equal(spec.parse('A "plan-base" "refs/base.dxf"'), true, 'the host accepts the A abbreviation');
  assert.equal(spec.parse('attach "Base Plan" "refs/New Plan/Base.DWG"'), true,
    'the keyword is case-insensitive and the quoted tokens keep their spelling');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ATTACH'), true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY'), true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY SCALE 2 ROTATE 45 INSERT 1 2'),
    true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3 4'), true,
    'three SCALE values are the per-axis form');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3 4 INSERT 1 2 3'), true,
    'INSERT takes an optional Z coordinate');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 3 SCALE 2 3 4'), true,
    'options may appear in any order');
  assert.equal(spec.parse('a "plan-base" "refs/base.dxf" overlay scale .5 rotate -90 insert -1 +2'),
    true, 'abbreviation, lowercase keywords and finite decimal spellings are admitted');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 SCALE 2 OVERLAY ROTATE 45'),
    true, 'the options may appear in any order');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 1e3'), true);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" PATHTYPE RELATIVE'), true,
    'PATHTYPE is admitted after the attach options');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" PATHTYPE full'), true,
    'the PATHTYPE token is case-insensitive');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" PATHTYPE BOGUS'), false,
    'an unknown path type is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" PATHTYPE'), false,
    'a missing PATHTYPE value is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" PATHTYPE FULL PATHTYPE NONE'), false,
    'duplicate PATHTYPE is refused');
  assert.equal(spec.parse('ATTACH'), false, 'ATTACH needs a name and a path');
  assert.equal(spec.parse('A'), false, 'the abbreviation still needs a name and a path');
  assert.equal(spec.parse('ATTACH "plan-base"'), false);
  assert.equal(spec.parse('A "plan-base"'), false);
  assert.equal(spec.parse('ATTACH "" "refs/base.dxf"'), false, 'empty names are refused');
  assert.equal(spec.parse('ATTACH " " "refs/base.dxf"'), false, 'whitespace-only names are refused');
  assert.equal(spec.parse('ATTACH "plan-base" ""'), false, 'empty paths are refused');
  assert.equal(spec.parse('ATTACH "plan-base" " "'), false, 'whitespace-only paths are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "unbalanced'), false, 'unbalanced quotes are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/\nbase.dxf"'), false,
    'control characters are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE'), false,
    'a missing scale value is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3'), false,
    'two scale values are neither uniform nor per-axis');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3 4 5'), false,
    'a fourth scale value is an unknown token');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE'), false,
    'a missing rotation value is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1'), false,
    'INSERT needs at least X and Y');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 3 4'), false,
    'extra tokens after the insertion triple are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3 4 SCALE 5 6 7'), false,
    'duplicate per-axis SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 SCALE 3'), false,
    'duplicate SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE 1 ROTATE 2'), false,
    'duplicate ROTATE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 INSERT 3 4'), false,
    'duplicate INSERT is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 3 INSERT 4 5 6'), false,
    'duplicate Z insertion is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ATTACH OVERLAY'), false,
    'the reference type appears at most once');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" OVERLAY ATTACH'), false);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" BOGUS'), false,
    'unknown options are refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE NaN'), false,
    'non-finite SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 2 3 NaN'), false,
    'non-finite per-axis SCALE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE Infinity'), false);
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" ROTATE inf'), false,
    'non-finite ROTATE is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 NaN'), false,
    'non-finite INSERT is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" INSERT 1 2 NaN'), false,
    'non-finite Z insertion is refused');
  assert.equal(spec.parse('ATTACH "plan-base" "refs/base.dxf" SCALE 0x10'), false,
    'hexadecimal spellings are refused');
  assert.equal(spec.parse('ATTACHX "plan-base" "refs/base.dxf"'), false,
    'other options stay outside this grammar');
  assert.equal(spec.parse('DETACH "plan-base"'), true, 'DETACH stays admitted');
  assert.equal(spec.parse('D "plan-base"'), true, 'the D abbreviation stays admitted');
  assert.equal(spec.parse('UNLOAD "plan-base"'), true, 'UNLOAD stays admitted');
  assert.equal(spec.parse('U "plan-base"'), true, 'the U abbreviation stays admitted');
  assert.equal(spec.parse('RELOAD "plan-base"'), true, 'RELOAD stays admitted');
  assert.equal(spec.parse('R "plan-base"'), true, 'the R abbreviation stays admitted');
  assert.equal(spec.parse('BIND "plan-base"'), true, 'BIND is admitted');
  assert.equal(spec.parse('B "plan-base"'), true, 'the B abbreviation is admitted');
  assert.equal(spec.parse('bind "Site Plan" other'), true, 'BIND takes one or more quoted names');
  assert.equal(spec.parse('BIND'), false, 'BIND needs a name');
  assert.equal(spec.parse('B'), false, 'the B abbreviation needs a name');
  assert.equal(spec.parse('BIND ""'), false, 'BIND refuses an empty name');
  assert.equal(spec.parse('BIND "unbalanced'), false, 'BIND refuses unbalanced quotes');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg"'), true, 'PATH stays admitted');
  assert.equal(spec.parse('P "plan-base" "refs/new.dwg"'), true, 'the P abbreviation stays admitted');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" PATHTYPE FULL'), true,
    'PATH admits the optional PATHTYPE');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" PATHTYPE NONE'), true);
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" PATHTYPE'), false,
    'PATH refuses a missing PATHTYPE value');
  assert.equal(spec.parse('PATH "plan-base" "refs/new.dwg" PATHTYPE BOGUS'), false);
  assert.equal(spec.parse('PATH "plan-base"'), false, 'PATH still needs both a name and a new path');
  assert.equal(spec.requiresArgument, undefined, 'bare -XREF remains the read-only report');

  const typed = ' -xref ATTACH "Base Plan" "refs/New Plan/Base.DWG" OVERLAY SCALE 2 3 4 INSERT 1 2 3 ';
  assert.equal(commandTextForHost(splitCommandText(typed), typed),
    '-XREF ATTACH "Base Plan" "refs/New Plan/Base.DWG" OVERLAY SCALE 2 3 4 INSERT 1 2 3',
    'the selector is upper-cased but the name and path keep their typed case and spaces');
  const lowercaseKeyword = '-XREF attach "base plan" "Refs/New.DWG" overlay scale 2 3 4 rotate 45 insert 1 2 3';
  assert.equal(
    commandTextForHost(splitCommandText(lowercaseKeyword), lowercaseKeyword),
    lowercaseKeyword,
    'the tail is forwarded byte for byte; the host matches the keyword case-insensitively',
  );
  const bindTail = '-XREF bind "Site Plan"';
  assert.equal(
    commandTextForHost(splitCommandText(bindTail), bindTail),
    '-XREF bind "Site Plan"',
    'the BIND keyword case and quoted name are kept in the tail',
  );
  const abbreviation = '-xref a "base plan" "Refs/New.DWG"';
  assert.equal(
    commandTextForHost(splitCommandText(abbreviation), abbreviation),
    '-XREF a "base plan" "Refs/New.DWG"',
    'the A abbreviation and the name/path spelling are kept in the tail',
  );
});

test('Attach succeeds only from an accepted answer, a fresh snapshot and a new loaded row; failures keep inputs and host words', () => {
  const existing = status({ documentLabel: 'plan.dwg', references: [reference()] });
  const baseline = {
    status: existing, statusError: '', commandResult: null,
    existingNames: attachExistingNames(existing),
  };
  assert.deepEqual(baseline.existingNames, ['plan-base']);
  const command = '-XREF ATTACH "site-plan" "refs/Site Plan.dxf"';
  const accepted = { kind: 'accepted', command };
  const siteRow = reference({
    name: 'site-plan', path: 'refs/Site Plan.dxf',
    resolvedPath: 'D:\\work\\refs\\Site Plan.dxf', status: 'loaded', reason: null,
  });
  const fresh = status({ documentLabel: 'plan.dwg', references: [reference(), siteRow] });

  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: fresh, commandResult: null,
    }),
    { kind: 'wait' },
    'a fresh snapshot without this command\'s accepted answer is not attach success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing, commandResult: accepted,
    }),
    { kind: 'wait' },
    'an accepted answer against the pre-submit snapshot is not success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({ documentLabel: 'plan.dwg', references: [reference()] }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a refreshed list without the new row is still waiting',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({
        documentLabel: 'plan.dwg',
        references: [reference(), reference({
          name: 'site-plan', path: 'refs/Site Plan.dxf', resolvedPath: null, status: 'missing',
        })],
      }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a row that is not loaded is not attach success',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline,
      status: status({
        documentLabel: 'plan.dwg',
        references: [reference(), reference({
          name: 'Site-Plan', path: 'refs/Site Plan.dxf', status: 'loaded',
        })],
      }),
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'the new row must match the expected name exactly',
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: fresh, commandResult: accepted,
    }),
    { kind: 'succeeded' },
    'accepted plus a fresh snapshot with a new loaded row is success',
  );
  const refreshedRows = referenceRows(fresh);
  assert.ok(refreshedRows.some(row => row.name === 'site-plan' && row.status === 'loaded'),
    'the panel renders the refreshed host rows including the new reference');
  assert.ok(refreshedRows.some(row => row.name === 'plan-base'), 'existing rows stay');

  const preexisting = status({
    documentLabel: 'plan.dwg',
    references: [reference({ name: 'site-plan', path: 'refs/Site Plan.dxf' })],
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan',
      baseline: {
        status: existing, statusError: '', commandResult: null,
        existingNames: attachExistingNames(preexisting),
      },
      status: preexisting,
      commandResult: accepted,
    }),
    { kind: 'wait' },
    'a row with that name already in the baseline is not a NEW row',
  );

  const hostError = 'xref.attach_name_collision: this drawing already has an external reference '
    + "named 'site-plan'; detach it first or choose another name";
  const failedStatus = status({
    documentLabel: 'plan.dwg', references: [reference()], error: hostError,
  });
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: failedStatus, commandResult: accepted,
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
    'host refusal prose is carried verbatim',
  );
  assert.equal(referenceRows(failedStatus).some(row => row.name === 'site-plan'), false,
    'failure invents no row locally');
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'failed', command, error: hostError },
    }),
    { kind: 'failed', failure: { kind: 'host', detail: hostError } },
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'unsupported', command, reasonKey: 'command.unsupported' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'command.unsupported', params: { command } },
    },
  );
  assert.deepEqual(
    xrefAttachTransition({
      targetName: 'site-plan', baseline, status: existing,
      commandResult: { kind: 'blocked', command, messageKey: 'plugin.veto' },
    }),
    {
      kind: 'failed',
      failure: { kind: 'local', key: 'plugin.veto', params: { command } },
    },
  );
});

test('both panels wire the Attach dialog and every action list is live', async () => {
  const panel = await readModule('components/ReferencesPanel.tsx');
  const classic = await readModule('components/ClassicXrefPanel.tsx');
  const refs = await readModule('references/references.ts');
  const hook = await readModule('references/use-xref-attach.ts');
  const dialog = await readModule('references/XrefAttachDialog.tsx');
  const pure = await readModule('references/xref-attach.ts');
  for (const text of [panel, classic]) {
    assert.ok(text.includes('useXrefAttach'), 'Attach uses the shared controller');
    assert.ok(text.includes('XrefAttachDialog'), 'Attach is dialog-backed');
    assert.ok(text.includes('xrefAttachRefusalKey'), 'Attach availability is explicit');
    assert.ok(text.includes('attach.requestAttach'), 'the Attach button opens the dialog');
    assert.ok(text.includes('attach.busy'), 'an in-flight attach counts as busy');
    assert.ok(text.includes('attach.phase !== \'idle\''), 'the dialog opens from the controller phase');
    assert.ok(text.includes('disabled={attachRefusalKey !== null}'),
      'no-document and busy states disable the trigger with a reason');
    assert.ok(text.includes('t(attachRefusalKey)'), 'the disabled reason is shown');
    assert.ok(text.includes('attach.confirmAttach'));
    assert.ok(text.includes('attach.closeAttach'));
    assert.ok(text.includes('const rows = referenceRows(shell.status);'));
  }
  assert.ok(classic.includes('attach.closeAttach'),
    'Escape closes the attach dialog before the panel');
  assert.ok(hook.includes('shell.submitCommand(command)'), 'the one command funnel sends the line');
  assert.ok(hook.includes('attachXrefCommand'));
  assert.ok(hook.includes('xrefAttachTransition'));
  assert.ok(hook.includes('firstAttachInputRefusal'), 'fields are validated locally');
  assert.ok(hook.includes('pathStemDefault'), 'the name follows the path stem until edited');
  assert.ok(hook.includes('attachExistingNames'), 'the baseline names are recorded');
  assert.ok(hook.includes('applyAttachScaleValue'), 'per-axis edits go through the scale rule');
  assert.ok(hook.includes('applyAttachUniformScale'), 'Uniform Scale links Y/Z to X');
  assert.ok(hook.includes('setUniformScale'), 'the dialog can toggle Uniform Scale');
  assert.ok(hook.includes('setPathType'), 'the dialog can change Path type');
  assert.ok(hook.includes('pathType: statusRefPathType(latest.current.status)'),
    'the dialog default follows the host REFPATHTYPE preference');
  assert.ok(hook.includes('statusRefPathType'), 'the default preference is read strictly');
  assert.ok(hook.includes('setScaleX'), 'the dialog can edit scale X');
  assert.ok(hook.includes('setScaleY'), 'the dialog can edit scale Y');
  assert.ok(hook.includes('setScaleZ'), 'the dialog can edit scale Z');
  assert.ok(hook.includes('setInsertZ'), 'the dialog can edit insertion Z');
  assert.equal(hook.includes('setStatus'), false, 'the chrome never writes its own host rows');
  assert.equal(hook.includes('invoke('), false, 'the hook only submits through the shell funnel');
  assert.ok(hook.includes("setState(previous => previous.phase === 'submitting' ? IDLE : previous)"),
    'success closes the dialog and resets the form');
  assert.ok(pure.includes('requireFreshStatus: true'), 'success needs a fresh host snapshot');
  assert.ok(pure.includes('requireAccepted: true'), 'success needs this command accepted');
  assert.ok(pure.includes("row.status === 'loaded'"), 'success needs a loaded row');
  assert.ok(pure.includes('PATHTYPE'), 'the pure helper sends the path type');
  assert.ok(pure.includes('attachPathInfo'), 'Found in / Saved path derive from the typed path');
  assert.ok(pure.includes('statusRefPathType'), 'REFPATHTYPE defaults are read from the status');
  assert.ok(pure.includes('existingNames'), 'success needs a genuinely new row');
  assert.ok(pure.includes('SCALE sx sy sz'), 'the pure helper knows the per-axis spelling');
  assert.ok(pure.includes('INSERT ${insertX} ${insertY} ${insertZ}'), 'the pure helper emits Z');

  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes('aria-invalid'));
  assert.ok(dialog.includes("t('references.attach.title')"));
  assert.ok(dialog.includes("t('references.attach.name_label')"));
  assert.ok(dialog.includes("t('references.attach.name_hint')"));
  assert.ok(dialog.includes("t('references.attach.path_hint')"));
  assert.ok(dialog.includes("t('references.attach.browse_label')"));
  assert.ok(dialog.includes("t('references.attach.browse_title')"));
  assert.ok(dialog.includes("t('references.attach.browse_unavailable')"));
  assert.ok(dialog.includes("import { invoke } from '../host/invoke.ts';"),
    'the dialog uses the one transport seam for the file picker');
  assert.ok(dialog.includes('canPickFile(shell)'), 'the carrier gate is the reported surface mode');
  assert.ok(dialog.includes('pickFile(invoke, {'), 'Browse calls the shared helper');
  assert.ok(dialog.includes("title: t('references.attach.browse_title')"));
  assert.ok(dialog.includes("extensions: ['dwg', 'dxf']"));
  assert.ok(dialog.includes('onPathChange(picked)'), 'a chosen path fills the path field');
  assert.ok(dialog.includes('disabled={submitting || browsing || !canPick}'),
    'Browse is disabled while submitting/browsing and on a carrier without a picker');
  assert.ok(dialog.includes('{browseError !== null ?'),
    'a picker refusal is shown locally, not treated as a cancel');
  assert.ok(dialog.includes('<p className="xref-detach__error" role="alert">{browseError}</p>'));
  assert.ok(dialog.includes("t('references.attach.preview_group')"));
  assert.ok(dialog.includes('attachPreviewDisplay(infoState, { path, pathType })'));
  assert.ok(dialog.includes('<svg'));
  assert.ok(dialog.includes('preserveAspectRatio="xMidYMid meet"'));
  assert.ok(dialog.includes('role="img"'));
  assert.ok(dialog.includes('t(previewDisplay.messageKey)'));
  assert.ok(dialog.includes('t(previewDisplay.truncatedKey)'));
  assert.equal(dialog.includes("t('references.attach.preview_reason')"), false);
  assert.equal(dialog.includes('<img'), false);
  assert.ok(dialog.includes("t('references.attach.type_label')"));
  assert.ok(dialog.includes("t('references.attach.type_attachment')"));
  assert.ok(dialog.includes("t('references.attach.type_overlay')"));
  assert.ok(dialog.includes("t('references.attach.locate_geographic')"));
  assert.ok(dialog.includes("t('references.attach.geographic_reason')"));
  assert.ok(dialog.includes("t('references.attach.scale_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_x_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_y_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_z_label')"));
  assert.ok(dialog.includes("t('references.attach.scale_uniform_label')"));
  assert.ok(dialog.includes("t('references.attach.specify_onscreen')"));
  assert.ok(dialog.includes("t('references.attach.onscreen_reason')"));
  assert.ok(dialog.includes("t('references.attach.insert_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_x_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_y_label')"));
  assert.ok(dialog.includes("t('references.attach.insert_z_label')"));
  assert.ok(dialog.includes("t('references.attach.path_type_group')"));
  assert.ok(dialog.includes("t('references.attach.path_type_full')"));
  assert.ok(dialog.includes("t('references.attach.path_type_relative')"));
  assert.ok(dialog.includes("t('references.attach.path_type_none')"));
  assert.ok(dialog.includes("t('references.attach.path_type_hint')"));
  assert.ok(dialog.includes('value={pathType}'), 'Path type is a controlled select');
  assert.ok(dialog.includes('onPathTypeChange'), 'the select writes back to the controller');
  assert.ok(dialog.includes('parseXrefPathType'), 'the select only accepts the three tokens');
  assert.ok(dialog.includes('disabled={submitting}'),
    'Path type is live (disabled only while submitting)');
  assert.ok(dialog.includes('attachPathInfo'), 'Found in / Saved path derive from the input');
  assert.ok(dialog.includes('pathInfo.foundIn ?? noneValue'));
  assert.ok(dialog.includes('pathInfo.savedPath ?? noneValue'));
  assert.ok(dialog.includes("t('references.attach.none_value')"));
  assert.ok(dialog.includes("t('references.attach.rotation_label')"));
  assert.ok(dialog.includes("t('references.attach.angle_label')"));
  assert.ok(dialog.includes("t('references.attach.block_unit_group')"));
  assert.ok(dialog.includes("t('references.attach.unit_label')"));
  assert.ok(dialog.includes("t('references.attach.factor_label')"));
  assert.ok(dialog.includes("t('references.attach.unit_loading')"));
  assert.ok(dialog.includes("t('references.attach.unit_unavailable')"));
  assert.equal(dialog.includes("t('references.attach.block_unit_reason')"), false,
    'the retired source-units-unavailable placeholder copy is gone');
  assert.equal(dialog.includes("t('references.attach.path_label')"), false,
    'official dialog shape has no independent Path label');
  assert.ok(dialog.includes("t('references.attach.found_in_label')"));
  assert.ok(dialog.includes("t('references.attach.saved_path_label')"));
  assert.equal(dialog.includes("t('references.attach.details_reason')"), false,
    'Found in / Saved path are static text, not disabled inputs');
  assert.equal(dialog.includes("t('references.attach.command_label')"), false,
    'the command preview is no longer rendered');
  assert.equal(dialog.includes('xref-detach__command'), false,
    'Hide Details only toggles the path text');
  assert.ok(dialog.includes("t('references.attach.hide_details')"));
  assert.ok(dialog.includes("t('references.attach.show_details')"));
  assert.ok(dialog.includes("t('references.attach.help_label')"));
  assert.ok(dialog.includes("t('references.attach.help_reason')"));
  assert.ok(dialog.includes('value={name}'));
  assert.ok(dialog.includes('value={path}'));
  assert.ok(dialog.includes('value={scaleX}'));
  assert.ok(dialog.includes('value={scaleY}'));
  assert.ok(dialog.includes('value={scaleZ}'));
  assert.ok(dialog.includes('value={rotation}'));
  assert.ok(dialog.includes('value={insertX}'));
  assert.ok(dialog.includes('value={insertY}'));
  assert.ok(dialog.includes('value={insertZ}'));
  assert.ok(dialog.includes('onNameChange(event.target.value)'));
  assert.ok(dialog.includes('onPathChange(event.target.value)'));
  assert.ok(dialog.includes('onOverlayChange(false)'));
  assert.ok(dialog.includes('onOverlayChange(true)'));
  assert.ok(dialog.includes('onScaleXChange(event.target.value)'));
  assert.ok(dialog.includes('onScaleYChange(event.target.value)'));
  assert.ok(dialog.includes('onScaleZChange(event.target.value)'));
  assert.ok(dialog.includes('onUniformScaleChange(event.target.checked)'));
  assert.ok(dialog.includes('onRotationChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertXChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertYChange(event.target.value)'));
  assert.ok(dialog.includes('onInsertZChange(event.target.value)'));
  assert.equal(dialog.split('disabled={submitting || uniformScale}').length - 1, 2,
    'Y and Z are disabled while Uniform Scale is checked');
  assert.ok(dialog.includes('checked={uniformScale}'));
  assert.ok(dialog.includes('defaultChecked={false} disabled'),
    'the unmodelled official controls are disabled placeholders');
  assert.ok(dialog.includes('aria-expanded={detailsOpen}'), 'Hide Details is a real toggle');
  assert.ok(dialog.includes("? t('references.attach.hide_details')"));
  assert.ok(dialog.includes(": t('references.attach.show_details')"));
  assert.ok(dialog.includes("failure.kind === 'host' ? failure.detail : t(failure.key, failure.params)"),
    'host refusal prose is rendered as-is');
  assert.ok(dialog.includes('onClick={() => { void browse(); }}'),
    'Browse is a real button');
  assert.equal(dialog.includes("t('references.attach.browse_reason')"), false,
    'the retired disabled-browse reason is gone');
  assert.equal(dialog.includes('type="file"'), false,
    'no browser file input pretends to pick a local path');
  assert.equal(dialog.includes("t('references.attach.confirm')"), false,
    'the retired confirm paragraph is no longer rendered');
  assert.equal(dialog.includes("t('references.attach.scale_hint')"), false,
    'the retired uniform-only scale hint is no longer rendered');
  assert.ok(panel.includes('attach.requestAttach'));
  assert.ok(classic.includes('attach.requestAttach'));
  assert.equal(panel.includes('REFERENCE_ACTIONS.map'), false,
    'Attach is not rendered from the action table');

  assert.deepEqual(REFERENCE_DISABLED_ACTIONS.map(action => action.id), []);
  assert.deepEqual(CLASSIC_XREF_DISABLED_ACTIONS.map(action => action.id), []);
  assert.equal(REFERENCE_ACTIONS.find(action => action.id === 'attach')?.refusalKey, null,
    'Attach is a live action');
  assert.equal(refs.includes('references.refusal.attach'), false,
    'the retired attach refusal key is not referenced');
  assert.equal(refs.includes('references.refusal.bind'), false,
    'the retired bind refusal key is not referenced');
  assert.equal(refs.includes('classicxref.bind_unsupported'), false,
    'the retired classic bind code is not referenced');
});

test('the Attach dialog copy is bilingual, grounded, has no developer note, and names no product', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'references.action.attach', 'references.action.bind',
    'references.attach.title',
    'references.attach.name_label', 'references.attach.name_hint',
    'references.attach.path_hint',
    'references.attach.browse_label', 'references.attach.browse_title',
    'references.attach.browse_unavailable',
    'references.attach.preview_group', 'references.attach.preview_aria',
    'references.attach.preview_loading', 'references.attach.preview_no_preview',
    'references.attach.preview_truncated',
    'references.attach.type_label', 'references.attach.type_attachment',
    'references.attach.type_overlay', 'references.attach.locate_geographic',
    'references.attach.geographic_reason',
    'references.attach.scale_label', 'references.attach.scale_x_label',
    'references.attach.scale_y_label', 'references.attach.scale_z_label',
    'references.attach.scale_uniform_label',
    'references.attach.specify_onscreen', 'references.attach.onscreen_reason',
    'references.attach.insert_label', 'references.attach.insert_x_label',
    'references.attach.insert_y_label', 'references.attach.insert_z_label',
    'references.attach.path_type_group', 'references.attach.path_type_full',
    'references.attach.path_type_relative', 'references.attach.path_type_none',
    'references.attach.path_type_hint',
    'references.attach.rotation_label', 'references.attach.angle_label',
    'references.attach.block_unit_group', 'references.attach.unit_label',
    'references.attach.factor_label',
    'references.attach.unit_loading', 'references.attach.unit_unavailable',
    'references.attach.found_in_label', 'references.attach.saved_path_label',
    'references.attach.none_value',
    'references.attach.hide_details', 'references.attach.show_details',
    'references.attach.help_label', 'references.attach.help_reason',
    'references.attach.submitting', 'references.attach.submitting_button',
    'references.attach.retry', 'references.attach.confirm_button',
    'references.attach.cancel', 'references.attach.close',
    'references.attach.refusal.no_document', 'references.attach.refusal.busy',
    'references.attach.refusal.name_required', 'references.attach.refusal.name_control',
    'references.attach.refusal.name_unquotable', 'references.attach.refusal.path_required',
    'references.attach.refusal.path_control', 'references.attach.refusal.path_unquotable',
    'references.attach.refusal.scale_x_invalid', 'references.attach.refusal.scale_y_invalid',
    'references.attach.refusal.scale_z_invalid',
    'references.attach.refusal.rotation_invalid',
    'references.attach.refusal.insert_x_invalid', 'references.attach.refusal.insert_y_invalid',
    'references.attach.refusal.insert_z_invalid',
    'references.attach.refusal.invalid_input',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].length > 0, `${key} is non-empty`);
    assert.ok(zh[key].length > 0, `${key} is non-empty`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not modeled|not modelled|in this build|this build|development|host/i, key);
    assert.doesNotMatch(zh[key], /本构建|未建模|开发|宿主/, key);
  }
  for (const [locale, catalog] of [['en', en], ['zh-CN', zh]]) {
    assert.equal(catalog['references.refusal.attach'], undefined,
      `${locale} no longer claims Attach is unavailable`);
    assert.equal(catalog['classicxref.refusal.attach'], undefined,
      `${locale} no longer claims classic Attach is unavailable`);
    assert.equal(catalog['classicxref.action.attach'], undefined,
      `${locale} no longer keeps the classic-only attach label`);
    assert.equal(catalog['references.attach.confirm'], undefined,
      `${locale} no longer keeps the retired confirm paragraph`);
    assert.equal(catalog['references.attach.scale_hint'], undefined,
      `${locale} no longer keeps the uniform-only scale hint`);
    assert.equal(catalog['references.attach.browse_reason'], undefined,
      `${locale} no longer keeps the disabled-browse reason`);
    assert.equal(catalog['references.attach.path_type_reason'], undefined,
      `${locale} no longer keeps the disabled-path-type reason`);
    assert.equal(catalog['references.attach.details_reason'], undefined,
      `${locale} no longer keeps the disabled-details reason`);
    assert.equal(catalog['references.attach.command_label'], undefined,
      `${locale} no longer keeps the command preview label`);
    assert.equal(catalog['references.attach.preview_placeholder'], undefined,
      `${locale} no longer keeps the placeholder dash for Preview`);
    assert.equal(catalog['references.attach.preview_reason'], undefined,
      `${locale} no longer claims Preview is unavailable`);
    assert.equal(catalog['references.attach.refusal.scale_invalid'], undefined,
      `${locale} no longer keeps the retired single-scale refusal`);
    assert.equal(catalog['references.refusal.bind'], undefined,
      `${locale} no longer claims panel Bind is unavailable`);
    assert.equal(catalog['classicxref.refusal.bind'], undefined,
      `${locale} no longer claims classic Bind is unavailable`);
    assert.equal(catalog['classicxref.action.bind'], undefined,
      `${locale} no longer keeps the classic-only bind label`);
  }
  assert.match(en['references.attach.submitting'], /\{name\}/);
  assert.match(zh['references.attach.submitting'], /\{name\}/);
  assert.match(en['references.attach.name_hint'], /case/i);
  assert.match(en['references.attach.name_hint'], /spaces/i);
  assert.match(en['references.attach.name_hint'], /double quote/i);
  assert.match(en['references.attach.name_hint'], /control character/i);
  assert.match(zh['references.attach.name_hint'], /大小写/);
  assert.match(zh['references.attach.name_hint'], /空格/);
  assert.match(zh['references.attach.name_hint'], /双引号/);
  assert.match(zh['references.attach.name_hint'], /控制字符/);
  assert.match(en['references.attach.path_hint'], /must not be empty/i);
  assert.match(en['references.attach.path_hint'], /double quote/i);
  assert.match(en['references.attach.path_hint'], /control character/i);
  assert.match(zh['references.attach.path_hint'], /不能为空/);
  assert.match(zh['references.attach.path_hint'], /双引号/);
  assert.match(zh['references.attach.path_hint'], /控制字符/);
  assert.match(en['references.attach.refusal.name_required'], /blank/i);
  assert.match(en['references.attach.refusal.name_unquotable'], /double quote/i);
  assert.match(en['references.attach.refusal.path_required'], /blank/i);
  assert.match(en['references.attach.refusal.path_control'], /control characters/i);
  assert.match(en['references.attach.refusal.path_unquotable'], /double quote/i);
  for (const key of [
    'scale_x_invalid', 'scale_y_invalid', 'scale_z_invalid',
    'rotation_invalid', 'insert_x_invalid', 'insert_y_invalid', 'insert_z_invalid',
  ]) {
    assert.match(en[`references.attach.refusal.${key}`], /valid number/i, key);
    assert.match(zh[`references.attach.refusal.${key}`], /有效/, key);
  }
  assert.match(en['references.attach.refusal.no_document'], /open a drawing/i);
  assert.match(zh['references.attach.refusal.no_document'], /先打开图纸/);
  assert.match(en['references.attach.refusal.busy'], /current command/i);
  assert.match(zh['references.attach.refusal.busy'], /当前命令/);
  assert.match(en['references.attach.refusal.invalid_input'], /check the attach settings/i);
  assert.match(zh['references.attach.refusal.invalid_input'], /检查附着设置/);
  assert.match(en['references.attach.path_type_relative'], /Relative path/);
  assert.match(en['references.attach.path_type_none'], /No path/);
  assert.match(zh['references.attach.path_type_relative'], /相对路径/);
  assert.match(zh['references.attach.path_type_none'], /无路径/);
  assert.match(en['references.attach.none_value'], /None/);
  assert.match(zh['references.attach.none_value'], /无/);
  assert.match(en['references.attach.browse_title'], /file/i);
  assert.match(zh['references.attach.browse_title'], /文件/);
  assert.match(en['references.attach.browse_unavailable'], /unavailable/i);
  assert.match(zh['references.attach.browse_unavailable'], /无法浏览/);

  const noteKeys = [
    'references.actions.note', 'classicxref.subtitle', 'classicxref.refusal.note',
    'draw.kind.xref.hint', 'draw.kind.externalreferences.hint',
    'draw.kind.classicxref.hint', 'draw.kind.dashxref.hint',
  ];
  for (const key of noteKeys) {
    assert.match(en[key], /-XREF ATTACH/, `${key} names the real attach command`);
    assert.match(zh[key], /-XREF ATTACH/, `${key} zh names the real attach command`);
    assert.match(en[key], /BIND/i, `${key} names bind`);
    assert.match(zh[key], /绑定/, `${key} zh names bind`);
    assert.doesNotMatch(en[key], /Bind.*disabled/i, `${key} no longer keeps bind disabled`);
    assert.doesNotMatch(en[key], /no write API/i, `${key} no longer says bind has no write API`);
    assert.doesNotMatch(en[key], /-XREF BIND <name>` command is available/i,
      `${key} no longer treats bind as command-line only`);
    assert.doesNotMatch(zh[key], /绑定.*禁用/, `${key} zh no longer keeps bind disabled`);
    assert.doesNotMatch(zh[key], /写 API/, `${key} zh no longer says bind has no write API`);
    assert.doesNotMatch(en[key], /autocad|2024/i, key);
    assert.doesNotMatch(zh[key], /autocad|2024/i, key);
    assert.doesNotMatch(en[key], /not wired/i, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(zh[key], /尚未接入/, `${key} no longer calls attach unwired`);
    assert.doesNotMatch(en[key], /not modeled|in this build/i, `${key} has no developer note`);
    assert.doesNotMatch(zh[key], /本构建|未建模/, `${key} has no developer note`);
  }
  for (const key of ['draw.kind.dashxref.hint']) {
    for (const catalog of [en, zh]) {
      assert.match(catalog[key], /ATTACH\|OVERLAY/, `${key} names the overlay option`);
      assert.match(catalog[key], /SCALE s \| SCALE sx sy sz/, `${key} names both scale forms`);
      assert.match(catalog[key], /ROTATE deg/, `${key} names the rotation option`);
      assert.match(catalog[key], /INSERT x y \[z\]/, `${key} names the insertion point option`);
      assert.match(catalog[key], /BIND/, `${key} names the bind action`);
    }
  }
});
