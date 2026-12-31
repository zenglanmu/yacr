// The BIM curtain-grid-tools panel: pure command construction, component
// source contract, stylesheet scope, tray/ribbon wiring and the Massing tab
// fit.
//
// The host owns the curtain grid geometry, its frame naming and every refusal;
// these tests pin the line the panel emits, the input gates and the
// source-level facts a UI edit could otherwise break. The i18n catalogs are
// shared with the rest of the shell, so this suite never pins a key total.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CURTAIN_GRID_FIELDS,
  CURTAIN_GRID_TOOLS_INVALID_KEY,
  CURTAIN_GRID_TOOLS_MAX_EXTENT,
  curtainGridCommand,
  curtainGridFieldValid,
  curtainGridInputError,
  isCurtainGridCoordinate,
  isCurtainGridPositiveLength,
  isCurtainGridSignedDecimal,
} from '../src/domains/bim/curtaingrid-tools-model.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';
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
  width: '+5',
  height: '4',
  spacing: '600',
  mullion: '0.05',
  depth: '0.1',
};

const NEGATIVE_SIZES = ['0', '-0', '+0', '-1', '1000000.0001'];

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs|pickFile/;

test('curtain grid coordinates and sizes follow the shared decimal and extent contract', () => {
  assert.equal(CURTAIN_GRID_TOOLS_INVALID_KEY, 'bim.curtaingrid.invalid');
  assert.equal(CURTAIN_GRID_TOOLS_MAX_EXTENT, 1_000_000);
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isCurtainGridSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isCurtainGridSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isCurtainGridSignedDecimal(bad), false, JSON.stringify(bad));
  }
  assert.equal(isCurtainGridCoordinate(' 1000000 '), true);
  assert.equal(isCurtainGridCoordinate('-1000000'), true);
  assert.equal(isCurtainGridCoordinate('1000000.0001'), false);
  assert.equal(isCurtainGridCoordinate('-1000000.0001'), false);
  assert.equal(isCurtainGridCoordinate(''), false);
  assert.equal(isCurtainGridPositiveLength('0.0001'), true);
  assert.equal(isCurtainGridPositiveLength('1000000'), true);
  assert.equal(isCurtainGridPositiveLength('1000000.0001'), false);
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(isCurtainGridPositiveLength(bad), false, bad);
  }
});

test('the panel exposes the nine contracted fields in command order', () => {
  assert.equal(CURTAIN_GRID_FIELDS.length, 9);
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.key),
    ['x', 'y', 'z', 'width', 'height', 'spacing', 'mullion', 'depth', 'panel'],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.labelKey),
    [
      'bim.mullion.x',
      'bim.mullion.y',
      'bim.mullion.z',
      'bim.mullion.width',
      'bim.mullion.height',
      'bim.curtaingrid.spacing',
      'bim.mullion.title',
      'bim.mullion.depth',
      'bim.curtaingrid.panel',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.kind),
    [
      'coordinate',
      'coordinate',
      'coordinate',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.optional === true),
    [false, false, false, false, false, false, false, false, true],
    'only the trailing panel field is optional',
  );
  const x = CURTAIN_GRID_FIELDS[0];
  const width = CURTAIN_GRID_FIELDS[3];
  const panel = CURTAIN_GRID_FIELDS[8];
  assert.equal(curtainGridFieldValid(x, '-12.5'), true);
  assert.equal(curtainGridFieldValid(x, '1000000.0001'), false);
  assert.equal(curtainGridFieldValid(width, '0.0001'), true);
  assert.equal(curtainGridFieldValid(width, '0'), false);
  assert.equal(panel.key, 'panel');
  assert.equal(panel.labelKey, 'bim.curtaingrid.panel');
  assert.equal(panel.kind, 'positive-length');
  assert.equal(panel.optional, true);
  assert.equal(curtainGridFieldValid(panel, ''), true, 'a blank optional panel is valid');
  assert.equal(curtainGridFieldValid(panel, '   '), true, 'a blank optional panel is valid');
  assert.equal(curtainGridFieldValid(panel, ' 0.05 '), true);
  for (const bad of ['0', '-0', '-1', 'NaN', 'Infinity', '1e3', 'abc', '1000000.0001']) {
    assert.equal(curtainGridFieldValid(panel, bad), false, `panel=${bad}`);
  }
});

