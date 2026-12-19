// Cross-drawing named page-setup import: PSETUPIN grammar, command builders,
// source/import state parsing, conflict detection and Manager admission.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import {
  pageSetupImportCommand,
  pageSetupImportConflicts,
  pageSetupImportListCommand,
  pageSetupManagerModel,
  parsePageSetupImportState,
  parsePageSetupLibrary,
} from '../src/cad/page-setup.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const entry = {
  name: 'Plot A3',
  paperName: 'ISO A3 (420.00 x 297.00 MM)',
  width: 420,
  height: 297,
  marginLeft: 5,
  marginBottom: 5,
  marginRight: 5,
  marginTop: 5,
  rotation: 90,
  scaleNumerator: 1,
  scaleDenominator: 2,
  plotType: 'extents',
  paperUnits: 'mm',
};

test('PSETUPIN admits the same-drawing copy, LIST and FROM forms', () => {
  const parse = ARGUMENT_COMMANDS.PSETUPIN.parse;
  assert.equal(parse('Source Target'), true);
  assert.equal(parse('Source'), false);
  assert.equal(parse('Source Target Extra'), false);
  assert.equal(parse('LIST /tmp/source.ymodel'), true);
  assert.equal(parse('LIST "/tmp/my source.ymodel"'), true);
  assert.equal(parse('LIST'), false);
  assert.equal(parse('LIST one two'), false);
  assert.equal(parse('FROM /tmp/source.ymodel PlotA4'), true);
  assert.equal(parse('FROM /tmp/source.ymodel PlotA4 "Plot A3" REDEFINE'), true);
  assert.equal(parse('FROM "/tmp/my source.ymodel" * REDEFINE'), true);
  assert.equal(parse('FROM /tmp/source.ymodel'), false);
  assert.equal(parse('FROM /tmp/source.ymodel REDEFINE'), false);
  assert.equal(parse('FROM "/tmp/unclosed'), false);
  // A quoted keyword is a name, not the flag/verb.
  assert.equal(parse('FROM /tmp/source.ymodel "REDEFINE"'), true);
  assert.equal(parse('"LIST" Target'), true, 'a quoted layout named LIST is the copy form');
  assert.equal(ARGUMENT_COMMANDS['-PSETUPIN'].parse('FROM /tmp/source.ymodel PlotA4'), true);
});

test('the import builders quote spaces and refuse unrepresentable input', () => {
  assert.equal(pageSetupImportListCommand('/tmp/source.ymodel'), 'PSETUPIN LIST /tmp/source.ymodel');
  assert.equal(
    pageSetupImportListCommand('/tmp/my source.ymodel'),
    'PSETUPIN LIST "/tmp/my source.ymodel"',
  );
  assert.equal(pageSetupImportCommand('/tmp/source.ymodel', ['Plot A4'], false),
    'PSETUPIN FROM /tmp/source.ymodel "Plot A4"');
  assert.equal(pageSetupImportCommand('/tmp/source.ymodel', ['Plot A4', 'Plot A3'], true),
    'PSETUPIN FROM /tmp/source.ymodel "Plot A4" "Plot A3" REDEFINE');
  // A setup literally named REDEFINE is quoted so it is not read as the flag.
  assert.equal(
    pageSetupImportCommand('/tmp/source.ymodel', ['REDEFINE'], false),
    'PSETUPIN FROM /tmp/source.ymodel "REDEFINE"',
  );
  assert.equal(pageSetupImportCommand('/tmp/source.ymodel', [], false), null);
  for (const bad of ['', '   ', 'a"b', 'a\u0001b']) {
    assert.equal(pageSetupImportListCommand(bad), null, bad);
    assert.equal(pageSetupImportCommand(bad, ['Plot A4'], false), null, bad);
    assert.equal(pageSetupImportCommand('/tmp/source.ymodel', [bad], false), null, bad);
  }
});

