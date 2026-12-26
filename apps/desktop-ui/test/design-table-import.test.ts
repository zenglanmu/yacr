// ConfigurationManager Design Table import row contracts (round 126).
//
// The pure helper `designTableImportCommand` is imported and executed; the
// component, its stylesheet and the two catalogs are read as text (the Node
// runner has no JSX loader). The import row mirrors the export row: one
// whitespace-free path token, the host owns the read and every semantic
// refusal, and a successful import keeps the typed path.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { designTableImportCommand } from '../src/domains/mechanical/design-table.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const COMPONENT_PATH = 'domains/mechanical/DesignTable.tsx';
const MODEL_PATH = 'domains/mechanical/design-table.ts';
const CSS_PATH = 'domains/mechanical/mechanical-design-table.css';

const noCjk = /[\u3400-\u4dbf\u4e00-\u9fff]/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('designTableImportCommand builds one whitespace-free DESIGNTABLEIMPORT path token', () => {
  assert.equal(designTableImportCommand('out.csv'), 'DESIGNTABLEIMPORT out.csv');
  assert.equal(
    designTableImportCommand('  /tmp/out.csv  '),
    'DESIGNTABLEIMPORT /tmp/out.csv',
    'leading and trailing whitespace is trimmed',
  );
  assert.equal(
    designTableImportCommand('MyTable.CSV'),
    'DESIGNTABLEIMPORT MyTable.CSV',
    'the typed spelling and case are preserved',
  );
  assert.equal(
    designTableImportCommand('table.txt'),
    'DESIGNTABLEIMPORT table.txt',
    'no .csv suffix is enforced locally; the host owns semantic validation',
  );
  // The host argument parser admits one non-empty token with no whitespace;
  // empty, multi-token and control-character paths are refused locally.
  for (const path of [
    '',
    '   ',
    'out.csv extra',
    ' out csv ',
    'a\tb.csv',
    'a\nb.csv',
    'a\rb.csv',
    'a\u0000b.csv',
    'a\u0007b.csv',
    'a\u007fb.csv',
    'a\u0085b.csv',
    'a\u00a0b.csv',
  ]) {
    assert.equal(designTableImportCommand(path), null, JSON.stringify(path));
  }
});

