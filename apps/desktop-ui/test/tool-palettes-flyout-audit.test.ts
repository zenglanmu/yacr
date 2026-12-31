// Flyout Options dialog hardening audit.
//
// The suite reads the dialog, the shared modal shell, the focus hook, the pure
// model and the stylesheet as text and exercises the pure model exports. It pins:
//
//   * the real flyout model: one frozen empty shape list, one Close action, no
//     invented OK/Cancel/Apply controls and no reference-product shapes;
//   * the palette-chrome menu rows (allow docking, auto hide, transparency, sort,
//     customize) stay disabled pending entries, while Flyout Options is a real
//     dialog opened from the menu and closed by unmounting it;
//   * no document / loading / error / busy state is fabricated for this read-only
//     dialog: it consults no shell status, owns no input, dispatches no command
//     and never writes the host preference;
//   * keyboard/focus ownership in the shared shell and hook: initial focus on
//     Close, Tab containment, capture-phase Escape that consumes the press before
//     the palette behind it, IME guard, backdrop close and focus restoration;
//   * full-text `title`s, long-title/shape-row ellipsis, button labels/aria,
//     header/backdrop accessibility and the single modal level;
//   * the existing catalog keys only (no new flyout key, no total count), no CJK
//     or product copy, no extra I/O or status writes, and a stylesheet scoped to
//     the dialog/view prefixes with narrow-window scrolling and >=22px targets.
//
// Source and pure-model assertions only: this suite mounts no DOM and runs no
// compile/test command.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TOOL_PALETTES_FLYOUT_SHAPES,
  TOOL_PALETTES_MENU,
  toolPalettesMenuRealEntries,
} from '../src/tools/tool-palettes.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const COMPONENTS = {
  dialog: 'components/ToolPalettesFlyoutOptionsDialog.tsx',
  shell: 'components/ToolPalettesDialogShell.tsx',
  model: 'tools/tool-palettes.ts',
  css: 'components/tool-palettes-dialogs.css',
  panel: 'components/ToolPalettesPanel.tsx',
  focus: 'components/confirm-focus.ts',
  primitives: 'components/primitives.tsx',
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

test('the flyout model is the real empty list: one Close action and no invented shapes or OK/Cancel', async () => {
  assert.equal(Array.isArray(TOOL_PALETTES_FLYOUT_SHAPES), true);
  assert.equal(TOOL_PALETTES_FLYOUT_SHAPES.length, 0);
  assert.equal(Object.isFrozen(TOOL_PALETTES_FLYOUT_SHAPES), true, 'the empty list cannot be mutated at runtime');

  const dialog = await readModule(COMPONENTS.dialog);
  assert.ok(dialog.includes("import { TOOL_PALETTES_FLYOUT_SHAPES } from '../tools/tool-palettes.ts';"));
  assert.ok(dialog.includes('const shapes = TOOL_PALETTES_FLYOUT_SHAPES;'));
  assert.ok(dialog.includes('shapes.length === 0 ?'), 'the empty branch is the shape length check');
  assert.ok(dialog.includes('<ToolPalettesDialogShell'));
  assert.ok(dialog.includes("title={t('toolpalettes.flyout.title')}"));
  assert.ok(dialog.includes('icon="more"'));
  assert.ok(dialog.includes('testId="tool-palettes-flyout-options"'));
  assert.ok(dialog.includes('initialFocus={closeRef}'));
  assert.ok(dialog.includes('onClose={onClose}'));

  // The only footer action is Close: the real form has no OK/Cancel/Apply/Help.
  assert.equal((dialog.match(/<Button\b/g) ?? []).length, 1);
  assert.equal((dialog.match(/<IconButton\b/g) ?? []).length, 0);
  const buttonStart = dialog.indexOf('<Button');
  const buttonEnd = dialog.indexOf('</Button>');
  assert.ok(buttonStart >= 0 && buttonEnd > buttonStart, 'one real footer button');
  const button = dialog.slice(buttonStart, buttonEnd);
  assert.ok(button.includes('ref={closeRef}'), 'initial focus lands on the real Close button');
  assert.ok(button.includes('variant="solid"'));
  assert.ok(button.includes('size="sm"'));
  assert.ok(button.includes("title={t('toolpalettes.flyout.close_button')}"), 'Close keeps a full tooltip');
  assert.ok(button.includes('onClick={onClose}'));
  assert.ok(button.includes("t('toolpalettes.flyout.close_button')"));
  for (const fake of [
    'toolpalettes.view.ok',
    'toolpalettes.view.cancel',
    'toolpalettes.view.apply',
    'toolpalettes.view.help',
  ]) {
    assert.equal(dialog.includes(fake), false, `${fake}: no fake control`);
  }

  // Empty state: named group with the available-shapes label, a pending tooltip
  // and the real one-sentence explanation.
  const emptyStart = dialog.indexOf('shapes.length === 0 ?');
  const emptyEnd = dialog.indexOf(') : (');
  assert.ok(emptyStart >= 0 && emptyEnd > emptyStart, 'the empty branch is explicit');
  const empty = dialog.slice(emptyStart, emptyEnd);
  assert.ok(empty.includes('className="tool-palettes-dialog__shapes is-empty"'));
  assert.ok(empty.includes('role="group"'));
  assert.ok(empty.includes("aria-label={t('toolpalettes.flyout.available')}"));
  assert.ok(empty.includes('title={pendingTitle}'));
  assert.ok(empty.includes('data-pending="true"'));
  assert.ok(empty.includes("t('toolpalettes.flyout.empty')"));
  assert.ok(dialog.indexOf("t('toolpalettes.flyout.available')") < emptyStart,
    'the field label precedes the group');
  assert.equal(dialog.includes('tool-palettes-dialog__note'), false, 'no explanatory paragraph');

  // No reference-product shape list is copied into this build.
  for (const name of ['Aligned Dimension', 'Linear Dimension', 'Ordinate Dimension']) {
    assert.equal(dialog.includes(name), false, name);
  }
});

