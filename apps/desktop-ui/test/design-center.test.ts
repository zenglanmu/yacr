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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

const ANSWER = {
  readOnly: true,
  path: '/work/drawings',
  parent: '/work',
  entries: [
    { name: 'blocks', isDirectory: true, size: null },
    { name: 'plan.dwg', isDirectory: false, size: 2048 },
    { name: 'link', isDirectory: false, size: null },
  ],
  truncated: false,
};

test('ADCENTER/ADCCLOSE/ADCNAVIGATE are chrome-local, never document-scoped refusals', () => {
  setCommandCatalog(HOST_NAMES);
  for (const id of [ADCENTER_COMMAND, ADCCLOSE_COMMAND, ADCNAVIGATE_COMMAND]) {
    assert.equal(LOCAL_CHROME_COMMANDS.includes(id), true, `${id} is chrome-local`);
    assert.equal(isLocalChromeCommand(id), true, `${id} is case-insensitive`);
    assert.equal(isSupportedCommand(id), true, `${id} is supported`);
    assert.equal(DOCUMENT_SCOPED_COMMANDS.includes(id), false, `${id} is not document-scoped`);
    assert.equal(admitCommandText(id, { status: null }).kind, 'admitted', id);
    assert.equal(
      admitCommandText(id, { status: { documentLabel: null, loading: false } }).kind,
      'admitted',
      id,
    );
    // No host vocabulary required: the chrome answers these words itself.
    setCommandCatalog([]);
    assert.equal(admitCommandText(id, { status: null }).kind, 'admitted', `${id} needs no catalog`);
    setCommandCatalog(HOST_NAMES);
    assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === id), false, `${id} is not a refusal`);
    const rows = COMMAND_CATALOG.filter(row => row.id === id);
    assert.equal(rows.length, 1, `${id} is catalogued exactly once`);
    assert.equal(rows[0].labelKey, `draw.kind.${id.toLowerCase()}`, id);
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[rows[0].labelKey], 'string', `${locale} ${id}`);
      assert.equal(typeof catalog[`${rows[0].labelKey}.hint`], 'string', `${locale} ${id}`);
    }
  }
  // BLOCKICON stays a document-scoped refusal whose user-facing hint says the
  // feature is unavailable; ADCSTATE is not modelled and never faked.
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('BLOCKICON'), true);
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'BLOCKICON'), true);
  assert.equal(zh['draw.kind.blockicon.hint'], '此功能在当前版本中不可用。');
  assert.equal(en['draw.kind.blockicon.hint'], 'This feature is not available in this version.');
  assert.equal(CHROME_COMMAND_NAMES.includes('ADCSTATE'), false);
  assert.equal(LOCAL_CHROME_COMMANDS.includes('ADCSTATE'), false);
  assert.equal(COMMAND_CATALOG.some(row => row.id === 'ADCSTATE'), false);
  assert.equal(localSelectorFor('ADCSTATE', 'desktop'), null);
  // The three new rows are appended at the end of the chrome selector table.
  assert.deepEqual([...CHROME_COMMAND_NAMES].slice(-3), ['ADCENTER', 'ADCCLOSE', 'ADCNAVIGATE']);
  assert.equal(CHROME_COMMANDS.length, CHROME_COMMAND_NAMES.length);
});

