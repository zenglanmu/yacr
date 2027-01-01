// Publish Sheets: the typed `PUBLISH PDF <path.pdf> [layout...]` subset, the
// chrome dialog model and wiring, admission/domain/argument grammar, and the
// bilingual surface copy. The Rust session/host tests own the PDF bytes and
// every named refusal; this suite pins the user-facing TypeScript surface.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  isPublishDialogCommand,
  movePublishSelection,
  publishCommand,
  publishDefaultSelection,
  publishLayoutsOf,
  publishPathValid,
  publishSheetRows,
  togglePublishSelection,
} from '../src/cad/publish-dialog.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  chromeSurfaceSnapshot, closePublish, openExportPdf, openPlot, openPublish,
} from '../src/chrome/surfaces.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const DOC = { documentLabel: 'drawing.dwg', loading: false };

const LAYOUTS = [
  {
    id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 0,
    paper: {
      name: 'ISO A4', width: 210, height: 297, scaleNumerator: 1, scaleDenominator: 1,
      rotation: 0, provenance: 'authored',
    },
  },
  {
    id: 2, name: 'Sheet A', supported: true, reason: null, viewportCount: 2,
    paper: null,
  },
  {
    id: 0, name: 'Model', supported: true, reason: null, viewportCount: 0,
    paper: null,
  },
];
const STATUS = { layouts: LAYOUTS };

test('the PUBLISH argument grammar admits the typed tail and preserves path/layout case', () => {
  const parse = ARGUMENT_COMMANDS.PUBLISH.parse;
  assert.equal(parse('PDF /tmp/sheets.pdf'), true);
  assert.equal(parse('PDF "/tmp/My Sheets.PDF" "Sheet A" Layout1'), true);
  // The host owns these grammars and answers with its own named refusals, so
  // the local predicate lets them reach the host instead of saying
  // `command.unsupported`.
  assert.equal(parse('DSD out.dsd'), true);
  assert.equal(parse('DWF out.dwf'), true);
  assert.equal(parse('PDF out.txt'), true);
  assert.equal(parse(''), false);
  assert.equal(parse('   '), false);

  const typed = 'PUBLISH PDF /tmp/Out.PDF "Sheet A" Layout1';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed);
  assert.equal(
    commandTextForHost(
      splitCommandText('publish PDF /tmp/Out.PDF "Sheet A" Layout1'),
      'publish PDF /tmp/Out.PDF "Sheet A" Layout1',
    ),
    typed,
  );
});

test('PUBLISH admission keeps its domains and stays document-scoped', () => {
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    const typed = admitCommandText('PUBLISH PDF /tmp/Out.PDF "Sheet A" Layout1', { status: DOC, domain });
    assert.deepEqual(typed, {
      kind: 'admitted',
      command: 'PUBLISH PDF /tmp/Out.PDF "Sheet A" Layout1',
      reasonKey: null,
    }, domain);
    const bare = admitCommandText('PUBLISH', { status: DOC, domain });
    assert.deepEqual(bare, { kind: 'admitted', command: 'PUBLISH', reasonKey: null }, domain);
  }
  // A non-PDF host answer still reaches the host under its own name; only the
  // argument-less selector is the local dialog.
  assert.deepEqual(
    admitCommandText('publish pdf /tmp/Out.PDF Sheet A', { status: DOC }),
    { kind: 'admitted', command: 'PUBLISH pdf /tmp/Out.PDF Sheet A', reasonKey: null },
  );
  assert.equal(admitCommandText('PUBLISH PDF /tmp/sheets.pdf', { status: { documentLabel: null, loading: false } }).kind, 'unavailable');
});

test('the dialog lists the host paper layouts, filters the model row and orders the checked sheets', () => {
  const rows = publishLayoutsOf(STATUS);
  assert.deepEqual(rows.map(row => row.name), ['Layout1', 'Sheet A']);
  assert.equal(rows[0].paperName, 'ISO A4');
  assert.equal(rows[1].paperName, null);
  assert.equal(rows[1].viewportCount, 2);
  assert.deepEqual(publishLayoutsOf(null), []);
  assert.deepEqual(publishLayoutsOf({ layouts: [] }), []);

  const all = publishDefaultSelection(rows);
  assert.deepEqual(all, [1, 2]);
  const cleared = all.reduce(
    (selected, id) => togglePublishSelection(selected, id),
    all,
  );
  assert.deepEqual(cleared, [], 'unchecking every selected layout clears the selection');
  const picked = rows
    .map(row => row.id)
    .reduce((selected, id) => togglePublishSelection(selected, id), []);
  assert.deepEqual(picked, [1, 2], 'checking layouts from empty appends them in status order');
  let selected = togglePublishSelection([1], 2);
  assert.deepEqual(selected, [1, 2], 'a newly checked layout is appended');
  selected = movePublishSelection(selected, 2, -1);
  assert.deepEqual(selected, [2, 1], 'moving up changes the publish order');
  selected = movePublishSelection(selected, 2, -1);
  assert.deepEqual(selected, [2, 1], 'a move past the top is a no-op');
  selected = movePublishSelection(selected, 2, 1);
  assert.deepEqual(selected, [1, 2]);
  selected = movePublishSelection(selected, 2, 1);
  assert.deepEqual(selected, [1, 2], 'a move past the bottom is a no-op');

  const visible = publishSheetRows(rows, [2]);
  assert.deepEqual(visible.map(row => [row.name, row.checked, row.order]), [
    ['Sheet A', true, 1],
    ['Layout1', false, null],
  ]);
  assert.deepEqual(publishSheetRows(rows, [99]).map(row => row.checked), [false, false]);
});

