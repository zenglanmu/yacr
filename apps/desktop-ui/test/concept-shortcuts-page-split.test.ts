// Concept Preferences Shortcuts page split structure (round 196).
//
// The command list rows and the capture/assigned/import-export side controls
// live in their own display modules. The page keeps every shared state owner,
// the filtered row derivation, the live override store, the capture flow, the
// row keyboard navigation, the file reading and the download, and only passes
// the derived values and callbacks down. This suite pins the named exports,
// the import/render chain, the DOM order, the exact import sets, the no-cycle
// boundary, the display-only rule, the state ownership and the line budgets.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PAGE = 'domains/concept/ConceptShortcutsPage.tsx';
const LIST = 'domains/concept/ShortcutsCommandList.tsx';
const SIDE = 'domains/concept/ShortcutsSidePanel.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
const HOOKS = /\buse(State|Ref|Effect|LayoutEffect|Memo|Reducer|Callback|SyncExternalStore|Shell|I18n)\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source) {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the command list and side panel are named display components imported and rendered by the page', async () => {
  const page = await readModule(PAGE);
  const list = await readModule(LIST);
  const side = await readModule(SIDE);

  for (const [name, source] of [
    ['ShortcutsCommandList', list],
    ['ShortcutsSidePanel', side],
  ]) {
    assert.match(source, new RegExp(`export function ${name}\\(`), `${name}: named export`);
    assert.ok(source.includes(`export interface ${name}Props {`), `${name}: explicit props interface`);
    assert.ok(page.includes(`import { ${name} } from './${name}.tsx';`), `${name}: imported by the page`);
    assert.match(page, new RegExp(`<${name}\\b`), `${name}: rendered by the page`);
    assert.equal(page.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.ok(!page.includes(`export function ${name}(`), `${name}: not re-declared in the page`);
    assert.ok(!page.includes(`interface ${name}Props`), `${name}: props stay in the module`);
  }
  assert.ok(page.includes('export function ConceptShortcutsPage('));
  assert.ok(page.includes('{ t }: { readonly t: Translator }'));

  // Render order (source order is DOM order): search box, list, side panel.
  const markers = [
    'className="concept-preferences__search"',
    'className="concept-preferences__shortcuts-body"',
    '<ShortcutsCommandList',
    '<ShortcutsSidePanel',
  ];
  let previous = -1;
  for (const marker of markers) {
    const at = page.indexOf(marker);
    assert.ok(at > previous, `${marker} follows the previous render site`);
    previous = at;
  }
  // The moved markup no longer lives inline in the page.
  for (const moved of [
    'concept-preferences__list-row',
    'concept-preferences__shortcut-side',
    'data-shortcut-capture',
    'data-shortcut-io-error',
    'concept-preferences__shortcut-io',
  ]) {
    assert.ok(!page.includes(moved), `page no longer inlines ${moved}`);
  }
  assert.ok(list.includes('concept-preferences__list-row'));
  assert.ok(side.includes('concept-preferences__shortcut-side'));
});