test('the predicates match only their words and ADCNAVIGATE keeps the path case', () => {
  assert.equal(isDesignCenterCommand('ADCENTER'), true);
  assert.equal(isDesignCenterCommand('  adcenter '), true);
  assert.equal(isDesignCenterCommand('ADCENTER 1'), false);
  assert.equal(isDesignCenterCloseCommand('adcclose'), true);
  assert.equal(isDesignCenterCloseCommand('ADCCLOSED'), false);
  assert.equal(isDesignCenterNavigateCommand('ADCNAVIGATE'), true);
  assert.equal(isDesignCenterNavigateCommand('adcnavigate /work/drawings'), true);
  assert.equal(isDesignCenterNavigateCommand('ADCNAVIGATE2 /x'), false);

  assert.equal(designCenterNavigatePath('ADCNAVIGATE'), '');
  assert.equal(designCenterNavigatePath('adcnavigate /work/My Drawings'), '/work/My Drawings');
  assert.equal(designCenterNavigatePath('ADCNAVIGATE "C:\\My Drawings"'), 'C:\\My Drawings');
  assert.equal(designCenterNavigatePath('TPNAVIGATE Blocks'), null);
  assert.equal(designCenterNavigatePath(''), null);

  assert.deepEqual(localSelectorFor('ADCENTER', 'desktop'), { kind: 'designCenter' });
  assert.deepEqual(localSelectorFor('adcenter', 'mobile'), { kind: 'designCenter' });
  assert.deepEqual(localSelectorFor('ADCCLOSE', 'desktop'), { kind: 'designCenterClose' });
  assert.deepEqual(localSelectorFor('adcclose', 'mobile'), { kind: 'designCenterClose' });
  assert.deepEqual(localSelectorFor('ADCNAVIGATE', 'desktop'), {
    kind: 'designCenterNavigate',
    path: '',
  });
  assert.deepEqual(localSelectorFor('ADCNAVIGATE /work/Drawings', 'desktop'), {
    kind: 'designCenterNavigate',
    path: '/work/Drawings',
  });
  assert.deepEqual(localSelectorFor('adcnavigate "C:\\My Drawings"', 'mobile'), {
    kind: 'designCenterNavigate',
    path: 'C:\\My Drawings',
  });
  assert.equal(localSelectorFor('ADCNAVIGATED /x', 'desktop'), null);
});

test('parseDesignCenterFolderAnswer accepts only a read-only, well-formed answer', () => {
  const parsed = parseDesignCenterFolderAnswer(ANSWER);
  assert.ok(parsed !== null);
  assert.equal(parsed.readOnly, true);
  assert.equal(parsed.path, '/work/drawings');
  assert.equal(parsed.parent, '/work');
  assert.equal(parsed.truncated, false);
  assert.deepEqual(parsed.entries.map(entry => ({ ...entry })), ANSWER.entries);
  assert.equal(Object.isFrozen(parsed), true);
  assert.equal(Object.isFrozen(parsed.entries), true);

  // A missing size is accepted as "unavailable", an absent parent as a root.
  const sparse = parseDesignCenterFolderAnswer({
    readOnly: true,
    path: '/',
    entries: [{ name: 'a.txt', isDirectory: false }],
    truncated: true,
  });
  assert.ok(sparse !== null);
  assert.equal(sparse.parent, null);
  assert.equal(sparse.entries[0].size, null);
  assert.equal(sparse.truncated, true);

  // Every malformed or non-read-only shape is refused as a whole.
  const bad = [
    null,
    undefined,
    'text',
    { ...ANSWER, readOnly: false },
    { ...ANSWER, path: '' },
    { ...ANSWER, parent: 7 },
    { ...ANSWER, truncated: 'no' },
    { ...ANSWER, entries: 'nope' },
    { ...ANSWER, entries: [{ name: '', isDirectory: true, size: null }] },
    { ...ANSWER, entries: [{ name: 'x', isDirectory: 'yes', size: null }] },
    { ...ANSWER, entries: [{ name: 'x', isDirectory: false, size: -1 }] },
    { ...ANSWER, entries: [{ name: 'x', isDirectory: false, size: 1.5 }] },
  ];
  for (const value of bad) {
    assert.equal(parseDesignCenterFolderAnswer(value), null);
  }
});

test('readDesignCenterFolder calls the host read and surfaces host refusals verbatim', async () => {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return ANSWER;
  };
  const answer = await readDesignCenterFolder(invoke, '/work/drawings');
  assert.equal(DESIGN_CENTER_FOLDER_COMMAND, 'cad_designcenter_folder');
  assert.equal(DESIGN_CENTER_FOLDER_KIND, 'designCenterFolder');
  assert.deepEqual(calls, [
    { command: 'cad_designcenter_folder', args: { path: '/work/drawings' } },
  ]);
  assert.equal(answer.path, '/work/drawings');

  // A host refusal keeps the host's exact words (missing, not a folder,
  // permission, no-filesystem and old-host unknown-command alike).
  const failing = async () => {
    throw new Error('designcenter.path_missing: /work/nope: no such folder: /work/nope');
  };
  await assert.rejects(
    () => readDesignCenterFolder(failing, '/work/nope'),
    /^designcenter\.path_missing: \/work\/nope: no such folder: \/work\/nope$/,
  );
  const oldHost = async () => {
    throw new Error('unknown command: cad_designcenter_folder');
  };
  await assert.rejects(
    () => readDesignCenterFolder(oldHost, '/work/drawings'),
    /unknown command: cad_designcenter_folder/,
  );
  // A malformed answer (not declaring readOnly) is refused, never shown.
  const malformed = async () => ({ ...ANSWER, readOnly: false });
  await assert.rejects(
    () => readDesignCenterFolder(malformed, '/work/drawings'),
    /designcenter\.invalid_answer/,
  );
});

