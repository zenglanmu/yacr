// Tool Palettes: the View Options store/draft, the two read-only tool dialogs,
// the palette menu and the redraw the view style actually drives.
//
// Nothing here mounts React, runs a host or paints a pixel. What is pinned is the
// part that would be wrong silently: a view style that stopped redrawing the
// palette, a size stop that no longer reached the glyph, an `OK` that applied
// nothing (or a `Cancel` that applied anyway), a menu entry that opened a dialog
// nobody built, a Tool Properties row that filled an absent field with a
// plausible value, and copy that named the reference product.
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
  TOOL_PALETTES_VIEW_STYLES,
  formatToolPoint,
  normalizeViewState,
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
  toolPalettesViewSnapshot,
  toolPropertiesModel,
  viewOptionsCancel,
  viewOptionsDirty,
  viewOptionsDraft,
  viewOptionsOk,
} from '../src/tools/tool-palettes.ts';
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
  'toolpalettes.view.cancel', 'toolpalettes.view.none', 'toolpalettes.view.one_palette',
  'toolpalettes.view.note',
  'toolpalettes.tool_properties.title', 'toolpalettes.tool_properties.image',
  'toolpalettes.tool_properties.name', 'toolpalettes.tool_properties.description',
  'toolpalettes.tool_properties.general', 'toolpalettes.tool_properties.color',
  'toolpalettes.tool_properties.layer', 'toolpalettes.tool_properties.linetype',
  'toolpalettes.tool_properties.no_tool', 'toolpalettes.tool_properties.close_button',
  'toolpalettes.tool_properties.pending', 'toolpalettes.tool_properties.read_only',
  'toolpalettes.tool_properties.no_document',
  'toolpalettes.flyout.title', 'toolpalettes.flyout.available', 'toolpalettes.flyout.empty',
  'toolpalettes.flyout.note', 'toolpalettes.flyout.close_button',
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

test('the view state is session memory: apply, notify once, reset, nothing on disk', async () => {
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

  // Nothing is persisted: this build has no palette display-setting channel, so a
  // storage write here would be a promise the next launch breaks.
  const model = await readModule('tools/tool-palettes.ts');
  assert.equal(/\b(?:localStorage|sessionStorage|indexedDB)\s*[.[]/.test(model), false);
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

test('both Apply to values reach the one palette, and the copy says so', () => {
  const current = viewState({ applyTo: 'currentPalette' });
  const all = viewState({ applyTo: 'allPalettes' });
  // The palette layout does not branch on the target, because there is one palette.
  assert.equal(toolPalettesIconPx(current), toolPalettesIconPx(all));
  assert.equal(toolPalettesTileMinWidthPx(current), toolPalettesTileMinWidthPx(all));
  assert.match(t('toolpalettes.view.one_palette'), /Blocks/, 'the note names the single palette');
  // Session scope is stated, not implied.
  assert.match(t('toolpalettes.view.note'), /session/);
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
  assert.match(t('toolpalettes.flyout.empty'), /INSERT/);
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
  // The disabled entries are honest: one sentence names everything they lack.
  assert.match(t('toolpalettes.menu.pending'), /Not in this build/);
});

test('the View Options dialog is the reference form: slider, three radios, target, OK/Cancel', async () => {
  const dialog = await readModule('components/ToolPalettesViewOptionsDialog.tsx');
  assert.ok(dialog.includes("from '../tools/tool-palettes.ts'"));
  // The reference field labels, in the reference reading order.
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
  // Two buttons, because the reference dialog has OK and Cancel and neither an
  // Apply nor a Help action exists to wire.
  assert.ok(dialog.includes("toolpalettes.view.ok") && dialog.includes("toolpalettes.view.cancel"));
  assert.equal(dialog.includes("toolpalettes.view.apply'"), false, 'no Apply button');
  assert.equal(dialog.includes('toolpalettes.view.help'), false, 'no Help button');
  // The commit path: seed from the applied state, publish the draft on OK.
  assert.ok(dialog.includes('viewOptionsDraft(applied)'));
  assert.ok(dialog.includes('onOk(viewOptionsOk(draft))'));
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
  // The reference entry is a right-click menu; the header button opens the same
  // list, so the surface is reachable with a pointer and with the keyboard.
  assert.ok(panel.includes('onContextMenu'));
  assert.ok(panel.includes('aria-haspopup="menu"') && panel.includes('aria-expanded={menuOpen}'));
  // The menu owns its Escape so closing it does not cost the float.
  assert.ok(panel.includes('event.stopPropagation()'));
  // The pending rows say why inside the menu (a disabled button hides its tooltip).
  assert.ok(panel.includes('tool-palettes__menu-note'));
  assert.ok(panel.includes("t('toolpalettes.menu.pending')"));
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
  // The one placeholder-bearing new key is the OK tooltip.
  assert.match(t('toolpalettes.view.ok_hint', { px: 24 }), /24/);
  assert.match(t('toolpalettes.view.ok_hint', { px: 16 }), /16/);
});