test('DesignTable adds an import row after the export row that dispatches DESIGNTABLEIMPORT through the same funnel', async () => {
  const component = stripComments(await readModule(COMPONENT_PATH));

  // The helper and the one shared funnel: local invalid paths become null and
  // are shown with the import-specific key; accepted lines still go through the
  // single `invoke('cad_command', …)` call in `run`.
  assert.ok(component.includes('designTableImportCommand,'));
  assert.ok(component.includes("const [importPath, setImportPath] = useState('');"));
  assert.ok(component.includes('const importTable = async (): Promise<void> => {'));
  const handler = component.match(/const importTable = async \(\): Promise<void> => \{[\s\S]*?\n  \};/);
  assert.ok(handler, 'the import handler is present');
  assert.ok(handler[0].includes('const command = designTableImportCommand(importPath);'));
  assert.ok(handler[0].includes("await run(command, 'configurations.design_table.import_invalid');"));
  assert.equal(handler[0].includes('onRefresh'), false, 'the shared funnel refreshes on success');
  assert.equal(handler[0].includes('invoke('), false, 'the import handler reuses the one funnel');
  assert.equal(handler[0].includes('await run('), true, 'the import handler awaits the shared funnel');
  assert.equal(component.match(/invoke\(/g)?.length, 1, 'import reuses the one command funnel');
  assert.equal(
    component.match(/await run\(command, 'configurations\.design_table\.import_invalid'\)/g)?.length,
    1,
  );
  assert.equal(component.match(/setImportPath\(/g)?.length, 1, 'the path only changes in the input');
  assert.equal(component.includes("setImportPath('')"), false, 'a successful import keeps the typed path');
  assert.equal(component.includes('localStorage'), false);
  assert.equal(component.includes('fetch('), false);
  assert.doesNotMatch(component, noCjk);

  // No optimistic state: the component only asks the parent to re-read through
  // `run`'s onRefresh; it never patches the host-owned rows or configurations.
  assert.equal(component.includes('setRows('), false);
  assert.equal(component.includes('setConfigurations('), false);
  assert.equal(component.includes('setActive('), false);

  // The import row sits after the export row and above the shared error alert:
  // one labelled text input (placeholder, no spell check) plus one import button.
  const exportStart = component.indexOf('<div className="design-table__export">');
  assert.ok(exportStart !== -1, 'the export row exists');
  const exportEnd = component.indexOf('</div>', exportStart);
  assert.ok(exportEnd !== -1, 'the export row closes');
  const importStart = component.indexOf('<div className="design-table__import">');
  assert.ok(importStart !== -1, 'the import row exists');
  assert.ok(importStart > component.indexOf('</fieldset>'), 'the import row follows the override form');
  assert.ok(importStart > exportEnd, 'the import row follows the export row');
  assert.ok(importStart < component.indexOf('role="alert"'), 'the import row precedes the error alert');
  const importEnd = component.indexOf('</div>', importStart);
  const importBlock = component.slice(importStart, importEnd);
  assert.equal((importBlock.match(/<input/g) ?? []).length, 1);
  assert.ok(importBlock.includes('type="text"'));
  assert.ok(importBlock.includes("placeholder={t('configurations.design_table.import_placeholder')}"));
  assert.ok(importBlock.includes("aria-label={t('configurations.design_table.import_label')}"));
  assert.ok(importBlock.includes('spellCheck={false}'));
  assert.ok(importBlock.includes('value={importPath}'));
  assert.ok(importBlock.includes('onChange={event => setImportPath(event.currentTarget.value)}'));
  assert.equal(
    (importBlock.match(/disabled=\{disabled \|\| busy\}/g) ?? []).length,
    2,
    'the import input and button disable with disabled || busy',
  );
  assert.ok(importBlock.includes('className="assembly-mates__apply-button"'));
  assert.ok(importBlock.includes('onClick={() => void importTable()}'));
  assert.ok(importBlock.includes("{t('configurations.design_table.import_button')}"));
  assert.equal(
    component.match(/t\('configurations\.design_table\.import_label'\)/g)?.length,
    2,
    'the label span and the input aria-label name the import file',
  );
  assert.equal(
    component.match(/t\('configurations\.design_table\.import_button'\)/g)?.length,
    1,
  );
});

test('the Design Table model exports designTableImportCommand and stays DOM-free', async () => {
  const model = stripComments(await readModule(MODEL_PATH));
  assert.ok(model.includes('export function designTableImportCommand('));
  assert.ok(model.includes('export function designTableExportCommand('));
  assert.ok(model.includes('DESIGNTABLEIMPORT ${source}'));
  for (const banned of [
    'document', 'window', 'localStorage', 'sessionStorage', 'indexedDB', 'React', 'useState',
    'invoke', '@tauri-apps', 'fetch(', 'XMLHttpRequest', 'runCommand', 'cad_command', 'localeCompare',
  ]) {
    assert.equal(model.includes(banned), false, `model must not reference ${banned}`);
  }
  assert.doesNotMatch(model, noCjk);
  for (const match of model.matchAll(/from\s+'(\.[^']+)'/g)) {
    assert.match(match[1], /\.(ts|tsx)$/);
  }
});

test('both catalogs carry the same Design Table import keys and hint wording', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  const expected = {
    'configurations.design_table.import_label': ['导入文件', 'Import file'],
    'configurations.design_table.import_placeholder': ['文件名.csv', 'file.csv'],
    'configurations.design_table.import_button': ['导入设计表（CSV）', 'Import design table (CSV)'],
    'configurations.design_table.import_invalid': [
      '导入路径无效：请输入不含空格的文件名。',
      'The import path is invalid: enter a file name without spaces.',
    ],
  };
  for (const [key, [zhCopy, enCopy]] of Object.entries(expected)) {
    assert.equal(zh[key], zhCopy, `zh-CN ${key}`);
    assert.equal(en[key], enCopy, `en ${key}`);
  }
  const tableKeys = [
    'configurations.design_table.heading',
    'configurations.design_table.hint',
    'configurations.design_table.empty',
    'configurations.design_table.empty_rows',
    'configurations.design_table.no_document',
    'configurations.design_table.matrix',
    'configurations.design_table.column.param',
    'configurations.design_table.base_column',
    'configurations.design_table.column.config',
    'configurations.design_table.active',
    'configurations.design_table.expr',
    'configurations.design_table.expr_placeholder',
    'configurations.design_table.invalid',
    'configurations.design_table.set',
    'configurations.design_table.unset',
    'configurations.design_table.refused',
    'configurations.design_table.suppress',
    'configurations.design_table.unsuppress',
    'configurations.design_table.cell_clear_label',
    'configurations.design_table.cell_unsuppress_label',
    'configurations.design_table.edit',
    'configurations.design_table.edit_apply',
    'configurations.design_table.edit_cancel',
    'configurations.design_table.cell_edit_label',
    'configurations.design_table.export_label',
    'configurations.design_table.export_placeholder',
    'configurations.design_table.export_button',
    'configurations.design_table.export_invalid',
    ...Object.keys(expected),
  ];
  assert.equal(tableKeys.length, 32, '32 Design Table keys');
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('configurations.design_table.')).sort(),
      [...tableKeys].sort(),
      'exactly these Design Table keys exist',
    );
  }
  assert.ok(
    zh['configurations.design_table.hint'].endsWith(
      '导入行可把 CSV 文件导入为设计表（路径为不含空格的单个文件名）。',
    ),
    'zh-CN hint explains the import row',
  );
  assert.ok(
    en['configurations.design_table.hint'].endsWith(
      ' The import row imports a CSV file as the design table (the path is a single file name without spaces).',
    ),
    'en hint explains the import row',
  );
});

test('the Design Table import files stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DesignTable.tsx', await readModule(COMPONENT_PATH)],
    ['design-table.ts', await readModule(MODEL_PATH)],
    ['mechanical-design-table.css', await readModule(CSS_PATH)],
    [
      'design-table-import.test.ts',
      await readFile(new URL('./design-table-import.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
