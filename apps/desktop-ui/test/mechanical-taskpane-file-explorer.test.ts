// Mechanical Task Pane File Explorer content panel.
//
// `file_explorer` is a real content entry placed second, after Resources and
// before View Palette. The body reuses the shipped DesignCenter folder read
// (`cad_designcenter_folder` via `readDesignCenterFolder`) instead of adding a
// command, IPC channel, storage key or fabricated entry. These tests pin the
// entry position and store integration, the reused host read (executed with an
// injected invoke), real path input/folder navigation/Up/Refresh wiring,
// loading/unsupported/error/empty/ready states, real file-row opens through
// `cad_open_path` (exact payload, in-flight disable, verbatim refusal alert,
// folder navigation unchanged, no fake success), the mechanical-scoped
// stylesheet, bilingual labels and the line ceiling.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  MECHANICAL_TASKPANE_SIMPLIFIED_IDS,
  MECHANICAL_TASKPANE_SIMPLIFIED_PENDING,
  runTaskPaneEntry,
  taskPaneClick,
  taskPaneContentInMode,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
} from '../src/domains/mechanical/taskpane.ts';
import {
  joinDesignCenterPath,
  readDesignCenterFolder,
  sortDesignCenterEntries,
} from '../src/tools/design-center.ts';
import {
  resetTaskPaneUiState,
  setOpenContent,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetTaskPaneTabsState,
  setTaskPaneDefault,
  setTaskPaneTabVisible,
  taskPaneDefaultContent,
  taskPaneTabOrderSnapshot,
  taskPaneTabsSnapshot,
} from '../src/domains/mechanical/taskpane-tabs-store.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const MODEL = 'domains/mechanical/taskpane.ts';
const BODY = 'domains/mechanical/FileExplorerBody.tsx';
const COMPONENT = 'domains/mechanical/MechanicalTaskPane.tsx';
const DIALOG = 'domains/mechanical/TaskPaneTabsDialog.tsx';
const CSS = 'domains/mechanical/mechanical-taskpane-file-explorer.css';
const SCOPE = ':root[data-domain="mechanical"]';

const FULL_ENTRY_IDS = [
  'resources', 'file_explorer', 'view_palette', 'appearance', 'custom_properties',
  'properties', 'parameters', 'fileinfo', 'recent', 'options',
  'action_recorder', 'diagnostics',
];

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

beforeEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});
afterEach(() => {
  resetTaskPaneUiState();
  resetTaskPaneTabsState();
});

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/gm, '$1');
}

function scopedRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function readTestFile(name) {
  return readFile(new URL(name, import.meta.url), 'utf8');
}

test('file explorer is the second real entry, between resources and view palette', () => {
  assert.deepEqual(MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id), FULL_ENTRY_IDS);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.length, 12);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'content').length, 11);
  assert.equal(MECHANICAL_TASKPANE_ENTRIES.filter(entry => entry.kind === 'action').length, 1);
  const ids = MECHANICAL_TASKPANE_ENTRIES.map(entry => entry.id);
  assert.equal(ids.indexOf('file_explorer'), ids.indexOf('resources') + 1, 'file explorer follows resources');
  assert.equal(ids.indexOf('view_palette'), ids.indexOf('file_explorer') + 1, 'view palette follows file explorer');
  const entry = taskPaneEntry('file_explorer');
  assert.equal(entry.kind, 'content');
  assert.equal(entry.content, 'file_explorer');
  assert.equal(entry.labelKey, 'mechanical.taskpane.file_explorer');
  assert.equal(entry.icon, 'open');
  for (const candidate of MECHANICAL_TASKPANE_ENTRIES) {
    assert.equal(typeof zh[candidate.labelKey], 'string', `zh-CN is missing ${candidate.labelKey}`);
    assert.equal(typeof en[candidate.labelKey], 'string', `en is missing ${candidate.labelKey}`);
  }
});

