// Sheet Set (DST) inspector contract: bare `SHEETSET` is a chrome-local
// selector (no drawing needed) that opens the read-only inspector; the host
// read `cad_sheet_set` / `kind: "sheetSet"` returns the real stored metadata,
// subset/sheet tree, layout references and custom properties, always
// `readOnly: true`. The dialog shows that answer, shows a host refusal
// verbatim, and has no open/save/edit/publish path. The other sheet-set
// commands stay router lines.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule, HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  DOCUMENT_SCOPED_COMMANDS,
  LOCAL_CHROME_COMMANDS,
} from '../src/commands/gating.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  SHEET_SET_COMMAND,
  SHEET_SET_INVALID_ANSWER,
  SHEETSET_COMMAND,
  countSheetSetNodes,
  isSheetSetDialogCommand,
  parseSheetSetAnswer,
  readSheetSet,
  sheetSetPathErrorKey,
  sheetSetPropertyScopeKeys,
} from '../src/cad/sheet-set.ts';
import {
  chromeSurfaceSnapshot,
  closeSheetSet,
  openPlot,
  openPlotStyleTable,
  openSheetSet,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

setCommandCatalog(HOST_NAMES);

const ANSWER = {
  readOnly: true,
  path: '/tmp/project.dst',
  fileName: 'project.dst',
  name: 'Fixture Set',
  description: 'Fixture set',
  fileRevision: 5,
  project: { name: 'Tower', number: 'P-100', phase: 'Design', milestone: 'M1' },
  customProperties: [
    { name: 'Discipline', value: 'Arch', flags: 3, sheetSetLevel: true, sheetLevel: true },
    { name: 'Drawn By', value: 'RS', flags: 2, sheetSetLevel: false, sheetLevel: true },
  ],
  publishOptions: [{ name: 'DwfType', value: '-1' }],
  viewCategories: ['Plan'],
  nodes: [
    {
      kind: 'subset',
      id: 'gSUB',
      name: 'Architectural',
      description: 'Arch subset',
      promptForDwt: '-1',
      defDwtLayout: {
        fileName: 'C:\\project\\template.dwt',
        relativeFileName: '.\\template.dwt',
        name: 'Template Layout',
        handle: 'AA',
      },
      newSheetLocation: {
        fileName: 'C:\\project\\sheets',
        relativeFileName: '.\\sheets',
      },
      customProperties: [],
      children: [
        {
          kind: 'sheet',
          id: 'gSHEET',
          number: 'A-101',
          title: 'Ground Floor Plan',
          description: 'Plan desc',
          revisionNumber: '2',
          revisionDate: '2026-12-01',
          issuePurpose: 'For Review',
          category: 'Plan',
          numberAndTitle: 'A-101 - Ground Floor Plan',
          layout: {
            fileName: 'C:\\project\\plan.dwg',
            relativeFileName: '.\\plan.dwg',
            name: 'Layout1',
            handle: '6F',
          },
          customProperties: [
            { name: 'Drawn By', value: 'RS', flags: 2, sheetSetLevel: false, sheetLevel: true },
          ],
          sheetViews: [
            {
              number: null,
              title: 'View title',
              numberAndTitle: 'View title',
              categoryId: 'gCAT',
              namedView: {
                fileName: 'C:\\project\\plan.dwg',
                relativeFileName: '.\\plan.dwg',
                name: 'NamedView1',
                handle: 'BEEF',
              },
            },
          ],
        },
        {
          kind: 'subset',
          id: 'gSUB2',
          name: 'Details',
          description: '',
          promptForDwt: null,
          defDwtLayout: null,
          newSheetLocation: null,
          customProperties: [],
          children: [],
        },
      ],
    },
  ],
  warnings: [],
};

test('SHEETSET is a chrome-local read-only inspector selector with no document gate', () => {
  assert.equal(SHEETSET_COMMAND, 'SHEETSET');
  assert.equal(SHEET_SET_COMMAND, 'cad_sheet_set');
  assert.equal(isSheetSetDialogCommand('SHEETSET'), true);
  assert.equal(isSheetSetDialogCommand('  sheetset '), true);
  assert.equal(isSheetSetDialogCommand('SHEETSET foo.dst'), false);
  assert.equal(isSheetSetDialogCommand('-SHEETSET'), false);
  assert.equal(isSheetSetDialogCommand('OPENSHEETSET'), false);
  assert.equal(isSheetSetDialogCommand('NEWSHEETSET'), false);
  assert.equal(isSheetSetDialogCommand('SHEETSETHIDE'), false);
  assert.equal(isSheetSetDialogCommand('SHEETSET2'), false);

  assert.deepEqual(localSelectorFor('SHEETSET', 'desktop'), { kind: 'sheetSet' });
  assert.deepEqual(localSelectorFor('sheetset', 'mobile'), { kind: 'sheetSet' });
  assert.equal(localSelectorFor('SHEETSET foo.dst', 'desktop'), null);
  assert.equal(localSelectorFor('-SHEETSET', 'desktop'), null);
  assert.equal(localSelectorFor('OPENSHEETSET /tmp/a.dst', 'desktop'), null);
  assert.equal(localSelectorFor('NEWSHEETSET', 'desktop'), null);
  assert.equal(localSelectorFor('SHEETSETHIDE', 'desktop'), null);
  assert.equal(localSelectorFor('ETRANSMIT', 'desktop'), null);
  assert.equal(localSelectorFor('ARCHIVE', 'desktop'), null);

  assert.equal(LOCAL_CHROME_COMMANDS.includes('SHEETSET'), true);
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('SHEETSET'), false);
  for (const status of [
    null,
    { documentLabel: null, loading: false },
    { documentLabel: 'a.dwg', loading: false },
  ]) {
    assert.deepEqual(admitCommandText('SHEETSET', { status }), {
      kind: 'admitted', command: 'SHEETSET', reasonKey: null,
    });
  }
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('SHEETSET', domain), true, domain);
  }
});

