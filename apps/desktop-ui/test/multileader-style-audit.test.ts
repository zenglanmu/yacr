// Multileader Style Manager + Modify Multileader Style audit: stored rows /
// current / filter / New / Rename / Delete / Modify, draft validation and the
// real `MLEADERSTYLE` argument channel (`SET`/`NEW`/`RENAME`/`DELETE`/`MODIFY`),
// loading / no-document / empty / command-error / busy states, long-name and
// text-style-name ellipsis + title, buttons/titles/aria/disabled, focus/Tab/
// Escape/backdrop/busy-close and the nested Modify body and Text Style
// hand-off, scoped CSS with >=22px touch targets and narrow-window scrolling,
// catalog-key closure with no hard-coded CJK/product copy or new keys, and no
// extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  MLEADER_BLOCK_CONNECTIONS,
  MLEADER_CONTENT_TYPES,
  MLEADER_PATH_TYPES,
  MLEADER_STYLE_FIELDS,
  MLEADER_STYLE_LIST_FILTERS,
  MLEADER_STYLE_MANAGER_ACTIONS,
  MLEADER_STYLE_NUMERIC_FIELDS,
  MLEADER_STYLE_TEXT_FIELDS,
  MLEADER_TEXT_ANGLES,
  currentMLeaderStyle,
  filterMLeaderStyleRows,
  mleaderStyleDeleteBlockKey,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleFieldErrorKey,
  mleaderStyleIsStandard,
  mleaderStyleListFilterPending,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNameToken,
  mleaderStyleNewCommand,
  mleaderStyleOptionKey,
  mleaderStylePreviewRows,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleSetCommand,
  mleaderStyleUsageCountsKnown,
} from '../src/properties/mleader-style.ts';
import {
  MLEADER_STYLE_TABS,
  mleaderStyleGroupRows,
  mleaderStyleRowDisabled,
  mleaderStyleTab,
  mleaderStyleTabForField,
} from '../src/properties/mleader-style-layout.ts';
import { isMLeaderStyleArgument } from '../src/commands/argument-mleader-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

const styleRow = {
  name: 'Standard',
  current: true,
  pathType: 'STRAIGHT',
  contentType: 2,
  textStyleName: 'Standard',
  textAngleType: 'HORIZONTAL',
  blockConnection: 0,
  inUse: false,
  usageCount: 0,
};
const plainRow = { ...styleRow, name: 'Detail', current: false };
const legacyRow = { name: 'Legacy', current: false };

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

function buttonSliceAt(dialog, index) {
  const start = dialog.lastIndexOf('<Button', index);
  const end = dialog.indexOf('</Button>', index);
  assert.ok(start >= 0 && end > start, 'expected a complete Button element');
  return dialog.slice(start, end + '</Button>'.length);
}

test('stored rows, current style, filters and delete protection stay host-driven', () => {
  assert.deepEqual(mleaderStyleRows(null), []);
  assert.deepEqual(mleaderStyleRows({}), []);
  assert.deepEqual(mleaderStyleRows({ mleaderStyles: [styleRow, plainRow] }).map(row => row.name), ['Standard', 'Detail']);
  assert.equal(currentMLeaderStyle([styleRow, plainRow]), styleRow);
  assert.equal(currentMLeaderStyle([plainRow]), null);
  assert.equal(mleaderStyleIsStandard(' standard '), true);
  assert.equal(mleaderStyleIsStandard('Standard 1'), false);

  assert.equal(mleaderStyleDeleteBlockKey({ ...styleRow, current: false }), 'mleader_style.standard_undeletable');
  assert.equal(mleaderStyleDeleteBlockKey({ ...styleRow, name: 'Mine', current: true }), 'mleader_style.current_undeletable');
  assert.equal(mleaderStyleDeleteBlockKey({ ...plainRow, inUse: true, usageCount: 2 }), 'mleader_style.in_use_undeletable');
  assert.equal(mleaderStyleDeleteBlockKey(legacyRow), null, 'an older host has no usage evidence to block on');
  assert.equal(mleaderStyleDeleteBlockKey({ ...plainRow, inUse: false, usageCount: 0 }), null);
  assert.equal(mleaderStyleDeleteBlockKey({ ...plainRow, inUse: true, usageCount: 0 }), null,
    'an inconsistent pair is not real usage evidence');

  assert.equal(mleaderStyleUsageCountsKnown([styleRow, plainRow]), true);
  assert.equal(mleaderStyleUsageCountsKnown([legacyRow]), false);
  assert.equal(mleaderStyleListFilterPending('all', [legacyRow]), false);
  assert.equal(mleaderStyleListFilterPending('inUse', [legacyRow]), true);
  assert.equal(filterMLeaderStyleRows([legacyRow], 'inUse').length, 1, 'legacy filter is a pending no-op');
  const counted = [
    { ...styleRow, current: true, inUse: false, usageCount: 0 },
    { ...plainRow, inUse: true, usageCount: 3 },
  ];
  assert.equal(mleaderStyleListFilterPending('inUse', counted), false);
  assert.deepEqual(filterMLeaderStyleRows(counted, 'inUse').map(row => row.name), ['Detail']);
  assert.deepEqual(MLEADER_STYLE_LIST_FILTERS.map(filter => [filter.id, filter.pendingKey]), [
    ['all', null], ['inUse', 'mleader_style.list_pending'],
  ]);
  assert.deepEqual(MLEADER_STYLE_MANAGER_ACTIONS.map(action => action.id),
    ['setCurrent', 'new', 'modify', 'delete']);

  const draft = mleaderStyleDraft(styleRow);
  assert.deepEqual(Object.keys(draft).sort(), [...MLEADER_STYLE_FIELDS].sort());
  const preview = mleaderStylePreviewRows(draft);
  assert.equal(preview.length, 31);
  assert.deepEqual(preview.map(row => row.field), MLEADER_STYLE_FIELDS);
  assert.equal(preview.find(row => row.field === 'pathType').optionKey, 'mleader_style.path.straight');
  assert.equal(preview.find(row => row.field === 'contentType').optionKey, 'mleader_style.content.mtext');
  const bad = mleaderStylePreviewRows({ ...draft, pathType: 'CURVED' });
  assert.equal(bad.find(row => row.field === 'pathType').optionKey, null);
  assert.equal(bad.find(row => row.field === 'pathType').value, 'CURVED');
});