test('the read answer carries real import/list state and ignores malformed blocks', () => {
  const answer = {
    setups: [],
    cap: 32,
    import: {
      active: false,
      revision: 4,
      sourcePath: '/tmp/source.ymodel',
      setups: [entry],
      error: null,
      imported: ['Plot A3'],
      redefined: ['Plot A4'],
      applied: true,
    },
  };
  const parsed = parsePageSetupLibrary(answer);
  assert.equal(parsed.setups.length, 0);
  assert.equal(parsed.import?.sourcePath, '/tmp/source.ymodel');
  assert.equal(parsed.import?.setups.length, 1);
  assert.equal(parsed.import?.setups[0].name, 'Plot A3');
  assert.deepEqual(parsed.import?.imported, ['Plot A3']);
  assert.deepEqual(parsed.import?.redefined, ['Plot A4']);
  assert.equal(parsed.import?.applied, true);
  assert.deepEqual(parsePageSetupImportState(answer), parsed.import);
  // A fresh answer has no import property.
  assert.deepEqual(parsePageSetupLibrary(undefined), { setups: [], cap: 0 });
  // A malformed import block is refused rather than repaired.
  for (const bad of [
    { active: 'no', revision: 1, applied: false },
    { active: false, revision: -1, applied: false },
    { active: false, revision: 1, applied: 'yes' },
  ]) {
    assert.equal(parsePageSetupImportState({ import: bad }), null);
    const library = parsePageSetupLibrary({ ...answer, import: bad });
    assert.equal(library.import, undefined);
  }
});

test('conflicts use the host ASCII case-insensitive name rule', () => {
  const library = { setups: [{ ...entry, name: 'plot a3' }], cap: 32 };
  assert.deepEqual(pageSetupImportConflicts([entry], library), ['Plot A3']);
  assert.deepEqual(pageSetupImportConflicts([{ ...entry, name: 'Plot A4' }], library), []);
  assert.deepEqual(pageSetupImportConflicts([entry], null), []);
});

test('Manager Import is admitted only with a document and a page-setup read lane', () => {
  const status = {
    documentLabel: 'plan.dwg',
    layouts: [{ id: 1, name: 'Sheet1', supported: true, reason: null, viewportCount: 0 }],
    activeSpace: { kind: 'model' },
  };
  const withLibrary = pageSetupManagerModel(status, 1, { setups: [], cap: 32 });
  assert.equal(withLibrary.buttons.importSetup.enabled, true);
  assert.equal(withLibrary.buttons.importSetup.pendingKey, null);
  const noLane = pageSetupManagerModel(status, 1, null);
  assert.equal(noLane.buttons.importSetup.enabled, false);
  assert.equal(noLane.buttons.importSetup.pendingKey, 'page_setup_manager.named.unavailable');
  const noDocument = pageSetupManagerModel(null, null, { setups: [], cap: 32 });
  assert.equal(noDocument.buttons.importSetup.enabled, false);
  assert.equal(noDocument.buttons.importSetup.pendingKey, 'page_setup_manager.pending.import');
});

test('the Import i18n keys exist in both catalogs without forbidden product copy', () => {
  const keys = [
    'page_setup_manager.import.heading', 'page_setup_manager.import.source',
    'page_setup_manager.import.source_placeholder', 'page_setup_manager.import.load',
    'page_setup_manager.import.loading', 'page_setup_manager.import.location',
    'page_setup_manager.import.empty_source', 'page_setup_manager.import.exists_badge',
    'page_setup_manager.import.redefine_confirm', 'page_setup_manager.import.redefine',
    'page_setup_manager.import.confirm', 'page_setup_manager.import.done',
    'page_setup_manager.import.path_invalid', 'page_setup_manager.import.no_selection',
    'page_setup_manager.import.timeout', 'page_setup_manager.pending.import',
    'page_setup_manager.pending.note',
  ];
  for (const catalog of [zh, en]) {
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
      assert.equal(/autocad|2024/i.test(catalog[key]), false, `${key} has forbidden copy`);
    }
  }
});

test('the Manager wires the real Import flow and has no hardcoded CJK', async () => {
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  assert.ok(manager.includes('pageSetupImportListCommand(importPath)'));
  assert.ok(manager.includes('pageSetupImportCommand(sourcePath, selectedImportNames, redefine)'));
  assert.ok(manager.includes('pageSetupImportConflicts(selectedImportEntries, library)'));
  assert.ok(manager.includes('data-testid="page-setup-manager-import"'));
  assert.ok(manager.includes('data-testid="page-setup-import-option"'));
  assert.ok(manager.includes('data-testid="page-setup-import-conflict"'));
  assert.ok(manager.includes('data-testid="page-setup-import-error"'));
  assert.ok(manager.includes('onClick={beginImport}'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(manager), false, 'no hardcoded CJK');
});
