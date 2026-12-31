// Quick Properties audit: compact palette rows/edit/read-only/empty states,
// customize dialog states and real settings I/O, layered focus/Escape/busy
// guards, titles/disabled states, long-label ellipsis, scoped CSS, >=22px
// touch targets, narrow-window overflow, catalog-key closure, no hard-coded
// CJK/product copy, and no extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  quickPropertiesCustomizationConfig,
  quickPropertiesCustomizationDraft,
  quickPropertiesTypeEnabled,
  quickPropertiesTypeLabelKey,
  sameQuickPropertiesCustomizationConfig,
  toggleQuickPropertiesGeneral,
  toggleQuickPropertiesType,
  toggleQuickPropertiesTypeKey,
} from '../src/properties/quick-properties-custom.ts';
import {
  QUICK_PROPERTIES_MAX_WIDTH,
  QUICK_PROPERTIES_MIN_WIDTH,
  QUICK_PROPERTIES_WIDTH,
  QUICK_PROPERTY_KEYS,
  QUICK_PROPERTY_LIMIT,
  quickPropertiesGeometry,
  quickPropertiesView,
  quickPropertiesWidth,
} from '../src/properties/quick-properties.ts';
import { quickPropertiesSelectionType } from '../src/properties/quick-properties-auto.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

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
  const code = stripComments(css);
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

const candidateKeys = [...QUICK_PROPERTY_KEYS];
const generalKeys = ['layer', 'color', 'linetype', 'lineweight', 'transparency'];
const supportedTypes = ['AcDbLine', 'AcDbCircle', 'AcDbBlockReference'];

function projection(extra = {}) {
  return {
    general: [...generalKeys],
    types: {
      AcDbLine: ['layer', 'color', 'start', 'end', 'length'],
      AcDbCircle: ['layer', 'color', 'center', 'radius'],
    },
    supportedTypes: [...supportedTypes],
    candidateKeys: [...candidateKeys],
    generalKeys: [...generalKeys],
    rejected: false,
    ...extra,
  };
}

function row(key, extra = {}) {
  return {
    key,
    group: 'entity',
    label: key,
    kind: 'text',
    editable: false,
    mixed: false,
    rawValue: 'v',
    value: 'v',
    mixedText: null,
    mixedHelp: null,
    options: [],
    editor: 'value',
    range: null,
    ...extra,
  };
}

test('rows keep the host view, edit flags and selection state without inventing data', () => {
  const p = projection();
  const view = {
    kind: 'single',
    count: 1,
    countLabel: null,
    mixedHelp: null,
    contextLabel: 'AcDbLine',
    sections: [
      { group: 'entity', label: 'Entity', rows: [row('id'), row('type', { value: 'AcDbLine' }), row('layer')] },
      {
        group: 'geometry',
        label: 'Geometry',
        rows: [
          row('start'),
          row('end'),
          row('length', { editable: true, editor: 'input' }),
          row('radius'),
        ],
      },
      { group: 'display', label: 'Display', rows: [row('color', { editable: true, editor: 'select' }), row('linetype')] },
    ],
  };
  const quick = quickPropertiesView(view, QUICK_PROPERTY_LIMIT, p);
  assert.deepEqual(
    quick.sections.flatMap(section => section.rows.map(item => item.key)),
    ['layer', 'start', 'end', 'length', 'color'],
  );
  // The compact view is a filter, never a second row model: edit/read-only
  // flags and the host values pass through unchanged.
  const length = quick.sections.flatMap(section => section.rows).find(item => item.key === 'length');
  assert.equal(length.editable, true);
  assert.equal(length.editor, 'input');
  const layer = quick.sections.flatMap(section => section.rows).find(item => item.key === 'layer');
  assert.equal(layer.editable, false);
  assert.equal(layer.editor, 'value');

  // Explicit empty type selection stays empty (no unrelated fallback rows).
  const emptyType = projection({ types: { AcDbLine: [] } });
  assert.deepEqual(quickPropertiesView(view, QUICK_PROPERTY_LIMIT, emptyType).sections, []);

  // Empty selection stays empty: the palette renders no fabricated rows.
  const empty = { ...view, kind: 'empty', count: 0, contextLabel: null, sections: [] };
  assert.equal(quickPropertiesView(empty, QUICK_PROPERTY_LIMIT, p), empty);

  // Mixed selection uses only the shared General list; the mixed facts are
  // read from the real host type row.
  const mixed = {
    ...view,
    kind: 'multi',
    sections: view.sections.map(section => ({
      ...section,
      rows: section.rows.map(item => (
        item.key === 'type' ? row('type', { mixed: true, value: null, rawValue: null }) : item
      )),
    })),
  };
  // Only rows the host actually projects for this entity are kept: General
  // keys absent from the view (lineweight/transparency) are never fabricated.
  assert.deepEqual(
    quickPropertiesView(mixed, QUICK_PROPERTY_LIMIT, p).sections.flatMap(section => section.rows.map(item => item.key)),
    ['layer', 'color', 'linetype'],
  );
  assert.deepEqual(
    quickPropertiesSelectionType({ count: 2, rows: [{ key: 'type', mixed: true, value: null }] }),
    { type: null, mixed: true },
  );
});