test('file explorer toggles the drawer, forwards no action and stays out of simplified mode', () => {
  assert.deepEqual(taskPaneClick(null, 'file_explorer'), { content: 'file_explorer', run: false });
  assert.deepEqual(taskPaneClick('file_explorer', 'file_explorer'), { content: null, run: false });
  assert.deepEqual(taskPaneClick('fileinfo', 'file_explorer'), { content: 'file_explorer', run: false });
  assert.deepEqual(taskPaneClick('file_explorer', 'recent'), { content: 'recent', run: false });
  assert.deepEqual(taskPaneClick('file_explorer', 'options'), { content: 'file_explorer', run: true });
  const actions = [];
  runTaskPaneEntry('file_explorer', { runAction: action => { actions.push(action); } });
  assert.deepEqual(actions, [], 'file explorer opens the drawer and forwards no shell action');

  assert.deepEqual([...MECHANICAL_TASKPANE_SIMPLIFIED_IDS], ['view_palette', 'appearance']);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_IDS.length, 2);
  assert.equal(MECHANICAL_TASKPANE_SIMPLIFIED_PENDING.length, 2);
  assert.equal(taskPaneEntryVisibleInSimplified('file_explorer'), false);
  assert.equal(taskPaneContentInMode('file_explorer', true), null);
  assert.equal(taskPaneContentInMode('file_explorer', false), 'file_explorer');
});

test('file explorer participates in the real tab order, visibility and default stores', () => {
  assert.deepEqual([...taskPaneTabOrderSnapshot()], FULL_ENTRY_IDS);
  assert.equal(taskPaneTabOrderSnapshot().length, 12);
  assert.equal(taskPaneTabsSnapshot().hiddenIds.size, 0);
  assert.equal(taskPaneTabsSnapshot().orderIds.includes('file_explorer'), true);

  assert.equal(setTaskPaneDefault('file_explorer'), true);
  assert.equal(taskPaneDefaultContent(), 'file_explorer');

  setOpenContent('file_explorer');
  assert.equal(taskPaneUiSnapshot().openContent, 'file_explorer');
  assert.equal(setTaskPaneTabVisible('file_explorer', false), true);
  assert.equal(taskPaneUiSnapshot().openContent, null, 'hiding the open file explorer closes the drawer');
  assert.equal(taskPaneDefaultContent(), null, 'hiding the default file explorer clears the default');
  assert.equal(setTaskPaneTabVisible('file_explorer', true), true);
  assert.equal(taskPaneTabOrderSnapshot().includes('file_explorer'), true);
});

test('the body reuses the shipped folder host read and session history', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes("import { invoke } from '../../host/invoke.ts';"), 'the body uses the one host invoke module');
  assert.ok(body.includes("from '../../tools/design-center.ts'"), 'the body imports the shipped DesignCenter helpers');
  assert.ok(body.includes('readDesignCenterFolder(invoke, trimmed)'), 'the host read receives the trimmed path');
  assert.ok(body.includes('designCenterHistorySnapshot()[0]'), 'the initial path is the first real history location');
  assert.ok(body.includes('recordDesignCenterLocation(answer.path)'), 'a successful read reuses the session history recorder');
  assert.ok(body.includes('joinDesignCenterPath(current.path, name)'), 'folder navigation reuses the real path join');
  assert.ok(body.includes('sortDesignCenterEntries(current.entries)'), 'entries use the shipped deterministic order');
  assert.ok(body.includes('designCenterEntryKindKey(entry.isDirectory)'), 'kind copy comes from the shipped helper');
  assert.ok(body.includes("designCenterEntrySizeText(entry.size, t('design_center.size.unavailable'))"));
  assert.ok(body.includes("import './mechanical-taskpane-file-explorer.css';"), 'the body carries its own scoped stylesheet');

  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    return ANSWER;
  };
  const answer = await readDesignCenterFolder(invoke, '/work/drawings');
  assert.deepEqual(calls, [
    { command: 'cad_designcenter_folder', args: { path: '/work/drawings' } },
  ]);
  assert.equal(answer.readOnly, true);
  assert.equal(answer.path, '/work/drawings');
  assert.equal(answer.parent, '/work');
  assert.deepEqual(answer.entries.map(entry => entry.name), ['blocks', 'plan.dwg', 'link']);
  assert.equal(answer.truncated, false);

  const refusing = async () => {
    throw new Error('designcenter.path_missing: /work/nope: no such folder');
  };
  await assert.rejects(
    () => readDesignCenterFolder(refusing, '/work/nope'),
    /^designcenter\.path_missing: \/work\/nope: no such folder$/,
  );
  const unsupported = async () => {
    throw new Error('unsupported-runtime: designCenterFolder');
  };
  await assert.rejects(
    () => readDesignCenterFolder(unsupported, '/work'),
    /^unsupported-runtime: designCenterFolder$/,
  );
});