test('the answer parser keeps real stored values and refuses malformed shapes', () => {
  const parsed = parseSheetSetAnswer(ANSWER);
  assert.ok(parsed);
  assert.equal(parsed.readOnly, true);
  assert.equal(parsed.path, '/tmp/project.dst');
  assert.equal(parsed.fileName, 'project.dst');
  assert.equal(parsed.name, 'Fixture Set');
  assert.equal(parsed.description, 'Fixture set');
  assert.equal(parsed.fileRevision, 5);
  assert.deepEqual(parsed.project, {
    name: 'Tower', number: 'P-100', phase: 'Design', milestone: 'M1',
  });
  assert.equal(parsed.customProperties.length, 2);
  assert.deepEqual(parsed.customProperties[0], {
    name: 'Discipline', value: 'Arch', flags: 3, sheetSetLevel: true, sheetLevel: true,
  });
  assert.deepEqual(parsed.publishOptions, [{ name: 'DwfType', value: '-1' }]);
  assert.deepEqual(parsed.viewCategories, ['Plan']);
  assert.equal(parsed.nodes.length, 1);
  const subset = parsed.nodes[0];
  assert.equal(subset.kind, 'subset');
  assert.equal(subset.name, 'Architectural');
  assert.equal(subset.promptForDwt, '-1');
  assert.equal(subset.defDwtLayout.fileName, 'C:\\project\\template.dwt');
  assert.equal(subset.children.length, 2);
  const plan = subset.children[0];
  assert.equal(plan.kind, 'sheet');
  assert.equal(plan.numberAndTitle, 'A-101 - Ground Floor Plan');
  assert.equal(plan.layout.fileName, 'C:\\project\\plan.dwg');
  assert.equal(plan.layout.relativeFileName, '.\\plan.dwg');
  assert.equal(plan.layout.name, 'Layout1');
  assert.equal(plan.layout.handle, '6F');
  assert.equal(plan.customProperties[0].name, 'Drawn By');
  assert.equal(plan.sheetViews[0].title, 'View title');
  assert.equal(plan.sheetViews[0].categoryId, 'gCAT');
  assert.equal(plan.sheetViews[0].namedView.name, 'NamedView1');
  const details = subset.children[1];
  assert.equal(details.kind, 'subset');
  assert.equal(details.description, '');
  assert.equal(details.defDwtLayout, null);
  assert.equal(details.newSheetLocation, null);

  // Absent optional fields stay null; nothing is fabricated.
  const sparse = parseSheetSetAnswer({
    readOnly: true,
    path: 'a.dst',
    fileName: 'a.dst',
    project: {},
    customProperties: [],
    publishOptions: [],
    viewCategories: [],
    nodes: [],
    warnings: [],
  });
  assert.ok(sparse);
  assert.equal(sparse.name, null);
  assert.equal(sparse.description, null);
  assert.equal(sparse.fileRevision, null);
  assert.deepEqual(sparse.project, { name: null, number: null, phase: null, milestone: null });
  assert.deepEqual(sparse.nodes, []);

  // Malformed rows are dropped, never repaired.
  const withBadRows = parseSheetSetAnswer({
    ...ANSWER,
    customProperties: [
      ...ANSWER.customProperties,
      null,
      { name: 'bad', value: 1, flags: 0 },
      { name: 'bad-flags', value: 'x', flags: 'y' },
    ],
    publishOptions: [...ANSWER.publishOptions, { name: 1, value: 'x' }],
    warnings: ['sheetset.tree_depth_limit: nested subsets were not inspected', 7],
  });
  assert.ok(withBadRows);
  assert.equal(withBadRows.customProperties.length, 2);
  assert.equal(withBadRows.publishOptions.length, 1);
  assert.deepEqual(withBadRows.warnings, ['sheetset.tree_depth_limit: nested subsets were not inspected']);

  // A non-read-only answer and malformed shapes are refused.
  assert.equal(parseSheetSetAnswer(null), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, readOnly: false }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, readOnly: undefined }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, path: 42 }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, fileName: undefined }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, nodes: undefined }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, project: null }), null);
  assert.equal(parseSheetSetAnswer({ ...ANSWER, nodes: [{ kind: 'unknown' }] }), null);
  assert.equal(
    parseSheetSetAnswer({ ...ANSWER, nodes: [{ ...ANSWER.nodes[0], children: undefined }] }),
    null,
  );
});

