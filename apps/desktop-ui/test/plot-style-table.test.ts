// Plot Style Table inspector contract: bare `STYLESMANAGER` is a chrome-local
// selector (no drawing needed) that opens the read-only inspector; the host
// read `cad_plot_style_table` / `kind: "plotStyleTable"` returns the real
// CTB/STB metadata and entries, always `readOnly: true`, `applied: false`. The
// dialog shows that answer, shows a host refusal verbatim, and has no
// apply/save/edit path.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule, HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  DOCUMENT_SCOPED_COMMANDS,
  LOCAL_CHROME_COMMANDS,
} from '../src/commands/gating.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  PLOT_STYLE_TABLE_COLUMNS,
  PLOT_STYLE_TABLE_COMMAND,
  PLOT_STYLE_TABLE_TABS,
  STYLESMANAGER_COMMAND,
  formatPlotStyleColor,
  formatPlotStyleNumber,
  isPlotStyleTableDialogCommand,
  parsePlotStyleTableAnswer,
  plotStyleEntryColorHex,
  plotStyleEntryDisplayName,
  plotStyleEntryLineweightMm,
  plotStyleEntryPen,
  plotStylePathErrorKey,
  plotStyleTableTypeKey,
  readPlotStyleTable,
} from '../src/cad/plot-style-table.ts';
import {
  chromeSurfaceSnapshot,
  closePlotStyleTable,
  openPlot,
  openPlotStyleTable,
  openPlotStyleTableFromPlot,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

setCommandCatalog(HOST_NAMES);

const ANSWER = {
  readOnly: true,
  applied: false,
  path: '/tmp/fixture.ctb',
  name: 'fixture.ctb',
  isStb: false,
  description: 'Fixture colour table',
  scaleFactor: 0.5,
  applyFactor: true,
  customLineweightDisplayUnits: 0,
  lineweights: [0, 0.05, 0.18],
  entries: [
    {
      aci: 1, name: 'Color_1', localizedName: 'Color_1', description: 'Red pen',
      color: [255, 0, 0], resolvedColor: [255, 0, 0], lineweight: 2,
      lineweightMm: 0.025, screening: 50, screeningFactor: 0.5, colorPolicy: 1,
      grayscale: false, physicalPenNumber: 1, virtualPenNumber: 2,
      linepatternSize: 0.5, linetype: 31, adaptiveLinetype: true,
      fillStyle: 73, endStyle: 4, joinStyle: 5,
    },
    {
      aci: null, name: 'Black', localizedName: 'Black', description: 'Black pen',
      color: [0, 0, 0], resolvedColor: [0, 0, 0], lineweight: 8,
      lineweightMm: 0.2, screening: 100, screeningFactor: 1, colorPolicy: 5,
      grayscale: false, physicalPenNumber: 0, virtualPenNumber: 0,
      linepatternSize: 0.5, linetype: 31, adaptiveLinetype: true,
      fillStyle: 73, endStyle: 4, joinStyle: 5,
    },
  ],
  loadWarnings: [],
};

test('STYLESMANAGER is a chrome-local inspector selector with no document gate', () => {
  assert.equal(STYLESMANAGER_COMMAND, 'STYLESMANAGER');
  assert.equal(PLOT_STYLE_TABLE_COMMAND, 'cad_plot_style_table');
  assert.equal(isPlotStyleTableDialogCommand('STYLESMANAGER'), true);
  assert.equal(isPlotStyleTableDialogCommand('  stylesmanager '), true);
  assert.equal(isPlotStyleTableDialogCommand('STYLESMANAGER foo'), false);
  assert.equal(isPlotStyleTableDialogCommand('-STYLESMANAGER'), false);
  assert.equal(isPlotStyleTableDialogCommand('STYLESMANAGER2'), false);

  assert.deepEqual(localSelectorFor('STYLESMANAGER', 'desktop'), { kind: 'plotStyleTable' });
  assert.deepEqual(localSelectorFor('stylesmanager', 'mobile'), { kind: 'plotStyleTable' });
  assert.equal(localSelectorFor('STYLESMANAGER foo', 'desktop'), null);

  assert.equal(LOCAL_CHROME_COMMANDS.includes('STYLESMANAGER'), true);
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('STYLESMANAGER'), false);
  for (const status of [null, { documentLabel: null, loading: false }, { documentLabel: 'a.dwg', loading: false }]) {
    assert.deepEqual(admitCommandText('STYLESMANAGER', { status }), {
      kind: 'admitted', command: 'STYLESMANAGER', reasonKey: null,
    });
  }
});

