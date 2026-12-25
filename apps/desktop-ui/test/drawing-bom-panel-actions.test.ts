// Drawing BOM panel actions: CSV export, cross-sheet roll-up and derived
// columns are UI entry points for the existing typed commands. The builders
// mirror only the local argument grammar; document state, file writes and
// semantic refusals stay the host's.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  bomDerivedAddCommand,
  bomDerivedDeleteCommand,
  bomExportCommand,
  bomRollupCommand,
} from '../src/domains/drawing/bom.ts';

const NEW_KEYS = [
  'drawing.bom_panel.rollup',
  'drawing.bom_panel.rollup_needs_empty',
  'drawing.bom_panel.rollup_needs_sheet',
  'drawing.bom_panel.export',
  'drawing.bom_panel.export_path',
  'drawing.bom_panel.export_placeholder',
  'drawing.bom_panel.export_invalid',
  'drawing.bom_panel.derived_title',
  'drawing.bom_panel.derived_empty',
  'drawing.bom_panel.derived_delete',
  'drawing.bom_panel.derived_key',
  'drawing.bom_panel.derived_header',
  'drawing.bom_panel.derived_source',
  'drawing.bom_panel.derived_add',
  'drawing.bom_panel.derived_invalid',
] as const;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

test('BOMEXPORT keeps the whole trimmed path, its case and the .csv rule', () => {
  assert.equal(bomExportCommand('/tmp/My BOM.csv'), 'BOMEXPORT /tmp/My BOM.csv');
  assert.equal(bomExportCommand('  out/BOM.CSV  '), 'BOMEXPORT out/BOM.CSV');
  assert.equal(bomExportCommand('C:\\Work\\bom.csv'), 'BOMEXPORT C:\\Work\\bom.csv');
  assert.equal(bomExportCommand(''), null);
  assert.equal(bomExportCommand('   '), null);
  assert.equal(bomExportCommand('out.txt'), null);
  assert.equal(bomExportCommand('out.csv.bak'), null);
  assert.equal(bomExportCommand('out\n.csv'), null);
  assert.equal(bomExportCommand('out\u007f.csv'), null);
  assert.equal(bomExportCommand('out\u0085.csv'), null);
});

test('BOMDERIVED ADD takes an uppercase key, a middle-token header and an uppercase source', () => {
  assert.equal(
    bomDerivedAddCommand('total', 'Total Qty', 'weight'),
    'BOMDERIVED ADD TOTAL Total Qty WEIGHT',
  );
  assert.equal(
    bomDerivedAddCommand('  total  ', '  Total Qty  ', '  weight  '),
    'BOMDERIVED ADD TOTAL Total Qty WEIGHT',
  );
  assert.equal(
    bomDerivedAddCommand('MASS', 'Mass', 'WEIGHT'),
    'BOMDERIVED ADD MASS Mass WEIGHT',
  );
});

test('BOMDERIVED ADD refuses keys, headers and sources outside the typed grammar', () => {
  assert.equal(bomDerivedAddCommand('', 'Header', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('bad-key', 'Header', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('1TOTAL', 'Header', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL_TOO_LONG_KEY', 'Header', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('QTY', 'Header', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', '', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', '   ', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'x'.repeat(25), 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'TWO\nLINES', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'TAB\tHERE', 'WEIGHT'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'Header', ''), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'Header', 'bad-source'), null);
  assert.equal(bomDerivedAddCommand('TOTAL', 'Header', 'QTY'), null);
});

test('BOMDERIVED DELETE and BOMROLLUP are the bare typed lines', () => {
  assert.equal(bomDerivedDeleteCommand('total'), 'BOMDERIVED DELETE TOTAL');
  assert.equal(bomDerivedDeleteCommand('  Mass_2  '), 'BOMDERIVED DELETE MASS_2');
  assert.equal(bomDerivedDeleteCommand(''), null);
  assert.equal(bomDerivedDeleteCommand('   '), null);
  assert.equal(bomDerivedDeleteCommand('bad-key'), null);
  assert.equal(bomRollupCommand(), 'BOMROLLUP');
});

test('the BOM panel calls the builders and keeps the single cad_command funnel', async () => {
  const source = await readModule('domains/drawing/BomPanel.tsx');
  assert.match(source, /bomExportCommand\(exportPath\)/);
  assert.match(source, /bomDerivedAddCommand\(derivedKey, derivedHeader, derivedSource\)/);
  assert.match(source, /bomDerivedDeleteCommand\(column\.key\)/);
  assert.match(source, /bomRollupCommand\(\)/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command funnel only');
  assert.doesNotMatch(source, /localStorage|sessionStorage|@tauri-apps/);
  // These three commands are built by the helpers; the panel does not spell
  // them out as literals.
  assert.doesNotMatch(source, /['"]BOMEXPORT\b/);
  assert.doesNotMatch(source, /['"]BOMROLLUP\b/);
  assert.doesNotMatch(source, /['"]BOMDERIVED\b/);
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
});

test('the BOM panel gates export, roll-up and derived management on host state', async () => {
  const source = await readModule('domains/drawing/BomPanel.tsx');
  assert.match(source, /shell\.status\?\.drawingBom/);
  assert.match(source, /activeSpaceOf\(shell\.status\)\.kind === 'paper'/);
  assert.match(source, /const canRollup = bom === null && paperActive/);
  assert.match(source, /drawing\.bom_panel\.rollup_needs_empty/);
  assert.match(source, /drawing\.bom_panel\.rollup_needs_sheet/);
  assert.match(source, /disabled=\{!canRollup\}/);
  assert.match(source, /disabled=\{bom === null\}/);
  assert.match(source, /drawing\.bom_panel\.export_invalid/);
  assert.match(source, /drawing\.bom_panel\.derived_invalid/);
  assert.match(source, /disabled=\{bom\?\.rollup === true\}/);
});

test('derived cells display the host-reported row.derived value without local recomputation', async () => {
  const source = await readModule('domains/drawing/BomPanel.tsx');
  assert.match(source, /bom\.derivedColumns/);
  assert.match(source, /column\.header/);
  assert.match(source, /column\.source/);
  assert.match(source, /row\.derived\?\.\[column\.key\] \?\? ''/);
  assert.match(source, /role="alert"/);
});

test('the new BOM panel copy exists in both catalogs with matching placeholders', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of NEW_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key} must exist`);
    assert.equal(typeof en[key], 'string', `en ${key} must exist`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} must not be empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} must not be empty`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
});

test('the BOM panel stays under the line ceiling and its new CSS class is in style.css', async () => {
  const source = await readModule('domains/drawing/BomPanel.tsx');
  const helpers = await readModule('domains/drawing/bom.ts');
  const css = await readModule('style.css');
  assert.ok(physicalLines(source) <= 1000, 'BomPanel.tsx stays at or below 1000 lines');
  assert.ok(physicalLines(helpers) <= 1000, 'bom.ts stays at or below 1000 lines');
  assert.match(source, /drawing-bom-panel__path/);
  assert.match(css, /\.drawing-bom-panel__row \.drawing-bom-panel__path \{[^}]*flex: 1/);
});
