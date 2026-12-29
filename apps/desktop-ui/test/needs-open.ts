// Split out of `xref-attach.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { attachInput, base, reference, status };
