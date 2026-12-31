// `DATAEXTRACTION <path.csv>`: the minimal top-level INSERT wide-table export
// and its dialog. The host owns the CSV derivation and the atomic file write;
// these contracts pin the quote-aware path grammar, the shared-base domain
// admission, the document scoping, the dialog wiring to the one command funnel
// and the bilingual copy. Pending surfaces (templates, wizard, non-block
// objects, in-drawing table) are described, never fabricated.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  NO_DOCUMENT_KEY, admitCommandText, setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  DATA_EXTRACTION_FIXED_COLUMNS,
  dataExtractionCommand,
  dataExtractionPath,
  dataExtractionPathValid,
  dataExtractionReady,
  isDataExtractionDialogCommand,
} from '../src/data-extraction/data-extraction.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 4,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const noDocument = { ...loaded, documentLabel: null };
const PRODUCT = /autocad/i;

test('the path grammar is quote-aware and mirrors the host .csv rule', () => {
  assert.equal(dataExtractionPath('/tmp/out.csv'), '/tmp/out.csv');
  assert.equal(dataExtractionPath('  a.csv  '), 'a.csv');
  assert.equal(dataExtractionPath('"C:\\My Folder\\out.CSV"'), 'C:\\My Folder\\out.CSV');
  assert.equal(dataExtractionPath('/tmp/My Folder/out.csv'), '/tmp/My Folder/out.csv');
  assert.equal(dataExtractionPath('" out.csv"'), ' out.csv');
  assert.equal(dataExtractionCommand('  C:\\Work\\Plan.CSV  '), 'DATAEXTRACTION C:\\Work\\Plan.CSV');
  assert.equal(dataExtractionCommand('"/tmp/My Folder/out.csv"'), 'DATAEXTRACTION /tmp/My Folder/out.csv');
  // The host trims the typed argument before parsing; a quoted name whose own
  // spelling starts with a space keeps its quotes so it reaches the same file.
  assert.equal(dataExtractionCommand('" out.csv"'), 'DATAEXTRACTION " out.csv"');
  for (const bad of [
    '', '   ', 'a.txt', 'a', '.csv', 'a/.csv', '"a.csv', '"a.csv" extra',
    'a"b.csv', '""', 'a\nb.csv', 'a\u0000.csv', 'a.csv\u0007',
  ]) {
    assert.equal(dataExtractionPath(bad), null, JSON.stringify(bad));
    assert.equal(dataExtractionPathValid(bad), false, JSON.stringify(bad));
    assert.equal(dataExtractionCommand(bad), null, JSON.stringify(bad));
  }
  assert.deepEqual([...DATA_EXTRACTION_FIXED_COLUMNS], ['EntityId', 'Block', 'Layer']);
});

test('the Export action needs a document, an admitted command and a valid path', () => {
  const base = { path: 'out.csv', documentOpen: true, commandAdmitted: true };
  assert.equal(dataExtractionReady(base), true);
  assert.equal(dataExtractionReady({ ...base, documentOpen: false }), false);
  assert.equal(dataExtractionReady({ ...base, commandAdmitted: false }), false);
  assert.equal(dataExtractionReady({ ...base, path: 'out.txt' }), false);
  assert.equal(dataExtractionReady({ ...base, path: '' }), false);
});

test('DATAEXTRACTION is an admitted argument command that preserves the path tail', () => {
  assert.ok('DATAEXTRACTION' in ARGUMENT_COMMANDS);
  assert.equal(ARGUMENT_COMMANDS.DATAEXTRACTION.parse('out.csv'), true);
  assert.equal(ARGUMENT_COMMANDS.DATAEXTRACTION.parse('"/tmp/My Folder/out.csv"'), true);
  assert.equal(ARGUMENT_COMMANDS.DATAEXTRACTION.parse('out.txt'), false);
  assert.equal(ARGUMENT_COMMANDS.DATAEXTRACTION.parse(''), false);
  const typed = 'DATAEXTRACTION /tmp/My Folder/Out.CSV';
  const admission = admitCommandText(typed, { status: loaded, domain: 'cad2d' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
  assert.equal(
    commandTextForHost(splitCommandText(typed), typed),
    typed,
    'the path tail keeps its typed case and spaces',
  );
  // Bare DATAEXTRACTION is admitted by name and opens the local dialog; the
  // host refuses the text-less IPC form by name (`dataextraction.needs_path`).
  assert.equal(admitCommandText('DATAEXTRACTION', { status: loaded }).kind, 'admitted');
  assert.deepEqual(localSelectorFor('DATAEXTRACTION', 'desktop'), { kind: 'dataExtraction' });
  assert.equal(localSelectorFor('dataextraction', 'desktop')?.kind, 'dataExtraction');
  assert.equal(localSelectorFor('DATAEXTRACTION out.csv', 'desktop'), null);
  assert.equal(isDataExtractionDialogCommand('dataextraction'), true);
  assert.equal(isDataExtractionDialogCommand('DATAEXTRACTION out.csv'), false);
  // `-DATAEXTRACTION` is a separate named refusal, never this typed export.
  assert.equal(admitCommandText('-DATAEXTRACTION out.csv', { status: loaded }).kind, 'unsupported');
});

test('DATAEXTRACTION is document-scoped and shared across the four domains', () => {
  assert.ok(DOCUMENT_SCOPED_COMMANDS.includes('DATAEXTRACTION'));
  const start = admitCommandText('DATAEXTRACTION out.csv', { status: noDocument });
  assert.equal(start.kind, 'unavailable');
  assert.equal(start.reasonKey, NO_DOCUMENT_KEY);
  assert.deepEqual(commandOwnerDomains('DATAEXTRACTION'), []);
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('DATAEXTRACTION', domain), true, domain);
    const admission = admitCommandText('DATAEXTRACTION out.csv', { status: loaded, domain });
    assert.equal(admission.kind, 'admitted', domain);
  }
});