test('the body renders loading, unsupported, error, empty, idle and ready states', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes("t('mechanical.taskpane.file_explorer_prompt')"), 'idle asks for a path');
  assert.ok(body.includes("phase === 'idle'"), 'idle is an explicit phase');
  assert.ok(body.includes("t('design_center.loading')"), 'loading reuses the DesignCenter copy');
  assert.ok(body.includes("role=\"status\"") && body.includes('aria-busy="true"'), 'loading is announced');
  assert.ok(body.includes('shell.loading'), 'the host loading state disables file opens');
  assert.ok(body.includes('openingPath !== null'), 'an open request in flight disables file opens');
  assert.ok(body.includes('role="alert">{openError}</p>'), 'an open refusal is shown in the panel');
  assert.ok(body.includes("'design_center.error.host_refusal'"), 'host errors reuse the DesignCenter heading');
  assert.ok(body.includes("'options.pending.unavailable'"), 'unsupported uses the shared unavailable copy');
  assert.ok(body.includes("hostError.startsWith('unsupported-runtime:')"), 'the real unsupported reason is detected');
  assert.ok(body.includes('<pre className="sw-taskpane__file-explorer-reason">{hostError}</pre>'), 'the host reason stays verbatim');
  assert.ok(body.includes("t('design_center.empty.folder')"), 'an empty folder is explicit');
  assert.ok(body.includes("t('design_center.count', { count: entries.length })"), 'the real count is shown');
  assert.ok(body.includes("t('design_center.truncated')"), 'host truncation is disclosed');
  assert.ok(body.includes('setPhase(\'loading\')') && body.includes('setPhase(\'ready\')') && body.includes('setPhase(\'error\')'));
  assert.ok(body.includes('function reasonText(error: unknown): string'));
  assert.ok(body.includes('error instanceof Error ? error.message : String(error ?? \'\')'));
});

test('the path input loads on submit or Enter, trims and refuses an empty path locally', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes('<form'), 'the input and buttons are a real form');
  assert.ok(body.includes('event.preventDefault();'), 'submit stays local');
  assert.ok(body.includes('submitPath();'), 'the form submits the current path');
  assert.ok(body.includes('const trimmed = rawPath.trim();'), 'paths are trimmed before the host read');
  assert.ok(body.includes("if (trimmed.length === 0)"), 'an empty path is checked locally');
  assert.ok(
    body.indexOf("t('design_center.path_required')") < body.indexOf('readDesignCenterFolder(invoke, trimmed)'),
    'an empty path returns before the host read',
  );
  assert.ok(body.includes('setInputError(null);'), 'editing clears the local input error');
  assert.ok(body.includes('type="submit"'), 'the load button submits the form');
  assert.ok(body.includes("t('design_center.go')"), 'the load button reuses the DesignCenter label');
  assert.ok(body.includes('disabled={loading}'), 'the load button is disabled while a read is running');
  assert.ok(body.includes('setPathInput(answer.path)'), 'the host-resolved path replaces the input');
  assert.ok(body.includes('if (initialPath !== \'\') void load(initialPath);'), 'a real history path loads on mount');
  assert.equal(body.includes('homedir'), false, 'no OS home directory is guessed');
  assert.equal(body.includes('HOME'), false, 'no environment home path is guessed');
});