test('sorting, path joining and display helpers keep only real values', () => {
  const sorted = sortDesignCenterEntries([
    { name: 'zeta.txt', isDirectory: false, size: 1 },
    { name: 'Beta', isDirectory: true, size: null },
    { name: 'alpha', isDirectory: true, size: null },
    { name: 'Alpha.txt', isDirectory: false, size: 2 },
  ]);
  assert.deepEqual(
    sorted.map(entry => entry.name),
    ['alpha', 'Beta', 'Alpha.txt', 'zeta.txt'],
  );
  // The input array is not mutated.
  assert.equal(sorted.length, 4);

  assert.equal(joinDesignCenterPath('/work', 'blocks'), '/work/blocks');
  assert.equal(joinDesignCenterPath('/work/', 'blocks'), '/work/blocks');
  assert.equal(joinDesignCenterPath('C:\\work', 'blocks'), 'C:\\work\\blocks');
  assert.equal(joinDesignCenterPath('C:\\', 'blocks'), 'C:\\blocks');
  assert.equal(designCenterEntryKindKey(true), 'design_center.kind.folder');
  assert.equal(designCenterEntryKindKey(false), 'design_center.kind.file');
  assert.equal(designCenterEntrySizeText(2048, '—'), '2048');
  assert.equal(designCenterEntrySizeText(null, '—'), '—');

  assert.deepEqual(
    DESIGN_CENTER_TABS.map(item => [item.id, item.pending]),
    [['folders', false], ['history', false], ['openDrawings', true]],
  );
  assert.deepEqual(
    DESIGN_CENTER_PENDING_ACTIONS.map(item => item.id),
    ['search', 'favorites'],
  );
});

test('History is session-only, newest-first, deduped and capped at 20', () => {
  resetDesignCenterHistory();
  assert.deepEqual([...designCenterHistorySnapshot()], []);
  let notifications = 0;
  const unsubscribe = subscribeDesignCenterHistory(() => { notifications += 1; });
  recordDesignCenterLocation('/work/a');
  recordDesignCenterLocation(' /work/b ');
  recordDesignCenterLocation('/work/a');
  recordDesignCenterLocation('   ');
  assert.deepEqual([...designCenterHistorySnapshot()], ['/work/a', '/work/b']);
  assert.equal(notifications, 3, 'blank paths do not notify');

  resetDesignCenterHistory();
  for (let index = 0; index < 25; index += 1) {
    recordDesignCenterLocation(`/work/folder-${index}`);
  }
  const history = designCenterHistorySnapshot();
  assert.equal(history.length, DESIGN_CENTER_HISTORY_LIMIT);
  assert.equal(DESIGN_CENTER_HISTORY_LIMIT, 20);
  assert.equal(history[0], '/work/folder-24');
  assert.equal(history[19], '/work/folder-5');
  assert.equal(history.includes('/work/folder-4'), false);
  unsubscribe();
  resetDesignCenterHistory();
  assert.deepEqual([...designCenterHistorySnapshot()], []);
});