test('name/field validation closes over the host grammar and command builders', () => {
  assert.equal(mleaderStyleNameErrorKey('', []), 'mleader_style.error.required');
  assert.equal(mleaderStyleNameErrorKey('   ', []), 'mleader_style.error.required');
  assert.equal(mleaderStyleNameErrorKey('a"b', []), 'mleader_style.error.invalid_name');
  assert.equal(mleaderStyleNameErrorKey('a\tb', []), 'mleader_style.error.invalid_name');
  assert.equal(mleaderStyleNameErrorKey('Detail', ['standard', 'detail']), 'mleader_style.error.duplicate');
  assert.equal(mleaderStyleNameErrorKey('detail', ['Standard', 'Detail'], 'Detail'), null,
    'rename may keep the current style name (case-insensitive)');
  assert.equal(mleaderStyleNameErrorKey('Standard', ['Standard', 'Detail'], 'Detail'), 'mleader_style.error.duplicate');
  assert.equal(mleaderStyleNameToken('Detail 1'), '"Detail 1"');
  assert.equal(mleaderStyleNameToken('Detail'), 'Detail');
  assert.equal(mleaderStyleNameToken(''), null);
  assert.equal(mleaderStyleNameToken('a"b'), null);

  const set = mleaderStyleSetCommand('Detail 1');
  const created = mleaderStyleNewCommand('Detail 1', 'Standard');
  const createdBare = mleaderStyleNewCommand('Detail', null);
  const renamed = mleaderStyleRenameCommand('Old', 'New Name');
  const deleted = mleaderStyleDeleteCommand('Detail 1');
  assert.equal(set, 'MLEADERSTYLE SET "Detail 1"');
  assert.equal(created, 'MLEADERSTYLE NEW "Detail 1" Standard');
  assert.equal(createdBare, 'MLEADERSTYLE NEW Detail');
  assert.equal(mleaderStyleNewCommand('Detail', ''), 'MLEADERSTYLE NEW Detail');
  assert.equal(renamed, 'MLEADERSTYLE RENAME Old "New Name"');
  assert.equal(deleted, 'MLEADERSTYLE DELETE "Detail 1"');
  assert.equal(mleaderStyleSetCommand(''), null);
  assert.equal(mleaderStyleNewCommand('Detail', 'bad"base'), null);
  assert.equal(mleaderStyleRenameCommand('Old', ''), null);
  assert.equal(mleaderStyleDeleteCommand('bad"name'), null);

  assert.equal(mleaderStyleFieldErrorKey('textHeight', '0'), 'mleader_style.error.positive');
  assert.equal(mleaderStyleFieldErrorKey('textHeight', '-1'), 'mleader_style.error.positive');
  assert.equal(mleaderStyleFieldErrorKey('textHeight', 'Infinity'), 'mleader_style.error.number');
  assert.equal(mleaderStyleFieldErrorKey('textHeight', '1e3'), null);
  assert.equal(mleaderStyleFieldErrorKey('landingGap', '0'), null);
  assert.equal(mleaderStyleFieldErrorKey('landingGap', '-0.1'), 'mleader_style.error.nonnegative');
  assert.equal(mleaderStyleFieldErrorKey('leftAttachment', '1.5'), 'mleader_style.error.integer');
  assert.equal(mleaderStyleFieldErrorKey('leftAttachment', '-1'), 'mleader_style.error.integer_range');
  assert.equal(mleaderStyleFieldErrorKey('leftAttachment', '11'), 'mleader_style.error.integer_range');
  assert.equal(mleaderStyleFieldErrorKey('leftAttachment', '10'), null);
  assert.equal(mleaderStyleFieldErrorKey('maxLeaderPoints', '2147483647'), null);
  assert.equal(mleaderStyleFieldErrorKey('maxLeaderPoints', '2147483648'), 'mleader_style.error.integer_nonnegative');
  assert.equal(mleaderStyleFieldErrorKey('maxLeaderPoints', '-1'), 'mleader_style.error.integer_nonnegative');
  assert.equal(mleaderStyleFieldErrorKey('autoLanding', 'true'), null);
  assert.equal(mleaderStyleFieldErrorKey('autoLanding', 'maybe'), 'mleader_style.error.boolean');
  assert.equal(mleaderStyleFieldErrorKey('leaderColor', 'ByBlock'), null);
  assert.equal(mleaderStyleFieldErrorKey('leaderColor', ' #12abEF '), null);
  assert.equal(mleaderStyleFieldErrorKey('leaderColor', '257'), null);
  assert.equal(mleaderStyleFieldErrorKey('leaderColor', '258'), 'mleader_style.error.color');
  assert.equal(mleaderStyleFieldErrorKey('leaderColor', 'abc'), 'mleader_style.error.color');
  assert.equal(mleaderStyleFieldErrorKey('textColor', 'None'), null);
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', ''), 'mleader_style.error.text_style');
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', 'Standard'), null);
  assert.equal(mleaderStyleFieldErrorKey('defaultText', 'Roof Drain'), null);
  assert.equal(mleaderStyleFieldErrorKey('defaultText', 'a"b'), 'mleader_style.error.text');
  assert.equal(mleaderStyleFieldErrorKey('defaultText', 'a\nb'), 'mleader_style.error.text');
  assert.equal(mleaderStyleFieldErrorKey('leaderLinetype', ''), 'mleader_style.error.text');
  assert.equal(mleaderStyleFieldErrorKey('pathType', 'straight'), null);
  assert.equal(mleaderStyleFieldErrorKey('pathType', 'CURVED'), 'mleader_style.error.option');
  assert.equal(mleaderStyleFieldErrorKey('contentType', '2'), null);
  assert.equal(mleaderStyleFieldErrorKey('contentType', '9'), 'mleader_style.error.option');
  assert.equal(mleaderStyleFieldErrorKey('blockConnection', '1'), null);
  assert.equal(mleaderStyleFieldErrorKey('textAngleType', 'optimized'), null);

  const baseDraft = mleaderStyleDraft(styleRow);
  assert.deepEqual(mleaderStyleModifyPlan(styleRow, baseDraft), { assignments: [], errorKey: null, changed: false });
  const missingTextStyle = mleaderStyleModifyPlan(styleRow, { ...baseDraft, textStyleName: '' });
  assert.deepEqual(missingTextStyle,
    { assignments: [], errorKey: 'mleader_style.error.text_style', changed: false },
    'a required empty text style is a plan error, not a silent assignment');
  const height = mleaderStyleModifyPlan(styleRow, { ...baseDraft, textHeight: '0.25' });
  assert.deepEqual(height.assignments, [['TEXT_HEIGHT', '0.25']]);
  assert.equal(height.changed, true);
  const spacing = mleaderStyleModifyPlan(styleRow, { ...baseDraft, defaultText: 'Roof Drain' });
  assert.deepEqual(spacing.assignments, [['DEFAULT_TEXT', '"Roof Drain"']]);
  const cleared = mleaderStyleModifyPlan({ ...styleRow, defaultText: 'Old' }, { ...baseDraft, defaultText: '' });
  assert.deepEqual(cleared.assignments, [['DEFAULT_TEXT', '""']]);
  const path = mleaderStyleModifyPlan(styleRow, { ...baseDraft, pathType: 'spline' });
  assert.deepEqual(path.assignments, [['PATH_TYPE', 'SPLINE']]);
  const flags = mleaderStyleModifyPlan(styleRow, { ...baseDraft, autoLanding: 'false', annotative: 'true' });
  assert.deepEqual(flags.assignments, [['AUTO_LANDING', 'OFF'], ['ANNOTATIVE', 'ON']]);
  const invalid = mleaderStyleModifyPlan(styleRow, { ...baseDraft, textHeight: '0' });
  assert.deepEqual(invalid, { assignments: [], errorKey: 'mleader_style.error.positive', changed: false });

  const modify = mleaderStyleModifyCommand('Detail 1', spacing.assignments);
  assert.equal(modify, 'MLEADERSTYLE MODIFY "Detail 1" DEFAULT_TEXT "Roof Drain"');
  assert.equal(mleaderStyleModifyCommand('Detail', []), null);
  assert.equal(mleaderStyleModifyCommand('bad"name', spacing.assignments), null);

  // Every built line is admitted by the shared host argument grammar and keeps
  // its typed case (style names and stored text are content).
  for (const line of [set, created, createdBare, renamed, deleted, modify]) {
    const split = splitCommandText(line);
    assert.equal(split.name, 'MLEADERSTYLE');
    assert.equal(isMLeaderStyleArgument(split.argument), true, line);
    assert.equal(commandTextForHost(split, line), line);
  }
});

