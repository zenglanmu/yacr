// The BIM link-model panel: pure command construction + component source
// contract. The host owns the user-named file read, the format probe and every
// semantic refusal; these tests pin only the lines the panel emits, the input
// gates, the error-key contract and the source-level facts a UI edit could
// otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  LINK_INVALID_KEY,
  isLinkFormat,
  linkCommand,
  linkIfcCommand,
  linkPathError,
  linkRevitCommand,
  normalizedLinkPath,
} from '../src/domains/bim/link-model.ts';
import { readModule } from './helpers.ts';

test('the IFC action emits LINKIFC <path> for case-insensitive .ifc paths', () => {
  assert.equal(linkIfcCommand('model.ifc'), 'LINKIFC model.ifc');
  assert.equal(linkIfcCommand(' /tmp/My Model.IFC '), 'LINKIFC /tmp/My Model.IFC');
  assert.equal(linkIfcCommand('C:\\Work\\My Model.Ifc'), 'LINKIFC C:\\Work\\My Model.Ifc');
  assert.equal(
    linkIfcCommand('/tmp/one two three.ifc'),
    'LINKIFC /tmp/one two three.ifc',
    'the whole trimmed path is one argument and keeps its spaces',
  );
  assert.equal(
    linkIfcCommand('"/tmp/My Model.ifc"'),
    null,
    'quotes are not stripped; a quoted tail is not a .ifc path',
  );
  assert.equal(
    linkIfcCommand('/tmp/My Model.ifc extra'),
    null,
    'trailing text after the extension is not a .ifc path',
  );
  for (const bad of [
    '', '   ', 'model.rvt', 'model.rte', 'model', 'model.ifc.bak', 'model.ifc.txt',
    'a\nb.ifc', 'a\u0000.ifc', 'a\tb.ifc', 'a\u007f.ifc', 'a\u0080.ifc', 'a\u009fb.ifc',
  ]) {
    assert.equal(linkIfcCommand(bad), null, JSON.stringify(bad));
  }
});

test('the RVT action emits LINKREVIT <path> for case-insensitive .rvt/.rte paths', () => {
  assert.equal(linkRevitCommand('model.rvt'), 'LINKREVIT model.rvt');
  assert.equal(linkRevitCommand(' /tmp/My Model.RVT '), 'LINKREVIT /tmp/My Model.RVT');
  assert.equal(linkRevitCommand('Template.RTE'), 'LINKREVIT Template.RTE');
  assert.equal(
    linkRevitCommand('C:\\Work\\My Model.rte'),
    'LINKREVIT C:\\Work\\My Model.rte',
  );
  assert.equal(
    linkRevitCommand('/tmp/one two three.rvt'),
    'LINKREVIT /tmp/one two three.rvt',
    'the whole trimmed path is one argument and keeps its spaces',
  );
  assert.equal(linkRevitCommand('"/tmp/My Model.rvt"'), null, 'quotes are not stripped');
  for (const bad of [
    '', '   ', 'model.ifc', 'model.rfa', 'model', 'model.rvt.bak', 'model.rte.bak',
    'a\rb.rvt', 'a\u0000.rvt', 'a\u001fb.rte', 'a\u007f.rvt', 'a\u009f.rvt',
  ]) {
    assert.equal(linkRevitCommand(bad), null, JSON.stringify(bad));
  }
  assert.equal(linkCommand('model.rvt', 'rvt'), 'LINKREVIT model.rvt');
  assert.equal(linkCommand('model.ifc', 'ifc'), 'LINKIFC model.ifc');
  assert.equal(linkCommand('model.ifc', 'dwg'), null, 'an unknown format emits nothing');
});

test('path normalization and the shared invalid key gate the fields', () => {
  assert.equal(normalizedLinkPath('  /tmp/My Model.IFC  ', 'ifc'), '/tmp/My Model.IFC');
  assert.equal(normalizedLinkPath('My Model.rte', 'rvt'), 'My Model.rte');
  for (const bad of ['', '   ', 'model.rvt', 'model', 'a\u0000.ifc']) {
    assert.equal(normalizedLinkPath(bad, 'ifc'), null, JSON.stringify(bad));
  }
  assert.equal(normalizedLinkPath('model.ifc', ''), null, 'empty format is not applicable');
  assert.equal(linkPathError('model.ifc', 'ifc'), null);
  assert.equal(linkPathError('model.rvt', 'rvt'), null);
  assert.equal(linkPathError('model.rte', 'rvt'), null);
  assert.equal(linkPathError('model.rvt', 'ifc'), LINK_INVALID_KEY);
  assert.equal(linkPathError('model.ifc', 'rvt'), LINK_INVALID_KEY);
  assert.equal(linkPathError('model', 'ifc'), LINK_INVALID_KEY);
  assert.equal(linkPathError('model.dwg', 'rvt'), LINK_INVALID_KEY);
  assert.equal(linkPathError('', 'ifc'), null, 'an empty path stays quiet before typing');
  assert.equal(linkPathError('   ', 'rvt'), null, 'a blank path stays quiet before typing');
  // An empty or absent format is not applicable: no format-specific hint fires.
  assert.equal(linkPathError('model.dwg', ''), null);
  assert.equal(linkPathError('model.dwg', null), null);
  assert.equal(linkPathError('', null), null);
  assert.equal(LINK_INVALID_KEY, 'bim.link.invalid');
  assert.equal(isLinkFormat('ifc'), true);
  assert.equal(isLinkFormat('rvt'), true);
  assert.equal(isLinkFormat('IFC'), false);
  assert.equal(isLinkFormat(''), false);
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimLink.tsx');
  assert.match(source, /export function BimLinkBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(ifcCommand\)/);
  assert.match(source, /shell\.runCommand\(rvtCommand\)/);
  assert.match(source, /disabled=\{ifcCommand === null\}/);
  assert.match(source, /disabled=\{rvtCommand === null\}/);
  assert.match(source, /linkCommand\(path, 'ifc'\)/);
  assert.match(source, /linkCommand\(path, 'rvt'\)/);
  assert.match(source, /placeholder="\.ifc \/ \.rvt"/);
  // The four panel copy keys plus the model's shared invalid key.
  for (const key of [
    'bim.link.hint',
    'bim.link.path',
    'bim.link.ifc',
    'bim.link.rvt',
  ]) {
    assert.ok(source.includes(`'${key}'`), `panel uses ${key}`);
  }
  // The invalid key belongs to the model; the component renders the key it
  // returns through `t(error)` instead of hard-coding the copy or the key.
  assert.match(source, /t\(error\)/);
  const model = await readModule('domains/bim/link-model.ts');
  assert.ok(model.includes("'bim.link.invalid'"), 'model owns bim.link.invalid');
  assert.ok(model.includes('LINK_INVALID_KEY'), 'model exports the invalid key const');
  // The component carries no hard-coded copy, no product name and no local I/O
  // or claimed outcome; the host's command status and error channel own those.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /Revit/i, 'no product name in the panel source');
  assert.doesNotMatch(source, /shell\.status/);
  assert.doesNotMatch(source, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  // The model is pure: no imports, no I/O, no hard-coded copy.
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(|readFile|pickFile|XMLHttpRequest/);
  const css = await readModule('domains/bim/link.css');
  assert.match(css, /\.bim-link\b/);
  assert.match(css, /\.bim-link__actions\b/);
});