test('the DesignCenter surface opens, re-focuses and closes idempotently', () => {
  resetChromeSurfaces();
  openDesignCenter('/work/drawings');
  assert.equal(chromeSurfaceSnapshot().designCenter, true);
  assert.equal(chromeSurfaceSnapshot().designCenterPath, '/work/drawings');
  assert.equal(chromeSurfaceSnapshot().designCenterFocus, 1);
  assert.equal(chromeSurfaceSnapshot().toolPalettes, false);
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);

  // Re-requesting while open bumps the focus revision and replaces the path.
  openDesignCenter('/work/other');
  assert.equal(chromeSurfaceSnapshot().designCenter, true);
  assert.equal(chromeSurfaceSnapshot().designCenterPath, '/work/other');
  assert.equal(chromeSurfaceSnapshot().designCenterFocus, 2);

  // A second float closes DesignCenter; a bare ADCENTER re-opens it on the
  // idle prompt (request path null) and closes the other float.
  openPlotStyleTable();
  assert.equal(chromeSurfaceSnapshot().designCenter, false);
  openDesignCenter();
  assert.equal(chromeSurfaceSnapshot().designCenter, true);
  assert.equal(chromeSurfaceSnapshot().designCenterPath, null);
  assert.equal(chromeSurfaceSnapshot().plotStyleTable, null);

  // Closing is idempotent: closing a closed float is still a success.
  closeDesignCenter();
  assert.equal(chromeSurfaceSnapshot().designCenter, false);
  assert.equal(chromeSurfaceSnapshot().designCenterPath, null);
  closeDesignCenter();
  assert.equal(chromeSurfaceSnapshot().designCenter, false);
  resetChromeSurfaces();
});

test('the panel reads the host folder, shows refusals verbatim and keeps pending actions disabled', async () => {
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const css = await readModule('components/design-center.css');
  const surfaces = await readModule('chrome/surfaces.ts');
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  const app = await readShellSource();

  assert.ok(surfaces.includes('readonly designCenter: boolean'));
  assert.ok(surfaces.includes('readonly designCenterFocus: number'));
  assert.ok(surfaces.includes('readonly designCenterPath: string | null'));
  assert.ok(surfaces.includes('export function openDesignCenter(path: string | null = null): void'));
  assert.ok(surfaces.includes('export function closeDesignCenter(): void'));
  assert.ok(chrome.includes('<DesignCenterPanel'));
  assert.ok(chrome.includes('focusRevision={state.designCenterFocus}'));
  assert.ok(chrome.includes('requestPath={state.designCenterPath}'));
  assert.ok(chrome.includes('onClose={closeDesignCenter}'));
  assert.ok(app.includes('openDesignCenter, closeDesignCenter'));
  assert.ok(app.includes('chromeSurfaces.designCenter'), 'the shell stands down from Escape for this float');

  // The selector dispatch: bare `ADCNAVIGATE` opens the float and reports the
  // missing-path sentence; a path opens the float with that exact request path.
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("if (isDesignCenterCommand(text)) return { kind: 'designCenter' };"));
  assert.ok(selectors.includes("if (isDesignCenterCloseCommand(text)) return { kind: 'designCenterClose' };"));
  assert.ok(selectors.includes("kind: 'designCenterNavigate', path: designCenterPath"));
  assert.ok(selectors.includes("openDesignCenter(null);\n          reportError(translate('design_center.refusal.no_path'));"));
  assert.ok(selectors.includes('openDesignCenter(result.path);'));
  assert.ok(selectors.includes("case 'designCenterClose': closeDesignCenter(); break;"));

  // One host seam: the component calls the shared reader with the injected
  // invoke and imports no other host module / router lane / file API.
  assert.ok(panel.includes("from '../host/invoke.ts'"));
  assert.equal((panel.match(/host\/invoke\.ts/g) ?? []).length, 1);
  assert.ok(panel.includes('readDesignCenterFolder(invoke, trimmed)'));
  assert.equal(panel.includes('cad_command'), false, 'the browser never reaches the router');
  assert.equal(panel.includes('queueCadCommand'), false);
  assert.ok(panel.includes('shell.submitCommand(line)'), 'Insert uses the one command funnel');
  assert.ok(panel.includes('design_center.insert.failed'), 'Insert shows the host refusal verbatim');
  assert.equal(panel.includes('@tauri-apps'), false);
  assert.equal(panel.includes('fetch('), false);
  assert.equal(panel.includes("from 'node:fs'"), false);

  // Non-modal float: shared focus/Escape hook, no scrim and no focus trap.
  assert.ok(panel.includes('useSurfacePanelFocus(onClose)'));
  assert.equal(panel.includes('focusTrap'), false);
  assert.equal(/className="[^"]*backdrop/.test(panel), false);
  assert.ok(panel.includes('role="dialog"'));

  // Real interactions: path submit, Up (host parent), Refresh, folder drill,
  // History list and a verbatim host refusal block.
  assert.ok(panel.includes('submitPath'));
  assert.ok(panel.includes('current.parent'));
  assert.ok(panel.includes('refresh()'));
  assert.ok(panel.includes('enterFolder(entry.name)'));
  assert.ok(panel.includes('joinDesignCenterPath(current.path, name)'));
  assert.ok(panel.includes('subscribeDesignCenterHistory'));
  assert.ok(panel.includes('design_center.error.host_refusal'));
  assert.ok(panel.includes('<pre className="design-center__reason">{hostError}</pre>'));
  assert.ok(panel.includes('design_center.empty.folder'));
  assert.ok(panel.includes('design_center.empty.prompt'));
  assert.ok(panel.includes('design_center.truncated'));
  assert.ok(panel.includes('design_center.history.empty'));
  assert.ok(panel.includes('design_center.history.session_only'));

  // Not modelled: disabled pending actions, the disabled Open Drawings tab and
  // the visible pending note; no fabricated content index or copy actions.
  assert.ok(panel.includes('DESIGN_CENTER_PENDING_ACTIONS'));
  assert.ok(panel.includes('design_center.open_drawings_pending'));
  assert.ok(panel.includes('design_center.pending.note'));
  assert.ok(panel.includes('data-pending="true"'));
  assert.equal(panel.includes('BLOCKICON'), false);
  assert.equal(panel.includes('BEDIT'), false);
  assert.equal(panel.includes('cad_insert'), false);
  assert.ok(css.includes('.design-center__grid'));
  assert.ok(css.includes('.design-center__history-list'));
  assert.ok(css.includes('.design-center__footer'));
  assert.equal(panel.includes('design-center__pending-note'), false, 'no development note in the footer');
  assert.equal(panel.includes('quick-view__subtitle'), false, 'no body subtitle');
  assert.equal(CJK.test(panel), false, 'no hardcoded CJK in the component');
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
  assert.equal(panel.includes('AutoCAD'), false, 'no vendor copy in the component');
  assert.equal(panel.includes('2024'), false, 'no year copy in the component');
  assert.equal(css.includes('AutoCAD'), false, 'no vendor copy in the stylesheet');
  assert.equal(css.includes('2024'), false, 'no year copy in the stylesheet');
});