test('the moved rows keep their class, aria, data and keyboard bindings', async () => {
  const list = await readModule(LIST);
  for (const needle of [
    '<ul className="concept-preferences__list" aria-label={t(\'concept.preferences.shortcuts.function\')}>',
    'rows.length === 0',
    '<li className="concept-preferences__list-empty">{t(\'concept.preferences.shortcuts.no_results\')}</li>',
    'rows.map(({ row, name, keys }) => (',
    '<li key={row.id} className="concept-preferences__list-row">',
    'className={`concept-preferences__list-button${selectedId === row.id ? \' is-selected\' : \'\'}`}',
    'data-shortcut-row={row.id}',
    'aria-keyshortcuts="ArrowUp ArrowDown Home End"',
    'onKeyDown={onRowKeyDown}',
    'onClick={() => onSelectRow(row.id)}',
    '<span className="concept-preferences__list-name">{name}</span>',
    '<span className="concept-preferences__list-keys">{keys}</span>',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.equal(list.split('onClick=').length - 1, 1);
  assert.equal(list.split('onKeyDown=').length - 1, 1);
  assert.ok(!list.includes('.click('));
  assert.ok(!list.includes('selectRow'), 'the row action stays a callback prop');
});

test('the moved side controls keep their capture, assigned, error and file markup', async () => {
  const side = await readModule(SIDE);
  for (const needle of [
    'className="concept-preferences__shortcut-side"',
    'className="concept-preferences__shortcut-add"',
    'ref={inputRef}',
    'type="text"',
    'className={`concept-preferences__input${capturing ? \' is-capturing\' : \'\'}`}',
    'aria-label={t(\'concept.preferences.shortcuts.add_shortcut\')}',
    'placeholder={t(\'concept.preferences.shortcuts.add_shortcut\')}',
    'value={capturing ? t(\'concept.preferences.shortcuts.press_key\') : \'\'}',
    'data-shortcut-capture={capturing ? \'true\' : undefined}',
    'readOnly',
    'disabled={!hasSelectedCommand}',
    'onClick={onBeginCapture}',
    'onKeyDown={onAddKeyDown}',
    'onBlur={onCaptureBlur}',
    'disabled={!hasSelectedCommand || capturing}',
    'Icon name="plus" size={13}',
    'concept.preferences.shortcuts.capture_hint',
    'role="alert"',
    'data-shortcut-io-error={ioError}',
    't(ERROR_KEYS[error])',
    't(IMPORT_ERROR_KEYS[ioError])',
    'concept.preferences.shortcuts.assigned',
    'role="listbox"',
    'role="option" aria-selected="true"',
    'concept.preferences.shortcuts.none',
    'concept.preferences.shortcuts.clear_custom_hint',
    'unavailable(t)',
    'Icon name="minus" size={13}',
    'concept-preferences__reset-all',
    'ref={fileInputRef}',
    'type="file"',
    'accept=".json,application/json"',
    'aria-label={t(\'concept.preferences.shortcuts.import_file\')}',
    'tabIndex={-1}',
    'hidden',
    'disabled={busy || capturing}',
    'onChange={event => { void onImportFile(event); }}',
    'concept-preferences__shortcut-io',
    'onClick={onChooseImportFile}',
    'onClick={onExportShortcuts}',
  ]) {
    assert.ok(side.includes(needle), needle);
  }
  for (const table of [
    'unknown_command: \'concept.preferences.shortcuts.error_unknown_function\'',
    'invalid_key: \'concept.preferences.shortcuts.error_invalid_key\'',
    'conflict: \'concept.preferences.shortcuts.error_conflict\'',
    'too_large: \'concept.preferences.shortcuts.import_too_large\'',
    'invalid_json: \'concept.preferences.shortcuts.import_invalid\'',
    'invalid_format: \'concept.preferences.shortcuts.import_invalid\'',
    'unsupported_version: \'concept.preferences.shortcuts.import_version\'',
    'unknown_command: \'concept.preferences.shortcuts.import_unknown_function\'',
    'invalid_key: \'concept.preferences.shortcuts.import_invalid_key\'',
    'conflict: \'concept.preferences.shortcuts.import_conflict\'',
  ]) {
    assert.ok(side.includes(table), table);
  }
  assert.equal(side.split('role="alert"').length - 1, 2);
  assert.equal(side.split('type="file"').length - 1, 1);
  assert.equal(side.split('disabled={busy || capturing}').length - 1, 3);
});

test('the page forwards every derived value and callback to the display modules', async () => {
  const page = await readModule(PAGE);
  for (const needle of [
    't={t}',
    'rows={displayRows}',
    'selectedId={selectedId}',
    'onRowKeyDown={onRowKeyDown}',
    'onSelectRow={selectRow}',
    'capturing={capturing}',
    'busy={busy}',
    'hasSelectedCommand={selectedCommand !== null}',
    'selected={selected !== null}',
    'selectedKeys={selectedKeys}',
    'canClear={canClear}',
    'hasOverride={hasOverride}',
    'hasCustom={hasCustom}',
    'error={error}',
    'ioError={ioError}',
    'inputRef={inputRef}',
    'fileInputRef={fileInputRef}',
    'onBeginCapture={beginCapture}',
    'onAddKeyDown={onAddKeyDown}',
    'onCaptureBlur={blurCapture}',
    'onClearSelected={clearSelected}',
    'onResetAll={resetAll}',
    'onChooseImportFile={chooseImportFile}',
    'onImportFile={onImportFile}',
    'onExportShortcuts={exportShortcuts}',
  ]) {
    assert.ok(page.includes(needle), needle);
  }
  // The page derives the visible display rows once from the real table.
  for (const needle of [
    'CONCEPT_SHORTCUT_FUNCTIONS.filter(row => {',
    'const displayRows = rows.map(row => ({',
    'name: t(row.labelKey),',
    'keys: rowKeysText(row, overrides, t),',
  ]) {
    assert.ok(page.includes(needle), needle);
  }
});

test('the new modules import only presentation dependencies with explicit extensions', async () => {
  const page = await readModule(PAGE);
  const list = await readModule(LIST);
  const side = await readModule(SIDE);
  assert.deepEqual(importSet(list), [
    '../../i18n.ts',
    './preferences-shortcuts.ts',
    'react',
  ].sort());
  assert.deepEqual(importSet(side), [
    '../../i18n.ts',
    '../../icons.tsx',
    './shortcut-overrides.ts',
    './shortcuts-io.ts',
    'react',
  ].sort());
  assert.ok(importSet(page).includes('./ShortcutsCommandList.tsx'));
  assert.ok(importSet(page).includes('./ShortcutsSidePanel.tsx'));
  for (const [name, source] of [['list', list], ['side', side], ['page', page]]) {
    for (const match of source.matchAll(/from ['"]([^'"]+)['"]/g)) {
      if (match[1].startsWith('.')) {
        assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit relative extension`);
      }
    }
  }
  // Type-only imports keep the browser bundle free of React value imports in
  // the display modules and keep every domain type import explicit.
  for (const needle of [
    "import type { KeyboardEvent } from 'react';",
    "import type { Translator } from '../../i18n.ts';",
    "import type { ConceptShortcutFunction } from './preferences-shortcuts.ts';",
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  for (const needle of [
    "import type { ChangeEvent, KeyboardEvent, RefObject } from 'react';",
    "import type { Translator } from '../../i18n.ts';",
    "import { Icon } from '../../icons.tsx';",
    "import type { ShortcutEditError } from './shortcut-overrides.ts';",
    "import type { ShortcutImportError } from './shortcuts-io.ts';",
  ]) {
    assert.ok(side.includes(needle), needle);
  }
  assert.ok(!/^import React/m.test(list));
  assert.ok(!/^import React/m.test(side));
});

test('the display modules stay display-only and cannot import the page back cyclically', async () => {
  const page = await readModule(PAGE);
  const list = stripComments(await readModule(LIST));
  const side = stripComments(await readModule(SIDE));
  for (const source of [list, side]) {
    assert.ok(!HOOKS.test(source), 'no state, effect, store or context hook');
    for (const forbidden of [
      'useState', 'useRef', 'useEffect', 'useSyncExternalStore',
      'shell.', 'invoke(', 'submitCommand', 'runCommand', 'cad_command', 'cad_set_',
      'setShortcut', 'clearShortcut', 'resetAllShortcuts', 'replaceShortcutOverrides',
      'subscribeConceptShortcuts', 'localStorage', 'sessionStorage',
      'addEventListener', 'window.', 'document.', 'URL.', 'Blob', 'file.text()', 'fetch(',
    ]) {
      assert.ok(!source.includes(forbidden), `display module must not use ${forbidden}`);
    }
  }
  assert.ok(!list.includes('ConceptShortcutsPage'), 'list never imports the page');
  assert.ok(!side.includes('ConceptShortcutsPage'), 'side never imports the page');
  assert.ok(!list.includes('ShortcutsSidePanel'), 'display siblings do not import each other');
  assert.ok(!side.includes('ShortcutsCommandList'), 'display siblings do not import each other');

  // The page owns every state, ref, store subscription and side effect.
  assert.equal((page.match(/\buseState[<(]/g) ?? []).length, 6,
    'search/selection/capture/edit error/import error/busy state');
  assert.equal((page.match(/\buseRef[<(]/g) ?? []).length, 2,
    'capture input and hidden file input refs');
  assert.equal((page.match(/\buseSyncExternalStore\(/g) ?? []).length, 1);
  assert.equal((page.match(/\buseEffect\(/g) ?? []).length, 1);
  for (const needle of [
    "const [filter, setFilter] = useState('');",
    "const [selectedId, setSelectedId] = useState<string | null>(null);",
    'const [capturing, setCapturing] = useState(false);',
    'const [error, setError] = useState<ShortcutEditError | null>(null);',
    'const [ioError, setIoError] = useState<ShortcutImportError | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'function selectRow(id: string): void {',
    'function onRowKeyDown(event: React.KeyboardEvent<HTMLButtonElement>): void {',
    'function beginCapture(): void {',
    'function clearSelected(): void {',
    'function resetAll(): void {',
    'function blurCapture(): void {',
    'function exportShortcuts(): void {',
    'function chooseImportFile(): void {',
    'async function onImportFile(event: React.ChangeEvent<HTMLInputElement>): Promise<void> {',
    'function onAddKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {',
  ]) {
    assert.ok(page.includes(needle), `page keeps ${needle}`);
  }
});

test('the split files stay concise, unbranded, hardcoding-free and bilingual', async () => {
  const page = await readModule(PAGE);
  const list = await readModule(LIST);
  const side = await readModule(SIDE);
  const pageLines = physicalLines(page);
  const listLines = physicalLines(list);
  const sideLines = physicalLines(side);
  assert.ok(pageLines >= 280 && pageLines <= 380, `${PAGE} is ${pageLines} lines`);
  assert.ok(listLines >= 40 && listLines <= 1000, `${LIST} is ${listLines} lines`);
  assert.ok(sideLines >= 120 && sideLines <= 1000, `${SIDE} is ${sideLines} lines`);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [name, source] of [
    ['ConceptShortcutsPage.tsx', page],
    ['ShortcutsCommandList.tsx', list],
    ['ShortcutsSidePanel.tsx', side],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains forbidden wording`);
    assert.ok(!/[\u3400-\u4dbf\u4e00-\u9fff]/.test(source), `${name} has no hardcoded CJK`);
  }
  const keys = new Set();
  for (const source of [page, list, side]) {
    for (const match of source.matchAll(/concept\.preferences\.[a-z0-9_.]+/g)) {
      keys.add(match[0]);
    }
  }
  assert.ok(keys.size > 10, 'the split keeps using the Preferences catalog');
  for (const key of keys) {
    for (const catalog of [zh, en]) {
      if (catalog[key] === undefined) continue;
      assert.ok(catalog[key].trim().length > 0, `${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED, `${key} uses forbidden wording`);
    }
  }
  // Every key the display modules reference directly is in both catalogs.
  for (const source of [list, side]) {
    for (const match of source.matchAll(/'(concept\.preferences\.[a-z0-9_.]+)'/g)) {
      assert.ok(zh[match[1]], `zh-CN is missing ${match[1]}`);
      assert.ok(en[match[1]], `en is missing ${match[1]}`);
    }
  }
});
