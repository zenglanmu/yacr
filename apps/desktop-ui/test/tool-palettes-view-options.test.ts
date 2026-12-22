// Tool Palettes: the View Options host-backed preference, its strict parse and
// read-back, the dialog draft/cancel/failure paths, the two read-only tool
// dialogs, the palette menu and the redraw the view style actually drives.
//
// Nothing here mounts React, runs a host or paints a pixel. What is pinned is the
// part that would be wrong silently: a view style that stopped redrawing the
// palette, a size stop that no longer reached the glyph, an `OK` that applied
// nothing or a write that was never confirmed (or a `Cancel` that wrote anyway),
// an older host that got written to as if it persisted the choice, a menu entry
// that opened a dialog nobody built, a Tool Properties row that filled an absent
// field with a plausible value, and copy that named the reference product.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  TOOL_PALETTES_APPLY_TO,
  TOOL_PALETTES_FLYOUT_SHAPES,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_MENU,
  TOOL_PALETTES_PALETTE_COUNT,
  TOOL_PALETTES_VIEW_DEFAULT,
  TOOL_PALETTES_VIEW_SETTING_KEY,
  TOOL_PALETTES_VIEW_STYLES,
  formatToolPoint,
  normalizeViewState,
  parseToolPalettesViewSetting,
  resetToolPalettesView,
  selectedBlockRow,
  setToolPalettesView,
  subscribeToolPalettesView,
  toolAdmission,
  toolPalettesIconPx,
  toolPalettesIsList,
  toolPalettesMenuRealEntries,
  toolPalettesShowsText,
  toolPalettesTileMinWidthPx,
  toolPalettesViewEquals,
  toolPalettesViewSettingPayload,
  toolPalettesViewSnapshot,
  toolPropertiesModel,
  viewOptionsCancel,
  viewOptionsDirty,
  viewOptionsDraft,
  viewOptionsOk,
} from '../src/tools/tool-palettes.ts';
import {
  applyToolPalettesViewPreference,
  readToolPalettesViewFromSnapshot,
  readToolPalettesViewPreference,
  writeToolPalettesViewPreference,
} from '../src/tools/tool-palettes-prefs.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'en');

/** One view state, filled from the defaults so a test names only what it changes. */
function viewState(overrides = {}) {
  return { ...TOOL_PALETTES_VIEW_DEFAULT, ...overrides };
}

const NEW_KEYS = [
  'toolpalettes.view_options', 'toolpalettes.menu.label', 'toolpalettes.menu.pending',
  'toolpalettes.menu.allow_docking', 'toolpalettes.menu.auto_hide', 'toolpalettes.menu.transparency',
  'toolpalettes.menu.tool_properties', 'toolpalettes.menu.flyout_options', 'toolpalettes.menu.sort_by',
  'toolpalettes.menu.customize_commands', 'toolpalettes.menu.customize_palettes',
  'toolpalettes.tools.none_selected',
  'toolpalettes.view.title', 'toolpalettes.view.image_size', 'toolpalettes.view.size.small',
  'toolpalettes.view.size.medium', 'toolpalettes.view.size.large', 'toolpalettes.view.style',
  'toolpalettes.view.style.icon_only', 'toolpalettes.view.style.icon_with_text',
  'toolpalettes.view.style.list', 'toolpalettes.view.apply_to', 'toolpalettes.view.apply_to.current',
  'toolpalettes.view.apply_to.all', 'toolpalettes.view.ok', 'toolpalettes.view.ok_hint',
  'toolpalettes.view.ok_hint_session',
  'toolpalettes.view.cancel', 'toolpalettes.view.none',
  'toolpalettes.view.write_failed', 'toolpalettes.tpstate_pending',
  'toolpalettes.tool_properties.title', 'toolpalettes.tool_properties.image',
  'toolpalettes.tool_properties.name', 'toolpalettes.tool_properties.description',
  'toolpalettes.tool_properties.general', 'toolpalettes.tool_properties.color',
  'toolpalettes.tool_properties.layer', 'toolpalettes.tool_properties.linetype',
  'toolpalettes.tool_properties.no_tool', 'toolpalettes.tool_properties.close_button',
  'toolpalettes.tool_properties.pending', 'toolpalettes.tool_properties.read_only',
  'toolpalettes.tool_properties.no_document',
  'toolpalettes.flyout.title', 'toolpalettes.flyout.available', 'toolpalettes.flyout.empty',
  'toolpalettes.flyout.close_button',
];

test('the dialog offers the reference list: three styles, three sizes, two targets', () => {
  assert.deepEqual([...TOOL_PALETTES_VIEW_STYLES], ['iconOnly', 'iconWithText', 'list']);
  assert.deepEqual([...TOOL_PALETTES_IMAGE_SIZES], ['small', 'medium', 'large']);
  assert.deepEqual([...TOOL_PALETTES_APPLY_TO], ['currentPalette', 'allPalettes']);
  // There is no fourth "Details" style: the reference style list has three, and
  // the list rows already carry the member count and the base point.
  assert.equal(TOOL_PALETTES_VIEW_STYLES.length, 3);
  // The stops ascend, because the slider's direction is the array's direction.
  const px = TOOL_PALETTES_IMAGE_SIZES.map(size => TOOL_PALETTES_ICON_PX[size]);
  assert.deepEqual(px, [16, 24, 32]);
  assert.deepEqual({ ...TOOL_PALETTES_VIEW_DEFAULT }, {
    style: 'iconWithText', size: 'medium', applyTo: 'currentPalette',
  });
  // One palette: "All Palettes" is a real answer here, not a palette-group model.
  assert.equal(TOOL_PALETTES_PALETTE_COUNT, 1);
});