test('the design-center catalog keys exist in both languages with matching placeholders and no product copy', async () => {
  const model = await readModule('tools/design-center.ts');
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const definitions = await readModule('components/DesignCenterDefinitionSections.tsx');
  const keys = new Set();
  for (const source of [model, panel, definitions]) {
    for (const match of source.matchAll(/'(design_center\.[a-z0-9_.]+)'/g)) keys.add(match[1]);
    for (const match of source.matchAll(/"design_center\.[a-z0-9_.]+"/g)) keys.add(match[0].slice(1, -1));
  }
  for (const key of [
    'draw.kind.adcenter', 'draw.kind.adcenter.hint',
    'draw.kind.adcclose', 'draw.kind.adcclose.hint',
    'draw.kind.adcnavigate', 'draw.kind.adcnavigate.hint',
  ]) {
    keys.add(key);
  }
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
    const devCopy = /not modelled|not modeled|this build|reference implementation|未建模|本构建|本版本/;
    assert.equal(devCopy.test(`${zh[key]} ${en[key]}`), false, `${key} stays user-facing`);
  }
  assert.ok(keys.has('design_center.title'));
  assert.ok(keys.has('design_center.error.host_refusal'));
  assert.ok(keys.has('design_center.pending.note'));
  assert.ok(en['design_center.pending.note'].length <= 60);
  // The ADC catalog hints are live selectors, not refusal hints.
  for (const key of ['draw.kind.adcenter.hint', 'draw.kind.adcclose.hint', 'draw.kind.adcnavigate.hint']) {
    assert.match(en[key], /Chrome-local selector/);
    assert.equal(/\.unsupported:/.test(en[key]), false);
  }
});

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