test('no document/loading/error/busy state is fabricated; palette-chrome entries stay pending', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const panel = await readModule(COMPONENTS.panel);
  const code = stripComments(dialog);

  // The dialog consumes only `onClose`: no shell status, no draft/error/busy state.
  assert.ok(dialog.includes('readonly onClose: () => void;'));
  assert.ok(dialog.includes('const { t } = useI18n();'));
  assert.equal(/useState|useShell|shell\.status|role="alert"|role="status"|aria-busy|setError|setPending/.test(code), false,
    'a static read-only dialog has no loading/error/busy state');
  assert.equal(/(?<![A-Za-z-])loading(?![A-Za-z])|(?<![A-Za-z-])error(?![A-Za-z])|(?<![A-Za-z-])busy(?![A-Za-z])/.test(code), false,
    'no loading/error/busy identifier or copy key');
  assert.equal(/disabled=/.test(code), false, 'Close is never disabled: nothing can be in flight');
  assert.equal(/no_document/.test(code), false, 'the flyout list does not depend on an open document');
  assert.equal(/(?:role="dialog"|aria-modal)/.test(code), false, 'the shared shell owns the modal element');

  // Read-only: no editable input; the only input is the checkbox in the
  // unreachable list branch, and the model's list is frozen empty.
  assert.equal(/onChange=|<select\b|<textarea\b|type="text"|type="number"|type="search"/.test(code), false,
    'no editable field exists in this dialog');
  assert.ok(dialog.includes('<input type="checkbox" checked readOnly aria-label={t(shape.labelKey)} />'));
  assert.equal(TOOL_PALETTES_FLYOUT_SHAPES.length, 0);

  // The palette chrome entries (dock, auto hide, transparency, sort, customize)
  // are disabled pending rows, not controls this dialog could pretend to edit.
  assert.deepEqual(TOOL_PALETTES_MENU.map(entry => entry.id), [
    'allowDocking', 'autoHide', 'transparency',
    'viewOptions', 'toolProperties', 'flyoutOptions',
    'sortBy', 'customizeCommands', 'customizePalettes',
  ]);
  for (const id of [
    'allowDocking', 'autoHide', 'transparency', 'sortBy', 'customizeCommands', 'customizePalettes',
  ]) {
    const item = TOOL_PALETTES_MENU.find(entry => entry.id === id);
    assert.ok(item, `${id} exists in the menu model`);
    assert.equal(item.opens, null, `${id} stays a disabled pending entry`);
  }
  const flyoutEntry = TOOL_PALETTES_MENU.find(entry => entry.id === 'flyoutOptions');
  assert.ok(flyoutEntry);
  assert.equal(flyoutEntry.opens, 'flyoutOptions');
  assert.deepEqual(toolPalettesMenuRealEntries().map(entry => entry.id), [
    'viewOptions', 'toolProperties', 'flyoutOptions',
  ]);
  for (const key of [
    'toolpalettes.menu.allow_docking',
    'toolpalettes.menu.auto_hide',
    'toolpalettes.menu.transparency',
    'toolpalettes.menu.sort_by',
    'toolpalettes.menu.customize_commands',
    'toolpalettes.menu.customize_palettes',
  ]) {
    assert.equal(dialog.includes(key), false, `${key} is not invented inside the dialog`);
  }

  // Real open/close path: the menu sets the shared dialog id, the panel renders
  // the dialog with an onClose that only unmounts it (no write, no command).
  assert.ok(panel.includes('if (item.opens === null) return;'));
  assert.ok(panel.includes('setDialog(item.opens);'));
  assert.ok(panel.includes("dialog === 'flyoutOptions'"));
  assert.ok(panel.includes('<ToolPalettesFlyoutOptionsDialog onClose={() => setDialog(null)} />'));
  assert.equal(/submitCommand|canCommand|invoke\s*\(|sendCadCommand|stepToolParameter/.test(code), false,
    'the dialog dispatches no command and touches no host channel');
  assert.equal(/\b(?:INSERT|TOOLPALETTES|TPNAVIGATE)\b/.test(code), false,
    'no command name is dispatched from the dialog');
});

