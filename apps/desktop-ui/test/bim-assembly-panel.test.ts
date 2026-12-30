// The BIM assembly tools panel: pure command construction + component source
// contract + CSS scoping + tray/fixture wiring.
//
// The host owns the current selection, assembly semantics and every refusal.
// These tests pin only the line the panel emits, the invalid-input gate, the
// source-level facts a UI edit could otherwise break and the wiring tables.
// The i18n catalog keys are registered separately, so this suite never asserts
// catalog key counts or catalog contents.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  ASSEMBLY_INVALID_KEY,
  ASSEMBLY_NAME_MAX_CHARS,
  assemblyCommand,
  assemblyInputError,
  normalizedAssemblyName,
} from '../src/domains/bim/assembly-tools-model.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { readModule } from './helpers.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

test('the assembly panel emits ASSEMBLY <name...> with the trimmed name unquoted', () => {
  assert.equal(assemblyCommand('Assembly 1'), 'ASSEMBLY Assembly 1');
  assert.equal(assemblyCommand('Curtain Wall Assembly'), 'ASSEMBLY Curtain Wall Assembly');
  assert.equal(assemblyCommand('  Assembly 1  '), 'ASSEMBLY Assembly 1');
  assert.equal(assemblyCommand('As-Built'), 'ASSEMBLY As-Built');
  assert.equal(assemblyCommand('图元 装配'), 'ASSEMBLY 图元 装配');
  assert.equal(
    assemblyCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    `ASSEMBLY ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`,
  );
  // The line never introduces quotes around a name with spaces.
  assert.doesNotMatch(assemblyCommand('A  B'), /["']/);
});

test('assembly names normalize to 1..=64 characters and reject blanks/overlong text', () => {
  assert.equal(normalizedAssemblyName('  Existing  '), 'Existing');
  assert.equal(normalizedAssemblyName('New Assembly'), 'New Assembly');
  assert.equal(normalizedAssemblyName('  Me  You  '), 'Me  You');
  assert.equal(normalizedAssemblyName(''), null);
  assert.equal(normalizedAssemblyName('   '), null);
  assert.equal(normalizedAssemblyName('\t\n'), null);
  assert.equal(normalizedAssemblyName('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS));
  assert.equal(normalizedAssemblyName('a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  // Length counts characters (code points), not UTF-16 code units.
  assert.equal(
    normalizedAssemblyName('\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    '\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS),
  );
  assert.equal(normalizedAssemblyName('\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  assert.equal(
    normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS),
  );
  assert.equal(normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
});

test('assembly names reject every control character range', () => {
  const bad = [
    'bad\nname',
    'bad\tname',
    'bad\rname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u0085name',
    'bad\u009fname',
  ];
  for (const name of bad) {
    assert.equal(normalizedAssemblyName(name), null, JSON.stringify(name));
    assert.equal(assemblyCommand(name), null, JSON.stringify(name));
    assert.equal(assemblyInputError(name), ASSEMBLY_INVALID_KEY, JSON.stringify(name));
  }
  // Empty and overlong names refuse the same way.
  for (const name of ['', '   ', '\t\n', 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)]) {
    assert.equal(assemblyCommand(name), null, JSON.stringify(name));
    assert.equal(assemblyInputError(name), ASSEMBLY_INVALID_KEY, JSON.stringify(name));
  }
});

test('the invalid message key is the panel gate', () => {
  assert.equal(assemblyInputError('Assembly 1'), null);
  assert.equal(assemblyInputError('  Assembly 1  '), null);
  assert.equal(assemblyInputError('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), null);
  assert.equal(assemblyInputError(''), ASSEMBLY_INVALID_KEY);
  assert.equal(assemblyInputError('   '), ASSEMBLY_INVALID_KEY);
  assert.equal(assemblyInputError('bad\nname'), ASSEMBLY_INVALID_KEY);
  assert.equal(ASSEMBLY_INVALID_KEY, 'bim.assembly.invalid');
  assert.equal(ASSEMBLY_NAME_MAX_CHARS, 64);
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /export function BimAssemblyToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  for (const key of [
    'bim.assembly.hint',
    'bim.assembly.name',
    'bim.assembly.create',
  ]) {
    assert.ok(source.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  assert.ok(model.includes("'bim.assembly.invalid'"), 'missing i18n key bim.assembly.invalid');
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
});

test('the panel renders the name input, create button, disabled gate and invalid alert', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /className="bim-assembly"/);
  assert.match(source, /className="bim-schedule__input bim-assembly__name"/);
  assert.match(source, /<input[\s\S]*?type="text"/);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.name'\)\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /className="concept-panel__action bim-assembly__create"/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  assert.equal((source.match(/<button\b/g) ?? []).length, 1);
  assert.match(source, /if \(command !== null\) shell\.runCommand\(command\)/);
});

test('the panel and model carry no hard-coded copy, product name, I/O or status writes', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|autodesk|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
    assert.doesNotMatch(text, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
    assert.doesNotMatch(text, /shell\.status\[[^\]]+\]\s*=[^=]/);
    assert.doesNotMatch(text, /Object\.assign\(shell\.status/);
    assert.doesNotMatch(text, /setStatus\s*\(/);
  }
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
  // No optimistic paint: the dispatch is the last statement of the click.
  assert.doesNotMatch(source, /runCommand\(command\);\s*set/);
  // The host owns selection creation; the panel never writes an assembly locally.
  assert.doesNotMatch(source, /setAssembly|setSelection/);
});

test('the assembly stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/assembly-tools.css');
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
    assert.ok(selector.startsWith('.bim-assembly'), `unscoped selector ${selector}`);
  }
  assert.match(stripped, /\.bim-assembly__name\b/);
  assert.match(stripped, /\.bim-assembly__fields\b/);
});

test('the BIM tray registers assembly and the fixture follows it', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.assembly');
  assert.equal(matches.length, 1, 'bim.assembly appears once in BIM_TRAY');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimAssembly');
  assert.equal(panel.titleKey, 'bim.assembly.title');
  assert.equal(panel.pendingKey, undefined);
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.families') < ids.indexOf('bim.assembly'), 'assembly follows families');
  assert.ok(ids.indexOf('bim.assembly') < ids.indexOf('bim.phasing'), 'assembly precedes phasing');

  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the tray kind, registry and body dispatcher accept bimAssembly', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("import { BimAssemblyToolsBody } from '../bim/BimAssemblyTools.tsx';"));
  assert.ok(body.includes("case 'bimAssembly': return <BimAssemblyToolsBody />;"));
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'bimAssembly'"), 'TrayPanelKind includes bimAssembly');
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'bimAssembly'"), 'registry accepts bimAssembly');
});