test('the dialog builds one typed PUBLISH PDF line in the checked order', () => {
  const rows = publishLayoutsOf(STATUS);
  assert.equal(
    publishCommand('/tmp/out.pdf', rows, [2, 1]),
    'PUBLISH PDF /tmp/out.pdf "Sheet A" Layout1',
  );
  assert.equal(
    publishCommand('/tmp/out.pdf', rows, [1, 2]),
    'PUBLISH PDF /tmp/out.pdf',
    'all sheets in status order use the all-non-empty form and skip empty layouts',
  );
  assert.equal(
    publishCommand(' /tmp/My Sheets.PDF ', rows, [1]),
    'PUBLISH PDF "/tmp/My Sheets.PDF" Layout1',
  );
  assert.equal(publishCommand('', rows, [1]), null);
  assert.equal(publishCommand('/tmp/out.txt', rows, [1]), null);
  assert.equal(publishCommand('/tmp/out.pdf\u0007', rows, [1]), null);
  assert.equal(publishCommand('/tmp/out.pdf', rows, []), null, 'never falls back to all layouts');
  assert.equal(publishCommand('/tmp/out.pdf', rows, [1, 1]), null);
  assert.equal(publishCommand('/tmp/out.pdf', rows, [99]), null);
  assert.equal(publishCommand('/tmp/out."pdf"', rows, [1]), null);
  assert.equal(publishPathValid('/tmp/sheets.pdf'), true);
  assert.equal(publishPathValid('sheets.txt'), false);
});

test('a bare PUBLISH opens the Publish Sheets dialog and argument forms stay router lines', () => {
  assert.deepEqual(localSelectorFor('PUBLISH', 'desktop'), { kind: 'publish' });
  assert.deepEqual(localSelectorFor(' publish ', 'mobile'), { kind: 'publish' });
  assert.equal(localSelectorFor('PUBLISH PDF /tmp/sheets.pdf', 'desktop'), null);
  assert.equal(localSelectorFor('PUBLISH PDF /tmp/sheets.pdf Layout1', 'desktop'), null);
  assert.equal(localSelectorFor('-PUBLISH', 'desktop'), null);
  assert.equal(localSelectorFor('AUTOPUBLISH', 'desktop'), null);
  assert.equal(isPublishDialogCommand('PUBLISH'), true);
  assert.equal(isPublishDialogCommand('PUBLISH PDF /tmp/sheets.pdf'), false);
});

test('opening the Publish Sheets dialog closes the other chrome floats and closing is idempotent', () => {
  openPlot();
  assert.equal(chromeSurfaceSnapshot().plot, true);
  openPublish();
  assert.equal(chromeSurfaceSnapshot().publish, true);
  assert.equal(chromeSurfaceSnapshot().publishPreselected, null, 'bare PUBLISH keeps the default selection');
  assert.equal(chromeSurfaceSnapshot().plot, false);
  openExportPdf();
  assert.equal(chromeSurfaceSnapshot().exportPdf, true);
  assert.equal(chromeSurfaceSnapshot().publish, false);
  openPublish();
  closePublish();
  assert.equal(chromeSurfaceSnapshot().publish, false);
  closePublish();
  assert.equal(chromeSurfaceSnapshot().publish, false, 'closing twice is a success');
});

test('Publish Selected Layouts opens the same dialog with the chosen layout preselected', () => {
  // The layout menu passes the clicked/active layout id through openPublish;
  // the dialog starts with exactly that sheet checked and submits the real
  // `PUBLISH PDF <path> <layout>` line for it.
  openPublish([2]);
  assert.equal(chromeSurfaceSnapshot().publish, true);
  assert.deepEqual(chromeSurfaceSnapshot().publishPreselected, [2]);
  assert.equal(
    publishCommand('/tmp/out.pdf', publishLayoutsOf(STATUS), chromeSurfaceSnapshot().publishPreselected),
    'PUBLISH PDF /tmp/out.pdf "Sheet A"',
  );
  // A fresh open copies the list (the caller's array cannot mutate the store);
  // an empty list is the bare-PUBLISH default, never an empty sheet selection.
  const chosen = [1];
  openPublish(chosen);
  chosen.push(2);
  assert.deepEqual(chromeSurfaceSnapshot().publishPreselected, [1]);
  openPublish([]);
  assert.equal(chromeSurfaceSnapshot().publishPreselected, null);
  closePublish();
  assert.equal(chromeSurfaceSnapshot().publishPreselected, null);
  // Opening another float replaces the preselection with the closed state.
  openPublish([1]);
  openExportPdf();
  assert.equal(chromeSurfaceSnapshot().publishPreselected, null);
});