test('Escape, Tab containment, initial focus and restore stay in the shared shell and focus hook', async () => {
  const shell = await readModule(COMPONENTS.shell);
  const dialog = await readModule(COMPONENTS.dialog);
  const focus = await readModule(COMPONENTS.focus);

  assert.ok(shell.includes("import { useConfirmDialogFocus } from './confirm-focus.ts';"));
  assert.ok(shell.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: initialFocus }, onClose);'));
  assert.ok(shell.includes('useConfirmDialogFocus'), 'the shared trap and focus restore are used');
  assert.ok(shell.includes('const dialogRef = useRef<HTMLDivElement | null>(null);'));
  assert.ok(shell.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("window.removeEventListener('keydown', onKeyDown, true)"));
  assert.ok(shell.includes("if (event.isComposing || event.keyCode === 229) return;"), 'IME guard');
  assert.ok(shell.includes("if (event.key !== 'Escape') return;"));
  assert.ok(shell.includes('event.preventDefault();'));
  assert.ok(shell.includes('event.stopPropagation();'), 'the palette Escape listener never sees the press');
  assert.ok(shell.includes('onClose();'));
  assert.ok(shell.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'),
    'the backdrop closes only on the backdrop itself');
  assert.ok(shell.includes('createPortal('));
  assert.ok(shell.includes('document.body'));
  assert.ok(shell.includes('role="dialog"'));
  assert.ok(shell.includes('aria-modal="true"'));
  assert.ok(shell.includes('aria-labelledby={headingId}'));
  assert.ok(shell.includes('data-testid={testId}'));
  assert.ok(shell.includes('tabIndex={-1}'));
  assert.ok(shell.includes('ref={dialogRef}'));
  assert.ok(shell.includes("<IconButton icon=\"close\" size=\"xs\" label={t('toolpalettes.close')} onClick={onClose} />"));
  assert.ok(dialog.includes('initialFocus={closeRef}'));
  assert.ok(dialog.includes('ref={closeRef}'));
  assert.ok(dialog.includes('useRef<HTMLButtonElement | null>(null)'));

  // The shared focus hook's mechanics the dialog relies on.
  assert.ok(focus.includes('export function useConfirmDialogFocus'));
  for (const selector of [
    "'button:not([disabled])'",
    "'[href]'",
    "'input:not([disabled])'",
    "'select:not([disabled])'",
    "'textarea:not([disabled])'",
    "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(focus.includes(selector), `focusable ${selector}`);
  }
  assert.ok(focus.includes('initial.current?.focus({ preventScroll: true });'));
  assert.ok(focus.includes('const target = restoreRef.current;'));
  assert.ok(focus.includes('document.contains(target)'));
  assert.ok(focus.includes('target.focus({ preventScroll: true });'));
  assert.ok(focus.includes("if (event.key === 'Escape')"));
  assert.ok(focus.includes('if (event.defaultPrevented) return;'));
  assert.ok(focus.includes('event.preventDefault();'));
  assert.ok(focus.includes('onCancel();'));
  assert.ok(focus.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(focus.includes("if (event.key !== 'Tab' || !node) return;"));
  assert.ok(focus.includes('event.shiftKey && (!inside || active === first)'));
  assert.ok(focus.includes('!event.shiftKey && (!inside || active === last)'));
  assert.ok(focus.includes("window.addEventListener('keydown', onKeyDown);"));
  assert.ok(focus.includes("window.removeEventListener('keydown', onKeyDown);"));

  // One modal level: the dialog has no local Escape handler, no trap and no busy
  // guard; closing is always the shell's `onClose` (nothing can be in flight).
  assert.equal((stripComments(dialog).match(/role="dialog"/g) ?? []).length, 0);
  assert.equal(dialog.includes('event.key'), false, 'Escape has one owner (the shared shell/hook)');
  assert.equal(/busy/.test(stripComments(dialog)), false, 'no busy close lock is needed');
  assert.equal(/setPending|aria-busy/.test(stripComments(dialog)), false);
});

test('labels, full-text titles and long-name ellipsis are wired on real elements', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const shell = await readModule(COMPONENTS.shell);
  const css = await readModule(COMPONENTS.css);
  const primitives = await readModule(COMPONENTS.primitives);

  // The heading keeps the full title as a tooltip; the text span is what
  // ellipsizes, because a flex item's bare text node would not.
  assert.ok(shell.includes('<h2 id={headingId} title={title}>'));
  assert.ok(shell.includes('<span className="tool-palettes-dialog__title">{title}</span>'));
  assert.ok(dialog.includes('title={pendingTitle}'), 'the pending empty group carries its tooltip');
  assert.ok(dialog.includes("title={t('toolpalettes.flyout.close_button')}"), 'the footer Close carries a tooltip');
  assert.ok(dialog.includes('title={t(shape.labelKey)}'), 'a shape row would carry its full label');
  assert.ok(dialog.includes("aria-label={t('toolpalettes.flyout.available')}"));
  assert.ok(dialog.includes('aria-label={t(shape.labelKey)}'));
  assert.ok(dialog.includes('{t(\'toolpalettes.flyout.available\')}'));

  // The header close is an IconButton: its required label is both the tooltip
  // and the accessible name through the primitive.
  assert.ok(shell.includes("label={t('toolpalettes.close')}"));
  assert.ok(primitives.includes('title={label}'));
  assert.ok(primitives.includes('aria-label={label}'));

  // Long dialog title and long shape names ellipsize instead of overflowing.
  for (const selector of [
    '.tool-palettes-dialog__head h2',
    '.tool-palettes-dialog__title',
    '.tool-palettes-dialog__shape-label',
  ]) {
    const declaration = declarationsFor(css, selector);
    assert.equal(declaration['min-width'], '0', `${selector} min-width`);
    assert.equal(declaration.overflow, 'hidden', `${selector} overflow`);
    assert.equal(declaration['text-overflow'], 'ellipsis', `${selector} text-overflow`);
    assert.equal(declaration['white-space'], 'nowrap', `${selector} white-space`);
  }

  // Every label/tooltip key exists in both languages, with matching placeholders.
  for (const key of [
    'toolpalettes.flyout.title',
    'toolpalettes.flyout.available',
    'toolpalettes.flyout.empty',
    'toolpalettes.flyout.close_button',
    'toolpalettes.tool_properties.pending',
    'toolpalettes.close',
  ]) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
    assert.equal(PRODUCT.test(en[key]) || PRODUCT.test(zh[key]), false, `${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
});

test('sources use only existing catalog keys and add no CJK, product copy, extra I/O or status writes', async () => {
  const dialog = await readModule(COMPONENTS.dialog);
  const shell = await readModule(COMPONENTS.shell);
  const model = await readModule(COMPONENTS.model);
  const css = await readModule(COMPONENTS.css);

  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.shell, shell],
    [COMPONENTS.model, model],
    [COMPONENTS.css, css],
  ]) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
  }
  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.shell, shell],
    [COMPONENTS.model, model],
  ]) {
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of [
    [COMPONENTS.dialog, dialog],
    [COMPONENTS.shell, shell],
    [COMPONENTS.model, model],
  ]) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(code.includes('@tauri-apps'), false, `${name}: no Tauri API import`);
    assert.equal(code.includes('cad_status'), false, `${name}: no status command`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // Pure model: no React or DOM.
  assert.equal(model.includes("from 'react'"), false);
  assert.equal(/\b(?:document|window)\./.test(stripComments(model)), false);

  // Every static catalog key the dialog and shell reference, and only those keys.
  const keys = new Set();
  for (const source of [dialog, shell]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      if (match[1].startsWith('toolpalettes.') || match[1].startsWith('linux.')) keys.add(match[1]);
    }
  }
  const expected = new Set([
    'toolpalettes.flyout.title',
    'toolpalettes.flyout.available',
    'toolpalettes.flyout.empty',
    'toolpalettes.flyout.close_button',
    'toolpalettes.tool_properties.pending',
    'toolpalettes.close',
  ]);
  assert.deepEqual([...keys].sort(), [...expected].sort(),
    'the dialog and shell reference exactly the existing keys');

  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }

  // Every shipped `toolpalettes.flyout.*` row is referenced by the dialog, so no
  // new flyout key was added for this work (and no i18n total is hardcoded).
  for (const catalog of [en, zh]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('toolpalettes.flyout.')) continue;
      assert.ok(keys.has(key), `shipped key ${key} is referenced by the dialog`);
    }
  }
});

test('the shared stylesheet stays scoped, scrolls in narrow windows and keeps >=22px touch targets', async () => {
  const shell = await readModule(COMPONENTS.shell);
  const dialog = await readModule(COMPONENTS.dialog);
  const css = await readModule(COMPONENTS.css);

  assert.ok(shell.includes("import './tool-palettes-dialogs.css'"));
  assert.ok(dialog.includes('className="tool-palettes-dialog__field"'));
  assert.ok(shell.includes('className="tool-palettes-dialog__backdrop"'));
  assert.ok(shell.includes('className="tool-palettes-dialog"'));
  assert.ok(shell.includes('className="tool-palettes-dialog__body"'));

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

  // Viewport-bounded card; the body owns vertical scrolling. Narrow windows
  // shrink via the card width and wrap the footer instead of clipping it.
  const backdrop = declarationsFor(css, '.tool-palettes-dialog__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  const card = declarationsFor(css, '.tool-palettes-dialog');
  assert.equal(card.width, 'min(320px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.tool-palettes-dialog__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const foot = declarationsFor(css, '.tool-palettes-dialog__foot');
  assert.equal(foot['flex-wrap'], 'wrap');
  assert.equal(foot['min-width'], '0');
  const shapes = declarationsFor(css, '.tool-palettes-dialog__shapes');
  assert.equal(shapes['max-height'], '190px');
  assert.equal(shapes['overflow-y'], 'auto');
  assert.equal(shapes['min-width'], '0');

  // The long-title icon/close cannot be squeezed by the title text.
  assert.equal(declarationsFor(css, '.tool-palettes-dialog__head .ui-icon-button')['flex'], '0 0 auto');
  assert.equal(declarationsFor(css, '.tool-palettes-dialog__head h2 > .icon')['flex'], '0 0 auto');

  // Touch targets: every button, icon button and control is >=22px.
  const touch = [
    ['.tool-palettes-dialog .ui-button', 'min-height'],
    ['.tool-palettes-dialog .ui-icon-button', 'min-width'],
    ['.tool-palettes-dialog .ui-icon-button', 'min-height'],
    ['.tool-palettes-dialog__control', 'min-height'],
  ];
  for (const [selector, property] of touch) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
