// The assembly mate list's per-row Flip button contract.
//
// The panel lists the host's `session.assembly_mates` rows in order (the
// `cad_mechanical_tree` mate rows keep session order); each row offers a Flip
// button that sends `MATEFLIP <n>` with the 1-based row position through the
// panel's existing `apply`/`cad_command` funnel. The host owns both the verdict
// (kind/reference refusal, reported verbatim) and the refresh (`commandCount`
// re-read), so this suite reads the panel source, both i18n catalogs and the
// stylesheet only. No DOM is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readCss, readModule } from './helpers.ts';

const PANEL = 'domains/assembly/MateList.tsx';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('every mate row renders a Flip button beside the delete button', async () => {
  const source = await readModule(PANEL);
  const mapAt = source.indexOf('{mates.map((row, idx) => (');
  assert.notEqual(mapAt, -1, 'the mate list map carries the 0-based position');
  const selectAt = source.indexOf('className="assembly-mates__select"', mapAt);
  const flipAt = source.indexOf('className="assembly-mates__flip-button"', mapAt);
  const deleteAt = source.indexOf('className="assembly-mates__delete"', mapAt);
  assert.ok(selectAt > mapAt, 'select button stays first');
  assert.ok(flipAt > selectAt, 'flip button follows the select button');
  assert.ok(deleteAt > flipAt, 'delete button stays after the flip button');
  assert.equal((source.match(/className="assembly-mates__flip-button"/g) ?? []).length, 1,
    'one flip button template per row, rendered inside the row map');

  const buttonStart = source.lastIndexOf('<button', flipAt);
  const buttonEnd = source.indexOf('</button>', flipAt) + '</button>'.length;
  const flip = source.slice(buttonStart, buttonEnd);
  assert.ok(flip.includes('type="button"'));
  assert.ok(flip.includes('title={t(\'assembly.mates.flip\')}'));
  assert.ok(flip.includes('{t(\'assembly.mates.flip\')}'), 'visible label uses the flip key');
  assert.ok(flip.includes('aria-label={t(\'assembly.mates.flip_row\', { index: idx + 1 })}'),
    'aria label names the 1-based row position');
  assert.ok(flip.includes('onClick={() => void apply(`MATEFLIP ${idx + 1}`)}'),
    'click dispatches MATEFLIP with the 1-based row position');
  // The existing delete row button is never disabled; the flip row button
  // follows it. Rows are absent without a document/mates, and the host rejects
  // unsupported kinds/references itself.
  assert.equal(flip.includes('disabled'), false, 'row action buttons carry no prop-side gate');
});

test('the row position maps to the host session mate index', async () => {
  const source = await readModule(PANEL);
  assert.match(source, /setMates\(tree\.rows\.filter\(row => row\.kind === 'mate'\)\)/,
    'mate rows are the host projection rows, in host order');
  assert.equal(source.includes('.sort('), false, 'no re-order');
  assert.equal(source.includes('.reverse('), false, 'no re-order');
  assert.match(source, /mates\.map\(\(row, idx\) => \(/);
  assert.ok(source.includes('MATEFLIP ${idx + 1}'));
});

test('flip uses the existing single cad_command funnel and does not touch local state', async () => {
  const source = await readModule(PANEL);
  const channels = [...source.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(channels, ['cad_select_entities', 'cad_command', 'cad_select_entities', 'cad_command'],
    'no new IPC channel; only the existing selection and command reads remain');
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 2);
  assert.equal((source.match(/invoke\('cad_select_entities'/g) ?? []).length, 2);
  assert.ok(source.includes('const apply = async (command: string) => {'));
  assert.ok(source.includes("const answer = await invoke('cad_command', { command });"));
  assert.ok(source.includes('accepted !== true'));
  assert.ok(source.includes('throw new Error(`${command} was not accepted`);'));

  const flipAt = source.indexOf('className="assembly-mates__flip-button"');
  const buttonStart = source.lastIndexOf('<button', flipAt);
  const flip = source.slice(buttonStart, source.indexOf('</button>', flipAt));
  assert.equal(flip.includes('setMates'), false, 'no optimistic list mutation');
  assert.equal(flip.includes('setError'), false, 'errors stay in the apply funnel');
  assert.equal(flip.includes('cad_select_entities'), false, 'flip does not change selection');
  const listAt = source.indexOf('<ul className="sw-tree">');
  assert.ok(listAt > 0);
  assert.equal(source.slice(listAt).includes('setMates('), false,
    'row rendering and click handlers never write the mates list');
});

test('host refusals are shown verbatim and success refreshes through commandCount', async () => {
  const source = await readModule(PANEL);
  assert.ok(source.includes('{error !== \'\' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}'));
  assert.match(source, /catch \(reason: unknown\) \{[\s\S]*?setError\(reason instanceof Error \? reason\.message : String\(reason\)\);/);
  assert.ok(source.includes('const commandCount = shell.status?.commandLog?.length ?? 0;'));
  assert.match(source, /\}, \[documentLabel, commandCount\]\);/);
});

test('the panel source stays CJK-free and within the code-file size gate', async () => {
  const source = await readModule(PANEL);
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded Chinese in TSX');
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
  assert.equal(source.includes('fetch('), false);
  assert.equal(source.includes('XMLHttpRequest'), false);
  const own = await readFile(new URL('./assembly-mates-flip.test.ts', import.meta.url), 'utf8');
  assert.ok(physicalLines(source) <= 1000, `MateList.tsx is ${physicalLines(source)} lines`);
  assert.ok(physicalLines(own) <= 1000, `assembly-mates-flip.test.ts is ${physicalLines(own)} lines`);
});

test('the flip copy exists in both i18n catalogs with the row placeholder', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['assembly.mates.flip'], '翻转');
  assert.equal(en['assembly.mates.flip'], 'Flip');
  assert.equal(zh['assembly.mates.flip_row'], '翻转第 {index} 个配合');
  assert.equal(en['assembly.mates.flip_row'], 'Flip mate {index}');
  for (const key of ['assembly.mates.flip', 'assembly.mates.flip_row']) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(zh[key].includes('{index}'), en[key].includes('{index}'), `${key} placeholder parity`);
  }
});

test('the flip button has a minimal assembly-scoped style', async () => {
  const css = await readCss();
  assert.match(css, /\.assembly-mates__select,\s*\.assembly-mates__flip-button,\s*\.assembly-mates__delete\s*\{/);
  assert.match(css, /\.assembly-mates__flip-button\s*\{[^}]*margin-left:\s*4px[^}]*\}/);
  assert.match(css, /\.assembly-mates__flip-button:hover\s*\{[^}]*color:\s*var\(--text\)[^}]*\}/);
});