test('customization state edits, read-back comparison and geometry stay closed and bounded', () => {
  const p = projection();
  const draft = quickPropertiesCustomizationDraft(p);
  assert.deepEqual(draft.types.map(entry => entry.type), supportedTypes);
  let next = toggleQuickPropertiesTypeKey(p, draft, 'AcDbLine', 'radius', true);
  assert.ok(next.types.find(entry => entry.type === 'AcDbLine').keys.includes('radius'));
  next = toggleQuickPropertiesType(p, next, 'AcDbCircle', false);
  assert.equal(
    Object.prototype.hasOwnProperty.call(quickPropertiesCustomizationConfig(p, next).types, 'AcDbCircle'),
    false,
  );
  next = toggleQuickPropertiesGeneral(p, next, 'color', false);
  assert.equal(next.general.includes('color'), false);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbLine', false), true);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbBlockReference', false), false);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbLine', true), false);

  // The dialog compares the written configuration with the host read-back by
  // membership: a host echo with a different key order is still a match.
  assert.equal(sameQuickPropertiesCustomizationConfig(
    { general: ['layer', 'color'], types: { AcDbLine: ['layer', 'start', 'end'] } },
    { general: ['color', 'layer'], types: { AcDbLine: ['end', 'layer', 'start'] } },
  ), true);
  assert.equal(sameQuickPropertiesCustomizationConfig(
    { general: ['layer', 'color'], types: { AcDbLine: ['layer', 'start'] } },
    { general: ['layer', 'color'], types: { AcDbLine: ['layer', 'end'] } },
  ), false);
  assert.equal(sameQuickPropertiesCustomizationConfig(
    { general: ['layer'], types: { AcDbLine: ['layer'], AcDbCircle: ['layer'] } },
    { general: ['layer'], types: { AcDbLine: ['layer'] } },
  ), false);

  // Geometry and width are bounded: a tiny/large viewport never asks for a
  // window outside the declared min/max range.
  assert.equal(quickPropertiesWidth(100000), QUICK_PROPERTIES_WIDTH);
  assert.ok(quickPropertiesWidth(100000) <= QUICK_PROPERTIES_MAX_WIDTH);
  assert.equal(quickPropertiesWidth(undefined), QUICK_PROPERTIES_WIDTH);
  assert.ok(quickPropertiesWidth(200) >= QUICK_PROPERTIES_MIN_WIDTH);
  assert.equal(quickPropertiesGeometry(1853).width, QUICK_PROPERTIES_WIDTH);
  for (const type of supportedTypes) {
    const key = quickPropertiesTypeLabelKey(type);
    assert.ok(key !== null && typeof en[key] === 'string' && typeof zh[key] === 'string', type);
  }
});

