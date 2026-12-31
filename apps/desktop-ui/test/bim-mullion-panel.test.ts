// The BIM mullion-tools panel: pure command construction, component source
// contract, stylesheet scope, tray/ribbon wiring and the Massing tab fit.
//
// The host owns the mullion solid, its document semantics and every refusal;
// these tests pin the line the panel emits, the input gates, the name join and
// the source-level facts a UI edit could otherwise break. The i18n catalogs are
// shared with the rest of the shell, so this suite never pins a key total.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MULLION_DIMENSION_LABEL_KEYS,
  MULLION_NAME_MAX_CHARS,
  MULLION_ORIENTATIONS,
  MULLION_TOOLS_INVALID_KEY,
  MULLION_TOOLS_MAX_EXTENT,
  isMullionCoordinate,
  isMullionPositiveLength,
  isMullionSignedDecimal,
  mullionCommand,
  mullionDimensionsFor,
  mullionInputError,
  mullionName,
} from '../src/domains/bim/mullion-tools-model.ts';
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

const VALID = {
  x: '1',
  y: '-2',
  z: '3.5',
  height: '4',
  width: '+5',
  depth: '6',
  name: '',
};

const VALID_HORIZONTAL = {
  x: '1',
  y: '-2',
  z: '3.5',
  orientation: 'horizontal',
  length: '7',
  height: '4',
  depth: '6',
  name: '',
};

const PANEL_KEYS = [
  'bim.mullion.hint',
  'bim.mullion.x',
  'bim.mullion.y',
  'bim.mullion.z',
  'bim.mullion.orientation',
  'bim.mullion.vertical',
  'bim.mullion.horizontal',
  'bim.mullion.name',
  'bim.mullion.create',
  'bim.mullion.invalid',
];

const MODEL_DIMENSION_KEYS = [
  'bim.mullion.height',
  'bim.mullion.width',
  'bim.mullion.depth',
  'bim.mullion.length',
];

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs|pickFile/;

function tags(source, name) {
  return source.match(new RegExp(`<${name}\\b[^>]*>`, 'g')) ?? [];
}

test('mullion coordinates and sizes follow the shared decimal and extent contract', () => {
  assert.equal(MULLION_TOOLS_INVALID_KEY, 'bim.mullion.invalid');
  assert.equal(MULLION_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(MULLION_NAME_MAX_CHARS, 64);
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isMullionSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isMullionSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isMullionSignedDecimal(bad), false, JSON.stringify(bad));
  }
  assert.equal(isMullionCoordinate(' 1000000 '), true);
  assert.equal(isMullionCoordinate('-1000000'), true);
  assert.equal(isMullionCoordinate('1000000.0001'), false);
  assert.equal(isMullionCoordinate('-1000000.0001'), false);
  assert.equal(isMullionCoordinate(''), false);
  assert.equal(isMullionPositiveLength('0.0001'), true);
  assert.equal(isMullionPositiveLength('1000000'), true);
  assert.equal(isMullionPositiveLength('1000000.0001'), false);
  assert.equal(isMullionPositiveLength('0'), false);
  assert.equal(isMullionPositiveLength('-0'), false);
  assert.equal(isMullionPositiveLength('-1'), false);
});

