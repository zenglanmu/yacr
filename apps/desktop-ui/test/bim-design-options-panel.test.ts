// The BIM design options panel: pure command construction + component source
// contract.
//
// The host owns design-option storage, the active option, assignment and every
// semantic refusal. These tests pin only the lines the panel emits, the name
// gate (including the ambiguous trailing ASSIGN token), the status list read
// and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DESIGN_OPTIONS_INVALID_KEY,
  DESIGN_OPTIONS_NAME_MAX_CHARS,
  designOptionNameError,
  designOptionsCommand,
  normalizedDesignOptionName,
} from '../src/domains/bim/design-options-model.ts';
import { readModule } from './helpers.ts';

test('DESIGNOPTIONS <name> without the assign tick', () => {
  assert.equal(designOptionsCommand({ name: 'Option A', assign: false }), 'DESIGNOPTIONS Option A');
  assert.equal(
    designOptionsCommand({ name: '  Option A  ', assign: false }),
    'DESIGNOPTIONS Option A',
  );
  assert.equal(designOptionsCommand({ name: 'MEP-HVAC', assign: false }), 'DESIGNOPTIONS MEP-HVAC');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(designOptionsCommand({ name: 'mep', assign: false }), 'DESIGNOPTIONS mep');
  assert.equal(
    designOptionsCommand({ name: 'a'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS), assign: false }),
    `DESIGNOPTIONS ${'a'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS)}`,
  );
});

test('DESIGNOPTIONS <name> ASSIGN with the assign tick', () => {
  assert.equal(
    designOptionsCommand({ name: 'Option A', assign: true }),
    'DESIGNOPTIONS Option A ASSIGN',
  );
  assert.equal(
    designOptionsCommand({ name: '  Option A  ', assign: true }),
    'DESIGNOPTIONS Option A ASSIGN',
  );
  assert.equal(designOptionsCommand({ name: 'mep', assign: true }), 'DESIGNOPTIONS mep ASSIGN');
});

test('names ending in a standalone ASSIGN token are refused, checked or not', () => {
  const ambiguous = [
    'ASSIGN',
    'assign',
    'Assign',
    'Option ASSIGN',
    'Option assign',
    '  Option ASSIGN  ',
    'Option  ASSIGN',
    'ASSIGN ASSIGN',
    'Option\tASSIGN',
  ];
  for (const name of ambiguous) {
    assert.equal(designOptionsCommand({ name, assign: false }), null, JSON.stringify(name));
    assert.equal(designOptionsCommand({ name, assign: true }), null, JSON.stringify(name));
    assert.equal(normalizedDesignOptionName(name), null, JSON.stringify(name));
    assert.equal(designOptionNameError(name), DESIGN_OPTIONS_INVALID_KEY, JSON.stringify(name));
  }
  // Only a standalone token is ambiguous: glued forms stay expressible.
  for (const name of ['myASSIGN', 'ASSIGNED', 'Option-ASSIGN', 'ASSIGN Option']) {
    assert.equal(normalizedDesignOptionName(name), name, JSON.stringify(name));
    assert.notEqual(designOptionsCommand({ name, assign: false }), null, JSON.stringify(name));
    assert.notEqual(designOptionsCommand({ name, assign: true }), null, JSON.stringify(name));
  }
});

test('invalid design option names yield no command, checked or not', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS + 1),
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
    assert.equal(designOptionsCommand({ name, assign: false }), null, JSON.stringify(name));
    assert.equal(designOptionsCommand({ name, assign: true }), null, JSON.stringify(name));
    assert.equal(normalizedDesignOptionName(name), null, JSON.stringify(name));
  }
});

test('name length is counted in characters, inner spaces kept', () => {
  assert.equal(normalizedDesignOptionName('  Shared - Level 1  '), 'Shared - Level 1');
  assert.equal(
    normalizedDesignOptionName('\u56fe'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS)),
    '\u56fe'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedDesignOptionName('\u56fe'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(
    normalizedDesignOptionName('\u{1F600}'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS),
  );
  assert.equal(
    normalizedDesignOptionName('\u{1F600}'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS + 1)),
    null,
  );
  assert.equal(DESIGN_OPTIONS_NAME_MAX_CHARS, 64);
});