test('the answer parser normalises real metadata and entries and drops malformed rows', () => {
  const parsed = parsePlotStyleTableAnswer(ANSWER);
  assert.ok(parsed);
  assert.equal(parsed.readOnly, true);
  assert.equal(parsed.applied, false);
  assert.equal(parsed.path, '/tmp/fixture.ctb');
  assert.equal(parsed.name, 'fixture.ctb');
  assert.equal(parsed.isStb, false);
  assert.equal(parsed.description, 'Fixture colour table');
  assert.equal(parsed.scaleFactor, 0.5);
  assert.equal(parsed.applyFactor, true);
  assert.deepEqual(parsed.lineweights, [0, 0.05, 0.18]);
  assert.equal(parsed.entries.length, 2);
  assert.equal(parsed.entries[0].aci, 1);
  assert.deepEqual(parsed.entries[0].resolvedColor, [255, 0, 0]);
  assert.equal(parsed.entries[0].lineweightMm, 0.025);
  assert.equal(parsed.entries[1].aci, null);
  assert.equal(parsed.entries[1].name, 'Black');

  const withBadRows = parsePlotStyleTableAnswer({
    ...ANSWER,
    entries: [...ANSWER.entries, null, { name: 'no-lineweight' }, { name: 'bad', lineweight: 'x', screening: 1 }],
    loadWarnings: ['the compressed payload\'s checksum does not match', 7],
  });
  assert.ok(withBadRows);
  assert.equal(withBadRows.entries.length, 2, 'malformed entries are dropped, never repaired');
  assert.deepEqual(withBadRows.loadWarnings, ["the compressed payload's checksum does not match"]);

  assert.equal(parsePlotStyleTableAnswer(null), null);
  assert.equal(parsePlotStyleTableAnswer({ ...ANSWER, entries: undefined }), null);
  assert.equal(parsePlotStyleTableAnswer({ ...ANSWER, name: 42 }), null);
});

test('the read calls cad_plot_style_table with the path and refuses non-read-only answers', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return ANSWER;
  };
  const result = await readPlotStyleTable(invoke, '/tmp/fixture.ctb');
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, 'cad_plot_style_table');
  assert.deepEqual(calls[0].args, { path: '/tmp/fixture.ctb' });
  assert.equal(result.readOnly, true);
  assert.equal(result.applied, false);

  await assert.rejects(
    () => readPlotStyleTable(async () => ({ ...ANSWER, applied: true }), '/tmp/fixture.ctb'),
    /plotstyle\.invalid_answer/,
  );
  await assert.rejects(
    () => readPlotStyleTable(async () => ({ ...ANSWER, readOnly: false }), '/tmp/fixture.ctb'),
    /plotstyle\.invalid_answer/,
  );
  await assert.rejects(
    () => readPlotStyleTable(async () => null, '/tmp/fixture.ctb'),
    /plotstyle\.invalid_answer/,
  );
  await assert.rejects(
    () => readPlotStyleTable(async () => {
      throw new Error('plotstyle.not_found: /tmp/missing.ctb: no such file');
    }, '/tmp/missing.ctb'),
    /plotstyle\.not_found: \/tmp\/missing\.ctb: no such file/,
    'a host refusal is thrown verbatim',
  );
  await assert.rejects(
    () => readPlotStyleTable(async () => {
      throw new Error('unsupported-runtime: plotStyleTable (this host has no filesystem)');
    }, 'x.ctb'),
    /unsupported-runtime: plotStyleTable/,
  );
});