test('manager state, actions, nested Modify hand-off and command channel stay closed', async () => {
  const dialog = await readModule('components/MultileaderStyleDialog.tsx');
  const modify = await readModule('components/MultileaderStyleModifyDialog.tsx');

  // Only the read-only status projection and the one submitCommand channel.
  const shellMembers = [...dialog.matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(shellMembers)].sort(), ['status', 'submitCommand'].sort());
  assert.equal((dialog.match(/await shell\.submitCommand\(/g) ?? []).length, 1);
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('mleaderStyleRows(shell.status)'));
  assert.ok(dialog.includes('currentMLeaderStyle(styles)'));
  assert.ok(dialog.includes('filterMLeaderStyleRows(styles, listFilter)'));
  assert.ok(dialog.includes("mleaderStyleListFilterPending('inUse', styles)"));
  assert.ok(dialog.includes('mleaderStyleDeleteBlockKey(selectedStyle)'));
  assert.ok(dialog.includes('mleaderStyleDraft(selectedStyle)'));
  assert.ok(dialog.includes('mleaderStyleModifyPlan(selectedStyle, draftValues)'));
  assert.ok(dialog.includes('mleaderStyleNameErrorKey(newName, styles.map(style => style.name))'));
  assert.ok(dialog.includes("mleaderStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name)"));

  // Real MLEADERSTYLE argument commands, each through `run`.
  assert.ok(dialog.includes('const line = mleaderStyleNewCommand(name, newBase || null);'));
  assert.ok(dialog.includes('await run(line, name);'));
  assert.ok(dialog.includes('const line = mleaderStyleRenameCommand(selectedStyle.name, next);'));
  assert.ok(dialog.includes('await run(line, next);'));
  assert.ok(dialog.includes('await run(mleaderStyleDeleteCommand(selectedStyle.name), null);'));
  assert.ok(dialog.includes('await run(mleaderStyleSetCommand(selectedStyle.name));'));
  assert.ok(dialog.includes('const line = mleaderStyleModifyCommand(selectedStyle.name, plan.assignments);'));
  assert.ok(dialog.includes('if (await run(line)) {'));

  // Loading is real, not painted as "no drawing"; empty and in-use empty are
  // status notices.
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'mleader_style.no_document')"));
  assert.ok(dialog.includes("t('mleader_style.empty')"));
  assert.ok(dialog.includes("t('mleader_style.list_in_use_empty')"));
  assert.ok(dialog.includes('className="mleader-style__notice" role="status"'));
  assert.ok(dialog.includes("t('mleader_style.modify_title', { name: selectedStyle.name })"));
  assert.ok(dialog.includes('title={heading}'));
  assert.ok(dialog.includes('title={current?.name}'));
  assert.ok(dialog.includes('data-current-style={current?.name'));
  assert.ok(dialog.includes('aria-pressed={style.name === selected}'));
  assert.ok(dialog.includes("aria-current={style.current ? 'true' : undefined}"));
  assert.ok(dialog.includes("data-autofocus={style.name === selected ? 'true' : undefined}"));
  assert.ok(dialog.includes('className="mleader-style__row-name" title={style.name}'));
  assert.ok(dialog.includes('MLEADER_STYLE_LIST_FILTERS.map(filter => {'));
  assert.ok(dialog.includes('disabled={pending}'));
  assert.ok(dialog.includes("data-pending={pending ? 'true' : undefined}"));
  assert.ok(dialog.includes('role="img"'));
  assert.ok(dialog.includes('aria-label={previewLabel}'));
  assert.ok(dialog.includes('data-preview-leader="true"'));
  assert.ok(dialog.includes('title={style.name}'));

  // Create New is a real form: Enter/Continue dispatches submitNew, which was
  // previously defined but never wired to a form.
  assert.ok(dialog.includes('className="mleader-style__create-new"'));
  assert.ok(dialog.includes('onSubmit={event => { void submitNew(event); }}'));
  assert.ok(dialog.includes('<fieldset className="mleader-style__inline">'));
  assert.ok(dialog.includes('<legend>{t(\'mleader_style.create_new_title\')}</legend>'));
  assert.ok((dialog.match(/submitNew/g) ?? []).length >= 2);
  const newIndex = dialog.indexOf("t('mleader_style.continue')");
  const continueButton = buttonSliceAt(dialog, newIndex);
  assert.ok(continueButton.includes('type="submit"'));
  assert.ok(continueButton.includes('disabled={busy}'));
  assert.ok(continueButton.includes('title={busyTitle}'));
  const createSlice = dialog.slice(dialog.indexOf('mleader-style__create-new'), dialog.indexOf("t('mleader_style.rename_name')"));
  assert.ok(createSlice.includes('disabled={busy}'));
  assert.ok(createSlice.includes('onClick={() => setMode(\'none\')}'));

  // Rename form: focus/select the old name, no command for an unchanged name,
  // real RENAME on change.
  assert.ok(dialog.includes('if (mode === \'rename\') {'));
  assert.ok(dialog.includes('renameNameRef.current?.focus?.({ preventScroll: true });'));
  assert.ok(dialog.includes('renameNameRef.current?.select?.();'));
  assert.ok(dialog.includes('if (next === selectedStyle.name) {'));
  assert.ok(dialog.includes('onSubmit={event => { void submitRename(event); }}'));

  // Delete is a real two-choice alert, blocked for Standard/current/in-use.
  assert.ok(dialog.includes('<div className="mleader-style__confirm" role="alert">'));
  assert.ok(dialog.includes("t('mleader_style.delete_confirm', { name: selectedStyle.name })"));
  assert.match(dialog, /function openDelete\(\) \{\s*if \(!selectedStyle \|\| deleteBlockKey !== null\) return;/);
  assert.match(dialog, /async function confirmDelete\(\) \{\s*if \(!selectedStyle \|\| deleteBlockKey !== null\) return;/);
  assert.match(dialog, /disabled=\{disabled \|\| !selectedStyle \|\| deleteBlockKey !== null\}/);
  assert.ok(dialog.includes('onClick={() => { void confirmDelete(); }}'));

  // Modify: Reset/Cancel discard only the local draft; OK applies one command
  // and closes the nested body only on success.
  assert.ok(dialog.includes('function openModify() {'));
  assert.ok(dialog.includes("setTab('leaderFormat');"));
  assert.ok(dialog.includes('setEditing(true);'));
  assert.match(dialog, /function cancelModify\(\) \{\s*setEditing\(false\);\s*setDraft\(null\);\s*setMode\('none'\);\s*setError\(null\);/);
  assert.ok(dialog.includes('onClick={() => { setDraft(null); setError(null); }}'));
  assert.match(dialog, /if \(await run\(line\)\) \{\s*setDraft\(null\);\s*setEditing\(false\);/);
  assert.ok(dialog.includes('<MultileaderStyleModifyDialog'));
  assert.ok(dialog.includes('styleName={selectedStyle.name}'));
  assert.ok(dialog.includes('draft={draftValues}'));
  assert.ok(dialog.includes('plan={plan}'));
  assert.ok(dialog.includes('textStyleOptions={textStyleOptions}'));
  assert.ok(dialog.includes('onOpenTextStyle={openTextStyle}'));
  assert.ok(dialog.includes("import { openTextStyle } from '../chrome/surfaces.ts';"));
  assert.ok(dialog.includes('onFieldChange={updateField}'));
  assert.ok(dialog.includes('onSubmit={event => { void submitModify(event); }}'));
  assert.ok(dialog.includes('form="mleader-style-modify-form"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('data-mode={editing ? \'modify\' : \'manager\'}'));

  // The Modify body shares the parent modal shell (no second portal/dialog)
  // and never writes; its text-style button is the shared chrome action that
  // closes this dialog while opening the Text Style Manager.
  assert.equal(modify.includes('createPortal'), false);
  assert.equal(modify.includes('role="dialog"'), false);
  assert.equal(modify.includes('mleader-style__backdrop'), false);
  assert.equal(modify.includes('submitCommand'), false);
  assert.equal(modify.includes('useShell'), false);
  assert.ok(modify.includes('id="mleader-style-modify-form"'));
  assert.equal((dialog.match(/role="dialog"/g) ?? []).length, 1);
  const surfaces = await readModule('chrome/quick-view-kind.ts');
  const openTextStyle = surfaces.slice(surfaces.indexOf('export function openTextStyle'));
  assert.ok(openTextStyle.slice(0, 220).includes('textStyle: true'));
  assert.ok(surfaces.slice(surfaces.indexOf('const CLOSED'), surfaces.indexOf('const CLOSED') + 1500)
    .includes('multileaderStyle: false'));
});

test('modal focus, Tab containment, Escape/backdrop and busy-close stay guarded', async () => {
  const dialog = await readModule('components/MultileaderStyleDialog.tsx');
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="mleader-style-heading"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('data-testid="multileader-style"'));

  // Tab is trapped in both directions (wrap from last to first and back).
  assert.ok(dialog.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'));
  assert.ok(dialog.includes('const FOCUSABLE = ['));
  assert.ok(dialog.includes("'button:not([disabled])',"));
  assert.ok(dialog.includes("'[tabindex]:not([tabindex=\"-1\"])',"));
  assert.ok(dialog.includes('element.getClientRects().length > 0'));
  assert.ok(dialog.includes('event.shiftKey && (!inside || activeElement === first)'));
  assert.ok(dialog.includes('!event.shiftKey && (!inside || activeElement === last)'));
  assert.ok(dialog.includes("if (event.key === 'Tab') trapTabKey(event, dialogRef.current);"));

  // Escape closes only when not busy, is not stolen from a nested handler, and
  // the backdrop/header/footer Close share the same lock.
  assert.match(dialog, /function requestClose\(\): void \{\s*if \(busy\) return;\s*onClose\(\);\s*\}/);
  assert.ok(dialog.includes("if (event.defaultPrevented) return;"));
  assert.ok(dialog.includes('requestClose();'));
  assert.ok(dialog.includes('}, [busy, onClose]);'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}"));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  const closeSlice = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndex), dialog.indexOf('/>', closeIndex) + 2);
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));

  const footerClose = buttonSliceAt(dialog, dialog.lastIndexOf("t('mleader_style.close')"));
  assert.ok(footerClose.includes('disabled={busy}'));
  assert.ok(footerClose.includes('title={busyTitle}'));
  assert.ok(footerClose.includes('onClick={requestClose}'));

  const footerCancel = buttonSliceAt(dialog, dialog.lastIndexOf("t('mleader_style.cancel')"));
  assert.ok(footerCancel.includes('disabled={busy}'));
  assert.ok(footerCancel.includes('title={busyTitle}'));
  assert.ok(footerCancel.includes('onClick={cancelModify}'));

  // Busy and no-document titles on side actions and the OK button; current
  // selection still prevents Set Current.
  assert.ok(dialog.includes('const busyTitle = busy ? t(\'linux.busy\') : undefined;'));
  assert.ok(dialog.includes('const notReadyTitle = !hasDocument'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'mleader_style.no_document')"));
  const setCurrentIndex = dialog.indexOf("t('mleader_style.set_current')");
  assert.ok(buttonSliceAt(dialog, setCurrentIndex).includes('disabled={disabled || !selectedStyle || selectedStyle.current}'));
  assert.ok(dialog.includes('title={disabled ? busyTitle ?? notReadyTitle : undefined}'));
  const deleteIndex = dialog.indexOf("{t('mleader_style.delete')}", dialog.indexOf('mleader-style__actions--column'));
  const deleteButton = buttonSliceAt(dialog, deleteIndex);
  assert.ok(deleteButton.includes('title={busy'));
  assert.ok(deleteButton.includes('busyTitle'));
  assert.ok(deleteButton.includes('notReadyTitle'));
  assert.ok(deleteButton.includes('t(deleteBlockKey)'));
  const renameButton = buttonSliceAt(dialog, dialog.indexOf("t('mleader_style.rename')"));
  assert.ok(renameButton.includes("title={busy ? busyTitle : !hasDocument ? notReadyTitle : t('mleader_style.rename_extension')}"));
  const okIndex = dialog.indexOf("t('mleader_style.ok')");
  const okButton = buttonSliceAt(dialog, okIndex);
  assert.ok(okButton.includes('disabled={disabled || !modifyReady}'));
  assert.ok(okButton.includes('aria-busy={busy || undefined}'));
  assert.ok(okButton.includes("title={busy"));
  assert.ok(okButton.includes("t('linux.busy')"));
  assert.ok(okButton.includes('t(plan.errorKey)'));

  // Initial focus prefers the selected row then the first live control; the
  // opener gets focus back only when it is still connected.
  assert.ok(dialog.includes('[data-autofocus="true"]:not(:disabled)'));
  assert.ok(dialog.includes('[data-style-name]:not(:disabled)'));
  assert.ok(dialog.includes("button:not(:disabled)"));
  assert.ok(dialog.includes('dialogRef.current?.focus'));
  assert.ok(dialog.includes('previous.isConnected'));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));
});

test('Modify body keeps tabs, fields, validation, pending rows and aria/title/disabled closed', async () => {
  const modify = await readModule('components/MultileaderStyleModifyDialog.tsx');
  assert.deepEqual(MLEADER_STYLE_TABS.map(tab => tab.id), ['leaderFormat', 'leaderStructure', 'content']);
  assert.equal(mleaderStyleTab('leaderFormat').groups[0].id, 'general');
  for (const tab of MLEADER_STYLE_TABS) {
    for (const group of tab.groups) {
      for (const row of mleaderStyleGroupRows(group)) {
        assert.ok(row.labelKey.startsWith('mleader_style.'), row.id);
      }
    }
  }
  for (const field of MLEADER_STYLE_FIELDS) {
    assert.notEqual(mleaderStyleTabForField(field), null, field);
  }
  const draft = mleaderStyleDraft(styleRow);
  assert.equal(mleaderStyleRowDisabled('textHeight', draft), false);
  assert.equal(mleaderStyleRowDisabled('textHeight', { ...draft, contentType: '1' }), true);
  assert.equal(mleaderStyleRowDisabled('blockScale', { ...draft, contentType: '0' }), true);
  assert.equal(mleaderStyleRowDisabled('blockScale', { ...draft, contentType: '1' }), false);
  assert.equal(mleaderStyleRowDisabled('scaleFactor', { ...draft, annotative: 'true' }), true);
  assert.equal(mleaderStyleRowDisabled('leftAttachment', { ...draft, contentType: '0' }), true);

  for (const token of [
    'role="tablist"', 'role="tab"', 'role="tabpanel"', 'aria-selected', 'aria-controls',
    'onKeyDown={event => handleTabKeyDown(event, index)}',
    'tabIndex={selected ? 0 : -1}',
    "id={`mleader-style-tabpanel-${tab.id}`}",
    "aria-labelledby={`mleader-style-tab-${tab.id}`}",
    'id="mleader-style-modify-form"',
    "aria-label={t('mleader_style.modify_title', { name: styleName })}",
    'aria-busy={busy || undefined}',
    'mleaderStyleFieldErrorKey(row.field, draft[row.field])',
    'mleaderStyleRowDisabled(row.field, draft)',
    'mleaderStyleOptionKey(selectSpec.key, value)',
    'aria-invalid={fieldError !== null || undefined}',
    "data-disabled-by-state={disabled ? undefined : (rowDisabled ? 'true' : undefined)}",
    'inputMode={numericSpec === undefined',
    "numericSpec.kind === 'integer' ? 'numeric' : 'decimal'",
    'autoComplete="off"',
    'spellCheck={false}',
    'title={draft.textStyleName.length > 0 ? draft.textStyleName : undefined}',
    'data-pending="true"',
    'role="alert"',
    'plan.errorKey !== null',
    'data-mapping-note={row.field}',
    'mleader-style__mapnote',
    'mleader-style__pending-note',
    'aria-label={t(row.labelKey)}',
    "title={busy ? t('linux.busy') : t('mleader_style.text_style_button_title')}",
    'onClick={onOpenTextStyle}',
    'disabled={disabled}',
  ]) {
    assert.ok(modify.includes(token), `modify body missing ${token}`);
  }
  assert.ok(modify.includes("if (event.key === 'ArrowRight' || event.key === 'ArrowDown')"));
  assert.ok(modify.includes("else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp')"));
  assert.ok(modify.includes("else if (event.key === 'Home') next = 0;"));
  assert.ok(modify.includes("else if (event.key === 'End') next = last;"));
  assert.ok(modify.includes("tabs?.[next]?.focus();"));

  // Pending rows are disabled reference controls with a catalog pending title.
  assert.ok(modify.includes('className="mleader-style__check mleader-style__field--pending"'));
  assert.ok(modify.includes('className="mleader-style__field-wrap mleader-style__field--pending"'));
  assert.ok(modify.includes('title={pending}'));
  assert.ok(modify.includes("const pending = t(row.pendingKey);"));
  assert.ok(modify.includes('readOnly'));
  assert.ok(modify.includes('onChange={() => undefined}'));
  assert.equal(modify.includes('onChange={event => onFieldChange'), true);
});

test('sources stay free of CJK/product/dev notes, new keys, extra I/O and status writes', async () => {
  const modules = {
    dialog: await readModule('components/MultileaderStyleDialog.tsx'),
    modify: await readModule('components/MultileaderStyleModifyDialog.tsx'),
    model: await readModule('properties/mleader-style.ts'),
    layout: await readModule('properties/mleader-style-layout.ts'),
    css: await readModule('components/mleader-style.css'),
  };
  for (const [name, source] of Object.entries(modules)) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${name}: product name`);
  }
  for (const name of ['dialog', 'modify', 'model', 'layout']) {
    assert.equal(DIRECT_IO.test(stripComments(modules[name])), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(stripComments(modules[name])), false, `${name}: status write`);
  }

  const keys = new Set();
  for (const source of [modules.dialog, modules.modify, modules.model, modules.layout]) {
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) keys.add(match[1]);
    for (const match of source.matchAll(/'(mleader_style\.[A-Za-z0-9_.]+)'/g)) keys.add(match[1]);
  }
  for (const filter of MLEADER_STYLE_LIST_FILTERS) {
    keys.add(filter.labelKey);
    if (filter.pendingKey) keys.add(filter.pendingKey);
  }
  for (const action of MLEADER_STYLE_MANAGER_ACTIONS) keys.add(action.labelKey);
  for (const tab of MLEADER_STYLE_TABS) {
    keys.add(tab.labelKey);
    keys.add(tab.pendingNoticeKey);
    for (const group of tab.groups) {
      keys.add(group.titleKey);
      for (const row of mleaderStyleGroupRows(group)) {
        keys.add(row.labelKey);
        if (row.kind === 'pending') {
          keys.add(row.pendingKey);
          if (row.referenceKey !== undefined) keys.add(row.referenceKey);
        } else if (row.noteKey !== undefined) {
          keys.add(row.noteKey);
        }
      }
    }
  }
  for (const spec of MLEADER_STYLE_NUMERIC_FIELDS) if (spec.rangeKey) keys.add(spec.rangeKey);
  for (const spec of MLEADER_STYLE_TEXT_FIELDS) keys.add(spec.errorKey);
  for (const value of MLEADER_PATH_TYPES) keys.add(mleaderStyleOptionKey('pathType', value));
  for (const value of MLEADER_CONTENT_TYPES) keys.add(mleaderStyleOptionKey('contentType', value));
  for (const value of MLEADER_TEXT_ANGLES) keys.add(mleaderStyleOptionKey('textAngleType', value));
  for (const value of MLEADER_BLOCK_CONNECTIONS) keys.add(mleaderStyleOptionKey('blockConnection', value));
  keys.add('field.loading');
  keys.add('linux.busy');
  keys.add('dialog.options.close');
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name in ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name in ${key}`);
  }
  const scoped = key => key.startsWith('mleader_style.');
  assert.deepEqual(
    Object.keys(en).filter(scoped).sort(),
    Object.keys(zh).filter(scoped).sort(),
    'mleader_style keys match between locales',
  );
  // This hardening pass reuses existing keys; no new shared key was invented.
  const sharedAllowed = new Set(['field.loading', 'linux.busy', 'dialog.options.close']);
  for (const source of [modules.dialog, modules.modify]) {
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) {
      if (match[1].startsWith('mleader_style.')) continue;
      assert.ok(sharedAllowed.has(match[1]), `unexpected shared key ${match[1]}`);
    }
  }
  for (const key of ['field.loading', 'linux.busy', 'dialog.options.close']) {
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
    assert.ok(en[key]?.trim(), `en missing ${key}`);
  }
});

