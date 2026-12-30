// The BIM opening-tools panel: pure command construction + component source
// contract. The host owns the opening geometry, the psets and every semantic
// refusal; these tests pin only the line the panel emits per group, the input
// gates and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  OPENING_PROFILE_SHAPES,
  OPENING_SLAB_HOSTS,
  OPENING_SLAB_SHAPES,
  OPENING_TOOLS_INVALID_KEY,
  isSignedDecimalText,
  openingFreeCommand,
  openingFreeInputError,
  openingProfileCommand,
  openingProfileInputError,
  openingProfileSlabCommand,
  openingProfileSlabInputError,
} from '../src/domains/bim/opening-tools-model.ts';
import { readModule } from './helpers.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '.5', '1.', '--1',
  '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

test('signed decimal validation matches the grammar and rejects non-finite text', () => {
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isSignedDecimalText(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isSignedDecimalText(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isSignedDecimalText(bad), false, JSON.stringify(bad));
  }
});

test('the wall profile opening emits OPENINGPROFILE <offset> <width> <height> <sill> <shape>', () => {
  assert.equal(
    openingProfileCommand({ offset: '600', width: '1200', height: '1500', sill: '900', shape: 'ELLIPSE' }),
    'OPENINGPROFILE 600 1200 1500 900 ELLIPSE',
  );
  assert.equal(
    openingProfileCommand({ offset: '+800', width: '+1500', height: '1400.25', sill: '0', shape: ' arch ' }),
    'OPENINGPROFILE +800 +1500 1400.25 0 ARCH',
  );
  assert.equal(
    openingProfileCommand({ offset: ' 25 ', width: ' 30 ', height: ' 40 ', sill: ' 10 ', shape: 'ellipse' }),
    'OPENINGPROFILE 25 30 40 10 ELLIPSE',
  );
  for (const shape of OPENING_PROFILE_SHAPES) {
    assert.equal(
      openingProfileCommand({ offset: '0.5', width: '1', height: '1', sill: '0', shape }),
      `OPENINGPROFILE 0.5 1 1 0 ${shape}`,
    );
  }
  const base = { offset: '600', width: '1200', height: '1200', sill: '900', shape: 'CIRCLE' };
  for (const field of ['offset', 'width', 'height', 'sill']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(openingProfileCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
  for (const bad of ['', '   ', 'RECT', 'CIRCLE X', 'CIRCLEX', 'FLOOR']) {
    assert.equal(openingProfileCommand({ ...base, shape: bad }), null, `shape=${JSON.stringify(bad)}`);
  }
});

test('the floor/roof profile opening emits OPENINGPROFILESLAB <host> <x> <y> <width> <depth> <shape>', () => {
  assert.equal(
    openingProfileSlabCommand({ host: 'FLOOR', x: '1', y: '-2.5', width: '3', depth: '+4.25', shape: 'ELLIPSE' }),
    'OPENINGPROFILESLAB FLOOR 1 -2.5 3 +4.25 ELLIPSE',
  );
  assert.equal(
    openingProfileSlabCommand({ host: ' roof ', x: '0', y: '0', width: '600', depth: '600', shape: 'circle' }),
    'OPENINGPROFILESLAB ROOF 0 0 600 600 CIRCLE',
  );
  for (const host of OPENING_SLAB_HOSTS) {
    assert.equal(
      openingProfileSlabCommand({ host, x: '0', y: '0', width: '1', depth: '1', shape: 'CIRCLE' }),
      `OPENINGPROFILESLAB ${host} 0 0 1 1 CIRCLE`,
    );
  }
  for (const shape of OPENING_SLAB_SHAPES) {
    assert.equal(
      openingProfileSlabCommand({ host: 'FLOOR', x: '0', y: '0', width: '1', depth: '1', shape }),
      `OPENINGPROFILESLAB FLOOR 0 0 1 1 ${shape}`,
    );
  }
  const base = { host: 'FLOOR', x: '1', y: '2', width: '4', depth: '4', shape: 'CIRCLE' };
  for (const field of ['x', 'y', 'width', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(openingProfileSlabCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
  for (const bad of ['', '   ', 'WALL', 'FLOOR X', 'ROOFS']) {
    assert.equal(openingProfileSlabCommand({ ...base, host: bad }), null, `host=${JSON.stringify(bad)}`);
  }
  for (const bad of ['', '   ', 'ARCH', 'RECT', 'ELLIPSE X']) {
    assert.equal(openingProfileSlabCommand({ ...base, shape: bad }), null, `shape=${JSON.stringify(bad)}`);
  }
});

test('the freestanding opening emits OPENINGFREE <x> <y> <z> <width> <depth> <height>', () => {
  assert.equal(
    openingFreeCommand({ x: '1', y: '-2', z: '3.5', width: '4', depth: '+5', height: '6' }),
    'OPENINGFREE 1 -2 3.5 4 +5 6',
  );
  assert.equal(
    openingFreeCommand({ x: ' -0 ', y: ' 0.5 ', z: ' -10.25 ', width: ' 1 ', depth: ' 2 ', height: ' 3 ' }),
    'OPENINGFREE -0 0.5 -10.25 1 2 3',
  );
  const base = { x: '1', y: '2', z: '3', width: '4', depth: '5', height: '6' };
  for (const field of ['x', 'y', 'z', 'width', 'depth', 'height']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(openingFreeCommand({ ...base, [field]: bad }), null, `${field}=${JSON.stringify(bad)}`);
    }
  }
});

test('the opening groups stay quiet until typed and report the shared invalid key', () => {
  const emptyProfile = { offset: '', width: '', height: '', sill: '', shape: 'CIRCLE' };
  assert.equal(openingProfileInputError(emptyProfile), null);
  assert.equal(
    openingProfileInputError({ ...emptyProfile, offset: '1' }),
    OPENING_TOOLS_INVALID_KEY,
  );
  assert.equal(
    openingProfileInputError({ ...emptyProfile, offset: '1', width: '2', height: '2', sill: '4' }),
    null,
  );
  assert.equal(
    openingProfileInputError({ ...emptyProfile, offset: 'NaN', width: '2', height: '2', sill: '4' }),
    OPENING_TOOLS_INVALID_KEY,
  );

  const emptySlab = { host: 'FLOOR', x: '', y: '', width: '', depth: '', shape: 'CIRCLE' };
  assert.equal(openingProfileSlabInputError(emptySlab), null);
  assert.equal(openingProfileSlabInputError({ ...emptySlab, x: '1' }), OPENING_TOOLS_INVALID_KEY);
  assert.equal(openingProfileSlabInputError({ ...emptySlab, x: '1', y: '2', width: '4', depth: '4' }), null);

  const emptyFree = { x: '', y: '', z: '', width: '', depth: '', height: '' };
  assert.equal(openingFreeInputError(emptyFree), null);
  assert.equal(openingFreeInputError({ ...emptyFree, x: '1' }), OPENING_TOOLS_INVALID_KEY);
  assert.equal(
    openingFreeInputError({ ...emptyFree, x: '1', y: '2', z: '3', width: '4', depth: '5', height: '6' }),
    null,
  );
  assert.equal(OPENING_TOOLS_INVALID_KEY, 'bim.openingtools.invalid');
});

test('the panel dispatches each group through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimOpeningTools.tsx');
  assert.match(source, /export function BimOpeningToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Every group builds its own command from the model and dispatches it on the
  // one command funnel; each button is gated by its own group's command.
  assert.match(source, /shell\.runCommand\(profileCommand\)/);
  assert.match(source, /shell\.runCommand\(slabCommand\)/);
  assert.match(source, /shell\.runCommand\(freeCommand\)/);
  assert.match(source, /disabled=\{profileCommand === null\}/);
  assert.match(source, /disabled=\{slabCommand === null\}/);
  assert.match(source, /disabled=\{freeCommand === null\}/);
  assert.match(source, /openingProfileCommand\(profileInput\)/);
  assert.match(source, /openingProfileSlabCommand\(slabInput\)/);
  assert.match(source, /openingFreeCommand\(freeInput\)/);
  for (const key of [
    'bim.openingtools.hint',
    'bim.openingtools.profile',
    'bim.openingtools.slab',
    'bim.openingtools.free',
    'bim.openingtools.offset',
    'bim.openingtools.x',
    'bim.openingtools.y',
    'bim.openingtools.z',
    'bim.openingtools.width',
    'bim.openingtools.height',
    'bim.openingtools.depth',
    'bim.openingtools.sill',
    'bim.openingtools.host',
    'bim.openingtools.shape',
    'bim.openingtools.apply',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The invalid copy lives in the model and is rendered through `t(error)`.
  assert.match(source, /t\(profileError\)/);
  assert.match(source, /t\(slabError\)/);
  assert.match(source, /t\(freeError\)/);
  const model = await readModule('domains/bim/opening-tools-model.ts');
  assert.ok(model.includes("'bim.openingtools.invalid'"));
  // No hard-coded copy, no product name, no shell status write and no local
  // I/O or claimed outcome; the host's command status owns the result.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  // The model is pure: no imports, no I/O and no localized copy.
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  // The CSS is scoped to the panel root.
  const css = await readModule('domains/bim/opening-tools.css');
  assert.match(css, /\.bim-openingtools\b/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = withoutComments
    .split('}')
    .map(chunk => chunk.split('{')[0].trim())
    .filter(Boolean);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith('.bim-openingtools'), `unscoped selector: ${part.trim()}`);
    }
  }
});
