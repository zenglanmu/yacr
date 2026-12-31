// Page Setup Manager / Page Setup / New Page Setup dialog audit.
//
// This is a source/pure-model audit: it pins the real `PAGESETUP`/`PSETUPIN`
// and `cad_page_setups` channels, loading/no-document/busy states, validation,
// focus/keyboard/nested-dialog mechanics, catalogue-key closure (no new keys),
// source hygiene and scoped CSS (touch targets, long-name title/ellipsis and
// narrow-window scrolling). No DOM mount and no compile/test command is run by
// this suite; the repo's own test command runs it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  PAGE_SETUPS_COMMAND,
  PAGESETUP_COMMAND,
  PSETUPIN_COMMAND,
  newPageSetupInitialDraft,
  newPageSetupModel,
  pageSetupChanged,
  pageSetupCommand,
  pageSetupDeleteCommand,
  pageSetupDraft,
  pageSetupFieldErrorKey,
  pageSetupImportCommand,
  pageSetupImportConflicts,
  pageSetupImportListCommand,
  pageSetupLayoutErrorKey,
  pageSetupLibraryDraft,
  pageSetupLibraryEntry,
  pageSetupLibraryNameToken,
  pageSetupManagerCurrentLayout,
  pageSetupManagerModel,
  pageSetupManagerRows,
  pageSetupRenameCommand,
  pageSetupSaveCommand,
  pageSetupSetCurrentCommand,
  parsePageSetupLibrary,
  quotePageSetupName,
} from '../src/cad/page-setup.ts';
import {
  pageSetupApplyCommand,
  pageSetupBindingCurrentSetup,
  pageSetupModifyCommand,
  pageSetupNamedSetCurrentCommand,
} from '../src/cad/page-setup-binding.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function literalKeys(source) {
  return [...new Set(
    [...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  )].sort();
}

function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