test('the invalid name key is the panel gate', () => {
  assert.equal(designOptionNameError('Option A'), null);
  assert.equal(designOptionNameError('  Option A  '), null);
  assert.equal(designOptionNameError(''), DESIGN_OPTIONS_INVALID_KEY);
  assert.equal(designOptionNameError('   '), DESIGN_OPTIONS_INVALID_KEY);
  assert.equal(designOptionNameError('bad\nname'), DESIGN_OPTIONS_INVALID_KEY);
  assert.equal(
    designOptionNameError('a'.repeat(DESIGN_OPTIONS_NAME_MAX_CHARS + 1)),
    DESIGN_OPTIONS_INVALID_KEY,
  );
  assert.equal(DESIGN_OPTIONS_INVALID_KEY, 'bim.designoptions.invalid');
});

test('the panel dispatches one command through useShell', async () => {
  const source = await readModule('domains/bim/BimDesignOptions.tsx');
  assert.match(source, /export function BimDesignOptionsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly one command dispatch: Apply.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 1);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /designOptionsCommand\(\{\s*name,\s*assign,?\s*\}\)/);
});

test('the panel has the name field, assign checkbox and one gated Apply button', async () => {
  const source = await readModule('domains/bim/BimDesignOptions.tsx');
  assert.match(source, /type="text"/);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /type="checkbox"/);
  assert.match(source, /checked=\{assign\}/);
  assert.match(source, /setAssign\(event\.currentTarget\.checked\)/);
  // Two buttons: the list rows (pick fills the name) and Apply.
  assert.equal((source.match(/<button\b/g) ?? []).length, 2);
  assert.match(source, /className="bim-designoptions__pick"/);
  // Only Apply is gated on a usable name and never optimistic.
  assert.match(source, /disabled=\{command === null\}/);
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 1);
  assert.match(source, /if \(command !== null\) shell\.runCommand\(command\)/);
});

test('the panel reads the host list and active option, never writes status', async () => {
  const source = await readModule('domains/bim/BimDesignOptions.tsx');
  // Host projections: options + optional active highlight.
  assert.match(source, /shell\.status\?\.designOptions/);
  assert.match(source, /shell\.status\?\.activeDesignOption/);
  assert.match(source, /aria-current=\{isActive \? 'true' : undefined\}/);
  // Clicking a row fills the name field; it does not dispatch or mutate status.
  assert.match(source, /onClick=\{\(\) => setName\(option\)\}/);
  // Empty list renders the empty hint instead of an invented list.
  assert.match(source, /options\.length === 0/);
  assert.match(source, /t\('bim\.designoptions\.empty'\)/);
  // No local copy of the list, no optimistic status write, no local success.
  assert.doesNotMatch(source, /setStatus\s*\(|setOptions\s*\(|setActiveOption\s*\(/);
  assert.doesNotMatch(source, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
  assert.doesNotMatch(source, /shell\.status\[[^\]]+\]\s*=[^=]/);
  assert.doesNotMatch(source, /Object\.assign\(shell\.status/);
});

test('the component and model use the seven contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimDesignOptions.tsx');
  const model = await readModule('domains/bim/design-options-model.ts');
  const keys = [
    'bim.designoptions.title',
    'bim.designoptions.hint',
    'bim.designoptions.name',
    'bim.designoptions.assign',
    'bim.designoptions.apply',
    'bim.designoptions.empty',
    'bim.designoptions.invalid',
  ];
  const combined = `${source}\n${model}`;
  for (const key of keys) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of keys.slice(0, 6)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.designoptions.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
});

test('the panel has no hard-coded copy, product name, I/O or local list state', async () => {
  const source = await readModule('domains/bim/BimDesignOptions.tsx');
  const model = await readModule('domains/bim/design-options-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  // The component carries no persisted/local option state and no fake success.
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|useEffect/);
  assert.doesNotMatch(source, /useState<[^>]*\[\]>/);
});

test('the design options stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/design-options.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) selectors.push(part.trim());
  }
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.bim-designoptions'),
      `unscoped selector ${selector}`,
    );
  }
  assert.match(stripped, /\.bim-designoptions__pick\[aria-current="true"\]/);
});