test('the Publish Sheets dialog, wiring and bilingual catalogs state the real publish', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'title', 'close', 'note', 'sheets_label', 'selected_count', 'select_all', 'clear_all',
    'no_sheets', 'no_paper', 'viewports', 'move_up', 'move_down', 'path_label',
    'path_placeholder', 'publish_action', 'path_invalid', 'selection_empty', 'unavailable',
    'failed', 'submitted',
  ];
  for (const key of keys) {
    const full = `publish_dialog.${key}`;
    assert.equal(typeof zh[full], 'string', `zh-CN ${full}`);
    assert.equal(typeof en[full], 'string', `en ${full}`);
    assert.equal(/AutoCAD|2024/.test(zh[full]), false, `zh-CN ${full} must not name the reference product`);
    assert.equal(/AutoCAD|2024/.test(en[full]), false, `en ${full} must not name the reference product`);
  }
  for (const [key, placeholders] of [
    ['publish_dialog.selected_count', ['{count}', '{total}']],
    ['publish_dialog.viewports', ['{count}']],
    ['publish_dialog.move_up', ['{name}']],
    ['publish_dialog.move_down', ['{name}']],
    ['publish_dialog.failed', ['{reason}']],
    ['publish_dialog.submitted', ['{path}', '{count}']],
  ]) {
    for (const catalog of [zh, en]) {
      for (const placeholder of placeholders) {
        assert.equal(catalog[key].includes(placeholder), true, `${key} ${placeholder}`);
      }
    }
  }
  for (const catalog of [zh, en]) {
    assert.match(catalog['draw.kind.publish.hint'], /PUBLISH PDF <path\.pdf> \[layout\.\.\.\]/);
    assert.match(catalog['draw.kind.exportpdf.hint'], /EXPORTPDF <path\.pdf>/);
    assert.match(catalog['draw.kind.exportpdf.hint'], /PUBLISH/);
    assert.equal(/AutoCAD|2024/.test(catalog['draw.kind.publish.hint']), false);
    assert.equal(/AutoCAD|2024/.test(catalog['draw.kind.exportpdf.hint']), false);
  }
  // The dialog copy is short user-facing status text, never development notes.
  const devCopy = /not modelled|not modeled|this build|reference implementation|named-file|host refused|本构建|本版本|未建模|宿主/;
  for (const key of Object.keys(en).filter(key => key.startsWith('publish_dialog.'))) {
    assert.equal(devCopy.test(`${en[key]} ${zh[key]}`), false, `${key} stays user-facing`);
    assert.ok(en[key].length <= 140, `${key} is a short status`);
  }
  // The boundary sentence is localized: English says "remain unsupported",
  // Chinese says "仍不受支持"; both must stay present in their own wording.
  assert.match(en['draw.kind.publish.hint'], /remain unsupported/i);
  assert.match(zh['draw.kind.publish.hint'], /仍不受支持/);

  const component = await readModule('components/PublishDialog.tsx');
  assert.match(component, /data-testid="publish-dialog"/);
  assert.match(component, /data-testid="publish-sheets"/);
  assert.match(component, /type="checkbox"/);
  assert.match(component, /type="submit"/);
  assert.match(component, /shell\.submitCommand\(line\)/);
  assert.match(component, /publishCommand\(pathDraft, rows, effectiveSelected\)/);
  assert.match(component, /publish_dialog\.path_label/);
  assert.match(component, /publish_dialog\.select_all/);
  assert.match(component, /publish_dialog\.clear_all/);
  assert.match(component, /publish_dialog\.move_up/);
  assert.match(component, /publish_dialog\.move_down/);
  assert.match(component, /publish_dialog\.publish_action/);
  assert.match(component, /shell\.status\?\.error/);
  assert.match(component, /role="alert"/);
  assert.match(component, /publishLayoutsOf\(shell\.status\)/);
  assert.match(component, /preselected\?: readonly number\[\] \| null/);
  assert.match(component, /useState<readonly number\[\] \| null>/);
  assert.match(component, /preselected === null \? null : \[\.\.\.preselected\]/);
  assert.match(component, /useEffect\(\(\) => \{/);

  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.match(chrome, /state\.publish/);
  assert.match(chrome, /<PublishDialog/);
  assert.match(chrome, /onClose=\{closePublish\}/);
  assert.match(chrome, /preselected=\{state\.publishPreselected\}/);

  const app = await readModule('App.tsx');
  assert.match(app, /openPublish/);

  const selectors = await readModule('commands/local-selectors.ts');
  assert.match(selectors, /isPublishDialogCommand/);
  assert.match(selectors, /case 'publish': openPublish\(\); break;/);

  const catalog = await readModule('commands/catalog-view-file.ts');
  assert.match(catalog, /id: 'PUBLISH'/);
});
