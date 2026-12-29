// DesignCenter Folders/History read-only browser contract.
//
// Pins the chrome-local routing (`ADCENTER`/`ADCCLOSE`/`ADCNAVIGATE`), the pure
// model (path parsing, strict answer parsing, sorting, helpers, session
// History), the surfaces open/close/focus rules, the panel wiring (host read,
// verbatim host refusal, disabled pending features), and the bilingual catalog
// with no reference-product name/year copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ADCENTER_COMMAND,
  ADCCLOSE_COMMAND,
  ADCNAVIGATE_COMMAND,
  DESIGN_CENTER_CONTENT_COMMAND,
  DESIGN_CENTER_CONTENT_KIND,
  DESIGN_CENTER_FOLDER_COMMAND,
  DESIGN_CENTER_FOLDER_KIND,
  DESIGN_CENTER_HISTORY_LIMIT,
  DESIGN_CENTER_PENDING_ACTIONS,
  DESIGN_CENTER_TABS,
  designCenterContentTotal,
  designCenterEntryKindKey,
  designCenterEntrySizeText,
  designCenterFlagText,
  designCenterHexColor,
  designCenterHistorySnapshot,
  designCenterInsertCommand,
  designCenterNavigatePath,
  joinDesignCenterPath,
  parseDesignCenterContentAnswer,
  parseDesignCenterFolderAnswer,
  readDesignCenterContent,
  readDesignCenterFolder,
  recordDesignCenterLocation,
  resetDesignCenterHistory,
  sortDesignCenterEntries,
  subscribeDesignCenterHistory,
} from '../src/tools/design-center.ts';
import {
  CHROME_COMMAND_NAMES,
  CHROME_COMMANDS,
  isDesignCenterCloseCommand,
  isDesignCenterCommand,
  isDesignCenterNavigateCommand,
} from '../src/commands/chrome-commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import {
  admitCommandText,
  isLocalChromeCommand,
  isSupportedCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import {
  ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS, LOCAL_CHROME_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import {
  chromeSurfaceSnapshot,
  closeDesignCenter,
  openDesignCenter,
  openPlotStyleTable,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { HOST_NAMES, readCatalog, readModule, readShellSource } from './helpers.ts';
import { ANSWER, CJK, en, zh } from "./adcclose-adcnavigate.ts";

const CONTENT_ANSWER = {
  readOnly: true,
  path: '/work/drawings/plan.dwg',
  format: 'dwg',
  blocks: [{ name: 'TITLE', memberCount: 2 }],
  layers: [
    {
      name: '0',
      visible: true,
      off: false,
      frozen: false,
      locked: false,
      plottable: true,
      colorAci: 7,
      colorRgb: [255, 255, 255],
      linetype: 'Continuous',
    },
  ],
  linetypes: [{ name: 'DASHED', pattern: [0.5, -0.25], cycle: 0.75, complex: false }],
  textStyles: [
    {
      name: 'NOTES',
      fonts: ['txt.shx'],
      height: null,
      widthFactor: null,
      obliqueAngle: null,
      vertical: null,
      annotative: null,
    },
  ],
  dimStyles: [
    {
      name: 'Standard',
      textHeight: 2.5,
      arrowSize: 2.5,
      scale: 1,
      textStyle: 'Standard',
      decimals: 2,
    },
  ],
  counts: { blocks: 1, layers: 1, linetypes: 1, textStyles: 1, dimStyles: 1 },
  truncated: true,
};

test('parseDesignCenterContentAnswer accepts only a read-only, well-formed content index', () => {
  const parsed = parseDesignCenterContentAnswer(CONTENT_ANSWER);
  assert.ok(parsed !== null);
  assert.equal(parsed.readOnly, true);
  assert.equal(parsed.path, '/work/drawings/plan.dwg');
  assert.equal(parsed.format, 'dwg');
  assert.equal(parsed.truncated, true);
  assert.deepEqual(parsed.blocks.map(row => ({ ...row })), CONTENT_ANSWER.blocks);
  assert.deepEqual(parsed.layers.map(row => ({ ...row })), CONTENT_ANSWER.layers);
  assert.equal(parsed.textStyles[0].height, null, 'missing style attributes stay null');
  assert.equal(parsed.counts.textStyles, 1);
  assert.equal(Object.isFrozen(parsed), true);
  assert.equal(Object.isFrozen(parsed.layers), true);
  assert.equal(designCenterContentTotal(parsed.counts), 5);

  // A sparse answer may omit nullable style attributes; they normalise to null.
  const sparse = parseDesignCenterContentAnswer({
    readOnly: true,
    path: '/work/plan.dxf',
    format: 'dxf',
    blocks: [],
    layers: [],
    linetypes: [],
    textStyles: [{ name: 'Standard', fonts: [] }],
    dimStyles: [],
    counts: { blocks: 0, layers: 0, linetypes: 0, textStyles: 1, dimStyles: 0 },
    truncated: false,
  });
  assert.ok(sparse !== null);
  assert.equal(sparse.textStyles[0].height, null);
  assert.equal(sparse.layers.length, 0);

  // Every malformed or non-read-only shape is refused as a whole.
  const bad = [
    null,
    undefined,
    'text',
    { ...CONTENT_ANSWER, readOnly: false },
    { ...CONTENT_ANSWER, path: '' },
    { ...CONTENT_ANSWER, format: 'pdf' },
    { ...CONTENT_ANSWER, truncated: 'no' },
    { ...CONTENT_ANSWER, blocks: 'nope' },
    { ...CONTENT_ANSWER, layers: 'nope' },
    { ...CONTENT_ANSWER, linetypes: 'nope' },
    { ...CONTENT_ANSWER, textStyles: 'nope' },
    { ...CONTENT_ANSWER, dimStyles: 'nope' },
    { ...CONTENT_ANSWER, counts: { blocks: 1 } },
    { ...CONTENT_ANSWER, counts: { ...CONTENT_ANSWER.counts, blocks: -1 } },
    { ...CONTENT_ANSWER, blocks: [{ name: '', memberCount: 2 }] },
    { ...CONTENT_ANSWER, blocks: [{ name: 'TITLE', memberCount: -1 }] },
    { ...CONTENT_ANSWER, layers: [{ ...CONTENT_ANSWER.layers[0], visible: 'yes' }] },
    { ...CONTENT_ANSWER, layers: [{ ...CONTENT_ANSWER.layers[0], colorRgb: [255, 255] }] },
    { ...CONTENT_ANSWER, layers: [{ ...CONTENT_ANSWER.layers[0], colorAci: 300 }] },
    { ...CONTENT_ANSWER, linetypes: [{ ...CONTENT_ANSWER.linetypes[0], pattern: [1, 'x'] }] },
    { ...CONTENT_ANSWER, textStyles: [{ ...CONTENT_ANSWER.textStyles[0], fonts: [1] }] },
    { ...CONTENT_ANSWER, dimStyles: [{ ...CONTENT_ANSWER.dimStyles[0], decimals: 1.5 }] },
  ];
  for (const value of bad) {
    assert.equal(parseDesignCenterContentAnswer(value), null);
  }
});

test('readDesignCenterContent calls the host read and surfaces refusals verbatim', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return CONTENT_ANSWER;
  };
  const answer = await readDesignCenterContent(invoke, '/work/drawings/plan.dwg');
  assert.equal(DESIGN_CENTER_CONTENT_COMMAND, 'cad_designcenter_content');
  assert.equal(DESIGN_CENTER_CONTENT_KIND, 'designCenterContent');
  assert.deepEqual(calls, [
    { command: 'cad_designcenter_content', args: { path: '/work/drawings/plan.dwg' } },
  ]);
  assert.equal(answer.path, '/work/drawings/plan.dwg');

  // Host refusals keep the host's exact words: missing, unreadable, too large,
  // unsupported format, corrupt drawing and no-filesystem alike.
  for (const message of [
    'designcenter.path_missing: /work/nope.dwg: no such file',
    'designcenter.unreadable: /work/denied.dwg: permission denied',
    'designcenter.too_large: /work/big.dwg is 99 bytes; the limit is 16 bytes',
    'designcenter.unsupported_format: /work/notes.txt is not a .dxf or .dwg drawing path',
    'designcenter.invalid_drawing: /work/broken.dxf: drawing read failed',
    'unsupported-runtime: designCenterContent (this host has no filesystem)',
  ]) {
    const failing = async () => { throw new Error(message); };
    await assert.rejects(
      () => readDesignCenterContent(failing, '/work/drawings/plan.dwg'),
      error => String(error) === message,
      message,
    );
  }
  const oldHost = async () => {
    throw new Error('unknown command: cad_designcenter_content');
  };
  await assert.rejects(
    () => readDesignCenterContent(oldHost, '/work/drawings/plan.dwg'),
    /unknown command: cad_designcenter_content/,
  );
  const malformed = async () => ({ ...CONTENT_ANSWER, readOnly: false });
  await assert.rejects(
    () => readDesignCenterContent(malformed, '/work/drawings/plan.dwg'),
    /designcenter\.invalid_answer/,
  );
});

