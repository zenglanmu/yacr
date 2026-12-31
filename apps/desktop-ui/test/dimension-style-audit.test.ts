// Dimension Style dialog audit: styles list/current/new/rename/delete/
// set-current/modify/compare, real DIMSTYLE commands and the single shell
// channel, empty/loading/no-document/error/busy states, name and field
// validation, long-name/font-name ellipsis with titles, button title/aria/
// disabled wiring, keyboard/focus/nested Compare/Escape/backdrop/busy-close
// guards, >=22px touch targets, narrow-window scrolling, CSS scope, catalog-key
// closure without new keys or hard-coded CJK/product copy, and no extra I/O or
// status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  DIM_STYLE_BOOLEAN_FIELDS,
  DIM_STYLE_FIELDS,
  DIM_STYLE_LIST_FILTERS,
  DIM_STYLE_SELECT_FIELDS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleDeleteBlockReason,
  dimStyleDeleteCommand,
  dimStyleDeleteReasonKey,
  dimStyleDraft,
  dimStyleFieldErrorKey,
  dimStyleFieldLabelKey,
  dimStyleListFilterPending,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
  filterDimStyleRows,
  isDimensionStyleDialogCommand,
} from '../src/properties/dimension-style.ts';
import {
  dimStyleCompareDisplayValue,
  dimStyleCompareRows,
  dimStyleCompareText,
} from '../src/properties/dimension-style-compare.ts';
import { DIM_STYLE_TABS } from '../src/properties/dimension-style-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|writeStatus|saveStatus)\b/;

const styleRow = {
  name: 'Standard',
  current: true,
  textHeight: 2.5,
  arrowSize: 2.5,
  extOffset: 0.625,
  extBeyond: 1.25,
  textGap: 0.625,
  scale: 1,
  decimals: 4,
  centerMark: 0,
  linearFactor: 1,
  rounding: 0,
  textStyleName: 'Standard',
  textVertical: 1,
  postfix: '',
  suppressExt1: false,
  suppressExt2: false,
  suppressDim1: false,
  suppressDim2: false,
};

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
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
  const code = stripComments(css).replace(/@media[^{]*\{[\s\S]*?\}\s*\}/g, '');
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

function buttonSliceAt(source, index) {
  const start = source.lastIndexOf('<Button', index);
  const end = source.indexOf('</Button>', index);
  assert.ok(start >= 0 && end > start, 'expected a complete Button element');
  return source.slice(start, end + '</Button>'.length);
}