test('the read calls cad_sheet_set with the path and refuses non-read-only answers', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return ANSWER;
  };
  const result = await readSheetSet(invoke, '/tmp/project.dst');
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, 'cad_sheet_set');
  assert.deepEqual(calls[0].args, { path: '/tmp/project.dst' });
  assert.equal(result.readOnly, true);
  assert.equal(SHEET_SET_INVALID_ANSWER, 'sheetset.invalid_answer');

  await assert.rejects(
    () => readSheetSet(async () => ({ ...ANSWER, readOnly: false }), '/tmp/project.dst'),
    /sheetset\.invalid_answer/,
  );
  await assert.rejects(
    () => readSheetSet(async () => null, '/tmp/project.dst'),
    /sheetset\.invalid_answer/,
  );
  await assert.rejects(
    () => readSheetSet(async () => ({ ...ANSWER, nodes: [{ kind: 'bogus' }] }), '/tmp/project.dst'),
    /sheetset\.invalid_answer/,
  );
  await assert.rejects(
    () => readSheetSet(async () => {
      throw new Error('sheetset.not_found: /tmp/missing.dst: no such file');
    }, '/tmp/missing.dst'),
    /sheetset\.not_found: \/tmp\/missing\.dst: no such file/,
    'a host refusal is thrown verbatim',
  );
  await assert.rejects(
    () => readSheetSet(async () => {
      throw new Error('unsupported-runtime: sheetSet (this host has no filesystem)');
    }, 'x.dst'),
    /unsupported-runtime: sheetSet/,
  );
});

test('inspection helpers count the tree and decode scope flags from real values', () => {
  const parsed = parseSheetSetAnswer(ANSWER);
  assert.ok(parsed);
  assert.deepEqual(countSheetSetNodes(parsed.nodes), { subsets: 2, sheets: 1 });
  assert.equal(sheetSetPathErrorKey('   '), 'sheet_set.path_required');
  assert.equal(sheetSetPathErrorKey('/tmp/a.dst'), null);
  assert.deepEqual(
    sheetSetPropertyScopeKeys(parsed.customProperties[0]),
    ['sheet_set.scope.sheet_set', 'sheet_set.scope.sheet'],
  );
  assert.deepEqual(sheetSetPropertyScopeKeys(parsed.customProperties[1]), ['sheet_set.scope.sheet']);
  assert.deepEqual(
    sheetSetPropertyScopeKeys({
      name: 'x', value: 'y', flags: 0, sheetSetLevel: false, sheetLevel: false,
    }),
    [],
  );
});