test('the floating window keeps its real placement, drag handle, close path and semantics', async () => {
  const window = await readModule('components/QuickPropertiesWindow.tsx');
  assert.ok(window.includes("import { FloatingWindow } from './FloatingWindow.tsx';"));
  assert.ok(window.includes("import { PropertiesPalette } from './PropertiesPalette.tsx';"));
  assert.ok(window.includes("windowKey=\"quick-properties\""));
  assert.ok(window.includes('container="viewport"'));
  assert.ok(window.includes('dragHandle=".palette__head"'));
  assert.ok(window.includes('axes="width"'));
  assert.ok(window.includes('minWidth={QUICK_PROPERTIES_MIN_WIDTH}'));
  assert.ok(window.includes('maxWidth={QUICK_PROPERTIES_MAX_WIDTH}'));
  assert.ok(window.includes('stackGroup="quick-properties"'));
  assert.ok(window.includes('raiseOnPress={false}'));
  assert.ok(window.includes('role="complementary"'));
  assert.ok(window.includes("ariaLabel={t('quick_properties.title')}"));
  assert.ok(window.includes('testId="quick-properties"'));
  assert.ok(window.includes('resizeLabel={t(\'palette.resize_width\')}'));
  assert.ok(window.includes('defaultGeometry={layer => quickPropertiesGeometryForLocation('));
  assert.ok(window.includes('placementKey'));
  assert.ok(window.includes("qpLocation === null ? 'unknown' : String(qpLocation)"));
  assert.ok(window.includes("qpConfig === null ? 'default' : `${qpConfig.quadrant}:${qpConfig.distancePx}`"));
  assert.ok(window.includes('<PropertiesPalette variant="quick" onClose={closeQuickPropertiesPanel} />'));
  assert.ok(window.includes("import './quick-properties.css'"));
  // No second IPC or status writes in the window layer.
  assert.equal(DIRECT_IO.test(stripComments(window)), false);
  assert.equal(STATUS_WRITE.test(stripComments(window)), false);
  assert.equal(CJK.test(window), false);
});