test('entry display helpers use the real stored values', () => {
  const entry = {
    aci: 1, name: 'Color_1', localizedName: 'Color_1', description: '',
    color: [255, 0, 0], resolvedColor: [76, 76, 76], lineweight: 2,
    lineweightMm: 0.025, screening: 50, screeningFactor: 0.5, colorPolicy: 3,
    grayscale: true, physicalPenNumber: 1, virtualPenNumber: 0,
    linepatternSize: 0.5, linetype: 31, adaptiveLinetype: true,
    fillStyle: 73, endStyle: 4, joinStyle: 5,
  };
  assert.equal(formatPlotStyleColor([76, 76, 76]), '#4C4C4C');
  assert.equal(plotStyleEntryColorHex(entry), '#4C4C4C');
  assert.equal(plotStyleEntryColorHex({ ...entry, resolvedColor: null, color: null }), null);
  assert.equal(plotStyleEntryLineweightMm(entry), '0.025 mm');
  assert.equal(plotStyleEntryLineweightMm({ ...entry, lineweightMm: null }), null);
  assert.equal(plotStyleEntryPen(entry), '1');
  assert.equal(plotStyleEntryPen({ ...entry, physicalPenNumber: 0 }), '—');
  assert.equal(plotStyleEntryDisplayName(entry), 'Color_1');
  assert.equal(plotStyleEntryDisplayName({ ...entry, localizedName: '红色' }), 'Color_1 (红色)');
  assert.equal(formatPlotStyleNumber(0.025), '0.025');
  assert.equal(plotStylePathErrorKey('   '), 'plot_style_table.path_required');
  assert.equal(plotStylePathErrorKey('/tmp/a.ctb'), null);
  assert.equal(plotStyleTableTypeKey(false), 'plot_style_table.type.ctb');
  assert.equal(plotStyleTableTypeKey(true), 'plot_style_table.type.stb');
});

test('the inspector surface opens standalone or over the Plot dialog and closes idempotently', () => {
  resetChromeSurfaces();
  openPlotStyleTable('/tmp/a.ctb');
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, '/tmp/a.ctb');
  assert.equal(chromeSurfaceSnapshot().plot, false);
  closePlotStyleTable();
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);
  closePlotStyleTable();
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);

  openPlot();
  assert.equal(chromeSurfaceSnapshot().plot, true);
  openPlotStyleTableFromPlot('monochrome.ctb');
  assert.equal(chromeSurfaceSnapshot().plot, true, 'the Plot dialog stays behind the inspector');
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, 'monochrome.ctb');
  closePlotStyleTable();
  assert.equal(chromeSurfaceSnapshot().plot, true, 'closing returns to the Plot dialog');
  resetChromeSurfaces();
});

test('the inspector dialog is read-only with tabs, real entries and verbatim host errors', async () => {
  const dialog = await readModule('components/PlotStyleTableDialog.tsx');
  assert.ok(dialog.includes("t('plot_style_table.read_only_note')"));
  assert.ok(dialog.includes('PLOT_STYLE_TABLE_TABS.map'));
  assert.ok(dialog.includes('PLOT_STYLE_TABLE_COLUMNS.map'));
  assert.ok(dialog.includes('readPlotStyleTable(invoke, trimmed)'));
  assert.ok(dialog.includes("t('plot_style_table.error.failed')"));
  assert.ok(dialog.includes('{reason}'), 'the host message is rendered verbatim');
  assert.ok(dialog.includes('data-testid="plot-style-table-entries"'));
  assert.ok(dialog.includes('data-testid="plot-style-table-general"'));
  assert.ok(dialog.includes('data-testid="plot-style-table-error"'));
  assert.ok(dialog.includes("t('plot_style_table.general.type')"));
  assert.ok(dialog.includes("t('plot_style_table.general.description')"));
  assert.ok(dialog.includes("t('plot_style_table.general.warnings')"));
  assert.ok(dialog.includes('plotStyleEntryColorHex(entry)'));
  assert.ok(dialog.includes('plotStyleEntryLineweightMm(entry)'));
  assert.ok(dialog.includes('plotStyleEntryPen(entry)'));
  // No apply/save/edit button or command exists in this dialog: the only
  // buttons are the inspect submit, the close icon and the Close footer.
  assert.equal(dialog.includes('plot_style_table.apply'), false);
  assert.equal(dialog.includes('plot_style_table.save'), false);
  assert.equal(dialog.includes('plot_style_table.edit'), false);
  assert.equal((dialog.match(/onSubmit=/g) ?? []).length, 1);
  assert.equal((dialog.match(/onClick=/g) ?? []).length, 3, 'tabs, close icon and Close footer');
  assert.equal(dialog.includes('readPlotStyleTable('), true);

  const css = await readModule('components/PlotStyleTable.css');
  assert.ok(css.includes('.plot-style-table__backdrop'));
  assert.ok(css.includes('.plot-style-table__grid'));

  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly plotStyleTable: string | null'));
  assert.ok(surfaces.includes('export function openPlotStyleTable(initialPath = \'\')'));
  assert.ok(surfaces.includes('export function openPlotStyleTableFromPlot(initialPath: string)'));
  assert.ok(surfaces.includes('export function closePlotStyleTable()'));

  const renderer = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(renderer.includes("import { PlotStyleTableDialog } from './PlotStyleTableDialog.tsx';"));
  assert.ok(renderer.includes('state.plotStyleTable !== null'));
  assert.ok(renderer.includes('initialPath={state.plotStyleTable}'));
  assert.ok(renderer.includes('onClose={closePlotStyleTable}'));

  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("import { isPlotStyleTableDialogCommand } from '../cad/plot-style-table.ts';"));
  assert.ok(selectors.includes("if (isPlotStyleTableDialogCommand(text)) return { kind: 'plotStyleTable' };"));
  assert.ok(selectors.includes("case 'plotStyleTable': openPlotStyleTable(); break;"));
  assert.ok(selectors.includes('readonly openPlotStyleTable: () => void;'));

  const app = await readModule('App.tsx');
  assert.ok(app.includes('openPlotStyleTable,'), 'App passes the surface opener to the selector host');

  const plotDialog = await readModule('components/PlotDialog.tsx');
  assert.ok(plotDialog.includes("import { openPlotStyleTableFromPlot } from '../chrome/surfaces.ts';"));
  assert.ok(plotDialog.includes('openPlotStyleTableFromPlot(model.plotStyle)'));
  assert.ok(plotDialog.includes('disabled={model.plotStyle === null}'));
  // The style-table button uses the table glyph, not the inspector pencil.
  assert.ok(plotDialog.includes('icon="table"'));
  assert.equal(plotDialog.includes('icon="pencil"'), false);
});