test('the inspector surface opens standalone and closes idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().sheetSet, false);
  openSheetSet();
  assert.equal(chromeSurfaceSnapshot().sheetSet, true);
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);
  closeSheetSet();
  assert.equal(chromeSurfaceSnapshot().sheetSet, false);
  closeSheetSet();
  assert.equal(chromeSurfaceSnapshot().sheetSet, false);

  openSheetSet();
  openPlotStyleTable('a.ctb');
  assert.equal(chromeSurfaceSnapshot().sheetSet, false, 'a modal closes the other inspector');
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, 'a.ctb');
  openSheetSet();
  assert.equal(chromeSurfaceSnapshot().sheetSet, true);
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);
  openPlot();
  assert.equal(chromeSurfaceSnapshot().plot, true);
  assert.equal(chromeSurfaceSnapshot().sheetSet, false, 'a modal closes the floating panel');
  resetChromeSurfaces();
});

test('the inspector dialog is read-only, shows the tree/layout/custom properties and verbatim host errors', async () => {
  const dialog = await readModule('components/SheetSetInspectorDialog.tsx');
  assert.ok(dialog.includes("t('sheet_set.read_only_note')"));
  assert.ok(dialog.includes('readSheetSet(invoke, trimmed)'));
  assert.ok(dialog.includes("t('sheet_set.error.failed')"));
  assert.ok(dialog.includes('{reason}'), 'the host message is rendered verbatim');
  assert.ok(dialog.includes('data-testid="sheet-set-inspector"'));
  assert.ok(dialog.includes('data-testid="sheet-set-result"'));
  assert.ok(dialog.includes('data-testid="sheet-set-error"'));
  assert.ok(dialog.includes('data-testid="sheet-set-subset"'));
  assert.ok(dialog.includes('data-testid="sheet-set-sheet"'));
  assert.ok(dialog.includes('CustomProperties properties={answer.customProperties}'));
  assert.ok(dialog.includes('CustomProperties properties={node.customProperties}'));
  assert.ok(dialog.includes('<ReferenceFields reference={node.layout} />'));
  assert.ok(dialog.includes('sheetSetPropertyScopeKeys(property)'));
  assert.ok(dialog.includes('<details className="sheet-set__details">'));
  assert.ok(dialog.includes("t('sheet_set.custom_properties.details')"));
  assert.ok(dialog.includes("t('sheet_set.sheet.layout')"));
  assert.ok(dialog.includes("t('sheet_set.tree.heading')"));
  assert.ok(dialog.includes('requestRef.current !== requestId'), 'stale answers are ignored');
  // No write/open/publish control exists: only the Inspect submit (onSubmit),
  // the close icon and the Close footer are interactive.
  for (const forbidden of [
    "'sheet_set.open",
    "'sheet_set.save",
    "'sheet_set.edit",
    "'sheet_set.new",
    "'sheet_set.write",
    "'sheet_set.publish'",
  ]) {
    assert.equal(dialog.includes(forbidden), false, forbidden);
  }
  assert.equal(dialog.includes('open_sheet'), false);
  assert.equal(dialog.includes('publish_sheet'), false);
  assert.equal((dialog.match(/onSubmit=/g) ?? []).length, 1);
  assert.equal((dialog.match(/onClick=/g) ?? []).length, 2, 'close icon and Close footer');
  assert.equal(dialog.includes('readSheetSet('), true);

  const css = await readModule('components/SheetSetInspector.css');
  assert.ok(css.includes('.sheet-set__backdrop'));
  assert.ok(css.includes('.sheet-set__props'));
  assert.ok(css.includes('.sheet-set__tree'));

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly sheetSet: boolean'));
  assert.ok(surfaces.includes('export function openSheetSet()'));
  assert.ok(surfaces.includes('export function closeSheetSet()'));

  const renderer = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(renderer.includes("import { SheetSetInspectorDialog } from './SheetSetInspectorDialog.tsx';"));
  assert.ok(renderer.includes('state.sheetSet'));
  assert.ok(renderer.includes('onClose={closeSheetSet}'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isSheetSetDialogCommand } from '../cad/sheet-set.ts';"));
  assert.ok(selectors.includes("if (isSheetSetDialogCommand(text)) return { kind: 'sheetSet' };"));
  assert.ok(selectors.includes("case 'sheetSet': openSheetSet(); break;"));
  assert.ok(selectors.includes('readonly openSheetSet: () => void;'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openSheetSet,'), 'App passes the surface opener to the selector host');

  const gating = await readModule('commands/gating-local-chrome.ts');
  assert.ok(gating.includes("'SHEETSET'"));
});

test('the inspector copy exists in both languages without the reference product name', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.sheetset',
    'draw.kind.sheetset.hint',
    'sheet_set.title',
    'sheet_set.read_only_note',
    'sheet_set.path_label',
    'sheet_set.path_placeholder',
    'sheet_set.path_required',
    'sheet_set.inspect',
    'sheet_set.close',
    'sheet_set.loading',
    'sheet_set.idle',
    'sheet_set.error.failed',
    'sheet_set.summary.file',
    'sheet_set.summary.path',
    'sheet_set.summary.name',
    'sheet_set.summary.description',
    'sheet_set.summary.file_revision',
    'sheet_set.summary.nodes',
    'sheet_set.summary.nodes_count',
    'sheet_set.summary.warnings',
    'sheet_set.summary.no_warnings',
    'sheet_set.project.heading',
    'sheet_set.project.name',
    'sheet_set.project.number',
    'sheet_set.project.phase',
    'sheet_set.project.milestone',
    'sheet_set.custom_properties.heading',
    'sheet_set.custom_properties.none',
    'sheet_set.custom_properties.name',
    'sheet_set.custom_properties.value',
    'sheet_set.custom_properties.details',
    'sheet_set.custom_properties.flags',
    'sheet_set.custom_properties.scope',
    'sheet_set.scope.sheet_set',
    'sheet_set.scope.sheet',
    'sheet_set.scope.none',
    'sheet_set.publish_options.heading',
    'sheet_set.publish_options.none',
    'sheet_set.view_categories.heading',
    'sheet_set.view_categories.none',
    'sheet_set.tree.heading',
    'sheet_set.tree.empty',
    'sheet_set.tree.subset',
    'sheet_set.tree.sheet',
    'sheet_set.sheet.number',
    'sheet_set.sheet.title',
    'sheet_set.sheet.description',
    'sheet_set.sheet.revision_number',
    'sheet_set.sheet.revision_date',
    'sheet_set.sheet.issue_purpose',
    'sheet_set.sheet.category',
    'sheet_set.sheet.layout',
    'sheet_set.sheet.sheet_views',
    'sheet_set.subset.prompt_for_dwt',
    'sheet_set.subset.def_dwt_layout',
    'sheet_set.subset.new_sheet_location',
    'sheet_set.reference.file_name',
    'sheet_set.reference.relative_file_name',
    'sheet_set.reference.name',
    'sheet_set.reference.handle',
    'sheet_set.view.number_and_title',
    'sheet_set.view.title',
    'sheet_set.view.category_id',
    'sheet_set.view.named_view',
    'sheet_set.value.not_stored',
    'sheet_set.value.empty',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)].map(m => m[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
    assert.equal(/AutoCAD|2024/i.test(zh[key]), false, `zh-CN ${key} must not name the reference product`);
    assert.equal(/AutoCAD|2024/i.test(en[key]), false, `en ${key} must not name the reference product`);
  }
  // The read-only state is one short neutral line, not a development paragraph.
  assert.match(en['sheet_set.read_only_note'], /^read-only/i);
  assert.ok(en['sheet_set.read_only_note'].length <= 40);
  assert.match(zh['sheet_set.read_only_note'], /只读/);
  assert.ok(zh['sheet_set.read_only_note'].length <= 20);
  // Raw storage vocabulary is gone from the visible labels.
  const devCopy = /not modelled|not modeled|this build|reference implementation|Raw flags|Scope bits|^Stored |\(raw\)|本构建|本版本|未建模|原始标志|作用域位|已存储/;
  for (const key of Object.keys(en).filter(key => key.startsWith('sheet_set.'))) {
    assert.equal(devCopy.test(en[key]), false, `en ${key} stays user-facing`);
    assert.equal(devCopy.test(zh[key]), false, `zh-CN ${key} stays user-facing`);
  }
  assert.match(en['draw.kind.sheetset.hint'], /SHEETSET/);
  assert.match(en['draw.kind.sheetset.hint'], /read-only/i);
});