test('rows, current selection, list filters, delete protection and empty/loading/no-document states stay host-driven', async () => {
  assert.deepEqual(dimensionStyleRows(null), []);
  const styles = [styleRow, { ...styleRow, name: 'Detail', current: false }];
  assert.deepEqual(dimensionStyleRows({ dimStyles: styles }).map(row => row.name), ['Standard', 'Detail']);
  assert.equal(currentDimensionStyle(styles)?.name, 'Standard');
  assert.equal(currentDimensionStyle([{ ...styleRow, current: false }]), null);
  assert.equal(currentDimensionStyle([]), null);
  assert.deepEqual(DIM_STYLE_LIST_FILTERS.map(filter => filter.id), ['all', 'inUse']);
  assert.equal(isDimensionStyleDialogCommand('DIMSTYLE'), true);
  assert.equal(isDimensionStyleDialogCommand(' dimstyle '), true);
  assert.equal(isDimensionStyleDialogCommand('DIMSTYLE SET Standard'), false);
  assert.equal(isDimensionStyleDialogCommand('-DIMSTYLE'), false);

  // An older host omits usage counts: the Styles in use filter is a pending
  // no-op, never a guessed list from current/Standard.
  assert.equal(dimStyleListFilterPending('all', styles), false);
  assert.equal(dimStyleListFilterPending('inUse', styles), true);
  assert.equal(filterDimStyleRows(styles, 'all'), styles);
  assert.equal(filterDimStyleRows(styles, 'inUse'), styles);
  const counted = [
    { ...styleRow, name: 'Standard', current: true, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Detail', current: false, inUse: true, usageCount: 2 },
    { ...styleRow, name: 'Unused', current: false, inUse: false, usageCount: 0 },
  ];
  assert.equal(dimStyleListFilterPending('inUse', counted), false);
  assert.deepEqual(filterDimStyleRows(counted, 'all').map(row => row.name), ['Standard', 'Detail', 'Unused']);
  assert.deepEqual(filterDimStyleRows(counted, 'inUse').map(row => row.name), ['Detail'],
    'only rows whose real host usage is positive are listed');
  assert.deepEqual(filterDimStyleRows([], 'inUse'), []);

  // Delete protection keeps the host order Standard -> current -> in-use.
  assert.equal(dimStyleDeleteBlockReason({ ...styleRow, name: 'standard', current: true, inUse: true }), 'standard');
  assert.equal(dimStyleDeleteBlockReason({ ...styleRow, name: 'Detail', current: true, inUse: true }), 'current');
  assert.equal(dimStyleDeleteBlockReason({ ...styleRow, name: 'Detail', current: false, inUse: true }), 'inUse');
  assert.equal(dimStyleDeleteBlockReason({ ...styleRow, name: 'Detail', current: false }), null);
  assert.equal(dimStyleDeleteBlockReason(null), null);
  assert.equal(dimStyleDeleteReasonKey('standard'), 'dim_style.standard_undeletable');
  assert.equal(dimStyleDeleteReasonKey('current'), 'dim_style.current_undeletable');
  assert.equal(dimStyleDeleteReasonKey('inUse'), 'dim_style.in_use_undeletable');

  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  assert.ok(dialog.includes('dimensionStyleRows(shell.status)'));
  assert.ok(dialog.includes('currentDimensionStyle(styles)'));
  assert.ok(dialog.includes('filterDimStyleRows(styles, listFilter)'));
  assert.ok(dialog.includes("dimStyleListFilterPending('inUse', styles)"));
  // Loading is a real state, not painted as "no drawing is open".
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes("{t(loading ? 'field.loading' : 'dim_style.no_document')}"));
  assert.ok(dialog.includes("'field.loading'"));
  assert.ok(dialog.includes("'dim_style.no_document'"));
  assert.ok(dialog.includes("t('dim_style.empty')"));
  assert.ok(dialog.includes("t('dim_style.list_in_use_empty')"));
  assert.ok(dialog.includes('className="dim-style__notice" role="status"'));
  assert.ok(dialog.includes("t('dim_style.current_style'"));
  assert.ok(dialog.includes("t('dim_style.styles')"));
  assert.ok(dialog.includes("t('dim_style.preview_of'"));
  assert.ok(dialog.includes("t('dim_style.description')"));
  assert.ok(dialog.includes('aria-pressed={style.name === selected}'));
  assert.ok(dialog.includes("aria-current={style.current ? 'true' : undefined}"));
  assert.ok(dialog.includes('aria-haspopup="menu"'));
  assert.ok(dialog.includes('data-style-name={style.name}'));
  assert.ok(dialog.includes("data-autofocus={style.name === selected ? 'true' : undefined}"));
  assert.ok(dialog.includes('title={style.name}'));
  assert.ok(dialog.includes('disabled={disabled}'));
  assert.ok(dialog.includes('onDoubleClick={openModify}'));
  assert.ok(dialog.includes('onContextMenu={event => { openRowMenu(style, event); }}'));
  assert.ok(dialog.includes('onKeyDown={event => { openRowMenuFromKeyboard(style, event); }}'));
  assert.ok(dialog.includes('const pending = dimStyleListFilterPending(filter.id, styles);'));
  assert.ok(dialog.includes('<option key={filter.id} value={filter.id} disabled>'));
  assert.ok(dialog.includes("t('dim_style.pending_tip')"));
});