test('the size stop is the number the icon views really draw', () => {
  for (const size of TOOL_PALETTES_IMAGE_SIZES) {
    assert.equal(toolPalettesIconPx(viewState({ size })), TOOL_PALETTES_ICON_PX[size], size);
  }
  // The tile grows with the glyph, so the choice is visible in the layout too.
  const widths = TOOL_PALETTES_IMAGE_SIZES.map(size => toolPalettesTileMinWidthPx(viewState({ size })));
  assert.ok(widths[0] < widths[1], `${widths[0]} < ${widths[1]}`);
  assert.ok(widths[1] < widths[2], `${widths[1]} < ${widths[2]}`);
  // An icon-only tile needs no label allowance, so it stays narrower at the same stop.
  assert.ok(
    toolPalettesTileMinWidthPx(viewState({ style: 'iconOnly', size: 'medium' }))
      < toolPalettesTileMinWidthPx(viewState({ style: 'iconWithText', size: 'medium' })),
  );
});

test('only List view keeps the shared block rows; the icon styles print text where asked', () => {
  assert.equal(toolPalettesIsList(viewState({ style: 'list' })), true);
  for (const style of ['iconOnly', 'iconWithText']) {
    assert.equal(toolPalettesIsList(viewState({ style })), false, style);
  }
  assert.equal(toolPalettesShowsText(viewState({ style: 'iconOnly' })), false);
  assert.equal(toolPalettesShowsText(viewState({ style: 'iconWithText' })), true);
  assert.equal(toolPalettesShowsText(viewState({ style: 'list' })), true);
});