test('mullion orientation selects the vertical or horizontal dimension set', () => {
  assert.deepEqual([...MULLION_ORIENTATIONS], ['vertical', 'horizontal']);
  assert.deepEqual(
    mullionDimensionsFor('vertical').map(field => field.key),
    ['height', 'width', 'depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('horizontal').map(field => field.key),
    ['length', 'height', 'depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('vertical').map(field => field.labelKey),
    ['bim.mullion.height', 'bim.mullion.width', 'bim.mullion.depth'],
  );
  assert.deepEqual(
    mullionDimensionsFor('horizontal').map(field => field.labelKey),
    ['bim.mullion.length', 'bim.mullion.height', 'bim.mullion.depth'],
  );
  assert.equal(MULLION_DIMENSION_LABEL_KEYS.height, 'bim.mullion.height');
  assert.equal(MULLION_DIMENSION_LABEL_KEYS.width, 'bim.mullion.width');
  assert.equal(MULLION_DIMENSION_LABEL_KEYS.length, 'bim.mullion.length');
  assert.equal(MULLION_DIMENSION_LABEL_KEYS.depth, 'bim.mullion.depth');
});

test('mullion emits MULLION <x> <y> <z> <height> <width> <depth> [name]', () => {
  // The command order is height, width, depth even though the section's width
  // runs along X and its depth along Y.
  assert.equal(mullionCommand(VALID), 'MULLION 1 -2 3.5 4 +5 6');
  assert.equal(
    mullionCommand({
      x: ' 1000000 ',
      y: ' -1000000 ',
      z: ' 0.0001 ',
      height: ' 1000000 ',
      width: ' 0.0001 ',
      depth: ' +2 ',
      name: '  Corner   Post  ',
    }),
    'MULLION 1000000 -1000000 0.0001 1000000 0.0001 +2 Corner Post',
  );
  assert.equal(mullionCommand({ ...VALID, name: '   ' }), 'MULLION 1 -2 3.5 4 +5 6');
  assert.equal(
    mullionCommand({ x: '-0', y: '+0', z: '0', height: '1', width: '2', depth: '3', name: '' }),
    'MULLION -0 +0 0 1 2 3',
  );
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        mullionCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['1000000.0001', '-1000000.0001']) {
      assert.equal(mullionCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  for (const field of ['height', 'width', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        mullionCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['0', '-0', '+0', '-1', '1000000.0001']) {
      assert.equal(mullionCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
});

test('horizontal mullion emits MULLIONH <x> <y> <z> <length> <height> <depth> [name]', () => {
  assert.equal(mullionCommand(VALID), 'MULLION 1 -2 3.5 4 +5 6', 'default stays vertical');
  assert.equal(
    mullionCommand({ ...VALID, orientation: 'vertical' }),
    'MULLION 1 -2 3.5 4 +5 6',
  );
  assert.equal(mullionCommand(VALID_HORIZONTAL), 'MULLIONH 1 -2 3.5 7 4 6');
  assert.equal(
    mullionCommand({ ...VALID_HORIZONTAL, width: '999' }),
    'MULLIONH 1 -2 3.5 7 4 6',
    'the horizontal grammar never reads the vertical width field',
  );
  assert.equal(
    mullionCommand({ ...VALID, length: '999' }),
    'MULLION 1 -2 3.5 4 +5 6',
    'the vertical grammar never reads the horizontal length field',
  );
  assert.equal(
    mullionCommand({
      x: ' 1000000 ',
      y: ' -1000000 ',
      z: ' 0.0001 ',
      orientation: 'horizontal',
      length: ' 1000000 ',
      height: ' 0.0001 ',
      depth: ' +2 ',
      name: '  Corner   Post  ',
    }),
    'MULLIONH 1000000 -1000000 0.0001 1000000 0.0001 +2 Corner Post',
  );
  assert.equal(
    mullionCommand({ ...VALID_HORIZONTAL, name: '   ' }),
    'MULLIONH 1 -2 3.5 7 4 6',
  );
  assert.equal(
    mullionCommand({
      x: '-0', y: '+0', z: '0', orientation: 'horizontal',
      length: '1', height: '2', depth: '3', name: '',
    }),
    'MULLIONH -0 +0 0 1 2 3',
  );
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        mullionCommand({ ...VALID_HORIZONTAL, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['1000000.0001', '-1000000.0001']) {
      assert.equal(
        mullionCommand({ ...VALID_HORIZONTAL, [field]: bad }),
        null,
        `${field}=${bad}`,
      );
    }
  }
  for (const field of ['length', 'height', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        mullionCommand({ ...VALID_HORIZONTAL, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['0', '-0', '+0', '-1', '1000000.0001']) {
      assert.equal(
        mullionCommand({ ...VALID_HORIZONTAL, [field]: bad }),
        null,
        `${field}=${bad}`,
      );
    }
  }
  assert.equal(
    mullionCommand({ ...VALID_HORIZONTAL, name: 'Corner ASSIGN' }),
    'MULLIONH 1 -2 3.5 7 4 6 Corner ASSIGN',
    'no parser reads a trailing keyword out of the free name',
  );
  assert.equal(
    mullionCommand({ ...VALID_HORIZONTAL, name: 'a'.repeat(64) }),
    `MULLIONH 1 -2 3.5 7 4 6 ${'a'.repeat(64)}`,
  );
  assert.equal(mullionCommand({ ...VALID_HORIZONTAL, name: 'a'.repeat(65) }), null);
  assert.equal(mullionCommand({ ...VALID_HORIZONTAL, name: '😀'.repeat(65) }), null);
  for (const bad of ['A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB']) {
    assert.equal(mullionCommand({ ...VALID_HORIZONTAL, name: bad }), null, JSON.stringify(bad));
  }
  assert.equal(mullionCommand({ ...VALID, orientation: 'diagonal' }), null);
  assert.equal(
    mullionInputError({ ...VALID, orientation: 'diagonal' }),
    MULLION_TOOLS_INVALID_KEY,
  );
});

test('mullion name contract: 1..64 code points, spaces collapse, controls refused', () => {
  assert.equal(mullionName('Corner Post'), 'Corner Post');
  assert.equal(mullionName('  Corner   Post  '), 'Corner Post');
  assert.equal(mullionName('Box\u00a0One'), 'Box One');
  assert.equal(mullionName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(mullionName('a'.repeat(65)), null);
  assert.equal(mullionName('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(mullionName('😀'.repeat(65)), null, '65 astral characters are too long');
  for (const bad of [
    '', '   ', '\t\n', 'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB', 'A\u0085B',
  ]) {
    assert.equal(mullionName(bad), null, JSON.stringify(bad));
  }
  assert.equal(
    mullionCommand({ ...VALID, name: 'a'.repeat(64) }),
    `MULLION 1 -2 3.5 4 +5 6 ${'a'.repeat(64)}`,
  );
  assert.equal(mullionCommand({ ...VALID, name: 'a'.repeat(65) }), null);
  assert.equal(mullionCommand({ ...VALID, name: '😀'.repeat(65) }), null);
  assert.equal(
    mullionCommand({ ...VALID, name: '  Corner   Post  ' }),
    'MULLION 1 -2 3.5 4 +5 6 Corner Post',
    'internal whitespace collapses to the single-space token join the host parser applies',
  );
  assert.equal(mullionCommand({ ...VALID, name: '   ' }), 'MULLION 1 -2 3.5 4 +5 6');
  for (const bad of ['A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB']) {
    assert.equal(mullionCommand({ ...VALID, name: bad }), null, JSON.stringify(bad));
  }
  // No parser reads a trailing keyword out of the free name.
  assert.equal(
    mullionCommand({ ...VALID, name: 'Corner ASSIGN' }),
    'MULLION 1 -2 3.5 4 +5 6 Corner ASSIGN',
  );
});

test('the mullion group stays quiet when empty and reports the shared invalid key', () => {
  const empty = { x: '', y: '', z: '', height: '', width: '', depth: '', name: '' };
  assert.equal(mullionInputError(empty), null);
  assert.equal(mullionInputError({ ...empty, name: '   ' }), null);
  assert.equal(mullionInputError({ ...empty, name: 'Post' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...empty, x: '1' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...empty, height: '2' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ x: '1', y: '2', z: '3', height: '4', width: '5', depth: '6', name: '' }), null);
  assert.equal(mullionInputError({ x: '1', y: '2', z: '3', height: '4', width: '5', depth: '6', name: 'Post' }), null);
  assert.equal(mullionInputError({ ...VALID, height: '0' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID, width: 'NaN' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID, depth: '1000000.0001' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID, x: '1000000.0001' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID, name: 'a'.repeat(65) }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID, name: 'A\u0000B' }), MULLION_TOOLS_INVALID_KEY);
});

test('the horizontal mullion group stays quiet when empty and reports the shared invalid key', () => {
  const empty = {
    x: '', y: '', z: '', orientation: 'horizontal',
    length: '', height: '', depth: '', name: '',
  };
  assert.equal(mullionInputError(empty), null);
  assert.equal(mullionInputError({ ...empty, name: '   ' }), null);
  assert.equal(mullionInputError({ ...empty, name: 'Post' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...empty, x: '1' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...empty, length: '2' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError(VALID_HORIZONTAL), null);
  assert.equal(mullionInputError({ ...VALID_HORIZONTAL, length: '0' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(mullionInputError({ ...VALID_HORIZONTAL, height: 'NaN' }), MULLION_TOOLS_INVALID_KEY);
  assert.equal(
    mullionInputError({ ...VALID_HORIZONTAL, depth: '1000000.0001' }),
    MULLION_TOOLS_INVALID_KEY,
  );
  assert.equal(
    mullionInputError({ ...VALID_HORIZONTAL, width: 'not-a-size' }),
    null,
    'the hidden vertical width field does not make a horizontal group invalid',
  );
  assert.equal(
    mullionInputError({ ...VALID, length: 'not-a-size' }),
    null,
    'the hidden horizontal length field does not make a vertical group invalid',
  );
});

test('the panel dispatches through useShell and keeps the contracted source shape', async () => {
  const source = await readModule('domains/bim/BimMullionTools.tsx');
  assert.match(source, /export function BimMullionToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /mullionCommand\(input\)/);
  assert.match(source, /mullionInputError\(input\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /t\(error\)/);
  assert.match(source, /t\('bim\.mullion\.invalid'\)/);
  // The orientation select, coordinates, three orientation-specific dimensions
  // and the optional name all use the contracted i18n keys.
  for (const key of PANEL_KEYS) {
    assert.ok(source.includes(`'${key}'`), `panel uses ${key}`);
  }
  assert.match(source, /useState<MullionOrientation>\('vertical'\)/);
  assert.match(source, /mullionDimensionsFor\(orientation\)/);
  assert.match(source, /const changeOrientation = \(next: MullionOrientation\) => \{/);
  assert.match(source, /setOrientation\(next\)/);
  assert.match(
    source,
    /setDimensions\(\{ height: '', width: '', length: '', depth: '' \}\)/,
  );
  const switchStart = source.indexOf('const changeOrientation');
  const switchBody = source.slice(switchStart, source.indexOf('return (', switchStart));
  assert.doesNotMatch(
    switchBody,
    /setX\(|setY\(|setZ\(|setName\(/,
    'switching orientation keeps the position and name drafts',
  );
  assert.equal((source.match(/<select\b/g) ?? []).length, 1, 'one orientation select');
  const selectStart = source.indexOf('<select');
  const selectEnd = source.indexOf('</select>', selectStart);
  assert.ok(selectStart >= 0, 'orientation select opens');
  assert.ok(selectEnd > selectStart, 'orientation select closes');
  const select = source.slice(selectStart, selectEnd + '</select>'.length);
  assert.match(select, /className="bim-mullion__orientation"/);
  assert.match(select, /value=\{orientation\}/);
  assert.match(select, /title=\{t\('bim\.mullion\.orientation'\)\}/);
  assert.match(select, /aria-label=\{t\('bim\.mullion\.orientation'\)\}/);
  assert.match(select, /onChange=\{event =>\s*changeOrientation/);
  const options = tags(source, 'option');
  assert.equal(options.length, 2, 'two orientation options');
  assert.ok(options.some(option => /value="vertical"/.test(option)));
  assert.ok(options.some(option => /value="horizontal"/.test(option)));
  assert.match(
    source,
    /<option value="vertical">\{t\('bim\.mullion\.vertical'\)\}<\/option>/,
  );
  assert.match(
    source,
    /<option value="horizontal">\{t\('bim\.mullion\.horizontal'\)\}<\/option>/,
  );
  assert.match(source, /inputMode="text"/);
  assert.match(source, /name\s+invalid=\{nameInvalid\}/);
  // The helper input and the create button expose title/aria/invalid/gate.
  const inputs = tags(source, 'input');
  assert.equal(inputs.length, 1, 'one shared input helper');
  for (const input of inputs) {
    assert.match(input, /title=\{label\}/);
    assert.match(input, /aria-label=\{label\}/);
    assert.match(input, /aria-invalid=\{invalid \? true : undefined\}/);
    assert.match(input, /type="text"/);
  }
  const buttons = tags(source, 'button');
  assert.equal(buttons.length, 1, 'one create button');
  for (const button of buttons) {
    assert.match(button, /type="button"/);
    assert.match(button, /title=/);
    assert.match(button, /aria-label=\{t\('bim\.mullion\.create'\)\}/);
    assert.match(button, /disabled=/);
  }
  assert.equal((source.match(/role="alert"/g) ?? []).length, 1, 'one alert paragraph');
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 1, 'one dispatch call');
  // Only the contracted new keys appear in the component; the invalid key lives
  // in the model and is rendered through `t(error)`.
  const referenced = new Set(
    [...source.matchAll(/bim\.mullion\.[a-z0-9_]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [...PANEL_KEYS].sort());
  assert.match(source, /from '\.\/mullion-tools-model\.ts'/);
  assert.match(source, /import '\.\/mullion-tools\.css'/);
  assert.match(source, /const error = mullionInputError\(input\)/);
  assert.doesNotMatch(source, CJK);
  assert.doesNotMatch(source, PRODUCT);
  assert.doesNotMatch(source, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
  assert.doesNotMatch(source, IO);
  assert.doesNotMatch(source, /shell\.status\s*=(?!=)|shell\.status\.\w+\s*=(?!=)|setStatus\s*\(|setError\s*\(|setSuccess\s*\(/);
  assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=/);
  assert.doesNotMatch(source, /<ul\b|<ol\b|<li\b/);

  const model = await readModule('domains/bim/mullion-tools-model.ts');
  assert.ok(model.includes("'bim.mullion.invalid'"));
  assert.ok(model.includes('MULLION_TOOLS_INVALID_KEY'));
  assert.ok(model.includes('MULLION_NAME_MAX_CHARS'));
  assert.ok(model.includes('MULLIONH'));
  assert.ok(model.includes('mullionDimensionsFor'));
  for (const key of MODEL_DIMENSION_KEYS) {
    assert.ok(model.includes(`'${key}'`), `model maps ${key}`);
  }
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, IO);
  assert.doesNotMatch(model, CJK);
  assert.doesNotMatch(model, PRODUCT);
  assert.doesNotMatch(model, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
});

test('the mullion stylesheet stays scoped, wraps in a narrow tray and keeps 22px inputs', async () => {
  const css = await readModule('domains/bim/mullion-tools.css');
  const cssRules = rules(css);
  assert.ok(cssRules.length > 0, 'the stylesheet has rules');
  for (const entry of cssRules) {
    for (const part of entry.selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-mullion'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  const root = declarations(bodyOf(css, '.bim-mullion'));
  assert.equal(root.get('min-width'), '0');
  assert.equal(root.get('max-width'), '100%');
  const fields = declarations(bodyOf(css, '.bim-mullion__fields'));
  assert.equal(fields.get('flex-wrap'), 'wrap');
  assert.equal(fields.get('min-width'), '0');
  assert.equal(fields.get('max-width'), '100%');
  const field = declarations(bodyOf(css, '.bim-mullion__field'));
  assert.equal(field.get('min-width'), '0');
  assert.equal(field.get('max-width'), '100%');
  const inputSelector = '.bim-mullion__field .bim-mullion__input';
  const input = declarations(bodyOf(css, inputSelector));
  assert.ok(px(input.get('height'), inputSelector, 'height') >= 22, 'input height >= 22px');
  assert.equal(input.get('max-width'), '100%');
  assert.equal(input.get('min-width'), '0');
  const orientationSelector = '.bim-mullion__orientation';
  const orientation = declarations(bodyOf(css, orientationSelector));
  assert.equal(
    px(orientation.get('height'), orientationSelector, 'height'),
    22,
    'orientation select keeps the 22px control height',
  );
  assert.match(orientation.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.equal(orientation.get('max-width'), '100%');
  assert.equal(orientation.get('min-width'), '0');
  const nameSelector = '.bim-mullion__field--name .bim-mullion__input';
  const nameInput = declarations(bodyOf(css, nameSelector));
  assert.match(input.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.match(nameInput.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.ok(
    Number.parseFloat(nameInput.get('width')) > Number.parseFloat(input.get('width')),
    'the name input is wider than a numeric input',
  );
  assert.equal(nameInput.get('max-width'), '100%');
  assert.equal(nameInput.get('min-width'), '0');
  const error = declarations(bodyOf(css, '.bim-mullion__error'));
  assert.equal(error.get('overflow-wrap'), 'anywhere');
});

test('the mullion tray panel is registered, dispatched and recorded in the fixture', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.mullion');
  assert.equal(matches.length, 1, 'bim.mullion tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimMullion');
  assert.equal(panel.titleKey, 'bim.mullion.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.equal(ids.indexOf('bim.mullion'), ids.indexOf('bim.assembly') + 1, 'mullion sits next to assembly');
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\|\s*'bimMullion'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'bimMullion'/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ BimMullionToolsBody \} from '\.\.\/bim\/BimMullionTools\.tsx'/);
  assert.match(body, /case 'bimMullion': return <BimMullionToolsBody \/>/);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.mullion'));
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the Massing mullion ribbon row opens its panel exactly once', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const panel = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(panel, 'bim.model_by_face panel');
  assert.deepEqual(
    panel.items.map(item => item.id),
    ['bim.wall_by_face', 'bim.roof_by_face', 'bim.curtain_by_face', 'bim.mullion', 'bim.curtaingrid'],
    'the mullion row appends to the existing Model by Face panel',
  );
  const rows = panel.items.filter(item => item.id === 'bim.mullion');
  assert.equal(rows.length, 1);
  const row = rows[0];
  assert.equal(row.labelKey, 'bim.mullion.title');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.mullion);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(row.large, undefined, 'the row is a small button in the same column');
  const all = BIM_RIBBON_TABS
    .flatMap(entry => entry.panels)
    .flatMap(entry => entry.items)
    .filter(item => item.id === 'bim.mullion');
  assert.equal(all.length, 1, 'the mullion row appears once in the ribbon');
  const icons = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(icons);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  assert.match(map[1], /\n  bimCurtainByFace:/, 'bimCurtainByFace resolves');
  assert.equal(SHELL_ACTIONS.mullion, 'mullion');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'mullion').length,
    1,
    'the shell action token appears once',
  );
  assert.equal(typeof PANEL_ACTIONS.mullion, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.mullion], PANEL_ACTIONS.mullion);
  resetDomainStore();
  try {
    PANEL_ACTIONS.mullion();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.mullion');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }
});

test('the Massing tab keeps its recorded width after adding the fourth small row', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab);
  const panels = offeredPanels(tab.panels, true);
  const metrics = await bimTabRibbonMetrics('bim.massing');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const { total } = panelsWidth(panels, catalog, metrics);
    const expected = locale === 'zh-CN' ? 783.5 : 798.0;
    assert.ok(
      Math.abs(total - expected) <= 0.05,
      `${locale} Massing width moved: ${total}px (expected ${expected}px)`,
    );
    assert.ok(total <= 1920, `${locale} Massing tab needs ${total}px at 1920`);
    assert.ok(1920 - total >= 100, `${locale} Massing tab keeps ${1920 - total}px of margin`);
  }
});
