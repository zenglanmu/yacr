// The BIM curtain-by-face-tools panel: pure command construction, validation
// matrix, component source contract, stylesheet scope, tray/ribbon wiring and
// the Massing tab fit.
//
// The host owns the selected planar face, the curtain grid geometry, its frame
// naming and every refusal; these tests pin the line the panel emits, the input
// gates and the source-level facts a UI edit could otherwise break. The shared
// i18n catalogs are owned elsewhere, so this suite never pins a key total or
// requires the new panel keys to exist in the catalog files.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CURTAIN_BY_FACE_FIELDS,
  CURTAIN_BY_FACE_NAME_MAX_CHARS,
  CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  CURTAIN_BY_FACE_TOOLS_MAX_EXTENT,
  curtainByFaceCommand,
  curtainByFaceFieldValid,
  curtainByFaceInputError,
  curtainByFaceName,
  isCurtainByFacePositiveLength,
  isCurtainByFaceSignedDecimal,
} from '../src/domains/bim/curtainbyface-tools-model.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import {
  bimTabRibbonMetrics,
  bodyOf,
  declarations,
  panelsWidth,
  px,
  rules,
} from './helpers-bim-ribbon.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '1e-3', '.5', '1.',
  '--1', '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

const NEGATIVE_SIZES = ['0', '-0', '+0', '-1', '-0.05', '1000000.0001'];

const VALID = {
  spacing: '1',
  mullion: '0.1',
  depth: '0.2',
};

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs|pickFile/;

test('curtain-by-face sizes follow the shared signed-decimal and positive-length contract', () => {
  assert.equal(CURTAIN_BY_FACE_TOOLS_INVALID_KEY, 'bim.curtainbyface.invalid');
  assert.equal(CURTAIN_BY_FACE_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(CURTAIN_BY_FACE_NAME_MAX_CHARS, 64);
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isCurtainByFaceSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isCurtainByFaceSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isCurtainByFaceSignedDecimal(bad), false, JSON.stringify(bad));
  }
  assert.equal(isCurtainByFacePositiveLength(' 0.0001 '), true);
  assert.equal(isCurtainByFacePositiveLength('1000000'), true);
  assert.equal(isCurtainByFacePositiveLength('1000000.0001'), false);
  assert.equal(isCurtainByFacePositiveLength(''), false);
  for (const bad of ['0', '-0', '+0', '-1', '-0.05', 'NaN', 'Infinity', '1e3', '.5', '1.', 'abc', '1 2']) {
    assert.equal(isCurtainByFacePositiveLength(bad), false, bad);
  }
});