const ENTRY = {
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
const LIBRARY = { setups: [ENTRY], cap: 32 };
const PAPER = {
  name: 'A4',
  width: 210,
  height: 297,
  scaleNumerator: 1,
  scaleDenominator: 1,
  rotation: 0,
  provenance: 'default',
};
const LAYOUT1 = {
  id: 1, name: 'Layout1', supported: true, reason: null, viewportCount: 0, paper: PAPER,
};
const LAYOUT2 = {
  id: 2, name: 'Layout2', supported: true, reason: null, viewportCount: 0, paper: PAPER,
};
const STATUS = {
  documentLabel: 'plan.dwg',
  loading: false,
  layouts: [LAYOUT1, LAYOUT2],
  activeSpace: { kind: 'paper', id: 1 },
};

test('page setup models keep real commands, validation and loading/empty admissions', () => {
  assert.equal(PAGE_SETUPS_COMMAND, 'cad_page_setups');
  assert.equal(PAGESETUP_COMMAND, 'PAGESETUP');
  assert.equal(PSETUPIN_COMMAND, 'PSETUPIN');
  assert.deepEqual(pageSetupManagerRows(STATUS).map(row => row.name), ['Layout1', 'Layout2']);
  assert.equal(pageSetupSetCurrentCommand(pageSetupManagerRows(STATUS)[1]), 'SPACE #2');
  assert.equal(pageSetupSetCurrentCommand(pageSetupManagerRows(STATUS)[0]), null);
  assert.equal(pageSetupLayoutErrorKey('A"B'), 'page_setup.error.layout_name');
  assert.equal(quotePageSetupName('Sheet One'), '"Sheet One"');
  assert.equal(pageSetupLibraryNameToken(''), null);
  assert.equal(pageSetupLibraryNameToken('A"B'), null);

  const draft = pageSetupDraft(PAPER);
  assert.equal(pageSetupChanged(PAPER, draft), false);
  assert.equal(pageSetupChanged(PAPER, { ...draft, width: '220' }), true);
  assert.equal(
    pageSetupCommand('Sheet One', draft),
    'PAGESETUP "Sheet One" A4 210 297 1:1 0',
  );
  assert.equal(pageSetupFieldErrorKey('paperName', ' '), 'page_setup.error.paper_name');
  assert.equal(pageSetupFieldErrorKey('width', '0'), 'page_setup.error.size');
  assert.equal(pageSetupFieldErrorKey('height', 'NaN'), 'page_setup.error.size');
  assert.equal(pageSetupFieldErrorKey('scale', '1:0'), 'page_setup.error.scale');
  assert.equal(pageSetupFieldErrorKey('rotation', '45'), 'page_setup.error.rotation');

  assert.equal(pageSetupSaveCommand('Plot A3', 'Layout1'), 'PAGESETUP SAVE "Plot A3" Layout1');
  assert.equal(pageSetupRenameCommand('Plot A3', 'Plot A4'), 'PAGESETUP RENAME "Plot A3" "Plot A4"');
  assert.equal(pageSetupRenameCommand('Same', 'Same'), null);
  assert.equal(pageSetupDeleteCommand('Plot A3'), 'PAGESETUP DELETE "Plot A3"');
  assert.equal(
    pageSetupModifyCommand('Plot A3', pageSetupLibraryDraft(ENTRY)),
    'PAGESETUP MODIFY "Plot A3" "ISO A3 (420.00 x 297.00 MM)" 420 297 1:2 90',
  );
  assert.equal(
    pageSetupApplyCommand('Plot A3', 'Layout1'),
    'PAGESETUP APPLY "Plot A3" Layout1',
  );
  assert.equal(
    pageSetupNamedSetCurrentCommand('Plot A3', 'Sheet One'),
    'PAGESETUP APPLY "Plot A3" "Sheet One"',
  );
  assert.equal(pageSetupImportListCommand('/tmp/source.ymodel'), 'PSETUPIN LIST /tmp/source.ymodel');
  assert.equal(
    pageSetupImportCommand('/tmp/source.ymodel', ['Plot A3'], true),
    'PSETUPIN FROM /tmp/source.ymodel "Plot A3" REDEFINE',
  );
  assert.equal(pageSetupImportCommand('/tmp/source.ymodel', [], false), null);
  assert.deepEqual(pageSetupImportConflicts([ENTRY], LIBRARY), ['Plot A3']);

  const model = pageSetupManagerModel(STATUS, 2, LIBRARY);
  assert.equal(model.selectedItem?.key, 'layout:2');
  assert.equal(model.buttons.setCurrent.command, 'SPACE #2');
  assert.equal(model.buttons.setCurrent.enabled, true);
  assert.equal(model.buttons.modify.enabled, true);
  assert.equal(model.buttons.create.enabled, true);
  assert.equal(model.buttons.importSetup.enabled, true);
  const named = pageSetupManagerModel(STATUS, 2, LIBRARY, 'Plot A3');
  assert.equal(named.selectedItem?.key, 'named:Plot A3');
  assert.equal(named.selectedItem?.label, 'Plot A3');
  assert.equal(pageSetupLibraryEntry(LIBRARY, 'plot a3')?.name, 'Plot A3');

  const newModel = newPageSetupModel(STATUS, LIBRARY, 'Layout1');
  assert.equal(newModel.defaultBaseId, 'layout');
  assert.equal(newModel.defaultName, 'Setup1');
  const namedOption = newModel.options.find(option => option.id === 'named:Plot A3');
  assert.deepEqual(
    newPageSetupInitialDraft(STATUS, LIBRARY, namedOption.base, 'Layout1'),
    { paperName: 'ISO A3 (420.00 x 297.00 MM)', width: '420', height: '297', scale: '1:2', rotation: '90' },
  );

  // Loading and no-document states never expose stale Manager rows or enable
  // writes against a drawing that is not ready.
  const loading = { ...STATUS, loading: true };
  assert.deepEqual(pageSetupManagerRows(loading), []);
  assert.equal(pageSetupManagerCurrentLayout(loading).kind, 'none');
  assert.equal(pageSetupBindingCurrentSetup(loading, [{ layout: 'Layout1', pageSetup: 'Plot A3' }]), null);
  const loadingModel = pageSetupManagerModel(loading, 1, LIBRARY, 'Plot A3');
  assert.equal(loadingModel.items.length, 0);
  assert.equal(loadingModel.selectedItem, null);
  assert.equal(loadingModel.buttons.create.enabled, false);
  assert.equal(loadingModel.buttons.importSetup.enabled, false);
  assert.equal(loadingModel.buttons.modify.enabled, false);
  assert.equal(loadingModel.buttons.setCurrent.enabled, false);
  assert.equal(loadingModel.named.available, false);

  const empty = pageSetupManagerModel(null, null, LIBRARY, 'Plot A3');
  assert.equal(empty.items.length, 0);
  assert.equal(empty.selectedItem, null);
  assert.equal(empty.buttons.create.enabled, false);
  assert.equal(empty.buttons.importSetup.enabled, false);
  assert.equal(empty.buttons.setCurrent.enabled, false);
  // A malformed wire library never invents rows.
  assert.deepEqual(parsePageSetupLibrary({ setups: [{ ...ENTRY, width: 0 }], cap: 32 }).setups, []);
});

test('the Manager and both dialogs keep their real wires and blocked busy states', async () => {
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  assert.ok(manager.includes('createPortal('));
  assert.ok(manager.includes('role="dialog"'));
  assert.ok(manager.includes('aria-modal="true"'));
  assert.ok(manager.includes('aria-labelledby="page-setup-manager-heading"'));
  assert.ok(manager.includes('aria-busy={busy || undefined}'));
  assert.ok(manager.includes('data-testid="page-setup-manager"'));
  assert.ok(manager.includes('pageSetupManagerModel(shell.status, selectedId, library, selectedSetup)'));
  assert.ok(manager.includes('pageSetupBindingItems(model.items, currentSetupName, bindings)'));
  assert.ok(manager.includes('readPageSetupBindingState(invoke)'));
  assert.ok(manager.includes("invoke('cad_command', { command: line })"));
  assert.ok(manager.includes('shell.runCommand(setCurrentCommand)'));
  assert.ok(manager.includes('pageSetupSetCurrentCommand(row)'));
  assert.ok(manager.includes('pageSetupApplyCommand(target.name, model.currentLayout.name)'));
  assert.ok(manager.includes('pageSetupNamedSetCurrentCommand('));
  assert.ok(manager.includes('pageSetupRenameCommand(prompt.from, typed)'));
  assert.ok(manager.includes('pageSetupDeleteCommand(prompt.from)'));
  assert.ok(manager.includes('pageSetupImportListCommand(importPath)'));
  assert.ok(manager.includes('pageSetupImportCommand(sourcePath, selectedImportNames, redefine)'));
  assert.ok(manager.includes('pageSetupImportConflicts(selectedImportEntries, library)'));
  assert.ok(manager.includes('newPageSetupInitialDraft(shell.status, library, base, targetLayout)'));
  assert.ok(manager.includes('<NewPageSetupDialog'));
  assert.ok(manager.includes('onCreate={createNamedSetup}'));
  assert.ok(manager.includes('<PageSetupDialog'));
  assert.ok(manager.includes('initialLayout={editing.layout}'));
  assert.ok(manager.includes('setupName={editing.setupName}'));
  assert.ok(manager.includes('initialDraft={editing.initialDraft}'));
  assert.ok(manager.includes("namedTarget={editing.kind === 'named'}"));
  assert.ok(manager.includes("saveAs={editing.kind === 'new' ? editing.setupName : null}"));
  assert.ok(manager.includes('onContextMenu={event => { openRowMenu(item, event); }}'));
  assert.ok(manager.includes('<ContextMenu'));
  assert.ok(manager.includes('menuAnchorRef.current?.focus?.({ preventScroll: true })'));

  // Header/current/details/list titles expose the full value when CSS ellipsizes.
  assert.ok(manager.includes('title={currentLayoutLabel}'));
  assert.ok(manager.includes("title={currentSetupName ?? t('page_setup_manager.none')}"));
  assert.ok(manager.includes('title={item.label}'));
  assert.ok(manager.includes('title={importState.sourcePath}'));
  assert.ok(manager.includes('title={setup.name}'));

  // Busy blocks every close path and every other Manager action.
  assert.ok(manager.includes('function requestClose(): void {'));
  assert.ok(manager.includes('if (busy) return;'));
  assert.ok(manager.includes('if (busy || !setCurrentEnabled || setCurrentCommand === null) return;'));
  assert.ok(manager.includes('if (busy || !modifyEnabled) return;'));
  assert.ok(manager.includes('if (busy || !model.buttons.create.enabled) return;'));
  assert.ok(manager.includes("onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}"));
  assert.ok(manager.includes('disabled={!setCurrentEnabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.create.enabled || busy}'));
  assert.ok(manager.includes('disabled={!modifyEnabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.importSetup.enabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.close.enabled || busy}'));
  assert.ok(manager.includes('disabled={!model.buttons.help.enabled}'));
  assert.ok(manager.includes('title={busy ? t(\'linux.busy\') : undefined}'));
  assert.ok((manager.match(/disabled=\{busy\}/g) ?? []).length >= 6,
    'prompt/import close and cancel paths disable while busy');

  // Loading, empty and error states are real roles, not silent blanks.
  assert.ok(manager.includes("t('plot_dialog.loading')"));
  assert.ok(manager.includes("t('page_setup.no_document')"));
  assert.ok(manager.includes("t('page_setup_manager.empty')"));
  assert.ok(manager.includes('role="alert"'));
  assert.ok(manager.includes('role="status"'));
  assert.ok(manager.includes('data-testid="page-setup-import-error"'));
  assert.ok(manager.includes('data-testid="page-setup-import-local-error"'));

  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="page-setup-heading"'));
  assert.ok(dialog.includes('aria-describedby={describedBy.length > 0 ? describedBy : undefined}'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('data-testid="page-setup"'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose)'));
  assert.ok(dialog.includes('plot-dialog__backdrop plot-dialog__backdrop--nested'));
  assert.ok(dialog.includes("onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}"));
  assert.ok((dialog.match(/disabled=\{busy\}/g) ?? []).length >= 2,
    'close icon and Cancel disable while busy');
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes("t(loading ? 'plot_dialog.loading' : 'page_setup.no_document')"));
  assert.ok(dialog.includes('pageSetupFieldErrorKey'));
  assert.ok(dialog.includes('pageSetupLayoutErrorKey'));
  assert.ok(dialog.includes('pageSetupChanged'));
  assert.ok(dialog.includes('pageSetupCommandWithPlotArea('));
  assert.ok(dialog.includes('pageSetupModifyCommand(setupName, values)'));
  assert.ok(dialog.includes('pageSetupSaveCommand(saveAs, selectedLayout.name)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('if (saveLine !== null) await shell.submitCommand(saveLine)'));
  assert.ok(dialog.includes('setApplied(true)'));
  assert.ok(dialog.includes('onSaved?.()'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('id="page-setup-error"'));
  assert.ok(dialog.includes('id="page-setup-field-error"'));
  assert.ok(dialog.includes('id="page-setup-applied"'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="status"'));
  assert.ok(dialog.includes("t('page_setup.error.failed', { reason: reasonText(reason) })"));
  for (const section of [
    'PlotPrinterSection', 'PlotPaperSizeSection', 'PlotPlotAreaSection',
    'PlotPlotOffsetSection', 'PlotScaleSection', 'PlotStyleSection',
    'PlotShadedSection', 'PlotOptionsGroup', 'PlotOrientationSection',
  ]) {
    assert.ok(dialog.includes(section), section);
  }
  assert.ok(dialog.includes('rows={PAGE_SETUP_OPTION_ROWS}'));
  assert.ok(dialog.includes('title={okTitle}'));
  assert.ok(dialog.includes('disabled={disabled || (!named && saveAs === null && !changed) || firstErrorKey !== null}'));
  assert.ok(/<Button size="xs" disabled title=\{t\(PLOT_UNAVAILABLE_KEY\)\}>\s*\{t\('page_setup\.preview'\)\}/.test(dialog));

  const newDialog = await readModule('components/NewPageSetupDialog.tsx');
  assert.ok(newDialog.includes('createPortal('));
  assert.ok(newDialog.includes('role="dialog"'));
  assert.ok(newDialog.includes('aria-modal="true"'));
  assert.ok(newDialog.includes('aria-labelledby="new-page-setup-heading"'));
  assert.ok(newDialog.includes('newPageSetupModel(shell.status, library, targetLayout)'));
  assert.ok(newDialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: nameRef }, onClose)'));
  assert.ok(newDialog.includes('page-setup__backdrop--nested'));
  assert.ok(newDialog.includes('data-testid="new-page-setup"'));
  assert.ok(newDialog.includes('data-testid="new-page-setup-name"'));
  assert.ok(newDialog.includes('data-testid="new-page-setup-base"'));
  assert.ok(newDialog.includes('aria-invalid={error !== null || undefined}'));
  assert.ok(newDialog.includes("aria-describedby={error !== null ? 'new-page-setup-error' : undefined}"));
  assert.ok(newDialog.includes('id="new-page-setup-error"'));
  assert.ok(newDialog.includes('role="listbox"'));
  assert.ok(newDialog.includes('role="option"'));
  assert.ok(newDialog.includes('aria-selected={selected}'));
  assert.ok(newDialog.includes('disabled={disabled}'));
  assert.ok(newDialog.includes('title={option.pendingKey !== null ? t(option.pendingKey) : label}'));
  assert.ok(newDialog.includes('pageSetupLibraryNameToken(typed)'));
  assert.ok(newDialog.includes('pageSetupLibraryEntry(library, typed)'));
  assert.ok(newDialog.includes('onCreate(typed, base)'));
  assert.ok(newDialog.includes('disabled title={t(model.helpPendingKey)}'));
});

test('Manager/dialogs trap focus, keep nested stacking and close on Escape/backdrop', async () => {
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  assert.ok(manager.includes('const FOCUSABLE = ['));
  assert.ok(manager.includes('querySelectorAll<HTMLElement>(FOCUSABLE)'));
  assert.ok(manager.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(manager.includes('last.focus()'));
  assert.ok(manager.includes('first.focus()'));
  assert.ok(manager.includes('node.focus()'));
  assert.ok(manager.includes('window.addEventListener(\'keydown\', onKeyDown, true)'));
  assert.ok(manager.includes('previousFocusRef.current'));
  assert.ok(manager.includes('sectionRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(manager.includes('target.isConnected !== false'));
  assert.ok(manager.includes('importPreviousFocusRef.current'));
  assert.ok(manager.includes('const importRef = useRef<HTMLElement | null>(null);'));
  assert.ok(manager.includes('onDismiss={options => {'));
  assert.ok(manager.includes('if (options.restoreFocus)'));
  // Escape closes the prompt/import top-most surface and never the Manager
  // underneath while a overwrite/rename/import command is in flight.
  assert.ok(manager.includes('if (event.key !== \'Escape\' || event.isComposing) return;'));
  assert.ok(manager.includes('if (importOpen) {'));
  assert.ok(manager.includes('if (prompt !== null) {'));
  assert.ok(manager.includes('setPrompt(\'delete\')') || manager.includes('startPrompt(\'delete\''));
  assert.ok(manager.includes('data-testid="page-setup-manager-prompt"'));
  assert.ok(manager.includes('data-prompt={prompt.kind}'));
  assert.ok(manager.includes('page-setup__backdrop page-setup__backdrop--nested'));
  assert.ok(manager.includes('role="alert"'));

  const dialog = await readModule('components/PageSetupDialog.tsx');
  assert.ok(dialog.includes('plot-dialog__backdrop--nested'));
  assert.ok(dialog.includes('useConfirmDialogFocus('));
  assert.ok(dialog.includes('dialogRef'));
  assert.ok(dialog.includes('initialRef'));
  assert.ok(dialog.includes('ref={initialRef}'));

  const newDialog = await readModule('components/NewPageSetupDialog.tsx');
  assert.ok(newDialog.includes('page-setup__backdrop--nested'));
  assert.ok(newDialog.includes('useConfirmDialogFocus('));
  assert.ok(newDialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(newDialog.includes('tabIndex={-1}'));
});

test('page setup copy stays free of CJK/product names/direct I/O/status writes', async () => {
  const files = [
    'components/PageSetupManagerDialog.tsx',
    'components/PageSetupDialog.tsx',
    'components/NewPageSetupDialog.tsx',
    'components/page-setup.css',
    'cad/page-setup.ts',
    'cad/page-setup-binding.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${file}: development note marker`);
    if (file.endsWith('.tsx')) {
      assert.equal(DIRECT_IO.test(stripComments(source)), false, `${file}: direct I/O or storage`);
      assert.equal(STATUS_WRITE.test(source), false, `${file}: shell.status write`);
      assert.equal(source.includes('setShell'), false, `${file}: shell store mutation`);
    }
  }
  const manager = await readModule('components/PageSetupManagerDialog.tsx');
  const invoked = [...manager.matchAll(/\binvoke\(\s*'([^']+)'/g)].map(match => match[1]);
  assert.ok(invoked.length > 0);
  for (const command of invoked) assert.equal(command, 'cad_command', command);
  assert.equal(/(?:readFile|writeFile|fetch|localStorage|sessionStorage)\s*\(/.test(manager), false);
  const dialog = await readModule('components/PageSetupDialog.tsx');
  const newDialog = await readModule('components/NewPageSetupDialog.tsx');
  for (const [name, source] of [['PageSetupDialog', dialog], ['NewPageSetupDialog', newDialog]]) {
    assert.equal(/\binvoke\s*\(/.test(source), false, `${name}: no direct invoke`);
  }
});

test('every catalogue key used by these dialogs exists in both locales without a new namespace', async () => {
  const manager = stripComments(await readModule('components/PageSetupManagerDialog.tsx'));
  const dialog = stripComments(await readModule('components/PageSetupDialog.tsx'));
  const newDialog = stripComments(await readModule('components/NewPageSetupDialog.tsx'));
  const keys = new Set([
    ...literalKeys(manager),
    ...literalKeys(dialog),
    ...literalKeys(newDialog),
  ]);
  // Keys reached through the pinned models rather than a literal `t('…')`.
  const managerModel = pageSetupManagerModel(STATUS, 2, LIBRARY, 'Plot A3');
  for (const button of Object.values(managerModel.buttons)) {
    if (button.pendingKey !== null) keys.add(button.pendingKey);
  }
  keys.add(managerModel.displayWhenCreatingNewLayout.pendingKey);
  keys.add(managerModel.named.emptyKey);
  for (const detail of managerModel.details) {
    keys.add(detail.labelKey);
    if (detail.valueKey !== null) keys.add(detail.valueKey);
  }
  const newModel = newPageSetupModel(STATUS, LIBRARY, 'Layout1');
  for (const key of [
    newModel.titleKey, newModel.nameLabelKey, newModel.baseLabelKey,
    newModel.nameInvalidKey, newModel.nameExistsKey, newModel.helpPendingKey,
  ]) keys.add(key);
  for (const option of newModel.options) {
    if (option.labelKey !== null) keys.add(option.labelKey);
    if (option.pendingKey !== null) keys.add(option.pendingKey);
  }
  for (const key of [
    'page_setup.error.paper_name', 'page_setup.error.size', 'page_setup.error.scale',
    'page_setup.error.rotation', 'page_setup.error.layout_name', 'page_setup.error.name',
    'page_setup.no_document', 'page_setup.empty', 'page_setup.no_paper',
    'page_setup.applied', 'page_setup.title_space', 'page_setup.name_none',
    'page_setup.ok', 'page_setup.cancel', 'page_setup.help', 'page_setup.preview',
    'page_setup.error.failed', 'plot_dialog.loading', 'plot_dialog.unavailable',
    'plot_dialog.pending.no_page_setup', 'linux.busy',
    'page_setup_manager.pending.set_current',
    'page_setup_manager.pending.set_current_current',
    'page_setup_manager.pending.set_current_no_layout',
    'page_setup_manager.pending.modify', 'page_setup_manager.pending.modify_named',
    'page_setup_manager.pending.rename_layout',
    'page_setup_manager.pending.delete_layout',
    'page_setup_manager.set_current',
    'page_setup_manager.named.rename', 'page_setup_manager.named.delete',
    'page_setup_manager.named.unavailable',
  ]) keys.add(key);

  assert.ok(keys.size > 0);
  const allowed = [
    'page_setup.', 'page_setup_manager.', 'new_page_setup.', 'plot_dialog.',
    'dialog.options.', 'layout.tab.', 'command.', 'linux.',
  ];
  for (const key of keys) {
    assert.ok(allowed.some(prefix => key.startsWith(prefix)), `unexpected key namespace ${key}`);
    for (const catalog of [zh, en]) {
      assert.equal(typeof catalog[key], 'string', `missing catalog key ${key}`);
      assert.ok(catalog[key].trim().length > 0, `empty catalog key ${key}`);
      assert.equal(/autocad|2024/i.test(catalog[key]), false, `${key} has forbidden copy`);
    }
  }
});

test('page-setup stylesheet stays scoped, scrollable, touch-safe and ellipsizes long names', async () => {
  const css = await readModule('components/page-setup.css');
  for (const selector of selectorsOf(css)) {
    assert.ok(selector.startsWith('.page-setup'), `page-setup.css selector is out of scope: ${selector}`);
  }
  const card = declarationsFor(css, '.page-setup');
  assert.equal(card.width, 'min(650px, calc(100vw - 32px))');
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.page-setup__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.equal(declarationsFor(css, '.page-setup-manager').width, 'min(460px, calc(100vw - 32px))');
  assert.equal(declarationsFor(css, '.page-setup-import').width, 'min(520px, calc(100vw - 32px))');
  assert.equal(declarationsFor(css, '.page-setup-new').width, 'min(326px, calc(100vw - 32px))');
  assert.equal(declarationsFor(css, '.page-setup__list')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.page-setup__list')['max-height'], '240px');
  assert.equal(declarationsFor(css, '.page-setup-manager__list')['max-height'], '128px');
  assert.equal(declarationsFor(css, '.page-setup-new__list')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.page-setup-new__list')['max-height'], '136px');
  assert.equal(declarationsFor(css, '.page-setup__row-name')['text-overflow'], 'ellipsis');
  assert.equal(declarationsFor(css, '.page-setup__row-name')['white-space'], 'nowrap');
  assert.equal(declarationsFor(css, '.page-setup__row-name').overflow, 'hidden');
  assert.equal(declarationsFor(css, '.page-setup-manager__value')['text-overflow'], 'ellipsis');
  assert.equal(declarationsFor(css, '.page-setup-manager__value')['white-space'], 'nowrap');
  assert.equal(declarationsFor(css, '.page-setup-manager__current-name')['text-overflow'], 'ellipsis');
  assert.ok(css.includes('grid-template-columns: 210px minmax(0, 1fr);'));
  assert.ok(css.includes('grid-template-columns: minmax(0, 1fr) 96px;'));
  assert.ok(css.includes('@media (max-width: 620px)'));
  assert.ok(css.includes('.page-setup__layout { grid-template-columns: minmax(0, 1fr); }'));
  assert.ok(css.includes('.page-setup-manager__layout { grid-template-columns: minmax(0, 1fr); }'));
  assert.equal(declarationsFor(css, '.page-setup-manager__footer')['flex-wrap'], 'wrap');
  assert.equal(declarationsFor(css, '.page-setup-manager__buttons--row')['flex-wrap'], 'wrap');

  const touch = [
    ['.page-setup__head .ui-icon-button', 'min-height', 22],
    ['.page-setup__head .ui-icon-button', 'min-width', 22],
    ['.page-setup__footer .ui-button', 'min-height', 22],
    ['.page-setup-manager__buttons .ui-button', 'min-height', 22],
    ['.page-setup__row', 'min-height', 22],
    ['.page-setup__field input', 'min-height', 22],
    ['.page-setup-manager__prompt-field input', 'min-height', 22],
  ];
  for (const [selector, property, minimum] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= minimum, `${selector} ${property} >= ${minimum}px, got ${value}`);
  }
});