test('CSS stays scoped, ellipsizes long names and keeps >=22px targets without overflow', async () => {
  const css = await readModule('components/mleader-style.css');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 40, 'the stylesheet was parsed');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.mleader-style'), `unscoped selector: ${selector}`);
  }

  const root = declarationsFor(css, '.mleader-style');
  assert.equal(root.width, 'min(463px, calc(100vw - 32px))');
  assert.equal(root.overflow, 'hidden');
  const modifyBox = declarationsFor(css, ".mleader-style[data-mode='modify']");
  assert.equal(modifyBox.width, 'min(595px, calc(100vw - 32px))');
  assert.ok(css.includes('min(502px'));
  assert.equal(css.includes('min(820px'), false);
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.ok(css.includes('min-height: min(316px, calc(100dvh - 32px));'));

  const backdrop = declarationsFor(css, '.mleader-style__backdrop');
  assert.equal(backdrop.padding, '16px');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.position, 'fixed');
  const body = declarationsFor(css, '.mleader-style__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const layout = declarationsFor(css, '.mleader-style__layout');
  assert.equal(layout['grid-template-columns'], '132px minmax(0, 1fr) 104px');
  assert.equal(layout['min-height'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__left')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__preview-col')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__list')['max-height'], '180px');
  assert.equal(declarationsFor(css, '.mleader-style__list')['overflow-y'], 'auto');
  const modifyBody = declarationsFor(css, '.mleader-style__modify-body');
  assert.equal(modifyBody['grid-template-columns'], 'minmax(0, 1fr) 220px');
  assert.equal(modifyBody['min-height'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__tabpanel')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__inline')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__inline-field')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__list-filter')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__create-new')['min-width'], '0');
  assert.equal(declarationsFor(css, '.mleader-style__confirm')['flex-wrap'], 'wrap');
  assert.match(css, /@media \(max-width: 560px\) \{[\s\S]*\.mleader-style__layout \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 560px\) \{[\s\S]*\.mleader-style__modify-body \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 560px\) \{[\s\S]*\.mleader-style__field--inline \{ grid-template-columns: minmax\(0, 1fr\); \}/);
  assert.match(css, /@media \(max-width: 560px\) \{[\s\S]*\.mleader-style__mapnote \{ margin-left: 0; \}/);

  // Every interactive surface meets the 22px floor (xs buttons included).
  const button = declarationsFor(css, '.mleader-style .ui-button');
  assert.ok(px(button['min-height']) >= 22, 'dialog buttons min-height');
  assert.ok(px(button['min-width']) >= 22, 'dialog buttons min-width');
  const icon = declarationsFor(css, '.mleader-style .ui-icon-button');
  assert.ok(px(icon['min-height']) >= 22, 'icon buttons min-height');
  assert.ok(px(icon['min-width']) >= 22, 'icon buttons min-width');
  for (const selector of [
    '.mleader-style__row', '.mleader-style__tab', '.mleader-style__check',
    '.mleader-style__list-filter select', '.mleader-style__inline-field input',
    '.mleader-style__inline-field select', '.mleader-style__field input',
    '.mleader-style__field select',
  ]) {
    assert.ok(px(declarationsFor(css, selector)['min-height']) >= 22, selector);
  }

  // Long style names, text-style names, headings and errors ellipsize/wrap
  // with a full title instead of widening the dialog.
  for (const selector of ['.mleader-style__row-name', '.mleader-style__head h2', '.mleader-style__preview-head']) {
    const decl = declarationsFor(css, selector);
    assert.equal(decl.overflow, 'hidden', selector);
    assert.equal(decl['text-overflow'], 'ellipsis', selector);
    assert.equal(decl['white-space'], 'nowrap', selector);
  }
  for (const selector of ['.mleader-style__field select', '.mleader-style__inline-field select', '.mleader-style__list-filter select']) {
    const decl = declarationsFor(css, selector);
    assert.equal(decl.overflow, 'hidden', selector);
    assert.equal(decl['text-overflow'], 'ellipsis', selector);
    assert.equal(decl['white-space'], 'nowrap', selector);
  }
  for (const selector of [
    '.mleader-style__current-line', '.mleader-style__confirm span', '.mleader-style__error',
    '.mleader-style__field-label',
  ]) {
    assert.equal(declarationsFor(css, selector)['overflow-wrap'], 'anywhere', selector);
  }
});