test('quick palette rows edit/read-only, header naming, titles and empty state are wired', async () => {
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("const quick = variant === 'quick';"));
  assert.ok(palette.includes('quickPropertiesView(fullView, quickRowLimit, quickCustomization)'));
  assert.ok(palette.includes('quickPropertiesView(fullView, QUICK_PROPERTY_LIMIT, quickCustomization)'));
  assert.ok(palette.includes('quickPropertiesRowLimit(quickConfig, quickHovered)'));
  assert.ok(palette.includes('quickPropertiesFolded(quickConfig, quickHovered)'));
  assert.ok(palette.includes('statusQuickPropertiesCustomization(shell.status)'));
  assert.ok(palette.includes('statusQuickPropertiesConfig(shell.status)'));
  assert.ok(palette.includes("if (view.kind === 'empty' && !quick) void layersStore.load();"));
  // Header: read-only Object Type display, Customize trigger, Close and the
  // unobtrusive Open Properties entry are real controls.
  assert.ok(palette.includes('className="properties__quick-grip"'));
  assert.ok(palette.includes('aria-hidden="true"'));
  assert.ok(palette.includes('role="combobox"'));
  assert.ok(palette.includes('aria-readonly="true"'));
  assert.ok(palette.includes('aria-live="polite"'));
  assert.ok(palette.includes("aria-label={t('properties.topbar.object_type')}"));
  assert.ok(palette.includes('<span className="properties__context-label" title={contextLabel}>{contextLabel}</span>'));
  assert.ok(palette.includes("aria-label={t('quick_properties.customize')}"));
  assert.ok(palette.includes("title={t('quick_properties.customize')}"));
  assert.ok(palette.includes('onClick={() => setQuickCustomizeOpen(true)}'));
  assert.ok(palette.includes("label={t('properties.close')}"));
  assert.ok(palette.includes('onClick={closePalette}'));
  assert.ok(palette.includes('<QuickPropertiesCustomizeDialog onClose={() => setQuickCustomizeOpen(false)} />'));
  assert.ok(palette.includes('if (quick && onClose) { onClose(); return; }'));
  assert.ok(palette.includes("shell.runCommand('PROPERTIESCLOSE')"));
  assert.ok(palette.includes("onClick={() => { onClose?.(); shell.runCommand('PROPERTIES'); }}"));
  // Rows come from the same host view and keep the shared RowEditor/edit state
  // machine; labels ellipsize (title carries the full label), errors alert,
  // sections are real disclosure buttons and multi-selection explains scope.
  assert.ok(palette.includes("const editable = row.editor !== 'value';"));
  assert.ok(palette.includes('<RowEditor'));
  assert.ok(palette.includes("className={['properties__row', editable ? 'is-editable' : ''].filter(Boolean).join(' ')}"));
  assert.ok(palette.includes('<dt title={row.label}>'));
  assert.ok(palette.includes('className="properties__row-error" role="alert"'));
  assert.ok(palette.includes("view.kind === 'multi'"));
  assert.ok(palette.includes('view.mixedHelp'));
  assert.ok(palette.includes('aria-expanded={open}'));
  assert.ok(palette.includes('aria-labelledby={`properties-group-${section.group}`}'));
  assert.ok(palette.includes('<span className="properties__group-label" title={section.label}>{section.label}</span>'));
  assert.ok(palette.includes("const contextLabel = view.contextLabel ?? view.countLabel ?? t('properties.empty');"));
  assert.ok(palette.includes("view.kind === 'empty' && !quick && currentProps"));
  assert.ok(palette.includes('title={t(\'quick_properties.open_full\')}'));
});