test('the inspector copy exists in both languages without the reference product name', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.stylesmanager', 'draw.kind.stylesmanager.hint',
    'plot_dialog.field.plot_style_edit', 'plot_dialog.style.read_only_note',
    'plot_dialog.style.inspect_hint', 'plot_dialog.option.plot_with_plot_styles_off',
    'plot_style_table.title', 'plot_style_table.read_only_note',
    'plot_style_table.path_label', 'plot_style_table.path_placeholder',
    'plot_style_table.path_required', 'plot_style_table.inspect', 'plot_style_table.close',
    'plot_style_table.tab.general', 'plot_style_table.tab.table',
    'plot_style_table.loading', 'plot_style_table.idle', 'plot_style_table.error.failed',
    'plot_style_table.general.file', 'plot_style_table.general.path',
    'plot_style_table.general.type', 'plot_style_table.general.description',
    'plot_style_table.general.scale_factor', 'plot_style_table.general.apply_factor',
    'plot_style_table.general.display_units', 'plot_style_table.general.lineweights',
    'plot_style_table.general.warnings', 'plot_style_table.general.no_warnings',
    'plot_style_table.type.ctb', 'plot_style_table.type.stb',
    'plot_style_table.value.none', 'plot_style_table.value.yes', 'plot_style_table.value.no',
    'plot_style_table.value.object_color', 'plot_style_table.value.object_lineweight',
    'plot_style_table.empty', 'plot_style_table.table_count',
    ...PLOT_STYLE_TABLE_TABS.map(tab => tab.labelKey),
    ...PLOT_STYLE_TABLE_COLUMNS.map(column => column.labelKey),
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
  assert.match(en['draw.kind.stylesmanager.hint'], /read-only/i);
  assert.match(en['draw.kind.stylesmanager.hint'], /STYLESMANAGER/);
  assert.match(en['plot_style_table.read_only_note'], /does not apply/i);
  assert.match(en['plot_dialog.style.read_only_note'], /inspector/i);
  // The Plot style table button tooltip stays neutral.
  assert.equal(en['plot_dialog.field.plot_style_edit'], 'Plot style table');
  assert.equal(en['plot_dialog.style.inspect_hint'], 'Plot style table');
  assert.equal(zh['plot_dialog.field.plot_style_edit'], '打印样式表');
  assert.equal(zh['plot_dialog.style.inspect_hint'], '打印样式表');
});