test('the panel exposes the five contracted fields in command order and reuses shared labels', () => {
  assert.equal(CURTAIN_BY_FACE_FIELDS.length, 5);
  assert.deepEqual(
    CURTAIN_BY_FACE_FIELDS.map(field => field.key),
    ['spacing', 'mullion', 'depth', 'panel', 'name'],
  );
  assert.deepEqual(
    CURTAIN_BY_FACE_FIELDS.map(field => field.labelKey),
    [
      'bim.curtaingrid.spacing',
      'bim.mullion.width',
      'bim.mullion.depth',
      'bim.curtaingrid.panel',
      'bim.mullion.name',
    ],
  );
  assert.deepEqual(
    CURTAIN_BY_FACE_FIELDS.map(field => field.kind),
    ['positive-length', 'positive-length', 'positive-length', 'positive-length', 'name'],
  );
  assert.deepEqual(
    CURTAIN_BY_FACE_FIELDS.map(field => field.optional === true),
    [false, false, false, true, true],
    'only panel thickness and name are optional',
  );
  const spacing = CURTAIN_BY_FACE_FIELDS[0];
  const panel = CURTAIN_BY_FACE_FIELDS[3];
  const name = CURTAIN_BY_FACE_FIELDS[4];
  for (const field of [spacing, CURTAIN_BY_FACE_FIELDS[1], CURTAIN_BY_FACE_FIELDS[2]]) {
    assert.equal(curtainByFaceFieldValid(field, '1'), true, `${field.key} accepts a positive size`);
    assert.equal(curtainByFaceFieldValid(field, ''), false, `${field.key} is required`);
    assert.equal(curtainByFaceFieldValid(field, '0'), false, `${field.key} refuses zero`);
    assert.equal(curtainByFaceFieldValid(field, '1000000.0001'), false, `${field.key} refuses overflow`);
  }
  assert.equal(curtainByFaceFieldValid(panel, ''), true, 'a blank optional panel is valid');
  assert.equal(curtainByFaceFieldValid(panel, '   '), true, 'a whitespace optional panel is valid');
  assert.equal(curtainByFaceFieldValid(panel, ' 0.05 '), true);
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(curtainByFaceFieldValid(panel, bad), false, `panel=${bad}`);
  }
  assert.equal(curtainByFaceFieldValid(name, ''), true, 'a blank optional name is valid');
  assert.equal(curtainByFaceFieldValid(name, '   '), true, 'a whitespace optional name is valid');
  assert.equal(curtainByFaceFieldValid(name, '  Corner   Post '), true);
  assert.equal(curtainByFaceFieldValid(name, 'a'.repeat(64)), true);
  assert.equal(curtainByFaceFieldValid(name, 'a'.repeat(65)), false);
  assert.equal(curtainByFaceFieldValid(name, 'PANEL Lobby'), false);
  assert.equal(curtainByFaceFieldValid(name, 'PANEL'), false);
  assert.equal(curtainByFaceFieldValid(name, 'panel Lobby'), false);
  assert.equal(curtainByFaceFieldValid(name, 'PANEL2'), true);
  assert.equal(curtainByFaceFieldValid(name, 'My PANEL Lobby'), true);
});

test('curtain-by-face emits CURTAINBYFACE spacing mullion depth with PANEL then name', () => {
  assert.equal(curtainByFaceCommand(VALID), 'CURTAINBYFACE 1 0.1 0.2');
  assert.equal(
    curtainByFaceCommand({ spacing: ' 1.50 ', mullion: '+0.10', depth: ' 2 ' }),
    'CURTAINBYFACE 1.50 +0.10 2',
    'trimmed tokens keep their typed spelling',
  );
  assert.equal(
    curtainByFaceCommand({ spacing: '-0', mullion: '1', depth: '2' }),
    null,
    'negative zero is not a positive length',
  );
  assert.equal(
    curtainByFaceCommand({ ...VALID, panel: '0.05' }),
    'CURTAINBYFACE 1 0.1 0.2 PANEL 0.05',
  );
  assert.equal(
    curtainByFaceCommand({ ...VALID, panel: ' 0.05 ' }),
    'CURTAINBYFACE 1 0.1 0.2 PANEL 0.05',
    'the panel token is trimmed, not quoted',
  );
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(
      curtainByFaceCommand({ ...VALID, panel: blank }),
      'CURTAINBYFACE 1 0.1 0.2',
      `a blank panel ${JSON.stringify(blank)} keeps the shorter command`,
    );
  }
  assert.equal(
    curtainByFaceCommand({ ...VALID, name: 'Lobby' }),
    'CURTAINBYFACE 1 0.1 0.2 Lobby',
    'a name without a panel keeps the historical trailing position',
  );
  assert.equal(
    curtainByFaceCommand({ ...VALID, name: '  Corner   Post  ' }),
    'CURTAINBYFACE 1 0.1 0.2 Corner Post',
    'spaces stay inside the name and whitespace runs collapse',
  );
  assert.equal(
    curtainByFaceCommand({ ...VALID, panel: '0.05', name: '  Corner   Post  ' }),
    'CURTAINBYFACE 1 0.1 0.2 PANEL 0.05 Corner Post',
    'PANEL directly follows depth and the name follows PANEL',
  );
  for (const blank of [undefined, '', '   ']) {
    assert.equal(
      curtainByFaceCommand({ ...VALID, panel: '0.05', name: blank }),
      'CURTAINBYFACE 1 0.1 0.2 PANEL 0.05',
      `a blank name ${JSON.stringify(blank)} omits the name tail`,
    );
  }
});

