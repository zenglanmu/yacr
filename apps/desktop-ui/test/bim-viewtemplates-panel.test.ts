// The BIM view templates panel: pure command construction + component source
// contract.
//
// The host owns the document's view-template list (`cad_status.viewTemplates`)
// and every semantic refusal. These tests pin only the lines the panel emits,
// the name gate, the status-driven list read and the source-level facts a UI
// edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  VIEW_TEMPLATE_INVALID_KEY,
  VIEW_TEMPLATE_NAME_MAX_CHARS,
  normalizedViewTemplateName,
  viewTemplateCommand,
  viewTemplateNameError,
} from '../src/domains/bim/view-templates-model.ts';
import { readModule } from './helpers.ts';

test('the view templates panel emits VIEWTEMPLATE SAVE|APPLY|DELETE <name>', () => {
  assert.equal(viewTemplateCommand('SAVE', 'Coordination'), 'VIEWTEMPLATE SAVE Coordination');
  assert.equal(viewTemplateCommand('APPLY', 'Coordination'), 'VIEWTEMPLATE APPLY Coordination');
  assert.equal(viewTemplateCommand('DELETE', 'Coordination'), 'VIEWTEMPLATE DELETE Coordination');
  // The whole trimmed name is the trailing argument: inner spaces stay part of
  // it and no quotes are added around it.
  assert.equal(viewTemplateCommand('SAVE', 'Plan Level 1'), 'VIEWTEMPLATE SAVE Plan Level 1');
  assert.equal(viewTemplateCommand('APPLY', '  Plan Level 1  '), 'VIEWTEMPLATE APPLY Plan Level 1');
  assert.equal(viewTemplateCommand('DELETE', 'Plan   Level 1'), 'VIEWTEMPLATE DELETE Plan   Level 1');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(viewTemplateCommand('SAVE', 'myView'), 'VIEWTEMPLATE SAVE myView');
  assert.equal(viewTemplateCommand('APPLY', 'MYVIEW'), 'VIEWTEMPLATE APPLY MYVIEW');
  const max = 'a'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS);
  assert.equal(viewTemplateCommand('SAVE', max), `VIEWTEMPLATE SAVE ${max}`);
});

test('invalid template names yield no command for every action', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u009fname',
  ];
  for (const name of bad) {
    for (const action of ['SAVE', 'APPLY', 'DELETE']) {
      assert.equal(
        viewTemplateCommand(action, name),
        null,
        `${action}: ${JSON.stringify(name)}`,
      );
    }
    assert.equal(normalizedViewTemplateName(name), null, JSON.stringify(name));
  }
  // Only the three panel actions are accepted; LIST is host-driven, not a
  // button command.
  assert.equal(viewTemplateCommand('LIST', 'Coordination'), null);
});

test('template names normalize like the host validation', () => {
  assert.equal(normalizedViewTemplateName('  Plan Level 1  '), 'Plan Level 1');
  assert.equal(normalizedViewTemplateName('Plan   Level 1'), 'Plan   Level 1');
  assert.equal(normalizedViewTemplateName('As-Built'), 'As-Built');
  assert.equal(
    normalizedViewTemplateName('\u56fe'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS)),
    '\u56fe'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedViewTemplateName('\u56fe'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(
    normalizedViewTemplateName('\u{1F600}'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedViewTemplateName('\u{1F600}'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(VIEW_TEMPLATE_NAME_MAX_CHARS, 64);
});

test('the invalid name key is the panel gate', () => {
  assert.equal(viewTemplateNameError('Plan Level 1'), null);
  assert.equal(viewTemplateNameError('  Plan Level 1  '), null);
  assert.equal(viewTemplateNameError(''), VIEW_TEMPLATE_INVALID_KEY);
  assert.equal(viewTemplateNameError('   '), VIEW_TEMPLATE_INVALID_KEY);
  assert.equal(viewTemplateNameError('bad\nname'), VIEW_TEMPLATE_INVALID_KEY);
  assert.equal(
    viewTemplateNameError('a'.repeat(VIEW_TEMPLATE_NAME_MAX_CHARS + 1)),
    VIEW_TEMPLATE_INVALID_KEY,
  );
  assert.equal(VIEW_TEMPLATE_INVALID_KEY, 'bim.viewtemplates.invalid');
});

test('the panel dispatches all three actions through useShell with disabled gates', async () => {
  const source = await readModule('domains/bim/BimViewTemplates.tsx');
  assert.match(source, /export function BimViewTemplatesBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly three command dispatches: save, apply, delete.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 3);
  assert.match(source, /viewTemplateCommand\('SAVE', name\)/);
  assert.match(source, /viewTemplateCommand\('APPLY', name\)/);
  assert.match(source, /viewTemplateCommand\('DELETE', name\)/);
  assert.match(source, /disabled=\{saveCommand === null\}/);
  assert.match(source, /disabled=\{applyCommand === null\}/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 3);
});

test('the panel reads the status template list and fills the field from a row', async () => {
  const source = await readModule('domains/bim/BimViewTemplates.tsx');
  assert.match(source, /type="text"/);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  // The list comes from the host status and is treated as absent/empty when
  // the projection is missing.
  assert.match(source, /shell\.status\?\.viewTemplates/);
  assert.match(source, /Array\.isArray\(/);
  assert.match(source, /setName\(template\)/);
  assert.match(source, /aria-pressed=\{normalizedName === template\}/);
  assert.match(source, /templates\.length === 0/);
  assert.match(source, /t\('bim\.viewtemplates\.empty'\)/);
});

test('the component and model use the seven contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimViewTemplates.tsx');
  const model = await readModule('domains/bim/view-templates-model.ts');
  const keys = [
    'bim.viewtemplates.hint',
    'bim.viewtemplates.name',
    'bim.viewtemplates.save',
    'bim.viewtemplates.apply',
    'bim.viewtemplates.delete',
    'bim.viewtemplates.empty',
    'bim.viewtemplates.invalid',
  ];
  const combined = `${source}\n${model}`;
  for (const key of keys) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of keys.slice(0, 6)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.viewtemplates.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
});

test('the panel has no hard-coded copy, product name, I/O or status writes', async () => {
  const source = await readModule('domains/bim/BimViewTemplates.tsx');
  const model = await readModule('domains/bim/view-templates-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The component only reads the status projection; it never writes it and
  // keeps no optimistic local list/template store.
  assert.match(source, /shell\.status\?\.viewTemplates/);
  assert.doesNotMatch(source, /shell\.status\s*=(?!=)/);
  assert.doesNotMatch(source, /shell\.status\.\w+\s*=(?!=)/);
  assert.doesNotMatch(source, /shell\.status\s*\[[^\]]*\]\s*=(?!=)/);
  assert.doesNotMatch(source, /setTemplates|useEffect/);
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
});

test('the view templates stylesheet targets only the panel root', async () => {
  const css = await readModule('domains/bim/view-templates.css');
  assert.match(css, /\.bim-viewtemplates\b/);
  assert.match(css, /\.bim-viewtemplates__list\b/);
  assert.match(css, /\.bim-viewtemplates__pick\b/);
  const body = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const chunk of body.split('}')) {
    const selector = chunk.split('{')[0].trim();
    if (selector === '') continue;
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-viewtemplates'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
});