test('new, rename, delete, set-current, modify and compare use the real DIMSTYLE commands through one funnel', async () => {
  assert.equal(dimStyleSetCommand(' Standard '), 'DIMSTYLE SET Standard');
  assert.equal(dimStyleSetCommand('My Style'), 'DIMSTYLE SET My Style');
  assert.equal(dimStyleSetCommand(''), null);
  assert.equal(dimStyleSetCommand('a"b'), null);
  assert.equal(dimStyleSetCommand('a\nb'), null);
  assert.equal(dimStyleNewCommand('Detail', 'Standard'), 'DIMSTYLE NEW Detail Standard');
  assert.equal(dimStyleNewCommand('My Style', 'Standard'), 'DIMSTYLE NEW "My Style" Standard');
  assert.equal(dimStyleNewCommand('Detail'), 'DIMSTYLE NEW Detail');
  assert.equal(dimStyleNewCommand('', 'Standard'), null);
  assert.equal(dimStyleNewCommand('Detail', 'Bad"Base'), null);
  assert.equal(dimStyleRenameCommand('Detail', 'Dash'), 'DIMSTYLE RENAME Detail Dash');
  assert.equal(dimStyleRenameCommand('My Style', 'Dash Copy'), 'DIMSTYLE RENAME "My Style" "Dash Copy"');
  assert.equal(dimStyleRenameCommand('Detail', 'Bad"Name'), null);
  assert.equal(dimStyleDeleteCommand('Detail'), 'DIMSTYLE DELETE Detail');
  assert.equal(dimStyleDeleteCommand('My Style'), 'DIMSTYLE DELETE "My Style"');
  assert.equal(dimStyleDeleteCommand('a"b'), null);
  assert.equal(dimStyleNameErrorKey('', []), 'dim_style.error.required');
  assert.equal(dimStyleNameErrorKey('  ', []), 'dim_style.error.required');
  assert.equal(dimStyleNameErrorKey('a"b', []), 'dim_style.error.invalid_name');
  assert.equal(dimStyleNameErrorKey('a\nb', []), 'dim_style.error.invalid_name');
  assert.equal(dimStyleNameErrorKey('standard', ['Standard']), 'dim_style.error.duplicate');
  assert.equal(dimStyleNameErrorKey('STANDARD', ['Standard'], 'Standard'), null);
  assert.equal(dimStyleNameErrorKey('Detail', ['Standard']), null);

  const draft = dimStyleDraft(styleRow);
  assert.deepEqual(dimStyleModifyPlan(styleRow, draft), { assignments: [], errorKey: null, changed: false });
  const plan = dimStyleModifyPlan(styleRow, { ...draft, textHeight: '3.5', decimals: '2' });
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.deepEqual(plan.assignments, [['DIMTXT', '3.5'], ['DIMDEC', '2']]);
  assert.equal(dimStyleModifyCommand('Standard', plan.assignments),
    'DIMSTYLE MODIFY Standard DIMTXT 3.5 DIMDEC 2');
  assert.equal(dimStyleModifyCommand('My Style', [['DIMTXT', '4']]),
    'DIMSTYLE MODIFY "My Style" DIMTXT 4');
  assert.equal(dimStyleModifyCommand('Standard', []), null);
  assert.equal(dimStyleModifyCommand('a"b', [['DIMTXT', '4']]), null);
  const invalid = dimStyleModifyPlan(styleRow, { ...draft, textHeight: '0', arrowSize: '3' });
  assert.equal(invalid.errorKey, 'dim_style.error.positive');
  assert.equal(invalid.changed, false);
  assert.deepEqual(invalid.assignments, [], 'an invalid draft never builds a partial command');

  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  // Only the real command funnel plus the read-only status projection; no
  // second channel and no local current mirror.
  const shellMembers = [...dialog.matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(shellMembers)].sort(), ['status', 'submitCommand'].sort());
  assert.equal((dialog.match(/await shell\.submitCommand\(/g) ?? []).length, 1);
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('const line = dimStyleNewCommand(name, newBase || null);'));
  assert.ok(dialog.includes('await run(line, name)'));
  assert.ok(dialog.includes('const line = dimStyleRenameCommand(selectedStyle.name, next);'));
  assert.ok(dialog.includes('await run(line, next)'));
  assert.ok(dialog.includes('await run(dimStyleDeleteCommand(selectedStyle.name), null)'));
  assert.ok(dialog.includes('await run(dimStyleSetCommand(selectedStyle.name))'));
  assert.ok(dialog.includes('const line = dimStyleModifyCommand(selectedStyle.name, plan.assignments);'));
  assert.ok(dialog.includes('if (await run(line)) {'));
  assert.ok(dialog.includes('if (busy) return false;'));
  assert.ok(dialog.includes("setError(t('dim_style.error.failed', { reason: reasonText(reason) }))"));
  assert.ok(dialog.includes('setBusy(false)'));
  assert.ok(dialog.includes('if (nameError !== null)'));
  assert.ok(dialog.includes('const nameError = dimStyleNameErrorKey(newName, styles.map(style => style.name));'));
  assert.ok(dialog.includes('const nameError = dimStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);'));
  assert.ok(dialog.includes('if (next === selectedStyle.name)'));
  assert.ok(dialog.includes('if (busy || !selectedStyle || deleteBlockReason !== null) return;'));
  assert.ok(dialog.includes('if (busy || !selectedStyle || selectedStyle.current) return;'));
  assert.ok(dialog.includes('if (busy || !selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;'));
  assert.ok(dialog.includes('dimStyleDeleteBlockReason(selectedStyle)'));
  assert.ok(dialog.includes('pendingKey: dimStyleDeleteReasonKey(reason)'));
  assert.ok(dialog.includes('dimStyleCompareRows(current, selectedStyle)'));

  // Draft edits and field typing never write; only explicit commands do.
  const changeStart = dialog.indexOf('function changeDraft');
  const submitNewStart = dialog.indexOf('async function submitNew');
  assert.ok(changeStart > 0 && submitNewStart > changeStart);
  const changeSlice = dialog.slice(changeStart, submitNewStart);
  assert.equal(changeSlice.includes('submitCommand'), false);
  assert.equal(changeSlice.includes('run('), false);

  // Compare stays read-only and dispatches no command.
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  assert.equal(compare.includes('submitCommand'), false, 'Compare is read-only');
  assert.ok(compare.includes('navigator.clipboard'));
  assert.ok(compare.includes('clipboard.writeText'));
  assert.ok(compare.includes("t('dim_style.compare.readonly')"));
  assert.ok(compare.includes("t('dim_style.compare.copy')"));
  assert.ok(compare.includes('disabled={!compareStyle || !withStyle}'));
  const detail = { ...styleRow, name: 'Detail', current: false, textHeight: 3.5, arrowSize: 4, suppressExt1: true };
  const rows = dimStyleCompareRows(detail, styleRow);
  assert.deepEqual(rows.map(row => row.variable), ['DIMASZ', 'DIMSE1', 'DIMTXT']);
  assert.equal(rows[0].compareValue, '4');
  assert.equal(rows[0].withValue, '2.5');
  assert.equal(dimStyleCompareDisplayValue('suppressExt1', 'true'), 'ON');
  assert.equal(dimStyleCompareDisplayValue('suppressExt1', 'false'), 'OFF');
  assert.deepEqual(dimStyleCompareRows(styleRow, styleRow), []);
  const translate = (key, params) => (params ? `${key}(${JSON.stringify(params)})` : key);
  const report = dimStyleCompareText('Detail', 'Standard', rows, translate);
  assert.ok(report.includes('dim_style.compare.heading'));
  assert.ok(report.includes('dim_style.compare.with'));
  assert.ok(report.includes('\tDIMASZ\t4\t2.5'));
  assert.ok(report.includes('\tDIMSE1\tON\tOFF'));
});

