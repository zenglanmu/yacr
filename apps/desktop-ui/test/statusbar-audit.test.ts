// Status bar + Object Selection Filters dialog usability/accessibility audit.
//
// Source contracts on purpose: the dialog's modal mechanics live in the shared
// focus hook, the bar's readouts are host projections, and the suites run
// without a DOM. This audit pins the accessibility repairs made in round 27
// (value-carrying accessible names, ARIA group for the scale chip, listbox
// arrow-key navigation, aria-busy/describedby, touch targets) plus the honest
// boundaries around pending controls and real state writes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import * as selectionFilterDialog from '../src/cad/selection-filter-dialog.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u9fff\uf900-\ufaff]/;

/** Strip comments so a product name in a source note is not mistaken for UI copy. */
function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function literalKeys(source) {
  return [...source.matchAll(/\bt\('([A-Za-z0-9_.]+)'/g)].map(match => match[1]);
}

/** The body of one top-level CSS rule by its exact single-line selector. */
function rule(css, selector) {
  const start = css.indexOf(`\n${selector} {`);
  assert.ok(start >= 0, `missing CSS rule ${selector}`);
  const open = css.indexOf('{', start);
  const close = css.indexOf('}', open);
  return css.slice(open + 1, close);
}

test('status bar readouts carry their values and controls keep real accessible names', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  assert.ok(bar.includes('role="contentinfo"'), 'the bar is a named contentinfo region');
  assert.ok(bar.includes('aria-live="polite"'), 'the state word is a polite live region');
  assert.ok(bar.includes("aria-label={`${t('status.space.aria')}: ${spaceLabel}`}"),
    'the space readout announces the active space, not only its generic label');
  assert.ok(bar.includes("aria-label={`${t('status.grip_session.aria')}: ${statusBarGripTitle(gripBadge, t)}`}"),
    'the grip readout announces its mode and key hints');
  assert.ok(bar.includes("aria-label={`${t('error.status.open')}: ${bannerText}`}"),
    'the error trigger name keeps the host sentence it opens');
  assert.equal(bar.includes("aria-label={t('error.status.open')}"), false,
    'the error trigger label must not drop the visible message');
  assert.ok(bar.includes('role="group"'), 'the annotation-scale chip is a labelled group');
  assert.ok(bar.includes("const annotationScale = statusBarAnnotationScaleLabel(shell.status);"));
  assert.ok(bar.includes('const scaleChoices = activeScaleChoices(shell.status);'));
  assert.ok(bar.includes('volatileStatusStore.getCursor'), 'coordinates come from the host cursor store');
  assert.ok(bar.includes('make2dProgressView(shell.status?.make2dProgress, t)'));
  assert.ok(bar.includes('pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t)'));
  assert.ok(bar.includes('recoveryProgressView(shell.status?.recoveryProgress, t)'));
  assert.ok(bar.includes('statusBannerText(shell.errorText, t)'), 'notifications use the shared banner wording');
  assert.ok(bar.includes('className={`statusbar__notice statusbar__notice--${bannerTone(shell.errorText)}`}'));
  assert.equal(CJK.test(bar), false, 'no hardcoded CJK');
  assert.equal(/AutoCAD|2024/i.test(stripComments(bar)), false, 'no reference product name in shipped copy');
  // The bar is a projection: no direct I/O, storage or host state writes.
  assert.equal(/invoke\(|fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(bar), false);
  assert.equal(/shell\.status\s*=/.test(bar), false, 'no host status write from the bar');
  assert.equal(bar.includes('useState'), false, 'no local mirror in the drafting bar');
});

test('the BIM status strip renders the real readouts, actions and background chips', async () => {
  const domainBar = await readModule('components/DomainStatusBar.tsx');
  for (const kind of ['toolStep', 'selection', 'viewMode', 'space', 'workset', 'designOption']) {
    assert.ok(domainBar.includes(`case '${kind}':`), `readout ${kind} is real`);
  }
  assert.ok(domainBar.includes('shell.status?.selection?.count'), 'selection count is the host count');
  assert.ok(domainBar.includes("t('status.selection', { count })"));
  assert.ok(domainBar.includes('make2dProgressView(shell.status?.make2dProgress, t)'));
  assert.ok(domainBar.includes('pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t)'));
  assert.ok(domainBar.includes('recoveryProgressView(shell.status?.recoveryProgress, t)'));
  assert.ok(domainBar.includes('role="alert"'), 'the error banner is announced as an alert');
  assert.ok(domainBar.includes('role="status"'), 'notices are announced as status');
  assert.ok(domainBar.includes('aria-label={spec.ariaLabel ?? t(spec.ariaLabelKey)}'));
  assert.ok(domainBar.includes('disabled={!enabled}'), 'command items follow admission');
  assert.ok(domainBar.includes('title={title}'));
  assert.ok(domainBar.includes('shell.runCommand(item.command)'));
  assert.ok(domainBar.includes('shell.runAction(item.action)'));
  assert.equal(CJK.test(domainBar), false, 'no hardcoded CJK in the BIM strip');
  assert.equal(/invoke\(|fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(domainBar), false);
  assert.equal(/shell\.status\s*=/.test(domainBar), false, 'no host status write from the BIM strip');

  const items = BIM_STATUS_BAR.items ?? [];
  const filter = items.find(item => item.id === 'bim.status.filter');
  assert.ok(filter, 'the BIM bar keeps its selection-filter button');
  assert.equal(filter.command, 'FILTER');
  assert.equal(filter.pendingKey, undefined, 'the filter entry is a real command, not a pending placeholder');
  assert.ok(filter.labelKey && filter.hintKey);
});

test('every catalog key the audited components read exists in both locales', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  const domainBar = await readModule('components/DomainStatusBar.tsx');
  const keys = new Set([
    ...literalKeys(bar),
    ...literalKeys(dialog),
    ...literalKeys(domainBar),
  ]);
  for (const value of Object.values(selectionFilterDialog)) {
    if (typeof value === 'string' && value.startsWith('selection_filter.')) keys.add(value);
  }
  for (const row of selectionFilterDialog.SELECTION_FILTER_PROPERTIES) keys.add(row.labelKey);
  for (const row of selectionFilterDialog.SELECTION_FILTER_OPERATORS) keys.add(row.labelKey);
  for (const row of selectionFilterDialog.SELECTION_FILTER_COMPARATORS) keys.add(row.labelKey);
  for (const row of selectionFilterDialog.SELECTION_FILTER_LOGIC_OPTIONS) keys.add(row.labelKey);
  for (const row of selectionFilterDialog.SELECTION_FILTER_AXIS_ROWS) keys.add(row.labelKey);
  for (const row of selectionFilterDialog.SELECTION_FILTER_BUTTONS) keys.add(row.labelKey);
  assert.ok(keys.size > 0, 'the scan found real catalog keys');
  for (const locale of [zh, en]) {
    for (const key of keys) {
      assert.equal(typeof locale[key], 'string', `missing catalog key ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty catalog key ${key}`);
    }
  }
});

test('the Object Selection Filters dialog keeps modal, focus-path and validation wiring', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');
  const focus = await readModule('components/confirm-focus.ts');

  // Modal shell: portalled card, labelled by its heading, describing its note.
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="selection-filter-heading"'));
  assert.ok(dialog.includes('aria-describedby="selection-filter-pending-note"'));
  assert.ok(dialog.includes('aria-busy={busy}'), 'the in-flight Apply state is exposed to AT');
  assert.ok(dialog.includes('data-testid="selection-filter-dialog"'));

  // Shared focus helper: focus Cancel on open, trap Tab, Escape closes and
  // focus returns to the opener (the hook owns the keydown + restore logic).
  // Every close path shares the busy guard, so an in-flight Apply stays open.
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, requestClose);'));
  assert.ok(dialog.includes('<Button ref={cancelRef} disabled={busy} title={busyTitle} onClick={requestClose}>'));
  assert.ok(focus.includes("event.key === 'Escape'"));
  assert.ok(focus.includes("event.key !== 'Tab'"));
  assert.ok(focus.includes('last.focus()'));
  assert.ok(focus.includes('first.focus()'));
  assert.ok(focus.includes('target.focus({ preventScroll: true })'));
  assert.ok(focus.includes('document.contains(target)'), 'focus returns only to a still-mounted opener');

  // Close paths: header ×, Cancel and backdrop pointerdown.
  assert.ok(dialog.includes("label={t('dialog.options.close')}"));
  assert.ok(dialog.includes("title={busy ? t(BUSY_KEY) : t('dialog.options.close')}"));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.equal((dialog.match(/onClick=\{requestClose\}/g) ?? []).length, 2, 'header close + Cancel');

  // Validation and submit errors stay announced.
  assert.ok(dialog.includes('selectionFilterTermError({ property, operator, value })'));
  assert.ok(dialog.includes('aria-invalid={localDraftError !== null ? true : undefined}'));
  assert.ok(dialog.includes('className="selection-filter__error" role="alert"'));
  assert.ok(dialog.includes("t(SELECTION_FILTER_SUBMIT_FAILED_KEY"));
  assert.ok(dialog.includes('await shell.submitCommand(command);'));
  assert.ok(dialog.includes('onClose();'), 'Apply closes after the admitted submit resolves');
  assert.ok(dialog.includes('role="alert"'), 'submit failures render an alert');
  assert.ok((dialog.match(/role="alert"/g) ?? []).length >= 2, 'draft and submit errors both alert');
  assert.equal(dialog.includes('invoke('), false, 'the dialog never calls IPC directly');
  assert.equal(/fetch\(|localStorage|sessionStorage|indexedDB|WebSocket/.test(dialog), false);

  // Listbox conventions: roving tab stop + arrow/Home/End moves selection and
  // focus; the empty-list placeholder is presentational inside the listbox.
  assert.ok(dialog.includes('role="listbox"'));
  assert.ok(dialog.includes('role="option"'));
  assert.ok(dialog.includes('className="selection-filter__list-empty" role="presentation"'));
  assert.ok(dialog.includes("['ArrowDown', 'ArrowUp', 'Home', 'End']"));
  assert.ok(dialog.includes('onKeyDown={event => onPropertyKeyDown(event, row.command)}'));
  assert.ok(dialog.includes('onKeyDown={event => onFilterItemKeyDown(event, index)}'));
  assert.ok(dialog.includes('tabIndex={property === row.command ? 0 : -1}'));
  assert.ok(dialog.includes('tabIndex={selectedIndex === index || (selectedIndex === null && index === 0) ? 0 : -1}'));
  assert.ok(dialog.includes('propertyRefs.current[next]?.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('filterItemRefs.current[next]?.focus({ preventScroll: true })'));

  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(/AutoCAD|2024/i.test(stripComments(dialog)), false, 'no reference product name in shipped copy');
  assert.equal(/shell\.status\s*=/.test(dialog), false, 'no host status write from the dialog');
});

test('the dialog disabled states explain themselves and named filters stay honest placeholders', async () => {
  const dialog = await readModule('components/ObjectSelectionFiltersDialog.tsx');

  // Live controls carry a real reason while disabled.
  assert.ok(dialog.includes("button('add_to_list').enabled ? undefined : (draftError ?? pendingTitleFor('add_to_list'))"));
  assert.ok(dialog.includes("selectedTerm === null ? t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY) : (draftError ?? pendingTitleFor('substitute'))"));
  assert.ok(dialog.includes("button('edit_item').enabled ? undefined : t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)"));
  assert.ok(dialog.includes("button('delete').enabled ? undefined : t(SELECTION_FILTER_SELECT_ITEM_HINT_KEY)"));
  assert.ok(dialog.includes("button('clear_list').enabled ? undefined : t(SELECTION_FILTER_LIST_EMPTY_KEY)"));
  assert.ok(dialog.includes("title={busy ? busyTitle : (button('apply').enabled && refusal === null ? undefined : footerHint)}"),
    'Apply explains a refusal or missing document and shows the busy title while submitting');
  assert.ok(dialog.includes('disabled={!button(\'apply\').enabled || refusal !== null || busy}'));

  // Named filters are not modelled: the controls stay disabled with the
  // pending sentence, the Current list shows <None>, and Save As keeps the
  // 18-character limit and its placeholder copy.
  assert.ok(dialog.includes('t(SELECTION_FILTER_NAMED_HINT_KEY)'));
  assert.ok(dialog.includes('t(SELECTION_FILTER_CURRENT_NONE_KEY)'));
  const currentBlock = dialog.slice(
    dialog.indexOf('id="selection-filter-current"'),
    dialog.indexOf('</select>', dialog.indexOf('id="selection-filter-current"')),
  );
  assert.ok(currentBlock.includes('disabled'));
  assert.ok(currentBlock.includes('data-pending="true"'));
  assert.ok(currentBlock.includes('title={pendingTitle}'));
  assert.ok(currentBlock.includes('aria-describedby="selection-filter-named-hint"'));
  const saveAsStart = dialog.indexOf('id="selection-filter-save-as"');
  const saveAsBlock = dialog.slice(saveAsStart, dialog.indexOf('/>', saveAsStart));
  assert.ok(saveAsBlock.includes('disabled'));
  assert.ok(saveAsBlock.includes('data-pending="true"'));
  assert.ok(saveAsBlock.includes('title={pendingTitle}'));
  assert.ok(saveAsBlock.includes('maxLength={SELECTION_FILTER_NAME_MAX}'));
  assert.ok(saveAsBlock.includes('placeholder={t(SELECTION_FILTER_SAVE_AS_PLACEHOLDER_KEY)}'));
  const deleteNamedAt = dialog.indexOf("title={pendingTitleFor('delete_current_filter_list')}");
  assert.ok(deleteNamedAt > 0);
  const deleteNamedBlock = dialog.slice(dialog.lastIndexOf('<Button', deleteNamedAt), deleteNamedAt);
  assert.ok(deleteNamedBlock.includes('disabled'));
  assert.ok(deleteNamedBlock.includes('data-pending="true"'));

  // Pending controls never carry a live handler: the four pending buttons and
  // the operator/axis rows stay disabled with the pending title.
  const pendingIds = ['select', 'add_selected_object', 'delete_current_filter_list', 'help'];
  for (const id of pendingIds) {
    assert.ok(dialog.includes(`label('${id}')`), `pending button ${id} still renders`);
  }
  assert.ok(dialog.includes("title={pendingTitleFor('select')}"));
  assert.ok(dialog.includes("title={pendingTitleFor('add_selected_object')}"));
  assert.ok(dialog.includes("data-pending=\"true\""));
  assert.ok(dialog.includes('title={pendingTitle}'));
  assert.ok(dialog.includes('disabled'), 'the named/X/Y/Z controls stay visibly disabled');
});

test('the selection filter sheet is bounded, scrollable, focus-visible and touch-sized', async () => {
  const css = await readModule('components/object-selection-filters.css');
  const card = rule(css, '.selection-filter');
  assert.ok(card.includes('width: min(760px, calc(100vw - 32px));'), 'card never exceeds the viewport');
  assert.ok(card.includes('min-height: 0;'));
  assert.ok(card.includes('max-height: calc(100vh - 32px);'));
  assert.ok(card.includes('max-height: calc(100dvh - 32px);'));
  assert.ok(card.includes('overflow: hidden;'), 'the card clips while its body scrolls');

  const body = rule(css, '.selection-filter__body');
  assert.ok(body.includes('min-height: 0;'));
  assert.ok(body.includes('overflow-y: auto;'));
  assert.ok(body.includes('overscroll-behavior: contain;'));

  for (const selector of [
    '.selection-filter__hint',
    '.selection-filter__error',
    '.selection-filter__footer-hint',
    '.selection-filter__list-empty',
  ]) {
    assert.ok(rule(css, selector).includes('overflow-wrap: anywhere;'), `${selector} wraps long words`);
  }
  assert.ok(css.includes('.selection-filter__list-item:focus-visible,'));
  assert.ok(css.includes('outline: 2px solid var(--focus);'));
  assert.ok(css.includes('@media (max-width: 640px)'), 'the two columns collapse on a narrow card');
  assert.ok(css.includes('.selection-filter__columns { grid-template-columns: minmax(0, 1fr); }'));

  const coarse = css.slice(css.indexOf('@media (pointer: coarse)'));
  assert.ok(coarse.length > 0, 'coarse pointers get their own target sizes');
  assert.ok(coarse.includes('min-height: 40px;'));
  for (const selector of [
    '.selection-filter__list-item',
    '.selection-filter__option',
    '.selection-filter__control',
    '.selection-filter__footer .ui-button',
    '.selection-filter__group .ui-button',
  ]) {
    assert.ok(coarse.includes(selector), `touch target for ${selector}`);
  }
  assert.ok(coarse.includes('.selection-filter__expression-field { height: auto; min-height: 64px; }'));
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in the stylesheet');
});

test('the drafting status bar keeps its fixed cells, clipping and scroll fallback', async () => {
  const css = await readCss();
  const bar = rule(css, '.statusbar');
  assert.ok(bar.includes('height: 26px;'), 'the row stays one fixed line');
  assert.ok(bar.includes('overflow: hidden;'), 'an over-subscribed bar clips at its own edge');

  const coords = rule(css, '.statusbar__coords .mono');
  assert.ok(coords.includes('max-width: 30ch;'), 'a long coordinate is bounded, not unbounded');
  assert.ok(coords.includes('text-overflow: ellipsis;'));
  assert.ok(coords.includes('white-space: nowrap;'));

  const params = rule(css, '.statusbar__params');
  assert.ok(params.includes('min-width: 0;'));
  assert.ok(params.includes('overflow-x: auto;'), 'the parameter strip is the one scrollable part');
  assert.ok(params.includes('flex-shrink: 100;'), 'the strip gives up width first');

  const scale = rule(css, '.statusbar__scale');
  assert.ok(scale.includes('flex: 0 0 auto;'));
  assert.ok(scale.includes('width: 18ch;'));
  assert.ok(scale.includes('height: 20px;'));
  const scaleValue = rule(css, '.statusbar__scale .mono');
  assert.ok(scaleValue.includes('text-overflow: ellipsis;'));
  assert.ok(scaleValue.includes('white-space: nowrap;'));

  for (const selector of ['.statusbar__error', '.statusbar__notice']) {
    const banner = rule(css, selector);
    assert.ok(banner.includes('max-width: 44ch;'), `${selector} is bounded`);
    assert.ok(banner.includes('text-overflow: ellipsis;'), `${selector} clips honestly`);
    assert.ok(banner.includes('white-space: nowrap;'));
  }
  assert.ok(css.includes(':focus-visible { outline: 2px solid var(--focus); outline-offset: 1px; }'),
    'the shared focus-visible outline covers the bar controls');
  assert.ok(css.includes('.statusbar__error:focus-visible'));
});

test('the surface wiring opens the dialog through the one selector/store path', async () => {
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isSelectionFilterDialogCommand'));
  assert.ok(selectors.includes("case 'selectionFilter': openSelectionFilter(); break;"));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('<ObjectSelectionFiltersDialog onClose={closeSelectionFilter} />'));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly selectionFilter: boolean'));
});