test('the view state is the live host-preference mirror: apply, notify once, reset, no browser storage', async () => {
  resetToolPalettesView();
  assert.equal(toolPalettesViewSnapshot(), TOOL_PALETTES_VIEW_DEFAULT);

  let published = 0;
  const off = subscribeToolPalettesView(() => { published += 1; });
  setToolPalettesView({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' });
  assert.equal(published, 1, 'a real change publishes once');
  const applied = toolPalettesViewSnapshot();
  assert.deepEqual({ ...applied }, { style: 'iconOnly', size: 'large', applyTo: 'allPalettes' });
  assert.equal(toolPalettesIconPx(applied), 32, 'the applied state is what the grid draws');

  // The same state again is not a change: no subscriber wakes up for it.
  setToolPalettesView({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' });
  assert.equal(published, 1);

  off();
  resetToolPalettesView();
  assert.equal(toolPalettesViewSnapshot(), TOOL_PALETTES_VIEW_DEFAULT);
  assert.equal(published, 1, 'an unsubscribed listener is gone');

  // Persistence goes through the host preference only; browser storage would be
  // a second, unverified source the next launch could contradict.
  for (const file of ['tools/tool-palettes.ts', 'tools/tool-palettes-prefs.ts']) {
    const model = await readModule(file);
    assert.equal(/\b(?:localStorage|sessionStorage|indexedDB)\s*[.[]/.test(model), false, file);
  }
});

test('a bad field falls back on its own and leaves a good one alone', () => {
  assert.deepEqual({ ...normalizeViewState({ style: 'details', size: 'huge', applyTo: 'nope' }) },
    { ...TOOL_PALETTES_VIEW_DEFAULT });
  assert.deepEqual({ ...normalizeViewState({ style: 'list', size: 'huge' }) },
    { style: 'list', size: 'medium', applyTo: 'currentPalette' });
  for (const empty of [null, undefined, 'list', 42]) {
    assert.deepEqual({ ...normalizeViewState(empty) }, { ...TOOL_PALETTES_VIEW_DEFAULT });
  }
});

test('OK applies the draft; Cancel and Escape leave the applied view untouched', () => {
  resetToolPalettesView();
  const applied = toolPalettesViewSnapshot();
  const draft = viewOptionsDraft(applied);
  assert.equal(viewOptionsDirty(draft, applied), false, 'an untouched draft is not dirty');

  const edited = { ...draft, style: 'list', size: 'small' };
  assert.equal(viewOptionsDirty(edited, applied), true);

  // Cancel is the whole rollback: the palette never saw the draft.
  viewOptionsCancel();
  assert.equal(toolPalettesViewSnapshot(), applied);
  assert.equal(toolPalettesIsList(toolPalettesViewSnapshot()), false);

  // OK hands the dialog's draft to the store, and the palette redraws from it.
  setToolPalettesView(viewOptionsOk(edited));
  assert.equal(toolPalettesIsList(toolPalettesViewSnapshot()), true);
  assert.equal(toolPalettesIconPx(toolPalettesViewSnapshot()), 16);

  // `viewOptionsOk` normalizes, so a draft built in code cannot smuggle a style
  // the dialog does not offer.
  assert.equal(viewOptionsOk({ style: 'details' }).style, 'iconWithText');
  resetToolPalettesView();
});

test('both Apply to values reach the one palette, and the long explanatory notes are gone', () => {
  const current = viewState({ applyTo: 'currentPalette' });
  const all = viewState({ applyTo: 'allPalettes' });
  // The palette layout does not branch on the target, because there is one palette.
  assert.equal(toolPalettesIconPx(current), toolPalettesIconPx(all));
  assert.equal(toolPalettesTileMinWidthPx(current), toolPalettesTileMinWidthPx(all));
  // The two note rows (single-palette scope, host preference scope) are removed
  // from the catalogs, not just hidden: the dialog is the official form only.
  for (const removed of [
    'toolpalettes.view.one_palette',
    'toolpalettes.view.note',
    'toolpalettes.view.note_session',
  ]) {
    assert.equal(Object.prototype.hasOwnProperty.call(en, removed), false, `en ${removed}`);
    assert.equal(Object.prototype.hasOwnProperty.call(zh, removed), false, `zh ${removed}`);
  }
  // The older-host branch stays honest through the OK tooltip: it applies to
  // this session instead of claiming the value was saved.
  assert.match(t('toolpalettes.view.ok_hint_session', { px: 24 }), /session/);
  assert.match(t('toolpalettes.view.ok_hint_session', { px: 24 }), /24/);
});

test('the tile Insert is disabled by the same three reasons the list rows use', () => {
  const base = { documentOpen: true, loading: false, toolActive: false, insertable: true };
  assert.deepEqual(toolAdmission(base), { enabled: true, reasonKey: null });
  assert.deepEqual(toolAdmission({ ...base, documentOpen: false }),
    { enabled: false, reasonKey: 'classicinsert.refusal.no_document' });
  assert.deepEqual(toolAdmission({ ...base, loading: true }),
    { enabled: false, reasonKey: 'classicinsert.refusal.busy' });
  assert.deepEqual(toolAdmission({ ...base, toolActive: true }),
    { enabled: false, reasonKey: 'classicinsert.refusal.busy' });
  assert.deepEqual(toolAdmission({ ...base, insertable: false }),
    { enabled: false, reasonKey: 'classicinsert.refusal.no_metadata' });
  // A missing name is never announced as "busy".
  assert.equal(toolAdmission({ ...base, documentOpen: false, insertable: false }).reasonKey,
    'classicinsert.refusal.no_document');

  // The keys are the sentences that already exist in both catalogs.
  for (const key of [
    'classicinsert.refusal.no_document',
    'classicinsert.refusal.busy',
    'classicinsert.refusal.no_metadata',
    'classicinsert.action.insert',
    'classicinsert.memberCount',
    'classicinsert.basePoint',
  ]) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
  }
});

test('the selected tool is one of the real rows, and the base point prints as the list prints it', () => {
  const rows = [
    { name: 'Widget', memberCount: 2, basePoint: [1, 2, 3], insertable: true },
    { name: null, memberCount: 0, basePoint: null, insertable: false },
  ];
  assert.equal(selectedBlockRow(rows, 'Widget')?.memberCount, 2);
  assert.equal(selectedBlockRow(rows, 'Gone'), null, 'a vanished selection is not a guess');
  assert.equal(selectedBlockRow(rows, null), null, 'no selection is no selection');

  assert.equal(formatToolPoint([1, 2, 3]), '1, 2, 3');
  assert.equal(formatToolPoint([1.5, 0, 0]), '1.500000, 0, 0');
  assert.equal(formatToolPoint(null), null);
  assert.equal(formatToolPoint(undefined), null);
  assert.equal(formatToolPoint([1, 2]), null, 'a two-value point is not printed as three');
});

test('Tool Properties reports the real name, colour and linetype, and reports absence as absence', () => {
  assert.deepEqual(
    { ...toolPropertiesModel({ currentProperties: { colorAci: 256, linetype: 'ByLayer' } }, 'Widget', true) },
    { name: 'Widget', colorAci: 256, linetype: 'ByLayer', hasDocument: true },
  );
  assert.deepEqual({ ...toolPropertiesModel(null, null, false) },
    { name: null, colorAci: null, linetype: null, hasDocument: false });
  // `0` (ByBlock) is a measurement, not a missing value.
  assert.equal(toolPropertiesModel({ currentProperties: { colorAci: 0 } }, 'Widget', true).colorAci, 0);
  // An impossible colour is "not reported", never a ACI the host never sent.
  for (const colorAci of [999, -1, 1.5, '256', null]) {
    assert.equal(toolPropertiesModel({ currentProperties: { colorAci } }, 'Widget', true).colorAci, null,
      String(colorAci));
  }
  assert.equal(toolPropertiesModel({ currentProperties: { linetype: '   ' } }, 'Widget', true).linetype, null);
  assert.equal(toolPropertiesModel({ currentProperties: {} }, 'Widget', true).name, 'Widget');
});

test('the flyout list is empty, and the dialog explains it instead of borrowing shapes', async () => {
  assert.deepEqual([...TOOL_PALETTES_FLYOUT_SHAPES], []);
  assert.match(t('toolpalettes.flyout.empty'), /shapes/i);
  assert.equal(/this build|not modelled|INSERT/i.test(t('toolpalettes.flyout.empty')), false);
  const dialog = await readModule('components/ToolPalettesFlyoutOptionsDialog.tsx');
  assert.ok(dialog.includes('TOOL_PALETTES_FLYOUT_SHAPES'));
  assert.ok(dialog.includes("toolpalettes.flyout.empty"));
  assert.ok(dialog.includes("toolpalettes.flyout.available"), 'the reference field label stays');
  // No reference-product shape list is copied into this build.
  for (const name of ['Aligned Dimension', 'Linear Dimension', 'Ordinate Dimension']) {
    assert.equal(dialog.includes(name), false, name);
  }
});

test('the palette menu opens the three real dialogs and disables the rest by name', () => {
  assert.deepEqual(TOOL_PALETTES_MENU.map(item => item.id), [
    'allowDocking', 'autoHide', 'transparency',
    'viewOptions', 'toolProperties', 'flyoutOptions',
    'sortBy', 'customizeCommands', 'customizePalettes',
  ]);
  assert.deepEqual(toolPalettesMenuRealEntries().map(item => item.opens),
    ['viewOptions', 'toolProperties', 'flyoutOptions']);
  for (const item of TOOL_PALETTES_MENU) {
    assert.equal(typeof en[item.labelKey], 'string', `en ${item.labelKey}`);
    assert.equal(typeof zh[item.labelKey], 'string', `zh ${item.labelKey}`);
    assert.equal(en[item.labelKey].trim().length > 0, true, item.labelKey);
  }
  // The disabled entries explain themselves through a short title, not a paragraph.
  assert.equal(/this build|not modelled|本版本|未建模/i.test(t('toolpalettes.menu.pending')), false);
  assert.ok(t('toolpalettes.menu.pending').length <= 40);
});

test('the View Options dialog is the official form: dark preview + slider, three radios, target, OK/Cancel', async () => {
  const dialog = await readModule('components/ToolPalettesViewOptionsDialog.tsx');
  assert.ok(dialog.includes("from '../tools/tool-palettes.ts'"));
  // The field labels, in the official reading order.
  const order = [
    "t('toolpalettes.view.image_size')",
    "t('toolpalettes.view.style')",
    "t('toolpalettes.view.apply_to')",
  ];
  let cursor = -1;
  for (const key of order) {
    const at = dialog.indexOf(key);
    assert.ok(at > cursor, `${key} follows the previous field`);
    cursor = at;
  }
  // The dark Image size preview sits to the left of the Image size label and
  // slider. It is CSS only (no image asset), follows the real size stop through
  // `--tp-preview-px`, and changes shape with the current view style.
  const previewAt = dialog.indexOf('tool-palettes-view__preview');
  assert.ok(previewAt >= 0, 'the image-size preview is present');
  assert.ok(previewAt < dialog.indexOf("t('toolpalettes.view.image_size')"),
    'the preview precedes the Image size label');
  assert.ok(dialog.includes('data-view-style={draft.style}'), 'the preview follows the style');
  assert.ok(dialog.includes('data-image-size={draft.size}'), 'the preview follows the size');
  assert.ok(dialog.includes("'--tp-preview-px': `${iconPx}px`"),
    'the preview square is the stop\'s real glyph size');
  assert.ok(dialog.includes('TOOL_PALETTES_ICON_PX[draft.size]'));
  assert.ok(dialog.includes('toolPalettesShowsText(draft)'),
    'the preview shows a text bar only for the text styles');
  assert.equal(/<img\b/.test(dialog), false, 'no fake or real image asset is used');
  for (const key of [
    'toolpalettes.view.style.icon_only',
    'toolpalettes.view.style.icon_with_text',
    'toolpalettes.view.style.list',
  ]) {
    assert.ok(dialog.includes(key), key);
  }
  assert.ok(dialog.includes('type="range"'), 'Image size is the reference slider');
  assert.ok(dialog.includes('TOOL_PALETTES_IMAGE_SIZES.length - 1'), 'the slider has one stop per size');
  assert.ok(dialog.includes('name="tool-palettes-view-style"'), 'the styles are one radio group');
  // Two buttons: the official form has OK and Cancel; neither Apply nor Help is
  // present (an unwired button would be a fake control).
  assert.ok(dialog.includes("toolpalettes.view.ok") && dialog.includes("toolpalettes.view.cancel"));
  assert.equal(dialog.includes("toolpalettes.view.apply'"), false, 'no Apply button');
  assert.equal(dialog.includes('toolpalettes.view.help'), false, 'the official form has no Help button');
  // The two note rows are gone: no long explanatory paragraph, no dev-note copy.
  assert.equal(dialog.includes('tool-palettes-dialog__note'), false, 'no note rows');
  for (const removed of ['one_palette', 'view.note', 'note_session']) {
    assert.equal(dialog.includes(removed), false, removed);
  }
  // The commit path: seed from the applied state, await the host commit on OK.
  assert.ok(dialog.includes('viewOptionsDraft(applied)'));
  assert.ok(dialog.includes('onOk(viewOptionsOk(draft))'));
  assert.ok(dialog.includes('await onOk(viewOptionsOk(draft))'), 'OK awaits the host write');
  // A failure keeps the dialog open and shows the host reason; only success closes.
  assert.ok(dialog.includes('if (!result.ok)'));
  assert.ok(dialog.includes('setError(result.error)'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('toolpalettes.view.write_failed'));
  assert.ok(dialog.includes('disabled={pending}'));
  assert.ok(dialog.includes('aria-busy={pending}'));
  assert.ok(dialog.includes('onClick={() => { void submit(); }}'));
  // Cancel is the no-write path: it only requests close, and the dialog never
  // imports the invoke/settings write seam itself.
  assert.ok(dialog.includes('onClick={requestClose}'));
  // The dialog does not call a host write seam itself: no invoke import/call and
  // no writeSetting call. (Its prose may name `cad_set_setting` to explain where
  // the panel writes; the scan is about calls/imports, not comments.)
  assert.equal(dialog.includes("from '../host/invoke.ts'"), false);
  assert.equal(/\binvoke\s*\(/.test(dialog), false);
  assert.equal(dialog.includes('writeSetting('), false);
  // The OK tooltip distinguishes a saved commit from the session-only older-host
  // branch (no note row carries that sentence any more).
  assert.ok(dialog.includes("? t('toolpalettes.view.ok_hint', { px: iconPx })"));
  assert.ok(dialog.includes(": t('toolpalettes.view.ok_hint_session', { px: iconPx })"));
});

test('the panel draws the chosen view and opens the three dialogs', async () => {
  const panel = await readModule('components/ToolPalettesPanel.tsx');
  // The state is read from the store, and it reaches both the glyph and the body.
  assert.ok(panel.includes('subscribeToolPalettesView'));
  assert.ok(panel.includes("data-view-style={view.style}"));
  assert.ok(panel.includes("data-image-size={view.size}"));
  assert.ok(panel.includes('size={iconPx}'));
  assert.ok(panel.includes('toolPalettesIsList(view)'));
  assert.ok(panel.includes('toolPalettesShowsText(view)'));
  assert.ok(panel.includes('setToolPalettesView'));
  // The shared list and the INSERT flow are untouched.
  assert.ok(panel.includes('blockRows('));
  assert.ok(panel.includes('<BlockList'));
  assert.ok(panel.includes('onInsert={onInsert}'));
  assert.ok(panel.includes('useSurfacePanelFocus(onClose)'));
  // Entries: a header button, the menu, and the three dialogs behind them.
  assert.ok(panel.includes("label={t('toolpalettes.view_options')}"));
  assert.ok(panel.includes('role="menu"'));
  assert.ok(panel.includes('TOOL_PALETTES_MENU.map'));
  assert.ok(panel.includes('<ToolPalettesViewOptionsDialog'));
  assert.ok(panel.includes('<ToolPalettesToolPropertiesDialog'));
  assert.ok(panel.includes('<ToolPalettesFlyoutOptionsDialog'));
  // The pending entries stay disabled instead of opening an empty shell.
  assert.ok(panel.includes('disabled={item.opens === null}'));
  assert.ok(panel.includes("title={item.opens === null ? pendingTitle : t(item.labelKey)}"));
  // Host-backed View Options: seed/read from cad_settings, write through
  // cad_set_setting with a read-back, and pass the host-capability flag on.
  assert.ok(panel.includes("import { invoke } from '../host/invoke.ts'"));
  assert.ok(panel.includes('readToolPalettesViewPreference'));
  assert.ok(panel.includes('applyToolPalettesViewPreference'));
  assert.ok(panel.includes('async function openViewOptions'));
  assert.ok(panel.includes('async function commitViewOptions'));
  assert.ok(panel.includes('hostPersists={hostPersists}'));
  assert.ok(panel.includes('onOk={commitViewOptions}'));
  assert.ok(panel.indexOf('readToolPalettesViewPreference', panel.indexOf('async function openViewOptions'))
    < panel.indexOf("setDialog('viewOptions')"), 'the host read precedes opening the dialog');
  assert.ok(panel.includes("t('toolpalettes.tpstate_pending')"), 'the window-state note is a short title');
  assert.equal(panel.includes('tool-palettes__pending-note'), false, 'no development note in the body');
  assert.equal(/\b(?:localStorage|sessionStorage|indexedDB)\s*[.[]/.test(panel), false);
  // The dialog close path only unmounts the dialog; no write happens on cancel.
  assert.ok(panel.includes('onClose={() => setDialog(null)}'));
  // The reference entry is a right-click menu; the header button opens the same
  // list, so the surface is reachable with a pointer and with the keyboard.
  assert.ok(panel.includes('onContextMenu'));
  assert.ok(panel.includes('aria-haspopup="menu"') && panel.includes('aria-expanded={menuOpen}'));
  // The menu owns its Escape so closing it does not cost the float.
  assert.ok(panel.includes('event.stopPropagation()'));
  // The pending rows use their disabled state plus a short title; no long menu note.
  assert.equal(panel.includes('tool-palettes__menu-note'), false);
  assert.ok(panel.includes("t('toolpalettes.menu.pending')"));
});

test('Tool Palettes copy and dialogs contain no development prose in the body', async () => {
  const panel = await readModule('components/ToolPalettesPanel.tsx');
  const properties = await readModule('components/ToolPalettesToolPropertiesDialog.tsx');
  const flyout = await readModule('components/ToolPalettesFlyoutOptionsDialog.tsx');
  const devCopy = /not modelled|not modeled|not in this build|this build|reference implementation|本构建|本版本|未建模/;
  for (const key of Object.keys(en).filter(key => key.startsWith('toolpalettes.'))) {
    assert.equal(devCopy.test(en[key]), false, `en ${key} stays user-facing`);
    assert.equal(devCopy.test(zh[key]), false, `zh-CN ${key} stays user-facing`);
    assert.ok(en[key].length <= 120, `${key} is short copy`);
  }
  // The panel keeps the real Blocks list, INSERT flow and dialogs but drops the
  // subtitle, progress footer and inline TPSTATE paragraph.
  assert.ok(panel.includes('<BlockList'));
  assert.ok(panel.includes('onInsert={onInsert}'));
  assert.ok(panel.includes('<ToolPalettesToolPropertiesDialog'));
  assert.equal(panel.includes('quick-view__subtitle'), false);
  assert.equal(panel.includes('quick-view__foot'), false);
  assert.equal(panel.includes('tool-palettes__pending-note'), false);
  assert.ok(panel.includes("title={t('toolpalettes.tab.only_blocks')}"));
  // Tool Properties keeps its real read-only fields and moves the read-only
  // statement into the field title.
  assert.ok(properties.includes('readOnly'));
  assert.ok(properties.includes("title={t('toolpalettes.tool_properties.read_only')}"));
  assert.equal(properties.includes('tool-palettes-dialog__note'), true, 'only the no-document note remains');
  assert.equal(properties.includes("t('toolpalettes.tool_properties.pending')"), true);
  // Flyout Options keeps the real empty list and drops its explanatory paragraph.
  assert.ok(flyout.includes('TOOL_PALETTES_FLYOUT_SHAPES'));
  assert.equal(flyout.includes('tool-palettes-dialog__note'), false);
});

test('the stylesheets consume the size and the view style the state sets', async () => {
  const panelCss = await readModule('components/tool-palettes.css');
  assert.ok(panelCss.includes('--tp-icon-size'));
  assert.ok(panelCss.includes('--tp-tile-min'));
  assert.ok(panelCss.includes("[data-view-style='iconOnly']"));
  assert.ok(panelCss.includes("[data-image-size='small']"));
  assert.ok(panelCss.includes("[data-image-size='large']"));
  assert.ok(panelCss.includes('.tool-palettes__menu-item[disabled]'));
  const dialogCss = await readModule('components/tool-palettes-dialogs.css');
  assert.ok(dialogCss.includes('.tool-palettes-dialog__backdrop'));
  assert.ok(dialogCss.includes('.tool-palettes-dialog__foot'));
  assert.ok(dialogCss.includes('.tool-palettes-dialog__shapes.is-empty'));
  assert.ok(dialogCss.includes('[data-pending]'));
  // View Options is tightened to the official narrow form and draws its dark
  // preview with CSS only, driven by the real size and style state.
  assert.ok(dialogCss.includes(".tool-palettes-dialog[data-testid='tool-palettes-view-options']"));
  assert.ok(dialogCss.includes('width: min(236px, calc(100vw - 32px))'));
  assert.ok(dialogCss.includes('.tool-palettes-view__size'));
  assert.ok(dialogCss.includes('.tool-palettes-view__preview-icon'));
  assert.ok(dialogCss.includes('--tp-preview-px'));
  assert.ok(dialogCss.includes('background: #111'));
  assert.ok(dialogCss.includes("[data-view-style='list']"));
  assert.ok(dialogCss.includes("[data-view-style='iconWithText']"));
  assert.ok(dialogCss.includes('.tool-palettes-view__styles'));
  assert.equal(dialogCss.includes('.tool-palettes-view__preview img'), false, 'no image element in the preview');
});

test('the dialog shell keeps the palette alive on Escape', async () => {
  const shell = await readModule('components/ToolPalettesDialogShell.tsx');
  // The palette's own Escape listener lives on the window in the bubble phase;
  // the shell consumes the press in the capture phase first.
  assert.ok(shell.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes('event.stopPropagation()'));
  assert.ok(shell.includes('useConfirmDialogFocus'), 'the trap and focus restore are shared');
  assert.ok(shell.includes('role="dialog"'));
  assert.ok(shell.includes('aria-modal="true"'));
});

test('no new source names the reference product, and none hardcodes copy', async () => {
  const sources = await Promise.all([
    readModule('tools/tool-palettes.ts'),
    readModule('components/ToolPalettesPanel.tsx'),
    readModule('components/ToolPalettesDialogShell.tsx'),
    readModule('components/ToolPalettesViewOptionsDialog.tsx'),
    readModule('components/ToolPalettesToolPropertiesDialog.tsx'),
    readModule('components/ToolPalettesFlyoutOptionsDialog.tsx'),
  ]);
  for (const source of sources) {
    assert.equal(/AutoCAD/i.test(source), false, 'no reference product name');
    assert.equal(/2024/.test(source), false, 'no reference release name');
    assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hardcoded CJK copy');
  }
});

test('every new key exists in both languages with the same placeholders', () => {
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of NEW_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    assert.equal(/AutoCAD/i.test(zh[key]) || /AutoCAD/i.test(en[key]), false, `${key} names no product`);
  }
  // The placeholder-bearing new keys are the OK tooltip and the error line.
  assert.match(t('toolpalettes.view.ok_hint', { px: 24 }), /24/);
  assert.match(t('toolpalettes.view.ok_hint', { px: 16 }), /16/);
  assert.match(t('toolpalettes.view.ok_hint_session', { px: 24 }), /24/);
  assert.match(
    t('toolpalettes.view.write_failed', { error: 'settings.not_persisted: read-only' }),
    /settings\.not_persisted: read-only/,
    'the failure line shows the host error verbatim',
  );
  // Every View Options string is user-facing: no reference product/release name,
  // no developer note about this build or the preference file.
  for (const key of Object.keys(en).filter(key => key.startsWith('toolpalettes.view.'))) {
    const copy = `${en[key]} ${zh[key]}`;
    assert.equal(
      /AutoCAD|2024|this build|this host|not modelled|not modeled|preference\.json|reference|本版本|本构建|本宿主|未建模|参考/.test(copy),
      false,
      `${key} stays user-facing: ${copy}`,
    );
  }
});

// --- host-backed preference: strict parse, read, write/read-back, old host ------

/** A minimal fake of the two settings IPCs, with an in-memory durable snapshot. */
function createHost(initial, options = {}) {
  let snapshot = initial;
  let waitingReads = options.waitingReads ?? 0;
  const calls = [];
  const invoke = async (command, args) => {
    calls.push({ command, args });
    if (command === 'cad_settings') {
      if (waitingReads > 0) {
        waitingReads -= 1;
        throw new Error('cad_waiting');
      }
      if (options.readError) throw new Error(options.readError);
      return snapshot;
    }
    if (command === 'cad_set_setting') {
      if (options.writeError) throw new Error(options.writeError);
      if (options.refuseWrite) return { accepted: false };
      if (!options.ignoreWrite) {
        const parsed = JSON.parse(String(args.value));
        const base = snapshot !== null && typeof snapshot === 'object' ? snapshot : {};
        snapshot = { ...base, toolPalettesView: parsed };
      }
      return { accepted: true };
    }
    throw new Error(`unexpected command ${command}`);
  };
  return { invoke, calls, snapshot: () => snapshot };
}

const NEXT_VIEW = { style: 'iconOnly', size: 'large', applyTo: 'allPalettes' };

test('the setting key is the root toolPalettesView leaf and its payload is strict JSON text', () => {
  assert.equal(TOOL_PALETTES_VIEW_SETTING_KEY, 'toolPalettesView');
  const payload = toolPalettesViewSettingPayload({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' });
  assert.equal(payload, '{"style":"iconOnly","size":"large","applyTo":"allPalettes"}');
  // Normalization still protects the payload from an out-of-range draft built in code.
  assert.equal(
    toolPalettesViewSettingPayload({ style: 'details', size: 'large', applyTo: 'allPalettes' }),
    '{"style":"iconWithText","size":"large","applyTo":"allPalettes"}',
  );
});

test('the host preference parses strictly: exactly three closed fields, no per-field fallback', () => {
  assert.deepEqual(
    { ...parseToolPalettesViewSetting({ style: 'iconOnly', size: 'large', applyTo: 'allPalettes' }) },
    NEXT_VIEW,
  );
  const invalid = [
    { style: 'list', size: 'medium' },
    { style: 'list', size: 'medium', applyTo: 'allPalettes', extra: true },
    { style: 'details', size: 'medium', applyTo: 'currentPalette' },
    { style: 'list', size: 'huge', applyTo: 'currentPalette' },
    { style: 'list', size: 'medium', applyTo: 'somePalettes' },
    { style: 'List', size: 'medium', applyTo: 'allPalettes' },
    { style: 'list', size: 'medium ', applyTo: 'allPalettes' },
    null, undefined, 'list', 42, [], ['list', 'medium', 'allPalettes'],
  ];
  for (const value of invalid) {
    assert.equal(parseToolPalettesViewSetting(value), null, JSON.stringify(value));
  }
  assert.equal(
    toolPalettesViewEquals(
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
    ),
    true,
  );
  assert.equal(
    toolPalettesViewEquals(
      { style: 'list', size: 'small', applyTo: 'currentPalette' },
      { style: 'list', size: 'small', applyTo: 'allPalettes' },
    ),
    false,
  );
});

test('a snapshot without toolPalettesView is an older host; a malformed one is invalid', () => {
  assert.deepEqual(readToolPalettesViewFromSnapshot({}), { kind: 'absent' });
  assert.deepEqual(readToolPalettesViewFromSnapshot({ grid: true, theme: 'dark' }), { kind: 'absent' });
  assert.deepEqual(
    readToolPalettesViewFromSnapshot({ toolPalettesView: { style: 'iconOnly', size: 'large', applyTo: 'allPalettes' } }),
    { kind: 'available', view: NEXT_VIEW },
  );
  for (const bad of [
    null,
    'settings',
    { toolPalettesView: null },
    { toolPalettesView: { style: 'details', size: 'medium', applyTo: 'currentPalette' } },
    { toolPalettesView: { style: 'list', size: 'medium' } },
    { toolPalettesView: { style: 'list', size: 'medium', applyTo: 'allPalettes', extra: true } },
  ]) {
    assert.deepEqual(readToolPalettesViewFromSnapshot(bad), { kind: 'invalid' }, JSON.stringify(bad));
  }
});

test('the host read retries cad_waiting and reports absent, invalid, failure and value', async () => {
  const waiting = createHost({ toolPalettesView: NEXT_VIEW }, { waitingReads: 2 });
  const read = await readToolPalettesViewPreference(waiting.invoke, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.deepEqual(read, { kind: 'available', view: NEXT_VIEW });
  assert.equal(waiting.calls.length, 3, 'two waiting reads then the snapshot');

  const oldHost = createHost({});
  assert.deepEqual(await readToolPalettesViewPreference(oldHost.invoke, { attempts: 1 }), { kind: 'absent' });

  const malformed = createHost({ toolPalettesView: { style: 'details', size: 'medium', applyTo: 'currentPalette' } });
  assert.deepEqual(await readToolPalettesViewPreference(malformed.invoke, { attempts: 1 }), { kind: 'invalid' });

  const failed = createHost({}, { readError: 'cad_settings offline' });
  assert.deepEqual(
    await readToolPalettesViewPreference(failed.invoke, { attempts: 1 }),
    { kind: 'failed', error: 'cad_settings offline' },
  );
});

test('OK writes cad_set_setting, confirms the read-back, and never reports an unconfirmed value', async () => {
  const host = createHost({ toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } });
  const commit = await writeToolPalettesViewPreference(host.invoke, NEXT_VIEW, {
    attempts: 2,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.deepEqual(commit, { kind: 'persisted', view: NEXT_VIEW });
  assert.equal(host.calls[0].command, 'cad_set_setting');
  assert.deepEqual(host.calls[0].args, {
    key: 'toolPalettesView',
    value: '{"style":"iconOnly","size":"large","applyTo":"allPalettes"}',
  });
  assert.equal(host.calls[1].command, 'cad_settings', 'success is confirmed by a fresh read');
  // A restart reads the same value back from the host's durable snapshot.
  assert.deepEqual(
    await readToolPalettesViewPreference(host.invoke, { attempts: 1 }),
    { kind: 'available', view: NEXT_VIEW },
  );

  // A waiting host retries the read-back instead of declaring failure.
  const slow = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { waitingReads: 1 },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(slow.invoke, NEXT_VIEW, { attempts: 3, delayMs: 0, sleep: async () => {} }),
    { kind: 'persisted', view: NEXT_VIEW },
  );

  // A refused write returns the stable host code and changes nothing.
  const refused = createHost({}, { writeError: 'settings.invalid_value' });
  assert.deepEqual(
    await writeToolPalettesViewPreference(refused.invoke, NEXT_VIEW, { attempts: 1, sleep: async () => {} }),
    { kind: 'failed', error: 'settings.invalid_value' },
  );

  // Accepted but never visible: the real host error wins when present, and the
  // generic not-visible code is the last resort — never a fake success.
  const stale = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { ignoreWrite: true },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(stale.invoke, NEXT_VIEW, {
      attempts: 2,
      delayMs: 0,
      sleep: async () => {},
      hostError: () => 'settings.not_persisted: preference store is read-only',
    }),
    { kind: 'failed', error: 'settings.not_persisted: preference store is read-only' },
  );
  const staleWithoutError = createHost(
    { toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } },
    { ignoreWrite: true },
  );
  assert.deepEqual(
    await writeToolPalettesViewPreference(staleWithoutError.invoke, NEXT_VIEW, {
      attempts: 2,
      delayMs: 0,
      sleep: async () => {},
    }),
    { kind: 'failed', error: 'settings.not_visible' },
  );
});

test('an older host keeps the session-only path and receives no write', async () => {
  const host = createHost({});
  assert.deepEqual(
    await readToolPalettesViewPreference(host.invoke, { attempts: 1 }),
    { kind: 'absent' },
  );
  const sessionView = { style: 'list', size: 'small', applyTo: 'currentPalette' };
  const sessionCommit = await applyToolPalettesViewPreference(host.invoke, sessionView, false);
  assert.deepEqual(sessionCommit, { kind: 'session', view: sessionView });
  assert.equal(host.calls.some(call => call.command === 'cad_set_setting'), false,
    'an old host is never written to as if it persisted the choice');

  // A host that reports the field takes the real write path.
  const current = createHost({ toolPalettesView: { style: 'iconWithText', size: 'medium', applyTo: 'currentPalette' } });
  const persisted = await applyToolPalettesViewPreference(current.invoke, NEXT_VIEW, true, {
    attempts: 1,
    sleep: async () => {},
  });
  assert.deepEqual(persisted, { kind: 'persisted', view: NEXT_VIEW });
  assert.equal(current.calls[0].command, 'cad_set_setting');
});