test('modal focus, Tab containment, nested Compare, Escape/backdrop and busy-close stay guarded', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="dim-style-heading"'));
  assert.ok(dialog.includes('aria-hidden={compareTarget !== null || undefined}'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('ref={dialogRef}'));
  assert.ok(dialog.includes('data-testid="dimension-style"'));

  // Tab is trapped inside the active modal card (Compare owns the trap while
  // it is the frontmost nested dialog).
  assert.ok(dialog.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'));
  for (const selector of [
    "'button:not([disabled])'",
    "'[href]'",
    "'input:not([disabled])'",
    "'select:not([disabled])'",
    "'textarea:not([disabled])'",
    '\'[tabindex]:not([tabindex="-1"])\'',
  ]) {
    assert.ok(dialog.includes(selector), `missing focusable selector ${selector}`);
  }
  assert.ok(dialog.includes('if (event.key === \'Tab\') {'));
  assert.ok(dialog.includes('trapTabKey(event, compareTarget !== null ? compareDialogRef.current : dialogRef.current);'));
  assert.ok(dialog.includes('if (event.shiftKey && (!inside || activeElement === first))'));
  assert.ok(dialog.includes('last.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('first.focus({ preventScroll: true });'));

  // Escape closes Compare first, then leaves Modify, then cancels an inline
  // form, then closes the manager; a write in flight blocks all of them.
  const keyStart = dialog.indexOf('const onKeyDown = (event: KeyboardEvent) => {');
  const keyEnd = dialog.indexOf("window.addEventListener('keydown', onKeyDown, true);", keyStart);
  assert.ok(keyStart > 0 && keyEnd > keyStart);
  const keySlice = dialog.slice(keyStart, keyEnd);
  assert.ok(keySlice.includes('if (event.isComposing) return;'));
  assert.ok(keySlice.includes("if (event.key !== 'Escape') {"));
  assert.ok(keySlice.includes('if (event.defaultPrevented || menu !== null) return;'));
  const busyIndex = keySlice.indexOf('if (busy) return;');
  const compareIndex = keySlice.indexOf('if (compareTarget !== null) {');
  const modifyIndex = keySlice.indexOf("if (view === 'modify') {");
  const modeIndex = keySlice.indexOf("if (mode !== 'none') {");
  const closeIndex = keySlice.indexOf('requestClose();');
  assert.ok(busyIndex > 0 && busyIndex < compareIndex && compareIndex < modifyIndex
    && modifyIndex < modeIndex && modeIndex < closeIndex,
    'Escape order: busy lock -> Compare -> Modify -> inline form -> manager close');
  assert.ok(keySlice.includes('closeCompare();'));
  assert.ok(keySlice.includes('cancelModify();'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes('}, [onClose, compareTarget, view, mode, menu, busy]);'));
  assert.ok(dialog.includes('function requestClose(): void {\n    if (busy) return;\n    onClose();\n  }'));
  assert.ok(dialog.includes('function closeHeader(): void {\n    if (busy) return;\n    if (view === \'modify\') cancelModify();\n    else onClose();\n  }'));
  assert.ok(dialog.includes('function cancelModify() {\n    if (busy) return;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));

  const closeIndexAt = dialog.indexOf("label={t('dialog.options.close')}");
  assert.ok(closeIndexAt > 0);
  const closeSlice = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndexAt), dialog.indexOf('/>', closeIndexAt) + 2);
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={closeHeader}'));
  const footerCloseIndex = dialog.lastIndexOf("t('dialog.options.close')");
  const footerClose = buttonSliceAt(dialog, footerCloseIndex);
  assert.ok(footerClose.includes('disabled={busy}'));
  assert.ok(footerClose.includes('title={busyTitle}'));
  assert.ok(footerClose.includes('onClick={requestClose}'));

  // Busy locks every inline form control and the pending write buttons.
  assert.ok(dialog.includes("const busyTitle = busy ? t('linux.busy') : undefined;"));
  assert.ok((dialog.match(/title=\{busyTitle\}/g) ?? []).length >= 8);
  assert.ok((dialog.match(/disabled=\{busy\}/g) ?? []).length >= 10);
  assert.ok(dialog.includes('disabled={busy || deleteBlockReason !== null}'));
  const setCurrentAt = dialog.indexOf("{t('dim_style.set_current')}");
  const setCurrentButton = buttonSliceAt(dialog, setCurrentAt);
  assert.ok(setCurrentButton.includes('disabled={disabled || !selectedStyle || selectedStyle.current}'));
  assert.ok(setCurrentButton.includes('title={setCurrentTitle}'));
  const newAt = dialog.indexOf("{t('dim_style.new')}", setCurrentAt);
  const newButton = buttonSliceAt(dialog, newAt);
  assert.ok(newButton.includes('disabled={disabled || styles.length === 0}'));
  assert.ok(newButton.includes('title={disabled || styles.length === 0 ? disabledTitle : undefined}'));
  const modifyAt = dialog.indexOf("{t('dim_style.modify')}", newAt);
  const modifyButton = buttonSliceAt(dialog, modifyAt);
  assert.ok(modifyButton.includes('disabled={disabled || !selectedStyle}'));
  assert.ok(modifyButton.includes('title={disabled || !selectedStyle ? disabledTitle : undefined}'));
  const overrideAt = dialog.indexOf("{t('dim_style.override')}", modifyAt);
  const overrideButton = buttonSliceAt(dialog, overrideAt);
  assert.ok(overrideButton.includes('disabled data-pending="true"'));
  assert.ok(overrideButton.includes("title={t('dim_style.pending_tip')}"));
  const compareAt = dialog.indexOf("{t('dim_style.compare')}", overrideAt);
  const compareButton = buttonSliceAt(dialog, compareAt);
  assert.ok(compareButton.includes('disabled={disabled || styles.length === 0}'));
  assert.ok(compareButton.includes('title={disabled || styles.length === 0 ? disabledTitle : undefined}'));
  assert.ok(dialog.includes("t('dim_style.help')"));
  assert.ok(dialog.includes('disabled data-pending="true" title={t(\'dim_style.pending_tip\')}'));

  // Initial focus prefers the selected row, then the first live control; the
  // opener gets focus back only when it is still connected.
  assert.ok(dialog.includes("const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;"));
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('[data-autofocus=\"true\"]:not(:disabled)')"));
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('[data-style-name]:not(:disabled)')"));
  assert.ok(dialog.includes("root?.querySelector<HTMLElement>('button:not(:disabled)')"));
  assert.ok(dialog.includes('previous.isConnected'));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('if (mode === \'new\') newNameRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(dialog.includes('renameNameRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(dialog.includes('renameNameRef.current?.select?.();'));

  // Entering Modify focuses the active tab; returning to the manager restores
  // focus to the selected row.
  assert.ok(dialog.includes('dialogRef.current?.querySelector<HTMLElement>(\'[role="tab"][aria-selected="true"]:not(:disabled)\')'));
  assert.ok(dialog.includes('previousViewRef.current === \'modify\''));

  // Nested Compare dialog: focus moves to its first select, has its own dialog
  // semantics and restores the opener on close.
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  assert.ok(compare.includes('readonly dialogRef?: React.Ref<HTMLElement>;'));
  assert.ok(compare.includes('ref={dialogRef}'));
  assert.ok(compare.includes('role="dialog"'));
  assert.ok(compare.includes('aria-modal="true"'));
  assert.ok(compare.includes('aria-labelledby="dim-style-compare-heading"'));
  assert.ok(compare.includes('firstSelectRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(compare.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes('dialogRef={compareDialogRef}'));
  assert.ok(dialog.includes('onClose={closeCompare}'));
  assert.ok(dialog.includes('compareOpenerRef.current = document.activeElement instanceof HTMLElement ? document.activeElement : null;'));
  assert.ok(dialog.includes('opener.focus({ preventScroll: true })'));

  // Modify tabs keep roving tabindex/ARIA and the write buttons lock while busy.
  assert.ok(modify.includes('role="tablist"'));
  assert.ok(modify.includes('role="tab"'));
  assert.ok(modify.includes('role="tabpanel"'));
  assert.ok(modify.includes('aria-selected={selected}'));
  assert.ok(modify.includes('aria-controls="dim-style-tabpanel"'));
  assert.ok(modify.includes('aria-labelledby={`dim-style-tab-${activeTab}`}'));
  assert.ok(modify.includes('tabIndex={selected ? 0 : -1}'));
  assert.ok(modify.includes('onKeyDown={event => onTabKeyDown(event, index)}'));
  assert.ok(modify.includes('if (disabled) return;'));
  const okAt = modify.indexOf("{t('dim_style.ok')}");
  const okButton = buttonSliceAt(modify, okAt);
  assert.ok(okButton.includes('disabled={disabled || !plan.changed || plan.errorKey !== null}'));
  assert.ok(okButton.includes('aria-busy={busy || undefined}'));
  assert.ok(okButton.includes("t('linux.busy')"));
  assert.ok(okButton.includes('plan.errorKey !== null'));
  const modifyCancelAt = modify.indexOf("{t('dialog.options.cancel')}", okAt);
  const modifyCancel = buttonSliceAt(modify, modifyCancelAt);
  assert.ok(modifyCancel.includes('disabled={busy}'));
  assert.ok(modifyCancel.includes("t('linux.busy')"));
  const modifyHelpAt = modify.indexOf("{t('dim_style.help')}", modifyCancelAt);
  const modifyHelp = buttonSliceAt(modify, modifyHelpAt);
  assert.ok(modifyHelp.includes('disabled data-pending="true"'));
  assert.ok(modifyHelp.includes("title={t('dim_style.pending_tip')}"));
});

test('fields, validation, long-name/font-name ellipsis titles and aria wiring are closed', async () => {
  const draft = dimStyleDraft(styleRow);
  for (const [field, value, key] of [
    ['textHeight', '0', 'dim_style.error.positive'],
    ['textHeight', 'abc', 'dim_style.error.number'],
    ['arrowSize', '-1', 'dim_style.error.positive'],
    ['scale', '-1', 'dim_style.error.nonnegative'],
    ['scale', '0', null],
    ['extOffset', '-0.1', 'dim_style.error.nonnegative'],
    ['decimals', '9', 'dim_style.error.decimals_range'],
    ['decimals', '2.5', 'dim_style.error.integer'],
    ['linearFactor', '0', 'dim_style.error.nonzero'],
    ['linearFactor', '-2', null],
    ['textVertical', '5', 'dim_style.error.text_vertical_range'],
    ['textStyleName', '', 'dim_style.error.value'],
    ['textStyleName', 'Notes', null],
    ['postfix', 'a"b', 'dim_style.error.value'],
    ['suppressExt1', 'maybe', 'dim_style.error.value'],
    ['zeroSuppression', '3.5', 'dim_style.error.integer'],
    ['textFit', '99999', 'dim_style.error.integer_range'],
    ['dimLineIncrement', '0', 'dim_style.error.positive'],
    ['dimLineExtension', '-1', 'dim_style.error.nonnegative'],
    ['textVerticalPosition', 'x', 'dim_style.error.number'],
    ['dimLineLinetype', 'DASHED', null],
    ['arrowBlock1', '', null],
  ]) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  assert.ok(DIM_STYLE_FIELDS.length > 0);
  assert.ok(DIM_STYLE_SELECT_FIELDS.length > 0);
  assert.ok(DIM_STYLE_BOOLEAN_FIELDS.length > 0);
  for (const field of [...DIM_STYLE_FIELDS.map(spec => spec.key), ...DIM_STYLE_SELECT_FIELDS.map(spec => spec.key)]) {
    assert.equal(typeof dimStyleFieldLabelKey(field), 'string');
  }
  assert.equal(dimStyleFieldErrorKey('textHeight', ' 3.5 '), null);
  const changed = dimStyleModifyPlan(styleRow, { ...draft, textHeight: '3.5', textGap: '-0.625' });
  assert.equal(changed.errorKey, null);
  assert.deepEqual(changed.assignments, [['DIMTXT', '3.5'], ['DIMGAP', '-0.625']]);

  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const modifyA2 = await readModule('components/DimensionStyleModifyA2.tsx');
  const modifyA3 = await readModule('components/DimensionStyleModifyA3.tsx');
  const compare = await readModule('components/DimensionStyleCompare.tsx');

  // Form/field semantics.
  assert.ok(modify.includes('role="tablist"'));
  assert.ok(modify.includes('role="tabpanel"'));
  assert.ok(modify.includes("aria-label={t('dim_style.modify_title', { name: style.name })}"));
  assert.ok(modify.includes("entry.control === 'postfix'"));
  assert.ok(modify.includes('aria-readonly="true"'));
  assert.ok(modify.includes('aria-invalid={errorKey !== null || undefined}'));
  assert.ok(modify.includes('title={value || undefined}'));
  assert.ok(modify.includes('aria-label={t(\'dim_style.text_style_browse\')}'));
  assert.ok(modify.includes('title={t(\'dim_style.text_style_browse_title\')}'));
  assert.ok(modify.includes("t('dim_style.postfix.custom_label')"));
  assert.ok(modify.includes('role="radiogroup"'));
  assert.ok(modify.includes('role="group"'));
  assert.ok(modify.includes("const modeError = dimStyleFieldErrorKey('textFill', mode);"));
  assert.ok(modify.includes("dimStyleFieldErrorKey('textFillColor', draft.textFillColor)"));
  assert.ok(modify.includes('aria-invalid={modeError !== null || undefined}'));
  assert.ok(modify.includes('{plan.errorKey !== null ? ('));
  assert.ok(modify.includes('role="alert">{t(plan.errorKey)}</p>'));
  assert.ok(modify.includes('{error !== null ? <p className="dim-style__error dim-style__error--modify" role="alert">{error}</p> : null}'));
  assert.ok(modifyA2.includes('data-control="altPostfix"'));
  assert.ok(modifyA2.includes('data-control="toleranceMethod"'));
  assert.ok(modifyA2.includes('aria-label={t(ariaLabelKey)}'));
  assert.ok(modifyA3.includes('data-control="scaleForFeatures"'));
  assert.ok(modifyA3.includes('aria-label={t(\'dim_style.field.scale\')}'));
  assert.ok(modifyA3.includes('aria-invalid={scaleError !== null || undefined}'));
  assert.ok(modifyA3.includes('const scaleLocked = disabled || annotative;'));

  // Long style/font names ellipsize in CSS and keep the full value in title.
  assert.ok(dialog.includes('title={style.name}'));
  assert.ok(dialog.includes('title={headerTitle}'));
  assert.ok(dialog.includes('title={selectedStyle?.name ?? undefined}'));
  assert.ok(dialog.includes('title={busyTitle ?? (newBase || undefined)}'));
  assert.ok(modify.includes('title={style.name}'));
  assert.ok(compare.includes('title={compareName || undefined}'));
  assert.ok(compare.includes('title={withName || undefined}'));
  assert.ok(compare.includes('title={compareName}'));
  assert.ok(compare.includes('title={withName}'));
  assert.ok(compare.includes('aria-label={t(\'dim_style.compare.summary\', { compare: compareName, with: withName })}'));
  assert.ok(compare.includes('role="status"'));
  assert.ok(compare.includes('role="alert"'));
  assert.ok(DIM_STYLE_TABS.length > 0);
  for (const tab of DIM_STYLE_TABS) {
    assert.equal(typeof en[tab.labelKey], 'string', tab.labelKey);
    assert.equal(typeof zh[tab.labelKey], 'string', tab.labelKey);
  }
});

test('sources stay free of CJK/product/dev notes, new keys, extra I/O and status writes', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const modifyA2 = await readModule('components/DimensionStyleModifyA2.tsx');
  const modifyA3 = await readModule('components/DimensionStyleModifyA3.tsx');
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  const css = await readModule('components/dimension-style.css');
  const model = await readModule('properties/dimension-style.ts');
  const layout = await readModule('properties/dimension-style-layout.ts');
  const compareModel = await readModule('properties/dimension-style-compare.ts');
  const modules = { dialog, modify, modifyA2, modifyA3, compare, css, model, layout, compareModel };
  for (const [name, source] of Object.entries(modules)) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${name}: product name`);
  }
  for (const name of ['dialog', 'modify', 'modifyA2', 'modifyA3', 'compare', 'model', 'compareModel']) {
    assert.equal(DIRECT_IO.test(stripComments(modules[name])), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(stripComments(modules[name])), false, `${name}: status write`);
  }
  assert.equal(/shell\.status\s*=/.test(stripComments(dialog)), false, 'no local mirror of host status');
  assert.equal(/navigator\.clipboard/.test(dialog), false, 'the manager itself copies nothing');

  // Every static key the dialog/model reads exists in both catalogs; the
  // dim_style namespace agrees key-for-key between locales (no count pinned,
  // no new key added by this hardening pass).
  const keys = new Set();
  for (const source of [dialog, modify, modifyA2, modifyA3, compare, model, compareModel]) {
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) keys.add(match[1]);
    for (const match of source.matchAll(/'(dim_style\.[A-Za-z0-9_.]+)'/g)) keys.add(match[1]);
  }
  for (const filter of DIM_STYLE_LIST_FILTERS) keys.add(filter.labelKey);
  for (const tab of DIM_STYLE_TABS) keys.add(tab.labelKey);
  for (const field of [...DIM_STYLE_FIELDS.map(spec => spec.key), ...DIM_STYLE_SELECT_FIELDS.map(spec => spec.key)]) {
    keys.add(dimStyleFieldLabelKey(field));
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name in ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name in ${key}`);
  }
  const scoped = key => key.startsWith('dim_style.');
  assert.deepEqual(
    Object.keys(en).filter(scoped).sort(),
    Object.keys(zh).filter(scoped).sort(),
    'dim_style keys match between locales',
  );
  for (const key of ['linux.busy', 'field.loading', 'dialog.options.close', 'dialog.options.cancel']) {
    assert.ok(en[key]?.trim(), `en missing ${key}`);
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
  }
});

test('CSS stays scoped, ellipsizes long names and keeps >=22px targets without overflow', async () => {
  const css = await readModule('components/dimension-style.css');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 40, 'the stylesheet was parsed');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.dim-style'), `unscoped selector: ${selector}`);
  }

  // Dialog box is viewport-bounded with internal scrolling; the three-column
  // manager and the two-column Modify body collapse on narrow windows.
  const root = declarationsFor(css, '.dim-style');
  assert.equal(root.width, 'min(521px, calc(100vw - 32px))');
  assert.equal(root.overflow, 'hidden');
  const body = declarationsFor(css, '.dim-style__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.equal(declarationsFor(css, '.dim-style--manager').width, 'min(521px, calc(100vw - 32px))');
  assert.equal(declarationsFor(css, '.dim-style--modify').width, 'min(566px, calc(100vw - 32px))');
  assert.equal(declarationsFor(css, '.dim-style--compare').width, 'min(580px, calc(100vw - 32px))');
  const manager = declarationsFor(css, '.dim-style__manager');
  assert.equal(manager['grid-template-columns'], 'minmax(160px, 192px) minmax(0, 1fr) 112px');
  assert.equal(declarationsFor(css, '.dim-style__manager-left')['min-width'], '0');
  assert.equal(declarationsFor(css, '.dim-style__manager-center')['min-width'], '0');
  assert.equal(declarationsFor(css, '.dim-style__manager-actions')['min-width'], '0');
  assert.equal(declarationsFor(css, '.dim-style__modify-body')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.dim-style__list')['max-height'], '210px');
  assert.equal(declarationsFor(css, '.dim-style__list')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.dim-style__compare-table-wrap')['overflow'], 'auto');
  assert.equal(declarationsFor(css, '.dim-style__compare-table-wrap')['max-height'], '300px');
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.match(css, /@media \(max-width: 620px\) \{[\s\S]*\.dim-style__manager \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 620px\) \{[\s\S]*\.dim-style__modify-body \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 620px\) \{[\s\S]*\.dim-style__group-grid \{ grid-template-columns: minmax\(0, 1fr\); \}/);

  // Every interactive surface meets the 22px floor (xs buttons included).
  const button = declarationsFor(css, '.dim-style .ui-button');
  assert.ok(px(button['min-height']) >= 22, 'dialog buttons min-height');
  assert.ok(px(button['min-width']) >= 22, 'dialog buttons min-width');
  const icon = declarationsFor(css, '.dim-style .ui-icon-button');
  assert.ok(px(icon['min-height']) >= 22, 'icon buttons min-height');
  assert.ok(px(icon['min-width']) >= 22, 'icon buttons min-width');
  assert.ok(px(declarationsFor(css, '.dim-style__row')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.dim-style__tab')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.dim-style__check')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.dim-style__radio')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.dim-style__field-row .ui-button')['min-width']) >= 22);
  for (const selector of [
    '.dim-style__inline-field input',
    '.dim-style__inline-field select',
    '.dim-style__field input',
    '.dim-style__field select',
    '.dim-style__compare-field select',
  ]) {
    assert.ok(px(declarationsFor(css, selector)['min-height']) >= 22, selector);
  }

  // Long style names, preview headings and selects ellipsize with a full title
  // in the component; long confirm/summary/table text wraps instead of widening.
  for (const selector of ['.dim-style__row-name', '.dim-style__preview-title', '.dim-style__head h2']) {
    const rule = declarationsFor(css, selector);
    assert.equal(rule.overflow, 'hidden', selector);
    assert.equal(rule['text-overflow'], 'ellipsis', selector);
    assert.equal(rule['white-space'], 'nowrap', selector);
  }
  for (const selector of ['.dim-style__field select', '.dim-style__inline-field select', '.dim-style__compare-field select']) {
    const rule = declarationsFor(css, selector);
    assert.equal(rule.overflow, 'hidden', selector);
    assert.equal(rule['text-overflow'], 'ellipsis', selector);
    assert.equal(rule['white-space'], 'nowrap', selector);
  }
  assert.equal(declarationsFor(css, '.dim-style__confirm span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.dim-style__compare-summary > span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.dim-style__compare-table td')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.dim-style__current')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.dim-style__description')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.dim-style__error')['overflow-wrap'], 'anywhere');
});