test('the catalog advertises DATAEXTRACTION once and keeps -DATAEXTRACTION a refusal', () => {
  const rows = COMMAND_CATALOG.filter(command => command.id === 'DATAEXTRACTION');
  assert.equal(rows.length, 1);
  assert.deepEqual(
    { ...rows[0] },
    { id: 'DATAEXTRACTION', labelKey: 'draw.kind.dataextraction', icon: 'table', group: 'annotate' },
  );
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'DATAEXTRACTION'), false);
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === '-DATAEXTRACTION'), true);
  assert.equal(HOST_NAMES.includes('DATAEXTRACTION'), true);
});

test('the bilingual copy describes the export and names the pending surfaces', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.dataextraction',
    'draw.kind.dataextraction.hint',
    'data_extraction.title',
    'data_extraction.description',
    'data_extraction.pending',
    'data_extraction.no_document',
    'data_extraction.field.path',
    'data_extraction.field.placeholder',
    'data_extraction.field.hint',
    'data_extraction.export',
    'data_extraction.close',
    'data_extraction.error.path',
    'data_extraction.error.not_admitted',
    'data_extraction.error.failed',
    'data_extraction.success',
    'ribbon.table.pending.data_extraction',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() !== '', `zh ${key}`);
    assert.ok(en[key].trim() !== '', `en ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names the reference product`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names the reference product`);
    assert.equal(zh[key].includes('2024'), false, `zh ${key} pins a release year`);
    assert.equal(en[key].includes('2024'), false, `en ${key} pins a release year`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.match(en['draw.kind.dataextraction.hint'], /without a filesystem/i);
  assert.match(en['draw.kind.dataextraction.hint'], /command is refused/i);
  assert.match(en['draw.kind.dataextraction.hint'], /DXE\/BLK\/DFX/);
  assert.match(en['draw.kind.dataextraction.hint'], /not supported in this version/i);
  assert.match(zh['data_extraction.pending'], /DXE\/BLK\/DFX/);
  assert.notEqual(zh['data_extraction.description'], en['data_extraction.description']);
});

test('the Data Extraction dialog wires the path field and Export to the one command funnel', async () => {
  const source = await readModule('components/DataExtractionDialog.tsx');
  assert.ok(source.includes('dataExtractionCommand(path)'));
  assert.ok(source.includes('dataExtractionReady({'));
  assert.ok(source.includes('shell.canCommand(command)'));
  assert.ok(source.includes('await shell.submitCommand(command)'));
  assert.ok(source.includes("t('data_extraction.field.path')"));
  assert.ok(source.includes("t('data_extraction.export')"));
  assert.ok(source.includes("t('data_extraction.pending')"));
  assert.ok(source.includes("t('data_extraction.error.failed'"));
  assert.ok(source.includes("t('data_extraction.success'"));
  assert.ok(source.includes('disabled={!canExport}'));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('role="status"'));
  assert.equal(source.includes("invoke('cad_command'"), false, 'no second command channel');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the dialog');
  const model = await readModule('data-extraction/data-extraction.ts');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the model');
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isDataExtractionDialogCommand'));
  assert.ok(selectors.includes("kind: 'dataExtraction'"));
  assert.ok(selectors.includes('openDataExtraction'));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('openDataExtraction'));
  assert.ok(surfaces.includes('closeDataExtraction'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('DataExtractionDialog'));
  assert.ok(chrome.includes('closeDataExtraction'));
});
