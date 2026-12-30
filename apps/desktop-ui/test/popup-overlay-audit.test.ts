// Shared popup overlay audit: focus/Escape/backdrop mechanics, dialog naming,
// close button label, stacking with the sibling modal layers, scroll
// containment, narrow-window layout, and source/catalog/CSS hygiene.
//
// This is a source/pure-model audit: like the About and Options dialog audits
// it reads the shipped modules as text and imports only pure helpers; it does
// not mount a DOM and does not add a second Escape/focus owner to any body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readMobileCss, readModule } from './helpers.ts';
import {
  POPUP_BLANK,
  POPUP_CLOSE_COMMAND,
  POPUP_KEYS,
  POPUP_KINDS,
  POPUP_OPEN_COMMAND,
  popupView,
} from '../src/popup/popup.ts';
import { POPUP_TEXT_KEYS } from '../src/popup/popup-textedit.ts';
import { OPTIONS_KEYS } from '../src/options/options.ts';
import {
  DIALOG_BODY,
  DIALOG_CARD,
  DIALOG_TEXT_BODY,
  OPTIONS_CONTENT,
  POPUP_CARD_SIZE,
} from '../src/popup/popup-layout.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function ruleBody(css, selector) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const match = new RegExp(`${escaped}\\s*\\{([^}]*)\\}`).exec(code);
  assert.ok(match, `${selector} rule exists`);
  return match[1];
}

function zIndexOf(css, selector) {
  const match = /z-index:\s*(\d+)/.exec(ruleBody(css, selector));
  assert.ok(match, `${selector} declares a z-index`);
  return Number(match[1]);
}

test('the overlay is the one dialog chrome: persistent header, named card and close button', async () => {
  const source = await readModule('components/PopupOverlay.tsx');
  const chromeAt = source.indexOf('<header className="palette__head"');
  const boundaryAt = source.indexOf('<PopupBodyBoundary');
  assert.ok(chromeAt !== -1 && boundaryAt !== -1 && chromeAt < boundaryAt,
    'the title and close button sit outside the body boundary');
  assert.ok(source.includes('createPortal(content, document.body)'));
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes("aria-modal={popup?.modal === true ? 'true' : undefined}"));
  // The shared chrome names the card from its visible title; a body that has
  // richer naming (About's labelledby/describedby) upgrades the same card
  // itself, and the aria-label stays as the fallback.
  assert.ok(source.includes('aria-label={dialogTitle || undefined}'));
  assert.ok(source.includes('<h2 style={DIALOG_TITLE}>'));
  const aboutNaming = await readModule('components/AboutDialog.tsx');
  assert.ok(aboutNaming.includes("dialog.setAttribute('aria-labelledby', heading.id);"));
  assert.ok(aboutNaming.includes("dialog.setAttribute('aria-describedby', description.id);"));
  const textEditNaming = await readModule('components/TextEditDialog.tsx');
  assert.ok(textEditNaming.includes('aria-describedby={describedBy}'));
  // The card can receive programmatic focus when there is no focusable child.
  assert.ok(source.includes('tabIndex={-1}'));

  // One close button from the shared primitive: its label is both the
  // accessible name and the title tooltip.
  assert.ok(source.includes('label={t(POPUP_KEYS.close)}'));
  assert.ok(source.includes('onClick={requestClose}'));
  const primitives = await readModule('components/primitives.tsx');
  assert.ok(primitives.includes('title={label}'));
  assert.ok(primitives.includes('aria-label={label}'));
  assert.equal((source.match(/label=\{t\(POPUP_KEYS\.close\)\}/g) ?? []).length, 1,
    'the shared chrome has exactly one close control');

  // Every named kind reads its title through its declared key map; the
  // unnamed unknown state still gets a non-empty heading, not a blank dialog.
  assert.ok(source.includes('if (view.kind === \'about\') return t(POPUP_KEYS.title);'));
  assert.ok(source.includes('if (view.kind === \'textEdit\') return t(POPUP_TEXT_KEYS.title);'));
  assert.ok(source.includes('if (view.kind === \'options\') return t(OPTIONS_KEYS.title);'));
  assert.ok(source.includes("return view.requestedKind ?? t('status.toggle_unsupported', { name: POPUP_BLANK });"));

  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of [
    POPUP_KEYS.title,
    POPUP_KEYS.close,
    POPUP_KEYS.bodyFailed,
    POPUP_TEXT_KEYS.title,
    OPTIONS_KEYS.title,
    'status.toggle_unsupported',
  ]) {
    assert.equal(typeof en[key], 'string', `en catalog is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog is missing ${key}`);
  }
  assert.ok(en['status.toggle_unsupported'].includes('{name}'));
  assert.ok(zh['status.toggle_unsupported'].includes('{name}'));
  assert.equal(typeof POPUP_BLANK, 'string');
});