test('the customize dialog owns focus, layered Escape, busy-close and real read/write/read-back', async () => {
  const dialog = await readModule('components/QuickPropertiesCustomizeDialog.tsx');

  // Layered focus mechanics: the main card owns the shared focus trap; Escape
  // closes the object type layer, then the restore confirmation, then the main
  // dialog. Closing is refused while a save is in flight.
  assert.ok(dialog.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(dialog.includes('const dialogRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(dialog.includes('const closeRef = useRef<HTMLButtonElement | null>(null);'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: closeRef }, cancelLayer);'));
  assert.ok(dialog.includes('const requestClose = useCallback(() => {'));
  assert.ok(dialog.includes('if (busyRef.current) return;'));
  assert.ok(dialog.includes('onClose();\n  }, [onClose]);'));
  assert.ok(dialog.includes('const cancelLayer = useCallback(() => {'));
  assert.ok(dialog.includes('if (objectTypesOpenRef.current) {'));
  assert.ok(dialog.includes('if (confirmRestoreRef.current) {'));
  assert.ok(dialog.includes('useEffect(() => { objectTypesOpenRef.current = objectTypesOpen; }, [objectTypesOpen]);'));
  assert.ok(dialog.includes('useEffect(() => { confirmRestoreRef.current = confirmRestore; }, [confirmRestore]);'));
  assert.ok(dialog.includes('useEffect(() => { busyRef.current = busy; }, [busy]);'));
  assert.ok(dialog.includes('objectTypesFirstRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('restoreNoRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('objectTypesOpenerRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('restoreOpenerRef.current?.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes('className="quick-properties-customize-root"'));

  // Dialog semantics, loading/failed/unavailable/rejected states and the
  // tolerated waiting state: `cad_waiting` retries as loading, never an alert.
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="quick-properties-customize-title"'));
  assert.ok(dialog.includes('aria-busy={loadState === \'loading\' || busy || undefined}'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes("if (read.kind === 'waiting') {"));
  assert.ok(dialog.includes('retryTimer = setTimeout(() => { void load(); }, LOAD_RETRY_MS);'));
  assert.ok(dialog.includes('clearTimeout(retryTimer);'));
  assert.ok(dialog.includes("if (read.kind === 'failed') {"));
  assert.ok(dialog.includes('setError(read.error);'));
  assert.equal(dialog.includes("'cad_waiting'"), false, 'waiting is not painted as an error');
  assert.ok(dialog.includes("setLoadState('unavailable')"));
  assert.ok(dialog.includes("t('quick_properties.customize.loading')"));
  assert.ok(dialog.includes("t('quick_properties.customize.unavailable')"));
  assert.ok(dialog.includes("t('quick_properties.customize.rejected')"));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('role="status"'));

  // The one settings seam: read on open, one JSON-string write, then a bounded
  // matching read-back before closing; failures stay open with the host text.
  assert.ok(dialog.includes('const payload = quickPropertiesCustomizationPayload(projection, draft);'));
  assert.ok(dialog.includes('const result = await writeSetting(invoke, QUICK_PROPERTIES_CUSTOMIZATION_SETTING, payload);'));
  assert.ok(dialog.includes('const intended = quickPropertiesCustomizationConfig(projection, draft);'));
  assert.ok(dialog.includes('for (let attempt = 0; attempt < 12; attempt += 1)'));
  assert.ok(dialog.includes('if (saved !== null && sameQuickPropertiesCustomizationConfig(intended, saved)) {'));
  assert.ok(dialog.includes('setError(t(\'quick_properties.customize.save_failed\', { reason: result.code }));'));
  assert.ok(dialog.includes("t('quick_properties.customize.readback_mismatch')"));
  assert.ok(dialog.includes("t('quick_properties.customize.save_failed', { reason: String(reason ?? '') })"));
  assert.ok(dialog.includes('if (projection === null || draft === null || busyRef.current) return;'));
  assert.ok(dialog.includes('busyRef.current = true;'));
  assert.ok(dialog.includes('busyRef.current = false;'));
  assert.ok(dialog.includes('finally {'));
  assert.ok(dialog.includes('setBusy(false);'));
  assert.equal((dialog.match(/onClose\(\)/g) ?? []).length >= 1, true);
  assert.equal(dialog.includes('submitCommand('), false);
  assert.equal(dialog.includes('runCommand('), false);

  // Header close, footer Cancel and modal Save are disabled/titled while busy.
  const closeIndex = dialog.indexOf('ref={closeRef}');
  const close = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndex), dialog.indexOf('/>', closeIndex) + 2);
  assert.ok(close.includes("label={t('dialog.options.close')}"));
  assert.ok(close.includes('disabled={busy}'));
  assert.ok(close.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(close.includes('onClick={requestClose}'));

  const cancelIndex = dialog.indexOf("t('dialog.options.cancel')");
  const cancel = dialog.slice(dialog.lastIndexOf('<Button', cancelIndex), dialog.indexOf('</Button>', cancelIndex));
  assert.ok(cancel.includes('disabled={busy}'));
  assert.ok(cancel.includes("title={busy ? t('linux.busy') : t('dialog.options.cancel')}"));
  assert.ok(cancel.includes('onClick={requestClose}'));

  const saveIndex = dialog.indexOf("t('quick_properties.customize.save')");
  const save = dialog.slice(dialog.lastIndexOf('<Button', saveIndex), dialog.indexOf('</Button>', saveIndex));
  assert.ok(save.includes('disabled={!canEdit || busy}'));
  assert.ok(save.includes('aria-busy={busy || undefined}'));
  assert.ok(save.includes("title={busy\n                ? t('linux.busy')\n                : !canEdit ? t('quick_properties.customize.unavailable') : undefined}"));
  assert.ok(save.includes('onClick={() => { void save(); }}'));
});

test('customize lists, unavailable controls, long labels and titles stay real', async () => {
  const dialog = await readModule('components/QuickPropertiesCustomizeDialog.tsx');

  // Enabled object types are the real draft projection; selecting a type edits
  // its real candidate keys, and the General list is shared by all types.
  assert.ok(dialog.includes('const visibleTypes = draft === null'));
  assert.ok(dialog.includes('draft.types.filter(entry => entry.enabled)'));
  assert.ok(dialog.includes('aria-pressed={selectedType === entry.type}'));
  assert.ok(dialog.includes('onClick={() => setSelectedType(entry.type)}'));
  assert.ok(dialog.includes('projection.candidateKeys.map(key => ('));
  assert.ok(dialog.includes('selectedEntry.keys.includes(key)'));
  assert.ok(dialog.includes('toggleQuickPropertiesTypeKey('));
  assert.ok(dialog.includes('projection.generalKeys.map(key => ('));
  assert.ok(dialog.includes('toggleQuickPropertiesGeneral('));
  assert.ok(dialog.includes('resetQuickPropertiesGeneralOverrides(projection, draft)'));
  assert.ok(dialog.includes('restoreDefaultQuickPropertiesDraft(projection)'));
  assert.ok(dialog.includes('objectTypesDraft'));
  assert.ok(dialog.includes('applyObjectTypes'));
  assert.ok(dialog.includes('const enabled = new Set(objectTypesDraft);'));
  assert.ok(dialog.includes('setObjectTypesDraft(draft.types.filter(entry => entry.enabled).map(entry => entry.type));'));
  assert.ok(dialog.includes('onClick={openObjectTypes}'));
  assert.ok(dialog.includes('onClick={openRestore}'));

  // Unavailable items stay disabled with the short neutral tooltip and no
  // onClick; the restore confirmation is a real two-choice layer.
  assert.ok(dialog.includes('data-unavailable="true"'));
  assert.ok(dialog.includes("title={t('quick_properties.customize.unavailable')}"));
  assert.ok(dialog.includes('<input type="checkbox" disabled />'));
  assert.ok(dialog.includes('data-testid="quick-properties-restore"'));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_title')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_confirm_yes')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_confirm_no')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_always')"));
  assert.ok(dialog.includes('data-testid="quick-properties-object-types"'));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  assert.ok(dialog.includes("t('quick_properties.customize.sync_rollover')"));

  // Long type/property labels ellipsize; title carries the complete label.
  assert.ok(dialog.includes('const label = typeLabel(entry.type);'));
  assert.ok(dialog.includes('title={label}'));
  assert.ok(dialog.includes('<span title={propertyRowLabel(t, key)}>{propertyRowLabel(t, key)}</span>'));
  assert.ok(dialog.includes('title={selectedType !== null'));
  assert.ok(dialog.includes('title={busy ? t(\'linux.busy\') : t(\'quick_properties.customize.edit_object_type_list\')}'));
  assert.ok(dialog.includes('title={busy ? t(\'linux.busy\') : t(\'quick_properties.customize.reset_overrides\')}'));
  assert.ok(dialog.includes('title={busy ? t(\'linux.busy\') : t(\'quick_properties.customize.restore_default\')}'));
  assert.ok(dialog.includes('title={busy ? t(\'linux.busy\') : t(\'dialog.options.ok\')}'));
});