test('folder rows navigate through the real answer and Up/Refresh use host fields only', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes('function enterFolder(name: string): void'));
  assert.ok(body.includes('const next = joinDesignCenterPath(current.path, name);'));
  assert.ok(body.includes('onClick={() => enterFolder(entry.name)}'), 'a folder row is a real navigation button');
  assert.ok(body.includes('function goUp(): void'));
  assert.ok(body.includes('if (current === null || current.parent === null) return;'), 'a root or unknown parent is refused');
  assert.ok(body.includes('const parent = current.parent;'), 'Up uses the host parent field, never a fabricated one');
  assert.ok(body.includes('disabled={loading || current === null || current.parent === null}'), 'Up disables at the root');
  assert.ok(body.includes('function refresh(): void'));
  assert.ok(body.includes('void load(current.path);'), 'Refresh re-reads the host-resolved path');
  assert.ok(body.includes('disabled={loading || current === null}'), 'Refresh needs a loaded folder');
  assert.equal(body.includes("current.path.split"), false, 'the body never splits a path to derive a parent');
  assert.equal(body.includes("current.path.slice"), false, 'the body never slices a path to derive a parent');
  assert.equal(body.includes("'..'"), false, 'the body never fabricates a parent segment');
});

test('file rows open their explicit path through cad_open_path and folders still navigate', async () => {
  const body = await readModule(BODY);
  assert.ok(body.includes('entry.isDirectory ? ('), 'folders and files take different render branches');
  const folderAt = body.indexOf('entry.isDirectory ? (');
  const fileAt = body.indexOf(') : (', folderAt);
  const itemEnd = body.indexOf('</li>', fileAt);
  assert.ok(folderAt > 0 && fileAt > folderAt && itemEnd > fileAt, 'both row branches are present');
  const folderBranch = body.slice(folderAt, fileAt);
  const fileBranch = body.slice(fileAt, itemEnd);
  assert.ok(folderBranch.includes('<button'), 'folder rows are buttons');
  assert.ok(folderBranch.includes('onClick={() => enterFolder(entry.name)}'), 'folder rows keep their navigation');
  assert.ok(fileBranch.includes('<button'), 'file rows are real open buttons');
  assert.ok(fileBranch.includes('sw-taskpane__file-explorer-row--file'));
  assert.ok(fileBranch.includes('data-kind="file"'));
  assert.equal(fileBranch.includes('<div'), false, 'file rows are no longer static display rows');
  assert.equal(fileBranch.includes('<a'), false, 'file rows link nowhere');
  assert.ok(fileBranch.includes('onClick={() => { void openFile(entry.name); }}'), 'a file row starts a real open');
  assert.ok(fileBranch.includes('disabled={openDisabled}'), 'file rows disable while a read or open is in flight');
  assert.ok(
    fileBranch.includes("t('start.recent_open', { name: entry.name })"),
    'the file row label reuses the shipped open copy',
  );
  assert.ok(body.includes("t('design_center.enter_folder')"), 'the folder row title reuses the shipped copy');
  assert.ok(body.includes('designCenterEntryKindKey(entry.isDirectory)'), 'kind copy comes from the shipped helper');

  // The explicit path is the joined folder + entry name and the exact IPC payload.
  assert.ok(body.includes('async function openFile(name: string): Promise<void>'));
  assert.ok(body.includes('const path = joinDesignCenterPath(current.path, name);'));
  assert.ok(body.includes("await invoke('cad_open_path', { path });"), 'the open sends exactly the joined path');
  assert.ok(body.includes('setOpeningPath(path);') && body.includes('setOpeningPath(null);'));
  assert.ok(body.includes('setOpenError(reasonText(reason));'), 'the host refusal is kept verbatim');
  assert.ok(body.includes('sw-taskpane__file-explorer-open-error'), 'the refusal has its own in-panel style');
  assert.ok(
    body.includes('role="alert">{openError}</p>'),
    'the host refusal is an alert in the panel, not a translated success',
  );
  assert.ok(body.includes('shell.loading'), 'the host loading state disables file opens');
  assert.ok(body.includes('openingPath !== null'), 'a request in flight disables file opens');
  assert.ok(body.includes("setOpenError('')"), 'starting or succeeding clears the previous refusal');

  // No fake success: an admitted open never changes the folder phase or invents
  // a document — the outcome still arrives through the host's `cad_status`.
  const openFnAt = body.indexOf('async function openFile');
  const openFn = body.slice(openFnAt, body.indexOf('const entries =', openFnAt));
  assert.equal(openFn.includes('setPhase('), false, 'the open never fakes a folder/document transition');
  assert.equal(openFn.includes('setCurrent('), false, 'the open never fabricates a listing');
  assert.equal(openFn.includes('setHostError('), false, 'an open refusal is its own alert, not a folder error');
  assert.equal(openFn.includes('recordDesignCenterLocation('), false, 'an open adds no history row');
});