test('the overlay keeps focus inside the card and restores the opener without competing with body traps', async () => {
  const source = await readModule('components/PopupOverlay.tsx');
  // The card's fallback cycle is scoped to the dialog card, like the body
  // traps that compute their cycle on the nearest role=dialog ancestor.
  assert.ok(source.includes('const FOCUSABLE = ['));
  for (const part of [
    "'button:not([disabled])'",
    "'[href]'",
    "'input:not([disabled])'",
    "'select:not([disabled])'",
    "'textarea:not([disabled])'",
    `'[tabindex]:not([tabindex="-1"])'`,
  ]) {
    assert.ok(source.includes(part), `overlay focusable query keeps ${part}`);
  }
  assert.ok(source.includes('const cardRef = useRef<HTMLElement | null>(null);'));
  assert.ok(source.includes('ref={cardRef}'));

  // The opener is captured on first render, before a body dialog focuses its
  // own control. The About/Options bodies also restore the opener themselves.
  assert.ok(source.includes('const openerRef = useRef<HTMLElement | null>(null);'));
  assert.ok(source.includes("if (openerRef.current === null && typeof document !== 'undefined') {"));
  assert.ok(source.includes('if (active instanceof HTMLElement && active !== document.body) openerRef.current = active;'));
  assert.ok(source.includes('if (document.activeElement === opener) return;'));
  assert.ok(source.includes('opener.focus({ preventScroll: true });'));
  assert.ok(source.includes('!opener.isConnected'));

  // Initial focus: a body dialog focuses itself first (child effects run first)
  // and the overlay skips when focus is already inside the card; otherwise it
  // focuses the first control, or the card when there is none.
  assert.ok(source.includes('if (active !== null && card.contains(active)) return;'));
  assert.ok(source.includes('const target = card.querySelector<HTMLElement>(FOCUSABLE) ?? card;'));
  assert.ok(source.includes('target.focus({ preventScroll: true });'));
  assert.ok(source.includes('}, [view.kind, bodyFailures]);'));

  // Tab fallback: wraps at both ends, pulls focus back from outside, and skips
  // a key a body trap already handled (defaultPrevented) or an IME key.
  assert.ok(source.includes("if (event.key === 'Tab' && !event.defaultPrevented) {"));
  assert.ok(source.includes('const focusable = Array.from(card.querySelectorAll<HTMLElement>(FOCUSABLE))'));
  assert.ok(source.includes('.filter(element => element.getClientRects().length > 0);'));
  assert.ok(source.includes('card.focus({ preventScroll: true });'));
  assert.ok(source.includes('first.focus();') && source.includes('last.focus();'));
  assert.ok(source.includes('if (event.shiftKey && (!inside || active === first)) {'));
  assert.ok(source.includes('} else if (!event.shiftKey && (!inside || active === last)) {'));
  assert.ok(source.includes('const inside = active !== null && card.contains(active);'));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'));
  // A nested portal dialog (the colour chooser inside the text editor, the
  // plot style inspector) keeps its own focus cycle instead of being pulled
  // back into the shared card.
  assert.ok(source.includes('const activeDialog = active instanceof HTMLElement'));
  assert.ok(source.includes("active.closest<HTMLElement>('[role=\"dialog\"]')"));
  assert.ok(source.includes('if (activeDialog !== null && activeDialog !== card) return;'));
  const colorChooser = await readModule('components/ColorChooser.tsx');
  assert.ok(colorChooser.includes('role="dialog"'));
  assert.ok(colorChooser.includes('createPortal('));
  assert.ok(colorChooser.includes('event.stopPropagation();'),
    'the colour chooser claims Escape before the overlay listener');

  // A throwing body reports up so focus returns from the unmounted body to the
  // persistent chrome instead of falling out of the card.
  assert.ok(source.includes('readonly onFailure?: () => void;'));
  assert.ok(source.includes('this.props.onFailure?.();'));
  assert.ok(source.includes('onFailure={noteBodyFailure}'));
  assert.ok(source.includes('setBodyFailures(count => count + 1)'));
  assert.ok(source.includes('fallback={<BodyFailure text={t(POPUP_KEYS.bodyFailed)} />}'));
  assert.ok(source.includes('POPUP_KEYS.bodyFailed'));

  // The body dialogs that own a trap keep using the capture phase and only
  // handle the key once; the overlay listens in the bubble phase and skips a
  // prevented key, so the two cycles never both move focus.
  const about = await readModule('components/AboutDialog.tsx');
  const options = await readModule('components/OptionsDialog.tsx');
  const textEdit = await readModule('components/TextEditDialog.tsx');
  assert.ok(about.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(options.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(options.includes('const card = root.closest<HTMLElement>(\'[role="dialog"]\') ?? root;'));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown);"));
  assert.equal(source.includes("window.addEventListener('keydown', onKeyDown, true);"), false,
    'the overlay fallback is a bubble listener so body traps win');

  // The text editor has no trap/restore of its own; the overlay fallback fills
  // that gap. Its own initial caret placement stays untouched.
  assert.equal(textEdit.includes('FOCUSABLE'), false);
  assert.equal(textEdit.includes('addEventListener'), false);
  assert.ok(textEdit.includes('field.focus();'));
  assert.ok(textEdit.includes('field.setSelectionRange(end, end);'));
  // About starts on its safe footer Close; Options starts on its active tab.
  assert.ok(about.includes('closeRef.current?.focus({ preventScroll: true });'));
  assert.ok(options.includes('(selected ?? card)?.focus({ preventScroll: true });'));
});

test('Escape and the backdrop share one close path, and repeated presses send one request', async () => {
  const source = await readModule('components/PopupOverlay.tsx');
  const code = stripComments(source);

  // Escape stays the overlay's one owner; the shell handler stands down while
  // the popup is open (locked by popup-lifecycle.test.ts as well).
  assert.ok(source.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"));
  assert.ok(source.includes('event.preventDefault();'));
  assert.ok(source.includes('requestClose();'));
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown);"));
  assert.ok(source.includes("window.removeEventListener('keydown', onKeyDown);"));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'));
  for (const [name, body] of [
    ['AboutDialog', await readModule('components/AboutDialog.tsx')],
    ['OptionsDialog', await readModule('components/OptionsDialog.tsx')],
    ['TextEditDialog', await readModule('components/TextEditDialog.tsx')],
  ]) {
    assert.equal(/['"]Escape['"]/.test(stripComments(body)), false,
      `${name} must not add a second Escape owner`);
  }

  // Backdrop press starts on the scrim itself only; a press inside the card
  // never dismisses it.
  assert.ok(source.includes('onPointerDown={onBackdropPointerDown}'));
  assert.ok(source.includes('if (event.target === event.currentTarget) requestClose();'));

  // Close, Escape, backdrop and the bodies' success path all funnel through
  // one guarded request: a double press or held key cannot send two close IPCs.
  assert.ok(source.includes('if (closingRef.current) return;'));
  assert.ok(source.includes('closingRef.current = true;'));
  assert.ok(source.includes('closingRef.current = false;'));
  assert.ok(source.includes('setFailure(result.error);'));
  assert.ok(source.includes("setFailure('');"));
  assert.equal((code.match(/closePopup\(invoke\)/g) ?? []).length, 1);
  assert.equal((code.match(/\binvoke\(/g) ?? []).length, 0,
    'the overlay passes the imported invoke handle, it makes no other IPC');
  const guardAt = source.indexOf('if (closingRef.current) return;');
  const sendAt = source.indexOf('closePopup(invoke)');
  assert.ok(guardAt !== -1 && sendAt > guardAt, 'the guard runs before the close request');

  // Busy / close semantics are unchanged. The shared overlay has no busy
  // state: Close, Escape and backdrop stay live (matching the bodies' Close and
  // Cancel). The body-owned write guards stay where they are, and the separate
  // nested dialogs keep their own busy close blocks untouched.
  assert.equal(code.includes('disabled={'), false, 'the shared chrome never disables its close control');
  const options = await readModule('components/OptionsDialog.tsx');
  assert.ok(options.includes('if (!draft || !settings || busy || committingRef.current) return;'));
  assert.ok(options.includes('disabled={busy || (!pluginsTab && !ready)}'));
  assert.ok(options.includes('disabled={!ready || busy || dirtyCount === 0 || hasLocalErrors}'));
  assert.ok(options.includes('<Button onClick={onClose}>{t(OPTIONS_KEYS.cancel)}</Button>'));
  const textEdit = await readModule('components/TextEditDialog.tsx');
  assert.ok(textEdit.includes('const applyDisabled = busy || state.tooLong || state.singleLineBreak;'));
  assert.ok(textEdit.includes('<Button onClick={onClose}>{t(POPUP_TEXT_KEYS.close)}</Button>'));

  const inspector = await readModule('components/PlotStyleTableDialog.tsx');
  assert.ok(inspector.includes('const loading = phase === \'loading\';'));
  assert.ok(inspector.includes('if (!loading) onClose();'));
  assert.ok(inspector.includes('event.target === event.currentTarget && !loading'));
  assert.ok(inspector.includes('window.addEventListener(\'keydown\', onKeyDown, true);'));
  assert.ok(inspector.includes('event.stopPropagation();'));
  const units = await readModule('components/UnitsDialog.tsx');
  assert.ok(units.includes('if (directionOpen || busy) return;'));
  assert.ok(units.includes('event.target === event.currentTarget && !busy'));
});

test('the shared popup stacks above the shell floats and below notices, save-embed, settings and errors', async () => {
  const css = await readCss();
  const popup = zIndexOf(css, '.popup-overlay');
  assert.equal(popup, 60);
  const quickCalc = zIndexOf(css, '.quickcalc-window');
  const quickView = zIndexOf(css, '.quick-view');
  assert.ok(quickView < quickCalc, 'quick calc paints above quick view');
  assert.ok(quickCalc < popup, 'the modal covers the floats');
  // Equal-or-higher layers keep their documented order: the nested inspector
  // and the save-embed question sit one step above; notices, workspace
  // settings and the global error report sit above both.
  assert.ok(zIndexOf(css, '.popup-overlay.save-embed-overlay') > popup);
  assert.ok(zIndexOf(css, '.host-notice-overlay') > popup);
  assert.ok(zIndexOf(css, '.chrome-dialog-overlay') > popup);
  assert.ok(zIndexOf(css, '.popup-overlay.error-report-overlay') > popup);

  // Sibling dialogs that can be open at the same time as the shared popup:
  // the Plot Style Table inspector is a nested modal over the Plot dialog and
  // keeps a higher layer; the Units Direction dialog nests over Units. Their
  // capture-phase key handlers claim Escape/Tab before the overlay's bubble
  // listener, so a nested Escape never closes the dialog behind it.
  const plotStyleCss = await readModule('components/PlotStyleTable.css');
  assert.ok(zIndexOf(plotStyleCss, '.plot-style-table__backdrop') > popup);
  const unitsCss = await readModule('components/units-dialog.css');
  assert.equal(zIndexOf(unitsCss, '.units-dialog__backdrop'), popup);
  assert.ok(zIndexOf(unitsCss, '.units-direction__backdrop') > popup);

  // The overlay's own stacking rule is the base for the compound modifiers;
  // no popup rule invents a new layer.
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const popupRules = [...code.matchAll(/\.popup-overlay(?:\.[\w-]+)?\s*\{([^}]*)\}/g)];
  assert.ok(popupRules.length >= 3, 'the base and modifier popup rules parsed');
  for (const rule of popupRules) {
    const z = /z-index:\s*(\d+)/.exec(rule[1]);
    if (z !== null) assert.ok(['60', '61', '70'].includes(z[1]), `unexpected popup z-index ${z[1]}`);
  }
});

test('the overlay clamps to the viewport, contains scrolling and becomes a bottom sheet on mobile', async () => {
  const source = await readModule('components/PopupOverlay.tsx');
  const css = await readCss();
  const overlay = ruleBody(css, '.popup-overlay');
  assert.match(overlay, /position:\s*fixed/);
  assert.match(overlay, /inset:\s*0/);
  assert.match(overlay, /z-index:\s*60/);
  assert.match(overlay, /display:\s*flex/);
  assert.match(overlay, /padding:\s*16px/);
  assert.match(overlay, /overscroll-behavior:\s*contain/, 'wheel/touch scroll does not chain to the shell');
  // The shell behind the fixed scrim has no scroll of its own (full-height
  // root, clipped shell), so an open modal leaves no background scroll target.
  assert.ok(css.includes('html, body, #root { width: 100%; height: 100%; margin: 0; }'));
  assert.match(ruleBody(css, '.shell'), /overflow:\s*hidden/);

  const base = ruleBody(css, '.popup-dialog');
  assert.match(base, /max-width:\s*calc\(100vw - 16px\)/);
  assert.match(base, /max-height:\s*calc\(100vh - 16px\)/);
  assert.match(base, /max-height:\s*calc\(100dvh - 16px\)/);
  const sized = ruleBody(css, '.popup-dialog--sized');
  assert.match(sized, /height:\s*min\(var\(--popup-card-height, 360px\), calc\(100vh - 32px\)\)/);
  assert.match(sized, /height:\s*min\(var\(--popup-card-height, 360px\), calc\(100dvh - 32px\)\)/);
  const auto = ruleBody(css, '.popup-dialog--auto');
  assert.match(auto, /height:\s*auto/);
  assert.match(auto, /min\(var\(--popup-card-height, 360px\), calc\(100dvh - 32px\)\)/);

  // The inline width clamps against 32px of scrim padding; the CSS max-width
  // leaves 16px so a button outline is not clipped.
  assert.ok(source.includes('width: `min(${size.width}px, calc(100vw - 32px))`,'));
  assert.ok(source.includes("maxWidth: 'calc(100vw - 16px)',"));
  assert.ok(source.includes("'--popup-card-height': `${size.height}px`,"));
  assert.deepEqual(POPUP_CARD_SIZE, {
    about: { width: 520, height: 360 },
    textEdit: { width: 640, height: 480 },
    options: { width: 720, height: 560 },
  });
  assert.equal(source.includes('popup-dialog--sized'), true);
  assert.equal(source.includes('popup-dialog--auto'), true);
  assert.equal(source.includes("const fillsHeight = view.kind === 'textEdit' || view.kind === 'options';"), true);

  // Narrow/short windows scroll inside the body, not the card or the page.
  assert.equal(DIALOG_CARD.overflow, 'hidden');
  assert.equal(DIALOG_BODY.overflow, 'auto');
  assert.equal(DIALOG_BODY.overscrollBehavior, 'contain');
  assert.equal(DIALOG_BODY.minHeight, 0);
  assert.equal(DIALOG_TEXT_BODY.overflow, 'auto');
  assert.equal(OPTIONS_CONTENT.overflow, 'auto');

  // The compact layout pins the same card to the bottom edge as a full-width
  // sheet whose height still follows the visual viewport.
  const mobile = await readMobileCss();
  const mobileOverlay = ruleBody(mobile, ':root[data-layout="mobile"] .popup-overlay');
  assert.match(mobileOverlay, /padding:\s*0/);
  assert.match(mobileOverlay, /align-items:\s*flex-end/);
  const mobileDialog = ruleBody(mobile, ':root[data-layout="mobile"] .popup-dialog');
  assert.match(mobileDialog, /width:\s*100%\s*!important/);
  assert.match(mobileDialog, /max-width:\s*100%\s*!important/);
  assert.match(mobileDialog, /max-height:\s*100dvh/);
  assert.match(
    ruleBody(mobile, ':root[data-layout="mobile"] .popup-dialog--sized'),
    /height:\s*min\(var\(--popup-card-height, 360px\), calc\(100dvh - 32px\)\)/,
  );
});

test('the overlay uses only existing catalog keys and carries no CJK, product name or direct I/O', async () => {
  const source = await readModule('components/PopupOverlay.tsx');
  const code = stripComments(source);
  assert.equal(CJK.test(source), false, 'no hardcoded CJK');
  assert.equal(DEV_NOTE.test(source), false, 'no development note marker');
  assert.equal(PRODUCT.test(code.replace(/data-yacr-popup/g, '')), false,
    'no product name in shipped copy (the internal data-yacr-popup hook is not copy)');

  // The only literal key is the reused "unavailable" line; every key the
  // overlay addresses resolves in both catalogs and no new key was added.
  const literalKeys = [...new Set([...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(literalKeys, ['status.toggle_unsupported']);
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  for (const key of literalKeys) {
    assert.equal(typeof en[key], 'string', `en catalog is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog is missing ${key}`);
  }
  for (const key of Object.values(POPUP_KEYS)) {
    assert.equal(typeof en[key], 'string', `en catalog is missing POPUP_KEYS ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog is missing POPUP_KEYS ${key}`);
  }
  assert.equal(typeof en[POPUP_TEXT_KEYS.title], 'string');
  assert.equal(typeof zh[POPUP_TEXT_KEYS.title], 'string');
  assert.equal(typeof en[OPTIONS_KEYS.title], 'string');
  assert.equal(typeof zh[OPTIONS_KEYS.title], 'string');

  // No direct network/storage/filesystem access and no status or command
  // writes: the one host call is closePopup(invoke).
  assert.equal(DIRECT_IO.test(code), false);
  for (const forbidden of [
    'cad_command', 'cad_set_', 'cad_status', 'recordHistoryError', 'useShell()',
    'probe_input', 'openPopup(', 'setStatus(', 'setPopup(', 'writeClipboardText',
  ]) {
    assert.equal(code.includes(forbidden), false, `overlay must not contain ${forbidden}`);
  }
  assert.equal((code.match(/closePopup\(invoke\)/g) ?? []).length, 1);
  assert.equal((code.match(/\binvoke\(/g) ?? []).length, 0);
  assert.equal(code.includes("invoke('cad_"), false);
});

test('the shared popup CSS stays scoped to the overlay, its card and the Options body', async () => {
  const css = await readCss();
  const start = css.indexOf('/* Popup overlay');
  const end = css.indexOf('/* Global error report');
  assert.ok(start !== -1 && end > start, 'the popup block is delimited');
  const block = css.slice(start, end).replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(block)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) selectors.push(selector);
    }
  }
  assert.ok(selectors.length >= 8, 'the popup block parsed');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.popup-overlay')
        || selector.startsWith('.popup-dialog')
        || selector.startsWith('.options-'),
      `unscoped popup selector: ${selector}`,
    );
  }
  // The compound modifiers stay tied to the base overlay class.
  assert.ok(css.includes('.popup-overlay.error-report-overlay'));
  assert.ok(css.includes('.popup-overlay.save-embed-overlay'));
  // No CJK or product name inside the shared popup rules.
  const popupCss = selectors.join('\n') + block;
  assert.equal(CJK.test(popupCss), false);
  assert.equal(PRODUCT.test(block), false);
});

test('the kind allowlist and the two popup IPCs are unchanged', async () => {
  assert.deepEqual(POPUP_KINDS, ['about', 'textEdit', 'options']);
  assert.equal(POPUP_CLOSE_COMMAND, 'cad_close_popup');
  assert.equal(POPUP_OPEN_COMMAND, 'cad_open_popup');
  assert.deepEqual(popupView('future', null), { kind: 'unknown', requestedKind: 'future' });
  assert.deepEqual(popupView(null, null), { kind: 'unknown', requestedKind: null });
  assert.deepEqual(popupView('textEdit', null), { kind: 'unknown', requestedKind: 'textEdit' });
  assert.deepEqual(popupView('about', { kind: 'about', version: '1.0', build: 'release' }), {
    kind: 'about', requestedKind: 'about', version: '1.0', build: 'release',
  });
  assert.deepEqual(popupView('options', null), { kind: 'options', requestedKind: 'options' });
  assert.equal(popupView('textEdit', { kind: 'textEdit', text: 'x', multiline: false }).kind, 'textEdit');
});