test('curtain grid emits CURTAINGRID x y z width height spacing mullion depth with an optional PANEL tail', () => {
  assert.equal(
    curtainGridCommand(VALID),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1',
  );
  assert.equal(
    curtainGridCommand({
      x: ' 1000000 ',
      y: ' -1000000 ',
      z: ' 0.0001 ',
      width: ' 1000000 ',
      height: ' 0.0001 ',
      spacing: ' +2 ',
      mullion: ' 0.5 ',
      depth: ' 0.25 ',
    }),
    'CURTAINGRID 1000000 -1000000 0.0001 1000000 0.0001 +2 0.5 0.25',
  );
  assert.equal(
    curtainGridCommand({
      x: '-0', y: '+0', z: '0', width: '1', height: '2', spacing: '3', mullion: '4', depth: '5',
    }),
    'CURTAINGRID -0 +0 0 1 2 3 4 5',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, name: 'Frame' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1',
    'no name parameter is emitted',
  );
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: blank }),
      'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1',
      `a blank panel ${JSON.stringify(blank)} keeps the historical command verbatim`,
    );
  }
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: ' 0.05 ' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
    'the panel token is trimmed, not quoted',
  );
  assert.equal(
    curtainGridCommand({
      x: '-0', y: '+0', z: '0', width: '1', height: '2', spacing: '3', mullion: '4', depth: '5',
      panel: ' 1000000 ',
    }),
    'CURTAINGRID -0 +0 0 1 2 3 4 5 PANEL 1000000',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.0001' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.0001',
  );
  for (const bad of [
    '0', '-0', '+0', '-1', '-0.05', 'NaN', 'Infinity', '-Infinity', '∞', '1e3', '.5', '1.',
    'abc', '1 2', '0x10', '1,5', '1000000.0001', '-1000000.0001', '9'.repeat(400),
  ]) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of BAD_DECIMALS.filter(token => token.trim() !== '')) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(curtainGridCommand({ ...VALID, panel: bad }), null, `panel=${bad}`);
  }
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        curtainGridCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['1000000.0001', '-1000000.0001']) {
      assert.equal(curtainGridCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  for (const field of ['width', 'height', 'spacing', 'mullion', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        curtainGridCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of NEGATIVE_SIZES) {
      assert.equal(curtainGridCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  assert.equal(
    curtainGridCommand({
      x: '1', y: '2', z: '3', width: '4', height: '5', spacing: '6', mullion: '7',
    }),
    null,
    'a missing depth field is refused',
  );
  assert.equal(curtainGridCommand({ ...VALID, spacing: undefined }), null);
  assert.equal(curtainGridCommand({}), null);
});

test('the curtain grid group stays quiet when empty and reports the shared invalid key', () => {
  const empty = {
    x: '', y: '', z: '', width: '', height: '', spacing: '', mullion: '', depth: '', panel: '',
  };
  assert.equal(curtainGridInputError(empty), null);
  assert.equal(curtainGridInputError({}), null);
  assert.equal(curtainGridInputError({ ...empty, x: '   ' }), null);
  assert.equal(curtainGridInputError({ ...empty, panel: '   ' }), null, 'blank panel stays quiet');
  assert.equal(curtainGridInputError({ ...empty, x: '1' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, spacing: '600' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '-1' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: 'Infinity' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '1e3' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(
    curtainGridInputError({ ...empty, panel: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({ ...empty, panel: '0.05' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a panel without the required fields reports invalid',
  );
  assert.equal(curtainGridInputError(VALID), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '   ' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '0.05' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, panel: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, spacing: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, mullion: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(
    curtainGridInputError({ ...VALID, depth: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({ ...VALID, x: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({
      x: '1', y: '2', z: '3', width: '4', height: '5', spacing: '6', mullion: '7',
    }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a partial group with a missing field reports invalid',
  );
});

test('the panel dispatches through useShell and keeps the contracted source shape', async () => {
  const source = await readModule('domains/bim/BimCurtainGridTools.tsx');
  assert.match(source, /export function BimCurtainGridToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /const input = \{ \.\.\.values \}/);
  assert.match(source, /const command = curtainGridCommand\(input\)/);
  assert.match(source, /const error = curtainGridInputError\(input\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /t\(error\)/);
  assert.match(source, /t\('bim\.curtaingrid\.invalid'\)/);
  assert.match(source, /t\('bim\.curtaingrid\.hint'\)/);
  assert.match(source, /t\('bim\.curtaingrid\.create'\)/);
  // The nine fields render through the model's ordered descriptor list.
  assert.match(source, /CURTAIN_GRID_FIELDS\.map\(field => \(/);
  assert.match(source, /key=\{field\.key\}/);
  assert.match(source, /value=\{values\[field\.key\]\}/);
  assert.match(source, /title=\{t\(field\.labelKey\)\}/);
  assert.match(source, /aria-label=\{t\(field\.labelKey\)\}/);
  assert.match(
    source,
    /aria-invalid=\{typed && !curtainGridFieldValid\(field, values\[field\.key\]\)\s*\?\s*true\s*:\s*undefined\}/,
  );
  assert.match(source, /inputMode="decimal"/);
  assert.match(source, /type="text"/);
  assert.match(source, /panel: ''/, 'the panel state starts blank');
  assert.equal(CURTAIN_GRID_FIELDS.length, 9, 'the map renders nine inputs');
  assert.equal(CURTAIN_GRID_FIELDS.at(-1)?.key, 'panel', 'the optional input follows depth');
  assert.match(source, /bim-curtaingrid__input/, 'the optional input keeps the shared class');
  // One create button gates on the built command and the one dispatch call.
  const buttons = source.match(/<button\b[^>]*>/g) ?? [];
  assert.equal(buttons.length, 1, 'one create button');
  for (const button of buttons) {
    assert.match(button, /type="button"/);
    assert.match(button, /title=/);
    assert.match(button, /aria-label=\{t\('bim\.curtaingrid\.create'\)\}/);
    assert.match(button, /disabled=\{command === null\}/);
  }
  assert.match(
    source,
    /title=\{command === null[\s\S]*?t\('bim\.curtaingrid\.invalid'\)[\s\S]*?t\('bim\.curtaingrid\.create'\)\}/,
  );
  assert.equal((source.match(/role="alert"/g) ?? []).length, 1, 'one alert paragraph');
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 1, 'one dispatch call');
  assert.equal((source.match(/<select\b/g) ?? []).length, 0, 'no orientation select');
  assert.equal((source.match(/<input\b/g) ?? []).length, 1, 'one shared input inside the field map');
  assert.doesNotMatch(source, /bim\.mullion\.name/);
  assert.match(source, /from '\.\/curtaingrid-tools-model\.ts'/);
  assert.match(source, /import '\.\/curtaingrid-tools\.css'/);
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

  const model = await readModule('domains/bim/curtaingrid-tools-model.ts');
  assert.ok(model.includes("'bim.curtaingrid.invalid'"));
  assert.ok(model.includes('CURTAIN_GRID_TOOLS_INVALID_KEY'));
  assert.ok(model.includes("'bim.curtaingrid.spacing'"));
  assert.ok(model.includes("'bim.curtaingrid.panel'"));
  assert.ok(model.includes('panel?: string'), 'the panel field is optional in the input type');
  assert.ok(model.includes("PANEL ${panel}"), 'the PANEL tail is only built for a non-blank panel');
  for (const key of [
    'bim.mullion.x',
    'bim.mullion.y',
    'bim.mullion.z',
    'bim.mullion.width',
    'bim.mullion.height',
    'bim.mullion.title',
    'bim.mullion.depth',
  ]) {
    assert.ok(model.includes(`'${key}'`), `model reuses ${key}`);
  }
  assert.doesNotMatch(model, /bim\.mullion\.name/);
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, IO);
  assert.doesNotMatch(model, CJK);
  assert.doesNotMatch(model, PRODUCT);
  assert.doesNotMatch(model, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
  assert.ok(!model.includes('name?:'), 'the model has no name field');

  const text = `${source}\n${model}`;
  const referenced = new Set(
    [...text.matchAll(/bim\.curtaingrid\.[a-z0-9_]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [
    'bim.curtaingrid.create',
    'bim.curtaingrid.hint',
    'bim.curtaingrid.invalid',
    'bim.curtaingrid.panel',
    'bim.curtaingrid.spacing',
  ]);
});

test('the curtain grid stylesheet stays scoped, wraps in a narrow tray and keeps 22px inputs', async () => {
  const css = await readModule('domains/bim/curtaingrid-tools.css');
  const cssRules = rules(css);
  assert.ok(cssRules.length > 0, 'the stylesheet has rules');
  for (const entry of cssRules) {
    for (const part of entry.selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-curtaingrid'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  const root = declarations(bodyOf(css, '.bim-curtaingrid'));
  assert.equal(root.get('min-width'), '0');
  assert.equal(root.get('max-width'), '100%');
  const fields = declarations(bodyOf(css, '.bim-curtaingrid__fields'));
  assert.equal(fields.get('flex-wrap'), 'wrap');
  assert.equal(fields.get('min-width'), '0');
  assert.equal(fields.get('max-width'), '100%');
  const field = declarations(bodyOf(css, '.bim-curtaingrid__field'));
  assert.equal(field.get('min-width'), '0');
  assert.equal(field.get('max-width'), '100%');
  const inputSelector = '.bim-curtaingrid__field .bim-curtaingrid__input';
  const input = declarations(bodyOf(css, inputSelector));
  assert.ok(px(input.get('height'), inputSelector, 'height') >= 22, 'input height >= 22px');
  assert.match(input.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.equal(input.get('max-width'), '100%');
  assert.equal(input.get('min-width'), '0');
  const error = declarations(bodyOf(css, '.bim-curtaingrid__error'));
  assert.equal(error.get('overflow-wrap'), 'anywhere');
});

test('the curtain grid tray panel is registered, dispatched and recorded in the fixture', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.curtaingrid');
  assert.equal(matches.length, 1, 'bim.curtaingrid tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimCurtainGrid');
  assert.equal(panel.titleKey, 'bim.curtaingrid.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.equal(ids.indexOf('bim.curtaingrid'), ids.indexOf('bim.mullion') + 1, 'curtaingrid sits next to mullion');
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\|\s*'bimCurtainGrid'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'bimCurtainGrid'/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ BimCurtainGridToolsBody \} from '\.\.\/bim\/BimCurtainGridTools\.tsx'/);
  assert.match(body, /case 'bimCurtainGrid': return <BimCurtainGridToolsBody \/>/);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.curtaingrid'));
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the Massing curtain-grid ribbon row opens its panel exactly once', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const panel = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(panel, 'bim.model_by_face panel');
  assert.deepEqual(
    panel.items.map(item => item.id),
    ['bim.wall_by_face', 'bim.roof_by_face', 'bim.curtain_by_face', 'bim.mullion', 'bim.curtaingrid'],
    'the curtain-grid row appends to the existing Model by Face panel',
  );
  const rows = panel.items.filter(item => item.id === 'bim.curtaingrid');
  assert.equal(rows.length, 1);
  const row = rows[0];
  assert.equal(row.labelKey, 'bim.curtaingrid.title');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.curtainGrid);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(row.large, undefined, 'the row is a small button in the same column');
  const all = BIM_RIBBON_TABS
    .flatMap(entry => entry.panels)
    .flatMap(entry => entry.items)
    .filter(item => item.id === 'bim.curtaingrid');
  assert.equal(all.length, 1, 'the curtain-grid row appears once in the ribbon');
  const icons = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(icons);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  assert.match(map[1], /\n  bimCurtainByFace:/, 'bimCurtainByFace resolves');
  assert.equal(SHELL_ACTIONS.curtainGrid, 'curtainGrid');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'curtainGrid').length,
    1,
    'the shell action token appears once',
  );
  assert.equal(typeof PANEL_ACTIONS.curtainGrid, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.curtainGrid], PANEL_ACTIONS.curtainGrid);
  resetDomainStore();
  try {
    PANEL_ACTIONS.curtainGrid();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.curtaingrid');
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
    const state = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
    assert.equal(state.overflowing, false, `${locale} Massing tab shows every panel without a cue`);
    assert.equal(state.start, false);
    assert.equal(state.end, false);
  }
});