test('the name contract trims, collapses, bounds code points, refuses controls and the PANEL keyword', () => {
  assert.equal(curtainByFaceName('  Corner   Post  '), 'Corner Post');
  assert.equal(curtainByFaceName('Frame'), 'Frame');
  assert.equal(curtainByFaceName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(curtainByFaceName('a'.repeat(65)), null);
  assert.equal(curtainByFaceName('\u{1F600}'.repeat(64)), '\u{1F600}'.repeat(64));
  assert.equal(curtainByFaceName('\u{1F600}'.repeat(65)), null);
  for (const bad of [
    '', '   ', 'A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB', 'A\u2028B', 'A\u2029B',
  ]) {
    assert.equal(curtainByFaceName(bad), null, `name=${JSON.stringify(bad)}`);
  }
  for (const bad of ['PANEL', 'PANEL Lobby', 'panel Lobby', 'Panel   Lobby', '  PANEL  ']) {
    assert.equal(curtainByFaceName(bad), null, `name=${JSON.stringify(bad)}`);
  }
  assert.equal(curtainByFaceName('PANEL2'), 'PANEL2', 'only a whole first token is the keyword');
  assert.equal(curtainByFaceName('My PANEL Lobby'), 'My PANEL Lobby');
  assert.equal(curtainByFaceName('XPOS ZPOS NAME'), 'XPOS ZPOS NAME');
});

test('curtain-by-face refuses invalid required, optional and conflict inputs', () => {
  for (const field of ['spacing', 'mullion', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        curtainByFaceCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of NEGATIVE_SIZES) {
      assert.equal(curtainByFaceCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  assert.equal(
    curtainByFaceCommand({ spacing: '1', mullion: '0.1' }),
    null,
    'a missing depth field is refused',
  );
  assert.equal(curtainByFaceCommand(null), null);
  assert.equal(curtainByFaceCommand(undefined), null);

  for (const bad of [
    '0', '-0', '+0', '-1', 'NaN', 'Infinity', '-Infinity', '∞', '1e3', '.5', '1.',
    'abc', '1 2', '0x10', '1,5', '1000000.0001', '-1000000.0001', '9'.repeat(400),
  ]) {
    assert.equal(
      curtainByFaceCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of BAD_DECIMALS.filter(token => token.trim() !== '')) {
    assert.equal(
      curtainByFaceCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(curtainByFaceCommand({ ...VALID, panel: bad }), null, `panel=${bad}`);
  }

  for (const bad of [
    'a'.repeat(65),
    'PANEL Lobby',
    'panel Lobby',
    'PANEL',
    'A\u0000B',
    'A\tB',
    'A\nB',
    '\u007f',
    'A\u009fB',
    'A\u2028B',
    'A\u2029B',
  ]) {
    assert.equal(
      curtainByFaceCommand({ ...VALID, name: bad }),
      null,
      `name=${JSON.stringify(bad)} without panel`,
    );
    assert.equal(
      curtainByFaceCommand({ ...VALID, panel: '0.05', name: bad }),
      null,
      `name=${JSON.stringify(bad)} with panel`,
    );
  }
  assert.equal(
    curtainByFaceCommand({ ...VALID, name: 'PANEL2' }),
    'CURTAINBYFACE 1 0.1 0.2 PANEL2',
    'a token that merely starts with PANEL is not the keyword',
  );
  assert.equal(
    curtainByFaceCommand({ ...VALID, panel: '0.05', name: 'My PANEL Lobby' }),
    'CURTAINBYFACE 1 0.1 0.2 PANEL 0.05 My PANEL Lobby',
    'PANEL later in the name is unambiguous after the panel tail',
  );
});

test('curtain-by-face input error is quiet on the empty group and reports partial or invalid input', () => {
  assert.equal(curtainByFaceInputError({ spacing: '', mullion: '', depth: '' }), null);
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', panel: '', name: '' }),
    null,
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '  ', mullion: '\t', depth: ' ', panel: ' ', name: '  ' }),
    null,
  );
  assert.equal(curtainByFaceInputError({}), null);
  assert.equal(curtainByFaceInputError(null), null);

  assert.equal(
    curtainByFaceInputError({ spacing: '1', mullion: '', depth: '' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
    'a partial required group reports invalid',
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', panel: '0.05' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
    'only an optional field typed still reports invalid',
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', name: 'Lobby' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', panel: '0' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
    'an invalid optional value alone reports invalid',
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', name: 'A\u0000B' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainByFaceInputError({ spacing: '', mullion: '', depth: '', name: 'PANEL Lobby' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  );

  assert.equal(curtainByFaceInputError(VALID), null);
  assert.equal(
    curtainByFaceInputError({ ...VALID, panel: '0.05', name: 'Lobby' }),
    null,
  );
  assert.equal(curtainByFaceInputError({ ...VALID, spacing: '0' }), CURTAIN_BY_FACE_TOOLS_INVALID_KEY);
  assert.equal(curtainByFaceInputError({ ...VALID, mullion: 'x' }), CURTAIN_BY_FACE_TOOLS_INVALID_KEY);
  assert.equal(curtainByFaceInputError({ ...VALID, depth: '' }), CURTAIN_BY_FACE_TOOLS_INVALID_KEY);
  assert.equal(curtainByFaceInputError({ ...VALID, panel: '-1' }), CURTAIN_BY_FACE_TOOLS_INVALID_KEY);
  assert.equal(
    curtainByFaceInputError({ ...VALID, name: 'a'.repeat(65) }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainByFaceInputError({ ...VALID, name: 'PANEL Lobby' }),
    CURTAIN_BY_FACE_TOOLS_INVALID_KEY,
  );
});

test('the panel dispatches through useShell and keeps the contracted source shape', async () => {
  const source = await readModule('domains/bim/BimCurtainByFaceTools.tsx');
  assert.match(source, /export function BimCurtainByFaceToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /const input = \{ \.\.\.values \}/);
  assert.match(source, /const command = curtainByFaceCommand\(input\)/);
  assert.match(source, /const error = curtainByFaceInputError\(input\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /t\(error\)/);
  assert.match(source, /t\('bim\.curtainbyface\.invalid'\)/);
  assert.match(source, /t\('bim\.curtainbyface\.hint'\)/);
  assert.match(source, /t\('bim\.curtainbyface\.create'\)/);
  assert.match(source, /CURTAIN_BY_FACE_FIELDS\.map\(field => \(/);
  assert.match(source, /key=\{field\.key\}/);
  assert.match(source, /value=\{values\[field\.key\]\}/);
  assert.match(source, /title=\{t\(field\.labelKey\)\}/);
  assert.match(source, /aria-label=\{t\(field\.labelKey\)\}/);
  assert.match(
    source,
    /aria-invalid=\{typed && !curtainByFaceFieldValid\(field, values\[field\.key\]\)\s*\?\s*true\s*:\s*undefined\}/,
  );
  assert.match(source, /inputMode=\{field\.kind === 'name' \? 'text' : 'decimal'\}/);
  assert.match(source, /type="text"/);
  assert.match(source, /spacing: ''/, 'the spacing state starts blank');
  assert.match(source, /mullion: ''/, 'the mullion state starts blank');
  assert.match(source, /depth: ''/, 'the depth state starts blank');
  assert.match(source, /panel: ''/, 'the panel state starts blank');
  assert.match(source, /name: ''/, 'the name state starts blank');
  assert.equal(CURTAIN_BY_FACE_FIELDS.length, 5, 'the map renders five inputs');
  assert.equal(CURTAIN_BY_FACE_FIELDS.at(-1)?.key, 'name', 'the optional name input comes last');
  assert.equal(CURTAIN_BY_FACE_FIELDS.at(-2)?.key, 'panel', 'the optional panel sits before the name');
  assert.match(source, /bim-curtainbyface__input/, 'the input keeps the panel-scoped class');
  const inputs = source.match(/<input\b/g) ?? [];
  assert.equal(inputs.length, 1, 'one shared input inside the field map');
  const buttons = source.match(/<button\b[^>]*>/g) ?? [];
  assert.equal(buttons.length, 1, 'one create button');
  for (const button of buttons) {
    assert.match(button, /type="button"/);
    assert.match(button, /title=/);
    assert.match(button, /aria-label=\{t\('bim\.curtainbyface\.create'\)\}/);
    assert.match(button, /disabled=\{command === null\}/);
  }
  assert.match(
    source,
    /title=\{command === null[\s\S]*?t\('bim\.curtainbyface\.invalid'\)[\s\S]*?t\('bim\.curtainbyface\.create'\)\}/,
  );
  assert.equal((source.match(/role="alert"/g) ?? []).length, 1, 'one alert paragraph');
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 1, 'one dispatch call');
  assert.equal((source.match(/<select\b/g) ?? []).length, 0, 'no select');
  assert.match(source, /from '\.\/curtainbyface-tools-model\.ts'/);
  assert.match(source, /import '\.\/curtainbyface-tools\.css'/);
  assert.doesNotMatch(source, CJK);
  assert.doesNotMatch(source, PRODUCT);
  assert.doesNotMatch(source, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
  assert.doesNotMatch(source, IO);
  assert.doesNotMatch(
    source,
    /shell\.status\s*=(?!=)|shell\.status\.\w+\s*=(?!=)|setStatus\s*\(|setError\s*\(|setSuccess\s*\(/,
  );
  assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=/);
  assert.doesNotMatch(source, /<ul\b|<ol\b|<li\b/);

  const model = await readModule('domains/bim/curtainbyface-tools-model.ts');
  assert.ok(model.includes("'bim.curtainbyface.invalid'"));
  assert.ok(model.includes('CURTAIN_BY_FACE_TOOLS_INVALID_KEY'));
  for (const key of [
    'bim.curtaingrid.spacing',
    'bim.curtaingrid.panel',
    'bim.mullion.width',
    'bim.mullion.depth',
    'bim.mullion.name',
  ]) {
    assert.ok(model.includes(`'${key}'`), `model reuses ${key}`);
  }
  assert.ok(model.includes('CURTAIN_BY_FACE_NAME_MAX_CHARS'), 'the model bounds the name length');
  assert.ok(model.includes('CURTAIN_BY_FACE_TOOLS_MAX_EXTENT'), 'the model bounds sizes');
  assert.ok(model.includes('PANEL_KEYWORD'), 'the model guards the PANEL keyword');
  assert.ok(model.includes('PANEL ${panel}'), 'the PANEL tail follows depth');
  assert.ok(model.includes("CURTAINBYFACE ${spacing} ${mullion} ${depth}"));
  assert.ok(model.includes('name?: string'), 'the name field is optional in the input type');
  assert.ok(model.includes('panel?: string'), 'the panel field is optional in the input type');
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, IO);
  assert.doesNotMatch(model, CJK);
  assert.doesNotMatch(model, PRODUCT);
  assert.doesNotMatch(model, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);

  const text = `${source}\n${model}`;
  const referenced = new Set(
    [...text.matchAll(/bim\.curtainbyface\.[a-z0-9_]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [
    'bim.curtainbyface.create',
    'bim.curtainbyface.hint',
    'bim.curtainbyface.invalid',
  ]);
});

test('the curtain-by-face stylesheet stays scoped, wraps in a narrow tray and keeps 22px inputs', async () => {
  const css = await readModule('domains/bim/curtainbyface-tools.css');
  const cssRules = rules(css);
  assert.ok(cssRules.length > 0, 'the stylesheet has rules');
  for (const entry of cssRules) {
    for (const part of entry.selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-curtainbyface'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  const root = declarations(bodyOf(css, '.bim-curtainbyface'));
  assert.equal(root.get('min-width'), '0');
  assert.equal(root.get('max-width'), '100%');
  const fields = declarations(bodyOf(css, '.bim-curtainbyface__fields'));
  assert.equal(fields.get('flex-wrap'), 'wrap');
  assert.equal(fields.get('min-width'), '0');
  assert.equal(fields.get('max-width'), '100%');
  const field = declarations(bodyOf(css, '.bim-curtainbyface__field'));
  assert.equal(field.get('min-width'), '0');
  assert.equal(field.get('max-width'), '100%');
  const inputSelector = '.bim-curtainbyface__field .bim-curtainbyface__input';
  const input = declarations(bodyOf(css, inputSelector));
  assert.ok(px(input.get('height'), inputSelector, 'height') >= 22, 'input height >= 22px');
  assert.match(input.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.equal(input.get('max-width'), '100%');
  assert.equal(input.get('min-width'), '0');
  const error = declarations(bodyOf(css, '.bim-curtainbyface__error'));
  assert.equal(error.get('overflow-wrap'), 'anywhere');
  assert.equal(error.get('margin'), '0');
});

test('the curtain-by-face tray panel is registered, dispatched and recorded in the fixture', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.curtainbyface');
  assert.equal(matches.length, 1, 'bim.curtainbyface tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimCurtainByFace');
  assert.equal(panel.titleKey, 'bim.curtainbyface.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.equal(
    ids.indexOf('bim.curtainbyface'),
    ids.indexOf('bim.curtaingrid') + 1,
    'curtainbyface sits directly after curtaingrid',
  );
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\|\s*'bimCurtainByFace'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'bimCurtainByFace'/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ BimCurtainByFaceToolsBody \} from '\.\.\/bim\/BimCurtainByFaceTools\.tsx'/);
  assert.match(body, /case 'bimCurtainByFace': return <BimCurtainByFaceToolsBody \/>/);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.curtainbyface'));
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the Massing curtain-by-face row is one action, focuses its panel and leaves the tab fit unchanged', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const panel = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(panel, 'bim.model_by_face panel');
  assert.deepEqual(
    panel.items.map(item => item.id),
    ['bim.wall_by_face', 'bim.roof_by_face', 'bim.curtain_by_face', 'bim.mullion', 'bim.curtaingrid'],
    'the Model by Face panel keeps its five rows',
  );
  const all = BIM_RIBBON_TABS
    .flatMap(entry => entry.panels)
    .flatMap(entry => entry.items);
  const rows = all.filter(item => item.id === 'bim.curtain_by_face');
  assert.equal(rows.length, 1, 'the curtain-by-face row appears once in the ribbon');
  const row = rows[0];
  assert.equal(row.labelKey, 'bim.item.curtain_by_face');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.curtainByFace);
  assert.equal(row.command, undefined, 'the row opens a panel, not the bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(row.large, undefined, 'the row stays a small button in the same column');
  assert.equal(
    all.filter(item => item.command === 'CURTAINBYFACE').length,
    0,
    'no ribbon row dispatches the bare command anymore',
  );
  assert.equal(SHELL_ACTIONS.curtainByFace, 'curtainByFace');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'curtainByFace').length,
    1,
    'the shell action token appears once',
  );
  assert.equal(typeof PANEL_ACTIONS.curtainByFace, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.curtainByFace], PANEL_ACTIONS.curtainByFace);
  resetDomainStore();
  try {
    PANEL_ACTIONS[SHELL_ACTIONS.curtainByFace]();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.curtainbyface');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }

  const panels = offeredPanels(tab.panels, true);
  const metrics = await bimTabRibbonMetrics('bim.massing');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const { total } = panelsWidth(panels, catalog, metrics);
    const expected = locale === 'zh-CN' ? 783.5 : 798.0;
    assert.ok(
      Math.abs(total - expected) <= 0.05,
      `${locale} Massing width moved after the action switch: ${total}px (expected ${expected}px)`,
    );
    assert.ok(total <= 1920, `${locale} Massing tab needs ${total}px at 1920`);
    assert.ok(1920 - total >= 100, `${locale} Massing tab keeps ${1920 - total}px of margin`);
  }
});