test('content display helpers keep only real values', () => {
  assert.equal(designCenterHexColor([255, 0, 16]), '#ff0010');
  assert.equal(designCenterHexColor([0, 0, 0]), '#000000');
  assert.equal(designCenterFlagText(true, 'Yes', 'No', '—'), 'Yes');
  assert.equal(designCenterFlagText(false, 'Yes', 'No', '—'), 'No');
  assert.equal(designCenterFlagText(null, 'Yes', 'No', '—'), '—');
});

test('the panel inspects a selected file read-only and keeps pending features disabled', async () => {
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const definitions = await readModule('components/DesignCenterDefinitionSections.tsx');
  const css = await readModule('components/design-center.css');
  assert.ok(panel.includes('readDesignCenterContent(invoke, trimmed)'));
  assert.ok(panel.includes('selectFile(entry.name)'));
  assert.ok(panel.includes('inspectSelected'));
  assert.ok(panel.includes('selectedPath'));
  assert.ok(panel.includes('joinDesignCenterPath(current.path, name)'));
  assert.ok(panel.includes('design_center.content.inspect'));
  assert.ok(panel.includes('design_center.content.loading'));
  assert.ok(panel.includes('design_center.content.error.host_refusal'));
  assert.ok(panel.includes('<pre className="design-center__reason">{contentError}</pre>'));
  assert.ok(panel.includes('design_center.content.truncated'));
  assert.ok(panel.includes('design_center.content.empty'));
  assert.ok(panel.includes('design_center.content.empty.blocks'));
  assert.ok(definitions.includes('design_center.content.empty.layers'));
  assert.ok(panel.includes('design_center.content.blocks'));
  assert.ok(definitions.includes('design_center.content.layers'));
  assert.ok(definitions.includes('design_center.content.linetypes'));
  assert.ok(definitions.includes('design_center.content.text_styles'));
  assert.ok(definitions.includes('design_center.content.dim_styles'));
  assert.ok(panel.includes('designCenterInsertCommand(content.path, block.name)'));
  assert.ok(panel.includes('data-testid="design-center-insert"'));
  assert.ok(panel.includes('disabled={!canInsert}'));
  assert.ok(panel.includes('shell.canCommand(insertLine)'));
  assert.ok(panel.includes('design_center.insert.select_block'));
  assert.ok(panel.includes('design_center.insert.unavailable'));
  assert.ok(panel.includes('design_center.insert.action'));
  assert.ok(panel.includes('data-testid="design-center-insert-error"'));
  assert.ok(panel.includes('design_center.content.column.action'));
  assert.ok(panel.includes('data-testid="design-center-content"'));
  assert.ok(panel.includes('design_center.content.format'));
  assert.ok(panel.includes("title={t('design_center.content.hint')}"));
  assert.equal(panel.includes('<p className="design-center__note">{t(\'design_center.content.hint\')}</p>'), false);
  assert.equal(panel.includes('cad_command'), false, 'the content read never reaches the router');
  assert.equal(panel.includes('BLOCKICON'), false);
  assert.equal(panel.includes('BEDIT'), false);
  assert.equal(panel.includes('cad_insert'), false);
  assert.equal(panel.includes('<img'), false, 'no fabricated thumbnail image');
  // Pending actions/tab stay disabled; Insert and Redefine are wired for blocks.
  assert.ok(panel.includes('DESIGN_CENTER_PENDING_ACTIONS'));
  assert.ok(panel.includes('data-pending="true"'));
  assert.ok(panel.includes('design_center.open_drawings_pending'));
  assert.equal(CJK.test(panel), false, 'no hardcoded CJK in the component');
  assert.equal(panel.includes('AutoCAD'), false, 'no vendor copy in the component');
  assert.equal(panel.includes('2024'), false, 'no year copy in the component');
  assert.ok(css.includes('.design-center__content'));
  assert.ok(css.includes('.design-center__entry--file.is-selected'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
  assert.equal(css.includes('AutoCAD'), false, 'no vendor copy in the stylesheet');
  assert.equal(css.includes('2024'), false, 'no year copy in the stylesheet');
});

test('the content catalog keys exist in both languages with matching placeholders and no product copy', () => {
  const keys = [
    'design_center.content.inspect',
    'design_center.content.title',
    'design_center.content.hint',
    'design_center.content.selected',
    'design_center.content.loading',
    'design_center.content.error.host_refusal',
    'design_center.content.format',
    'design_center.content.truncated',
    'design_center.content.empty',
    'design_center.content.blocks',
    'design_center.content.layers',
    'design_center.content.linetypes',
    'design_center.content.text_styles',
    'design_center.content.dim_styles',
    'design_center.content.empty.blocks',
    'design_center.content.empty.layers',
    'design_center.content.empty.linetypes',
    'design_center.content.empty.text_styles',
    'design_center.content.empty.dim_styles',
    'design_center.content.column.name',
    'design_center.content.column.members',
    'design_center.content.column.action',
    'design_center.content.column.visible',
    'design_center.content.column.locked',
    'design_center.content.column.color',
    'design_center.content.column.linetype',
    'design_center.content.column.pattern',
    'design_center.content.column.complex',
    'design_center.content.column.fonts',
    'design_center.content.column.height',
    'design_center.content.column.annotative',
    'design_center.content.column.text_height',
    'design_center.content.column.arrow_size',
    'design_center.content.column.scale',
    'design_center.content.column.text_style',
    'design_center.content.yes',
    'design_center.content.no',
    'design_center.content.continuous',
    'design_center.insert.action',
    'design_center.insert.definition_action',
    'design_center.insert.disabled',
    'design_center.insert.failed',
    'design_center.insert.failed_definition',
    'design_center.insert.inserting',
    'design_center.insert.inserting_definition',
    'design_center.insert.invalid_definition_name',
    'design_center.insert.invalid_name',
    'design_center.insert.none',
    'design_center.insert.select_block',
    'design_center.insert.select_item',
    'design_center.insert.unavailable',
    'design_center.insert.unsupported_category',
  ];
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    for (const [locale, text] of [['zh-CN', zh[key]], ['en', en[key]]]) {
      assert.equal(/AutoCAD/i.test(text), false, `${locale} ${key} must not name the reference product`);
      assert.equal(/2024/.test(text), false, `${locale} ${key} must not name a release year`);
    }
  }
});

test('the block Insert action is wired for blocks only and keeps pending actions disabled', async () => {
  const model = await readModule('tools/design-center.ts');
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const text = await readModule('commands/command-text.ts');
  assert.deepEqual(
    DESIGN_CENTER_PENDING_ACTIONS.map(action => action.id),
    ['search', 'favorites'],
    'Insert and Redefine are wired; Search/Favorites stay disabled',
  );
  assert.equal(DESIGN_CENTER_PENDING_ACTIONS.length, 2);
  assert.equal(
    designCenterInsertCommand('/work/My Drawings/plan.dwg', 'TITLE BLOCK'),
    'ADCINSERT "/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK"',
  );
  assert.equal(designCenterInsertCommand('/work/plan.dwg', 'BAD"NAME'), null);
  assert.equal(designCenterInsertCommand('/work/plan.dwg', 'bad\nname'), null);
  assert.equal(designCenterInsertCommand('', 'TITLE'), null);
  assert.equal(designCenterInsertCommand('/work/plan.dwg', ''), null);
  assert.ok(ARGUMENT_COMMANDS.ADCINSERT.parse('"/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK"'));
  assert.ok(ARGUMENT_COMMANDS.ADCINSERT.parse('/work/plan.dwg layer WALLS'));
  assert.equal(ARGUMENT_COMMANDS.ADCINSERT.parse('/work/plan.dwg BLOCK'), false);
  assert.equal(ARGUMENT_COMMANDS.ADCINSERT.parse('/work/plan.dwg BLOCK TITLE EXTRA'), false);
  assert.equal(ARGUMENT_COMMANDS.ADCINSERT.parse('/work/plan.dwg BLOCK ""'), false);
  assert.ok(text.includes('ADCINSERT: () => true'), 'path/name keep their typed case');
  assert.ok(model.includes('ADCINSERT "${cleanPath}" BLOCK "${cleanName}"'));
  assert.ok(panel.includes('DESIGN_CENTER_PENDING_ACTIONS.map'));
  assert.ok(panel.includes('shell.submitCommand(line)'));
  assert.equal(panel.includes('BEDIT'), false);
  assert.equal(panel.includes('BLOCKICON'), false);
  assert.equal(panel.includes('cad_insert'), false);
  assert.equal(CJK.test(panel), false);
});
