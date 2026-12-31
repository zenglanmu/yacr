// View Options and Tool Properties dialog hardening audit.
//
// Source and pure-model assertions only: this suite mounts no DOM and runs no
// compile or test command. It pins the real fields these two dialogs expose
// (size / view style / apply-to and name / colour / linetype), their validation
// and busy locks, the read-only/loading/no-tool/error states, titles and
// accessible attributes, keyboard/focus ownership through the shared shell,
// catalog-key closure without a hardcoded total, the absence of extra I/O or
// status writes, and the stylesheet's scoping, touch targets and narrow-window
// scrolling.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TOOL_PALETTES_APPLY_TO,
  TOOL_PALETTES_ICON_PX,
  TOOL_PALETTES_IMAGE_SIZES,
  TOOL_PALETTES_VIEW_DEFAULT,
  TOOL_PALETTES_VIEW_STYLES,
  toolPalettesViewSettingPayload,
  toolPropertiesModel,
  viewOptionsDirty,
  viewOptionsDraft,
  viewOptionsOk,
} from '../src/tools/tool-palettes.ts';
import { toolPalettesWriteErrorCode } from '../src/tools/tool-palettes-prefs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|BricsCAD|ZWCAD|GstarCAD|Fusion 360|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  view: 'components/ToolPalettesViewOptionsDialog.tsx',
  properties: 'components/ToolPalettesToolPropertiesDialog.tsx',
  shell: 'components/ToolPalettesDialogShell.tsx',
  flyout: 'components/ToolPalettesFlyoutOptionsDialog.tsx',
  panel: 'components/ToolPalettesPanel.tsx',
  model: 'tools/tool-palettes.ts',
  css: 'components/tool-palettes-dialogs.css',
  focus: 'components/confirm-focus.ts',
};

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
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
  const match = /^(-?[\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? Number.NaN : Number(match[1]);
}

function placeholders(text) {
  return [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
}

test('the view-options model coerces a bad seed without dropping good fields', () => {
  assert.deepEqual([...TOOL_PALETTES_VIEW_STYLES], ['iconOnly', 'iconWithText', 'list']);
  assert.deepEqual([...TOOL_PALETTES_IMAGE_SIZES], ['small', 'medium', 'large']);
  assert.deepEqual([...TOOL_PALETTES_APPLY_TO], ['currentPalette', 'allPalettes']);
  assert.deepEqual(TOOL_PALETTES_IMAGE_SIZES.map(size => TOOL_PALETTES_ICON_PX[size]), [16, 24, 32]);

  const applied = { style: 'list', size: 'small', applyTo: 'allPalettes' };
  const draft = viewOptionsDraft(applied);
  assert.deepEqual({ ...draft }, applied, 'a valid applied state is copied');
  assert.notEqual(draft, applied, 'the draft is its own object');
  assert.equal(viewOptionsDirty(draft, applied), false);
  assert.equal(viewOptionsDirty({ ...draft, applyTo: 'currentPalette' }, applied), true);

  // A malformed seed from outside the store falls back per field, so the
  // slider and the labels still name a real stop instead of `undefined`.
  assert.deepEqual(
    { ...viewOptionsDraft({ style: 'details', size: 'huge', applyTo: 'somewhere' }) },
    { ...TOOL_PALETTES_VIEW_DEFAULT },
  );
  assert.deepEqual(
    { ...viewOptionsDraft({ style: 'list', size: 'huge', applyTo: 'allPalettes' }) },
    { style: 'list', size: 'medium', applyTo: 'allPalettes' },
  );
  assert.deepEqual(
    { ...viewOptionsOk({ style: 'details', size: 'huge', applyTo: 'nope' }) },
    { ...TOOL_PALETTES_VIEW_DEFAULT },
  );
  assert.equal(
    toolPalettesViewSettingPayload({ style: 'details', size: 'large', applyTo: 'nope' }),
    '{"style":"iconWithText","size":"large","applyTo":"currentPalette"}',
  );
});

test('the tool-properties model reports only real host fields and keeps absent values absent', () => {
  assert.deepEqual(
    { ...toolPropertiesModel({ currentProperties: { colorAci: 256, linetype: 'ByLayer' } }, 'Widget', true) },
    { name: 'Widget', colorAci: 256, linetype: 'ByLayer', hasDocument: true },
  );
  assert.deepEqual(
    { ...toolPropertiesModel(null, null, false) },
    { name: null, colorAci: null, linetype: null, hasDocument: false },
  );
  assert.equal(toolPropertiesModel({ currentProperties: { colorAci: 0 } }, 'Widget', true).colorAci, 0);
  for (const colorAci of [999, -1, 1.5, '256', null]) {
    assert.equal(toolPropertiesModel({ currentProperties: { colorAci } }, 'Widget', true).colorAci, null,
      String(colorAci));
  }
  assert.equal(toolPropertiesModel({ currentProperties: { linetype: '   ' } }, 'Widget', true).linetype, null);
  assert.equal(toolPropertiesModel({ currentProperties: {} }, '   ', true).name, null);
  // The error line keeps the host's stable code when there is one, else the full reason.
  assert.equal(
    toolPalettesWriteErrorCode('settings.not_persisted: preference store is read-only'),
    'settings.not_persisted',
  );
  assert.equal(toolPalettesWriteErrorCode('plain failure'), 'plain failure');
});

test('View Options keeps the real fields, validates input, locks while saving and reports errors', async () => {
  const dialog = await readModule(COMPONENTS.view);
  const code = stripComments(dialog);

  // Real fields only, each label bound to its control.
  assert.ok(dialog.includes('viewOptionsDraft(applied)'));
  assert.ok(dialog.includes('await onOk(viewOptionsOk(draft))'));
  assert.ok(dialog.includes('type="range"'));
  assert.ok(dialog.includes('TOOL_PALETTES_IMAGE_SIZES.length - 1'));
  assert.ok(dialog.includes('name="tool-palettes-view-style"'));
  assert.ok(dialog.includes('TOOL_PALETTES_APPLY_TO.map'));
  assert.ok(dialog.includes('htmlFor="tool-palettes-view-size"'));
  assert.ok(dialog.includes('id="tool-palettes-view-size"'));
  assert.ok(dialog.includes('htmlFor="tool-palettes-view-apply-to"'));
  assert.ok(dialog.includes('id="tool-palettes-view-apply-to"'));
  assert.ok(dialog.includes('aria-valuetext={t(SIZE_LABEL_KEYS[draft.size])}'));

  // Input validation: the slider index and the apply-to token are closed lists,
  // and a setter cannot change the draft while the write is in flight.
  assert.ok(dialog.includes('const size = TOOL_PALETTES_IMAGE_SIZES[index];'));
  assert.ok(dialog.includes('if (size === undefined) return;'));
  assert.ok(dialog.includes('const applyTo = TOOL_PALETTES_APPLY_TO.find(item => item === value);'));
  assert.ok(dialog.includes('if (applyTo === undefined) return;'));
  assert.ok((dialog.match(/if \(busy\.current\) return;/g) ?? []).length >= 3,
    'style, size and apply-to setters are locked during the write');

  // Saving busy: the slider, radios, select and both footer buttons lock; the
  // OK button announces the busy state and swaps its tooltip to the busy reason.
  assert.ok((dialog.match(/disabled=\{pending\}/g) ?? []).length >= 5,
    'slider, radios, select, OK and Cancel all disable while pending');
  assert.ok(dialog.includes('aria-busy={pending}'));
  assert.ok(dialog.includes("title={pending ? t('linux.busy') : okTitle}"));
  assert.ok(dialog.includes("title={pending ? t('linux.busy') : t('toolpalettes.view.cancel')}"));
  assert.ok(dialog.includes('const requestClose = useCallback((): void => {'));
  assert.ok(dialog.includes('}, [onClose]);'));
  assert.ok(dialog.includes('if (!busy.current) onClose();'));
  assert.ok(dialog.includes('onClose={requestClose}'));
  assert.ok(dialog.includes('onClick={requestClose}'));

  // Error state: the dialog stays open, keeps the draft and names the host reason.
  assert.ok(dialog.includes('if (!result.ok)'));
  assert.ok(dialog.includes('setError(result.error)'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('data-error-code={toolPalettesWriteErrorCode(error)}'));
  assert.ok(dialog.includes('title={error}'));
  assert.ok(dialog.includes("t('toolpalettes.view.write_failed', { error })"));

  // Full-text tooltips on labels/radios/ticks for long localized strings.
  for (const title of [
    "title={t('toolpalettes.view.image_size')}",
    "title={t('toolpalettes.view.style')}",
    "title={t('toolpalettes.view.apply_to')}",
    'title={t(STYLE_LABEL_KEYS[style])}',
    'title={t(SIZE_LABEL_KEYS[size])}',
  ]) {
    assert.ok(dialog.includes(title), title);
  }

  // No command or store write is issued by the dialog itself.
  assert.equal(dialog.includes('setToolPalettesView'), false);
  assert.equal(dialog.includes('writeSetting('), false);
  assert.equal(code.includes('submitCommand'), false);
});

test('Tool Properties stays read-only, separates loading from no document, and titles full values', async () => {
  const dialog = await readModule(COMPONENTS.properties);
  const code = stripComments(dialog);

  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes('toolPropertiesModel(shell.status, toolName, hasDocument)'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'toolpalettes.tool_properties.no_document')"));
  assert.ok(dialog.includes('role="status"'));

  // Read-only name and description; the name tooltip carries the full value so
  // a long block name can be read even when the input clips it.
  assert.ok(dialog.includes('readOnly'));
  assert.equal((dialog.match(/aria-readonly="true"/g) ?? []).length, 2);
  assert.ok(dialog.includes('value={nameText}'));
  assert.ok(dialog.includes('title={nameText}'));
  assert.ok(dialog.includes("title={t('toolpalettes.tool_properties.read_only')}"));
  assert.ok(dialog.includes("title={t('toolpalettes.tool_properties.name')}"));
  assert.ok(dialog.includes("title={t('toolpalettes.tool_properties.description')}"));
  assert.ok(dialog.includes('title={pendingTitle}'));
  assert.ok((dialog.match(/data-pending="true"/g) ?? []).length >= 3,
    'image, description and layer remain explicit pending placeholders');

  // Ellipsized General values keep their full text in a title.
  assert.ok(dialog.includes('title={colorText}'));
  assert.ok(dialog.includes('title={linetypeText}'));
  assert.ok(dialog.includes('title={t(\'toolpalettes.tool_properties.color\')}'));
  assert.ok(dialog.includes('title={t(\'toolpalettes.tool_properties.layer\')}'));
  assert.ok(dialog.includes('title={t(\'toolpalettes.tool_properties.linetype\')}'));

  // Header title + footer Close button tooltip, initial focus on the real Close.
  assert.ok(dialog.includes("title={t('toolpalettes.tool_properties.title')}"));
  assert.ok(dialog.includes("title={t('toolpalettes.tool_properties.close_button')}"));
  assert.ok(dialog.includes('initialFocus={closeRef}'));
  assert.ok(dialog.includes('ref={closeRef}'));

  // Read-only: no edit control, no command dispatch, no save/busy state and no
  // invented Command group rows.
  assert.equal(/<textarea|<select|onChange=|type="text"|type="number"/.test(code), false);
  assert.equal(/aria-busy|setPending|submitCommand|sendCadCommand/.test(code), false);
  assert.equal(/tool_properties\.command|Command:/.test(code), false);
  assert.ok(dialog.includes("toolpalettes.tool_properties.no_tool"));
  assert.ok(dialog.includes("toolpalettes.tool_properties.no_document"));
  assert.ok(dialog.includes("toolpalettes.tool_properties.pending"));
  assert.ok(dialog.includes("toolpalettes.view.none"));
});

test('focus, initial focus, restore and Escape stay in the shared shell and hook', async () => {
  const shell = await readModule(COMPONENTS.shell);
  const focus = await readModule(COMPONENTS.focus);
  const view = await readModule(COMPONENTS.view);
  const properties = await readModule(COMPONENTS.properties);

  assert.ok(shell.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialFocus }, onClose);'));
  assert.ok(shell.includes('const dialogRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(shell.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("if (event.isComposing || event.keyCode === 229) return;"), 'IME guard');
  assert.ok(shell.includes("if (event.key !== 'Escape') return;"));
  assert.ok(shell.includes('event.preventDefault();'));
  assert.ok(shell.includes('event.stopPropagation();'));
  assert.ok(shell.includes('onClose();'));
  assert.ok(shell.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(shell.includes('createPortal('));
  assert.ok(shell.includes('role="dialog"'));
  assert.ok(shell.includes('aria-modal="true"'));
  assert.ok(shell.includes('aria-labelledby={headingId}'));
  assert.ok(shell.includes('tabIndex={-1}'));
  assert.ok(shell.includes("label={t('toolpalettes.close')}"));

  assert.ok(focus.includes('export function useConfirmDialogFocus'));
  assert.ok(focus.includes('initial.current?.focus({ preventScroll: true });'));
  assert.ok(focus.includes('const target = restoreRef.current;'));
  assert.ok(focus.includes('document.contains(target)'));
  assert.ok(focus.includes('target.focus({ preventScroll: true });'));
  assert.ok(focus.includes("if (event.key === 'Escape')"));
  assert.ok(focus.includes('if (event.defaultPrevented) return;'));
  assert.ok(focus.includes('onCancel();'));

  // Neither dialog owns a second modal or a local Escape handler; the view
  // dialog's one onClose callback is the busy lock the shell reaches.
  assert.ok(view.includes('onClose={requestClose}'));
  assert.equal(view.includes('event.key'), false);
  assert.equal((stripComments(view).match(/role="dialog"/g) ?? []).length, 0);
  assert.ok(properties.includes('initialFocus={closeRef}'));
  assert.ok(properties.includes('onClose={onClose}'));
  assert.equal(properties.includes('event.key'), false);
  assert.equal((stripComments(properties).match(/role="dialog"/g) ?? []).length, 0);
});

test('both dialogs use existing catalog keys only and add no CJK, product copy, extra I/O or status writes', async () => {
  const files = {
    view: await readModule(COMPONENTS.view),
    properties: await readModule(COMPONENTS.properties),
    shell: await readModule(COMPONENTS.shell),
    model: await readModule(COMPONENTS.model),
    css: await readModule(COMPONENTS.css),
  };

  for (const [name, source] of Object.entries(files)) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product or release names`);
  }
  for (const name of ['view', 'properties', 'shell', 'model']) {
    const code = stripComments(files[name]);
    assert.equal(DEV_NOTE.test(code), false, `${name}: no development notes`);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  assert.equal(files.model.includes("from 'react'"), false, 'the pure model has no React');
  assert.equal(/\b(?:document|window)\./.test(stripComments(files.model)), false, 'the pure model has no DOM');

  const keys = new Set();
  for (const source of [files.view, files.properties]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      keys.add(match[1]);
    }
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }

  // No new Tool Palettes key was added for this round: every non-refusal
  // `toolpalettes.*` row in the shipped catalogs is referenced by the panel,
  // shell, model or one of the three dialogs (no hardcoded total count).
  const referenced = new Set();
  for (const source of [
    files.view, files.properties, files.shell, files.model,
    await readModule(COMPONENTS.panel), await readModule(COMPONENTS.flyout),
  ]) {
    for (const match of stripComments(source).matchAll(/toolpalettes\.[a-z0-9_.]+/g)) {
      referenced.add(match[0]);
    }
  }
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('toolpalettes.') || key.startsWith('toolpalettes.refusal.')) continue;
      assert.ok(referenced.has(key), `shipped key ${key} is referenced by the UI`);
    }
  }
});

test('the stylesheet stays scoped, keeps >=22px touch targets, ellipsizes long values and scrolls when narrow', async () => {
  const css = await readModule(COMPONENTS.css);
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.tool-palettes-dialog') || selector.startsWith('.tool-palettes-view'),
      `scoped selector ${selector}`,
    );
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');
  assert.equal(DEV_NOTE.test(stripComments(css)), false, 'no development notes in the stylesheet');

  const backdrop = declarationsFor(css, '.tool-palettes-dialog__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.tool-palettes-dialog');
  assert.equal(card.width, 'min(320px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const viewCard = declarationsFor(css, ".tool-palettes-dialog[data-testid='tool-palettes-view-options']");
  assert.equal(viewCard.width, 'min(236px, calc(100vw - 32px))');
  const body = declarationsFor(css, '.tool-palettes-dialog__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const foot = declarationsFor(css, '.tool-palettes-dialog__foot');
  assert.equal(foot['flex-wrap'], 'wrap');
  assert.equal(foot['min-width'], '0');
  const ticks = declarationsFor(css, '.tool-palettes-dialog__ticks');
  assert.equal(ticks['flex-wrap'], 'wrap');
  assert.equal(ticks['min-width'], '0');
  const sizeRow = declarationsFor(css, '.tool-palettes-view__size');
  assert.equal(sizeRow['grid-template-columns'], 'auto minmax(0, 1fr)');
  assert.equal(sizeRow['min-width'], '0');

  for (const selector of [
    '.tool-palettes-dialog__label',
    '.tool-palettes-dialog__control',
    '.tool-palettes-dialog__prop > span:last-child',
  ]) {
    const declaration = declarationsFor(css, selector);
    assert.equal(declaration['min-width'], '0', `${selector} min-width`);
    assert.equal(declaration.overflow, 'hidden', `${selector} overflow`);
    assert.equal(declaration['text-overflow'], 'ellipsis', `${selector} text-overflow`);
    assert.equal(declaration['white-space'], 'nowrap', `${selector} white-space`);
  }

  for (const [selector, property] of [
    ['.tool-palettes-dialog .ui-button', 'min-height'],
    ['.tool-palettes-dialog .ui-icon-button', 'min-width'],
    ['.tool-palettes-dialog .ui-icon-button', 'min-height'],
    ['.tool-palettes-dialog__control', 'min-height'],
    ['.tool-palettes-dialog__slider', 'min-height'],
    ['.tool-palettes-dialog__radio', 'min-height'],
  ]) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