test('the body adds no command, IPC call, storage access or fabricated data beyond cad_open_path', async () => {
  const body = await readModule(BODY);
  const source = stripComments(body);
  for (const banned of [
    "'cad_command'",
    '"cad_command"',
    '@tauri-apps',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    'XMLHttpRequest',
    'window.',
    'document.',
    'queueCadCommand',
    'runCommand',
    'submitCommand',
    'runAction(',
    'design_center_folder',
    'designCenterFolder"',
    'fake',
    'mock',
    'fixture',
  ]) {
    assert.equal(source.includes(banned), false, `the body must not add ${banned}`);
  }
  // The only IPC call is the one explicit-path open with the exact payload.
  assert.equal(source.split('invoke(').length - 1, 1, 'the body makes exactly one IPC call');
  assert.ok(source.includes("await invoke('cad_open_path', { path });"));
  assert.equal(/cad_(?!open_path\b)/.test(source), false, 'no other CAD/IPC command name is added');
  const shellUses = source.match(/shell\.[A-Za-z_]+/g) ?? [];
  assert.deepEqual([...new Set(shellUses)], ['shell.loading'], 'the body reads only the host loading flag');
  assert.doesNotMatch(body, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the body carries no raw copy');
  const model = await readModule(MODEL);
  assert.equal(model.includes('cad_'), false, 'the model adds no IPC name');
  assert.equal(model.includes('invoke('), false, 'the model adds no IPC call');
  assert.equal(model.includes('localStorage'), false, 'the model adds no storage');
  const component = await readModule(COMPONENT);
  for (const banned of ["'cad_command'", 'invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'fetch(']) {
    assert.equal(component.includes(banned), false, `the pane must not add ${banned}`);
  }
});

test('the Task Pane opens FileExplorerBody under the file_explorer content id', async () => {
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import { FileExplorerBody } from './FileExplorerBody.tsx';"));
  assert.match(
    component,
    /openContent === 'diagnostics' \? \(\s*<DiagnosticsPalette \/>\s*\)\s*: openContent === 'file_explorer' \? \(\s*<FileExplorerBody \/>\s*\)\s*: \(/,
    'the file explorer content opens the body in the existing drawer fallback chain',
  );
  assert.ok(component.includes('<RecentFilesBody />'));
  assert.ok(component.includes('<ResourcesBody />'));
  assert.ok(component.includes('const outcome = taskPaneClick(openContent, entry.id);'));
  assert.ok(component.includes('const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)'));

  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('const orderedEntries = snapshot.orderIds.map(id => taskPaneEntry(id));'));
  assert.ok(dialog.includes('MECHANICAL_TASKPANE_ENTRIES.filter('));
});

test('both catalogs carry the entry label and prompt while reusing the DesignCenter keys', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.taskpane.file_explorer'], '文件资源管理器');
  assert.equal(en['mechanical.taskpane.file_explorer'], 'File Explorer');
  assert.equal(zh['mechanical.taskpane.file_explorer_prompt'], '输入本地文件夹路径并加载。');
  assert.equal(en['mechanical.taskpane.file_explorer_prompt'], 'Enter a local folder path and load it.');
  for (const key of [
    'design_center.path_label',
    'design_center.path_placeholder',
    'design_center.path_required',
    'design_center.go',
    'design_center.up',
    'design_center.refresh',
    'design_center.loading',
    'design_center.empty.folder',
    'design_center.count',
    'design_center.truncated',
    'design_center.kind.folder',
    'design_center.kind.file',
    'design_center.size.unavailable',
    'design_center.enter_folder',
    'design_center.error.host_refusal',
    'options.pending.unavailable',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
  }
});

test('the file explorer stylesheet is mechanical-scoped and styles real rows and states', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const parsed = scopedRules(css);
  assert.ok(parsed.length >= 12, `expected the full file explorer coverage, got ${parsed.length} rules`);
  for (const { selector } of parsed) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped file explorer selector: ${part.trim()}`);
      assert.ok(part.includes('.sw-taskpane__file-explorer'), `not a file explorer selector: ${part.trim()}`);
    }
  }
  for (const token of [
    'sw-taskpane__file-explorer-pathbar',
    'sw-taskpane__file-explorer-input',
    'sw-taskpane__file-explorer-button',
    'sw-taskpane__file-explorer-input-error',
    'sw-taskpane__file-explorer-open-error',
    'sw-taskpane__file-explorer-state',
    'sw-taskpane__file-explorer-state--loading',
    'sw-taskpane__file-explorer-state--error',
    'sw-taskpane__file-explorer-reason',
    'sw-taskpane__file-explorer-count',
    'sw-taskpane__file-explorer-note',
    'sw-taskpane__file-explorer-list',
    'sw-taskpane__file-explorer-item',
    'sw-taskpane__file-explorer-row',
    'sw-taskpane__file-explorer-row--folder',
    'sw-taskpane__file-explorer-row--file',
    'sw-taskpane__file-explorer-icon',
    'sw-taskpane__file-explorer-name',
    'sw-taskpane__file-explorer-kind',
    'sw-taskpane__file-explorer-size',
  ]) {
    assert.ok(clean.includes(token), `the stylesheet covers ${token}`);
  }
  assert.ok(clean.includes(':focus-visible'), 'focus rings are styled');
  assert.ok(clean.includes('cursor: not-allowed;'), 'disabled buttons are styled');
  assert.ok(clean.includes('min-height: 44px;'), 'folder rows keep a 44px real target');
  assert.equal(clean.includes('@import'), false, 'the stylesheet is self-contained');
  assert.equal(clean.includes('url('), false, 'the stylesheet loads no external asset');
  assert.equal(clean.includes('@media'), false, 'the stylesheet adds no media query');
  assert.equal(clean.includes('position:'), false, 'the stylesheet adds no positioning');
  assert.equal(clean.includes('z-index'), false, 'the stylesheet adds no stacking level');
  assert.ok(!clean.includes('--ribbon-h'), 'shared ribbon geometry stays with the shell');
  assert.doesNotMatch(clean, /[\u3400-\u4dbf\u4e00-\u9fff]/, 'the stylesheet carries no raw copy');
});

test('the changed files stay within the code-file size gate', async () => {
  const files = [
    [MODEL, await readModule(MODEL)],
    [BODY, await readModule(BODY)],
    [COMPONENT, await readModule(COMPONENT)],
    [DIALOG, await readModule(DIALOG)],
    [CSS, await readModule(CSS)],
    ['test/mechanical-taskpane-file-explorer.test.ts', await readTestFile('mechanical-taskpane-file-explorer.test.ts')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});

test('folder navigation joins with the real path separator and root answers stay roots', () => {
  assert.equal(joinDesignCenterPath('/work/drawings', 'blocks'), '/work/drawings/blocks');
  assert.equal(joinDesignCenterPath('/', 'blocks'), '/blocks');
  assert.equal(joinDesignCenterPath('C:\\work', 'blocks'), 'C:\\work\\blocks');
  assert.equal(joinDesignCenterPath('C:\\work\\', 'blocks'), 'C:\\work\\blocks');
  const sorted = sortDesignCenterEntries(ANSWER.entries);
  assert.deepEqual(sorted.map(entry => entry.name), ['blocks', 'link', 'plan.dwg']);
});