test('CSS stays scoped, ellipsizes long labels, keeps >=22px targets and narrows without overflow', async () => {
  const quickCss = await readModule('components/quick-properties.css');
  const customizeCss = await readModule('components/quick-properties-customize.css');

  for (const selector of selectorsOf(quickCss)) {
    assert.ok(
      selector.startsWith('.quick-properties')
        || selector.startsWith('.properties--quick')
        || selector.startsWith('.properties__quick'),
      `unscoped quick selector: ${selector}`,
    );
  }
  for (const selector of selectorsOf(customizeCss)) {
    assert.ok(selector.startsWith('.quick-properties'), `unscoped customize selector: ${selector}`);
  }

  // The compact window cannot outgrow the viewport and its body scrolls.
  const window = declarationsFor(quickCss, '.quick-properties-window');
  assert.equal(window['max-width'], 'calc(100vw - 16px)');
  assert.equal(window.overflow, 'hidden');
  const palette = declarationsFor(quickCss, '.quick-properties-window > .palette');
  assert.equal(palette['min-width'], '0');
  assert.equal(palette['min-height'], '0');
  const body = declarationsFor(quickCss, '.quick-properties-window .palette__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body.overflow, 'auto');
  const context = declarationsFor(quickCss, '.properties--quick .properties__context');
  assert.equal(context.height, '22px');

  // Quick header controls, group bands and the Open Properties action keep a
  // >=22px target; coarse pointers grow the resize grip.
  const cui = declarationsFor(quickCss, '.properties--quick .properties__cui');
  assert.ok(px(cui['min-width']) >= 22);
  assert.ok(px(cui['min-height']) >= 22);
  const icon = declarationsFor(quickCss, '.quick-properties-window .palette__head .ui-icon-button');
  assert.ok(px(icon['min-width']) >= 22);
  assert.ok(px(icon['min-height']) >= 22);
  const group = declarationsFor(quickCss, '.properties--quick .properties__group-toggle');
  assert.ok(px(group.height) >= 22);
  assert.ok(px(declarationsFor(quickCss, '.properties--quick .properties__input').height) >= 22);
  assert.ok(px(declarationsFor(quickCss, '.properties--quick .properties__select').height) >= 22);
  const swatch = declarationsFor(quickCss, '.properties--quick .color-field__trigger');
  assert.ok(px(swatch.width) >= 22);
  assert.ok(px(swatch.height) >= 22);
  const extra = declarationsFor(quickCss, '.properties__quick-extra .ui-button');
  assert.ok(px(extra['min-height']) >= 22);
  assert.ok(px(extra.height) >= 22);
  const extraLabel = declarationsFor(quickCss, '.properties__quick-extra .ui-button__label');
  assert.equal(extraLabel['text-overflow'], 'ellipsis');
  assert.equal(extraLabel.overflow, 'hidden');
  assert.match(quickCss, /@media \(pointer: coarse\) \{[\s\S]*\.quick-properties-window__resize \{[\s\S]*width: 22px;/);

  // Customize card: fixed viewport-bounded width/max-height, scrolling body,
  // single-column grid below 560px, and long labels ellipsized with min-width 0.
  assert.ok(customizeCss.includes('width: min(760px, calc(100vw - 48px));'));
  assert.ok(customizeCss.includes('max-height: calc(100dvh - 80px);'));
  const customize = declarationsFor(customizeCss, '.quick-properties-customize');
  assert.equal(customize.overflow, 'hidden');
  const customizeBody = declarationsFor(customizeCss, '.quick-properties-customize__body');
  assert.equal(customizeBody.flex, '1 1 auto');
  assert.equal(customizeBody['min-height'], '0');
  assert.equal(customizeBody.overflow, 'auto');
  assert.ok(customizeCss.includes('grid-template-columns: minmax(200px, 1fr) minmax(240px, 1fr);'));
  assert.match(
    customizeCss,
    /@media \(max-width: 560px\) \{[\s\S]*\.quick-properties-customize \{[\s\S]*width: calc\(100vw - 24px\);[\s\S]*\.quick-properties-customize__columns \{[\s\S]*grid-template-columns: minmax\(0, 1fr\);/,
  );
  const check = declarationsFor(customizeCss, '.quick-properties-customize__check');
  assert.ok(px(check['min-height']) >= 22);
  const checkSpan = declarationsFor(customizeCss, '.quick-properties-customize__check span');
  assert.equal(checkSpan['min-width'], '0');
  assert.equal(checkSpan.overflow, 'hidden');
  assert.equal(checkSpan['text-overflow'], 'ellipsis');
  const typeSelect = declarationsFor(customizeCss, '.quick-properties-customize__type-select');
  assert.ok(px(typeSelect['min-height']) >= 22);
  assert.equal(typeSelect.overflow, 'hidden');
  assert.equal(typeSelect['text-overflow'], 'ellipsis');
  assert.equal(typeSelect['white-space'], 'nowrap');
  const choice = declarationsFor(customizeCss, '.quick-properties-restore__choice');
  assert.ok(px(choice['min-height']) >= 22);
  const button = declarationsFor(customizeCss, '.quick-properties-customize .ui-button');
  assert.ok(px(button['min-height']) >= 22);
  const dialogIcon = declarationsFor(customizeCss, '.quick-properties-customize .ui-icon-button');
  assert.ok(px(dialogIcon['min-width']) >= 22);
  assert.ok(px(dialogIcon['min-height']) >= 22);
  assert.match(customizeCss, /@media \(pointer: coarse\) \{[\s\S]*min-height: 40px;/);
});

test('components and models add no CJK/product copy, new keys, direct I/O or status writes', async () => {
  const modules = {
    window: await readModule('components/QuickPropertiesWindow.tsx'),
    dialog: await readModule('components/QuickPropertiesCustomizeDialog.tsx'),
    palette: await readModule('components/PropertiesPalette.tsx'),
    custom: await readModule('properties/quick-properties-custom.ts'),
    model: await readModule('properties/quick-properties.ts'),
    auto: await readModule('properties/quick-properties-auto.ts'),
    panel: await readModule('properties/quick-properties-panel.ts'),
    quickCss: await readModule('components/quick-properties.css'),
    customizeCss: await readModule('components/quick-properties-customize.css'),
  };
  for (const [name, source] of Object.entries(modules)) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
  }
  for (const name of ['window', 'dialog', 'palette', 'custom', 'model', 'auto', 'panel']) {
    assert.equal(PRODUCT.test(stripComments(modules[name])), false, `${name}: product name`);
  }
  for (const name of ['window', 'palette', 'custom', 'model', 'auto', 'panel']) {
    assert.equal(DIRECT_IO.test(stripComments(modules[name])), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(stripComments(modules[name])), false, `${name}: status write`);
  }
  // The dialog uses only the shared settings seam, never a command funnel or
  // its own invoke/status write.
  assert.equal(DIRECT_IO.test(stripComments(modules.dialog)), false, 'dialog: direct I/O');
  assert.equal(STATUS_WRITE.test(stripComments(modules.dialog)), false, 'dialog: status write');
  assert.equal((stripComments(modules.dialog).match(/writeSetting\(/g) ?? []).length, 1);
  assert.equal((stripComments(modules.dialog).match(/readSettings\(/g) ?? []).length, 2);

  // Every literal catalog key read by the window/dialog exists in both locales;
  // the two catalogs stay key-for-key equal, and no total count is pinned.
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');
  const literalKeys = new Set();
  for (const source of [modules.window, modules.dialog]) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) literalKeys.add(match[1]);
  }
  for (const key of literalKeys) {
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
    assert.ok(en[key]?.trim(), `en missing ${key}`);
    assert.equal(/\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR)\b/.test(en[key]), false, `en ${key}`);
    assert.equal(/\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR)\b/.test(zh[key]), false, `zh-CN ${key}`);
  }
  // The dialog's own title/close/options keys stay present; no new key was
  // invented for this hardening pass.
  for (const key of [
    'dialog.options.close',
    'dialog.options.cancel',
    'dialog.options.ok',
    'linux.busy',
    'palette.resize_width',
    'quick_properties.title',
    'quick_properties.customize',
    'quick_properties.customize.title',
    'quick_properties.customize.save',
    'quick_properties.customize.save_failed',
    'quick_properties.customize.readback_mismatch',
  ]) {
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
    assert.ok(en[key]?.trim(), `en missing ${key}`);
  }
});
