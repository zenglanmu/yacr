// The BIM load-family panel: pure command construction + component source
// contract. The host owns the user-named file read, the PartAtom parse and
// every semantic refusal; these tests pin only the line the panel emits, the
// input gates and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LOAD_FAMILY_INVALID_KEY,
  loadFamilyCommand,
  loadFamilyPathError,
  loadFamilyTypeCommand,
  normalizedLoadFamilyPath,
} from '../src/domains/bim/load-family-model.ts';
import { readModule } from './helpers.ts';

test('the load-family panel emits LOADFAMILY <path>', () => {
  assert.equal(loadFamilyCommand({ path: 'family.rfa' }), 'LOADFAMILY family.rfa');
  assert.equal(loadFamilyCommand({ path: ' /tmp/My Family.RFT ' }), 'LOADFAMILY /tmp/My Family.RFT');
  assert.equal(loadFamilyCommand({ path: 'C:\\Work\\Door.rfa' }), 'LOADFAMILY C:\\Work\\Door.rfa');
  assert.equal(
    loadFamilyCommand({ path: 'family.rfa', typeName: 'Type A' }),
    'LOADFAMILY family.rfa',
    'the load-family action ignores the optional type field',
  );
  for (const bad of [
    '', '   ', 'family.rvt', 'family', 'family.rfa.bak',
    'a\nb.rfa', 'a\u0000.rfa', 'a\u007f.rfa', 'a\u0080.rfa', 'a\u009fb.rfa',
  ]) {
    assert.equal(loadFamilyCommand({ path: bad }), null, JSON.stringify(bad));
  }
});

test('the type-only action requires a non-empty type name and emits LOADFAMILYTYPE', () => {
  assert.equal(
    loadFamilyTypeCommand({ path: '/tmp/My Family.rfa', typeName: '600 x 2100mm' }),
    'LOADFAMILYTYPE /tmp/My Family.rfa 600 x 2100mm',
  );
  assert.equal(
    loadFamilyTypeCommand({ path: ' Door.rft ', typeName: ' Type A ' }),
    'LOADFAMILYTYPE Door.rft Type A',
  );
  assert.equal(
    loadFamilyTypeCommand({ path: 'Door.rft', typeName: 'Type' }),
    'LOADFAMILYTYPE Door.rft Type',
  );
  assert.equal(loadFamilyTypeCommand({ path: 'Door.rft' }), null, 'a missing type name is refused');
  for (const bad of ['', '   ', '\t\n', 'Type\u0000A', 'Type\nOne']) {
    assert.equal(loadFamilyTypeCommand({ path: 'Door.rft', typeName: bad }), null, JSON.stringify(bad));
  }
  for (const bad of ['', 'Door.rvt', 'bad\nDoor.rft']) {
    assert.equal(loadFamilyTypeCommand({ path: bad, typeName: 'Type' }), null, JSON.stringify(bad));
  }
  // The host splits at the first whitespace after a `.rfa`/`.rft` prefix; a
  // path whose own segment would split earlier must not be sent as one command.
  assert.equal(
    loadFamilyTypeCommand({ path: '/tmp/a.rfa b.rfa', typeName: 'Type A' }),
    null,
  );
});

test('path normalization and the invalid message key gate the fields', () => {
  assert.equal(normalizedLoadFamilyPath('  /tmp/My Family.RFA  '), '/tmp/My Family.RFA');
  assert.equal(normalizedLoadFamilyPath('family.rft'), 'family.rft');
  for (const bad of ['', '   ', 'family.rvt', 'family', 'a\u0000.rfa']) {
    assert.equal(normalizedLoadFamilyPath(bad), null, JSON.stringify(bad));
  }
  assert.equal(loadFamilyPathError('/tmp/My Family.rfa'), null);
  assert.equal(loadFamilyPathError(''), LOAD_FAMILY_INVALID_KEY);
  assert.equal(loadFamilyPathError('family.rvt'), LOAD_FAMILY_INVALID_KEY);
  assert.equal(LOAD_FAMILY_INVALID_KEY, 'bim.loadfamily.invalid');
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimLoadFamily.tsx');
  assert.match(source, /export function BimLoadFamilyBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(loadCommand\)/);
  assert.match(source, /shell\.runCommand\(typeOnlyCommand\)/);
  for (const key of [
    'bim.loadfamily.hint',
    'bim.loadfamily.path',
    'bim.loadfamily.type',
    'bim.loadfamily.load',
    'bim.loadfamily.load_type',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The path error key belongs to the model; the component renders the key it
  // returns through `t(error)` instead of hard-coding the copy or the key.
  assert.match(source, /t\(error\)/);
  const model = await readModule('domains/bim/load-family-model.ts');
  assert.ok(model.includes("'bim.loadfamily.invalid'"));
  // The component carries no hard-coded copy, no product name and no local I/O
  // or claimed outcome; the host's command status and error channel own those.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /AutoCAD|2024|SolidWorks|SketchUp|Revit/i);
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile/);
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|XMLHttpRequest/);
  const css = await readModule('domains/bim/load-family.css');
  assert.match(css, /\.bim-load-family\b/);
});
