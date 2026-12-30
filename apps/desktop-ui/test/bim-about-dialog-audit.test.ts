// About dialog audit: focus/Escape/close mechanics, ARIA naming, real update
// and download channels, disabled and error states, source/catalog hygiene,
// scoped CSS, narrow-card scrolling and >=22px touch targets.
//
// This is a source/pure-model audit: no DOM mount and no compile/test command
// is run by the suite. The host-owned popup chrome is read alongside the About
// body because the header close button, Escape and the portal live there.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule, readCss } from './helpers.ts';
import { POPUP_KEYS } from '../src/popup/popup.ts';
import {
  DIALOG_BODY,
  DIALOG_CONTENT,
  DIALOG_FOOT,
  POPUP_CARD_SIZE,
} from '../src/popup/popup-layout.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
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

test('the About body names its dialog, traps Tab, starts on Close and restores the opener', async () => {
  const source = await readModule('components/AboutDialog.tsx');
  assert.ok(source.includes("import React, { useEffect, useRef, useState } from 'react';"),
    'the focus effect uses the hooks it imports');
  assert.ok(source.includes("const FOCUSABLE = ["), 'the trap defines its focusable query');
  for (const part of [
    "'button:not([disabled])'",
    "'[href]'",
    "'input:not([disabled])'",
    "'select:not([disabled])'",
    "'textarea:not([disabled])'",
    "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(source.includes(part), `focusable query keeps ${part}`);
  }
  assert.ok(source.includes("body?.closest<HTMLElement>('[role=\"dialog\"]') ?? null"),
    'the trap scopes itself to the shared dialog card, not the whole document');
  assert.ok(source.includes('closeRef.current?.focus({ preventScroll: true })'),
    'initial focus lands on the safe Close action');
  assert.ok(source.includes('<Button ref={closeRef} variant="solid" onClick={onClose}>'),
    'the footer Close button is the focus target');

  // ARIA naming comes from the rendered heading and intro, not hardcoded copy.
  assert.ok(source.includes("dialog.querySelector<HTMLElement>('h2')"));
  assert.ok(source.includes("if (heading.id === '') heading.id = 'about-dialog-title';"));
  assert.ok(source.includes("dialog.setAttribute('aria-labelledby', heading.id);"));
  assert.ok(source.includes("dialog.querySelector<HTMLElement>('#about-dialog-description')"));
  assert.ok(source.includes("dialog.setAttribute('aria-describedby', description.id);"));
  assert.ok(source.includes('id="about-dialog-description"'));
  assert.ok(source.includes('{t(POPUP_KEYS.intro)}'));

  // Tab wraps at both ends and never depends on the browser's tab order.
  assert.ok(source.includes('Array.from(dialog.querySelectorAll<HTMLElement>(FOCUSABLE))'));
  assert.ok(source.includes(".filter(element => element.getClientRects().length > 0)"));
  assert.ok(source.includes('const first = focusable[0];'));
  assert.ok(source.includes('const last = focusable[focusable.length - 1];'));
  assert.ok(source.includes('const inside = active !== null && dialog.contains(active);'));
  assert.ok(source.includes('if (event.shiftKey && (!inside || active === first))'));
  assert.ok(source.includes('} else if (!event.shiftKey && (!inside || active === last))'));
  assert.ok(source.includes('window.addEventListener(\'keydown\', onKeyDown, true);'));
  assert.ok(source.includes('window.removeEventListener(\'keydown\', onKeyDown, true);'));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'),
    'IME composition keeps its keys');

  // Focus returns only when the dialog left the document, not when the body
  // boundary falls back while the card stays open.
  assert.ok(source.includes('if (dialog.isConnected) {'), 'body-fallback unmount keeps the card alive check');
  assert.ok(source.includes('} else if (previous !== null && previous.isConnected) {'));
  assert.ok(source.includes('previous.focus({ preventScroll: true });'));

  // Escape remains owned by the shared overlay, exactly once, including IME.
  assert.equal(source.includes("event.key === 'Escape'"), false,
    'About must not add a second Escape handler');
  const overlay = await readModule('components/PopupOverlay.tsx');
  assert.ok(overlay.includes("if (event.key !== 'Escape' || event.defaultPrevented) return;"));
  assert.ok(overlay.includes('if (event.isComposing || event.keyCode === 229) return;'));
  assert.ok(overlay.includes('window.addEventListener(\'keydown\', onKeyDown);'));
  assert.ok(overlay.includes('requestClose();'));
  assert.ok(overlay.includes('closePopup(invoke)'), 'Close/Escape still call cad_close_popup');
  assert.ok(overlay.includes('role="dialog"'));
  assert.ok(overlay.includes('aria-modal={popup?.modal === true ? \'true\' : undefined}'));
  assert.ok(overlay.includes('aria-label={dialogTitle || undefined}'),
    'the labelledby override still has the shared title label as fallback');
});

test('update, download, copy and project-site actions keep their real channels and states', async () => {
  const source = await readModule('components/AboutDialog.tsx');
  const code = stripComments(source);

  // Force check through the existing store; no direct version or manifest IPC.
  assert.match(source, /import \{[^}]*forceUpdateCheck[^}]*\} from '\.\.\/update\/store\.ts';/);
  assert.match(source, /import \{[^}]*openReleasePage[^}]*\} from '\.\.\/update\/store\.ts';/);
  assert.ok(source.includes('forceUpdateCheck();'));
  assert.ok(source.includes('useUpdateStatus()'));
  assert.ok(!/<a[\s>]/.test(code), 'no fabricated download link or navigation element');

  // The download and project-site buttons open the host's single release-page
  // capability; copy writes the two real URLs through the shared clipboard.
  assert.equal((code.match(/openReleasePage\(\)/g) ?? []).length, 2,
    'both open actions reuse the one host capability');
  assert.ok(code.includes('writeClipboardText(RELEASE_PAGE_URL)'));
  assert.ok(code.includes('writeClipboardText(LANDING_PAGE_URL)'));
  assert.ok(!DIRECT_IO.test(code), 'About does no direct fetch, storage or Tauri invoke');
  const store = await readModule('update/store.ts');
  assert.ok(store.includes("invokeFn('cad_open_release_page')"),
    'openReleasePage is the real host capability, not a local stub');
  assert.ok(store.includes('export function forceUpdateCheck'));
  assert.ok(store.includes('export async function openReleasePage'));

  // Each asynchronous action has a real busy guard and a disabled state.
  assert.ok(source.includes('if (opening) return;'));
  assert.ok(source.includes('if (landingOpening) return;'));
  assert.ok(source.includes('disabled={opening}'));
  assert.ok(source.includes('disabled={landingOpening}'));
  assert.ok(source.includes('disabled={status.kind === \'checking\'}'));
  assert.ok(source.includes('title={opening ? t(POPUP_KEYS.openDownload) : undefined}'));
  assert.ok(source.includes('title={landingOpening ? t(POPUP_KEYS.openLanding) : undefined}'));
  assert.ok(source.includes('title={status.kind === \'checking\' ? t(POPUP_KEYS.updateChecking) : undefined}'));

  // A failed open or copy is announced and visible; the update line is the
  // one polite live region and only the store can claim a state.
  assert.ok(source.includes('<p role="alert" style={UPDATE_HINT}>{t(\'update.open.failed\')}</p>'));
  assert.ok(source.includes('<p role="alert" style={LANDING_FAILURE}>{t(\'update.open.failed\')}</p>'));
  assert.equal((source.match(/<span role="alert" style=\{COPY_STATE_FAILED\}>/g) ?? []).length, 2);
  assert.ok(source.includes('role="alert"'));
  assert.equal((code.match(/role="status"/g) ?? []).length, 1);
  assert.ok(source.includes('role="status" aria-live="polite"'));
  assert.match(source, /status\.kind === 'unavailable'[\s\S]{0,200}<p style=\{UPDATE_REASON\}>\{status\.reason\}<\/p>/);
  assert.ok(source.includes('disabled={status.kind === \'checking\'}'));
  assert.ok(source.includes('{t(POPUP_KEYS.updateCheck)}'));
  assert.ok(source.includes('{t(POPUP_KEYS.openDownload)}'));
  assert.ok(source.includes('{t(POPUP_KEYS.openLanding)}'));

  // Close failures stay in the footer alert and show the complete message.
  assert.ok(source.includes('className="palette__error about-dialog__error"'));
  assert.ok(source.includes('role="alert"'));
  assert.ok(source.includes('title={failure}'));
  assert.ok(source.includes('overflowWrap: \'anywhere\''));
  assert.equal(source.includes("whiteSpace: 'nowrap'"), false);

  // License is not implemented in the current About surface: no fake control.
  assert.equal(/license/i.test(code), false);
});

test('About uses only existing catalog keys and carries no hardcoded copy', async () => {
  const files = [
    'components/AboutDialog.tsx',
    'components/about-dialog.css',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.equal(CJK.test(source), false, `${file}: hardcoded CJK`);
    // `data-yacr-popup` is the overlay's internal attribute hook (it scopes
    // this stylesheet to the About popup), not user-visible copy. Strip that
    // attribute selector before checking for a hardcoded product name; any
    // product name in a declaration value or text still fails.
    const shipped = file.endsWith('.css')
      ? stripComments(source).replace(/\[data-yacr-popup="about"\]/g, '')
      : stripComments(source);
    assert.equal(PRODUCT.test(shipped), false, `${file}: product name in shipped copy`);
    assert.equal(DEV_NOTE.test(source), false, `${file}: development note marker`);
  }
  const source = await readModule('components/AboutDialog.tsx');
  assert.equal(/'(dialog\.|file\.about)/.test(source), false,
    'dialog copy comes through POPUP_KEYS, not inline keys');
  assert.ok(source.includes('aboutVersionText(view, t)'));
  assert.equal(source.includes('t(POPUP_KEYS.version)'), false);

  const literalKeys = [...new Set(
    [...source.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(literalKeys, [
    'app.title',
    'update.copy',
    'update.copy.copied',
    'update.copy.failed',
    'update.open.failed',
  ], 'no new literal key was introduced');
  for (const key of literalKeys) {
    assert.equal(typeof en[key], 'string', `en catalog is missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }
  for (const key of Object.values(POPUP_KEYS)) {
    assert.equal(typeof en[key], 'string', `en catalog is missing POPUP_KEYS.${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing POPUP_KEYS.${key}`);
  }
});

test('the About stylesheet stays scoped, scrolls on narrow cards and keeps targets >=22px', async () => {
  const css = await readModule('components/about-dialog.css');
  const source = await readModule('components/AboutDialog.tsx');
  const overlay = await readModule('components/PopupOverlay.tsx');

  assert.ok(source.includes("import './about-dialog.css'"));
  assert.ok(source.includes('className="about-dialog__body"'));
  assert.ok(source.includes('className="about-dialog__footer"'));
  assert.ok(source.includes('style={DIALOG_BODY}'));
  assert.ok(source.includes('style={DIALOG_CONTENT}'));
  assert.ok(source.includes('style={DIALOG_FOOT}'));
  assert.equal(overlay.includes('data-yacr-popup={view.requestedKind ?? \'unknown\'}'), true);

  for (const selector of selectorsOf(css)) {
    assert.ok(
      selector.startsWith('.about-dialog')
        || selector.startsWith('.popup-overlay[data-yacr-popup="about"]'),
      `about-dialog.css selector is out of block scope: ${selector}`,
    );
  }

  // Narrow windows: the shared fixed card clamps, the body owns vertical
  // scrolling and the footer wraps instead of overflowing.
  assert.deepEqual(POPUP_CARD_SIZE.about, { width: 520, height: 360 });
  assert.equal(DIALOG_BODY.overflow, 'auto');
  assert.equal(DIALOG_BODY.overscrollBehavior, 'contain');
  assert.equal(DIALOG_BODY.minHeight, 0);
  assert.equal(DIALOG_CONTENT.minWidth, 0);
  assert.equal(DIALOG_CONTENT.maxWidth, '100%');
  assert.equal(DIALOG_FOOT.flexWrap, 'wrap');
  const body = declarationsFor(css, '.about-dialog__body');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const footer = declarationsFor(css, '.about-dialog__footer');
  assert.equal(footer['flex-wrap'], 'wrap');
  assert.equal(footer['min-width'], '0');
  const error = declarationsFor(css, '.about-dialog__error');
  assert.equal(error['min-width'], '0');
  assert.equal(error['white-space'], 'normal');
  assert.equal(error['overflow-wrap'], 'anywhere');
  const baseCss = await readCss();
  assert.ok(baseCss.includes('max-height: calc(100dvh - 16px)'));

  // Touch targets: the About buttons and the overlay's header close button.
  const touch = [
    ['.about-dialog__body .ui-button', 'min-height'],
    ['.about-dialog__footer .ui-button', 'min-height'],
    ['.popup-overlay[data-yacr-popup="about"] .popup-dialog > .palette__head .ui-icon-button', 'min-width'],
    ['.popup-overlay[data-yacr-popup="about"] .popup-dialog > .palette__head .ui-icon-button', 'min-height'],
  ];
  for (const [selector, prop] of touch) {
    const value = px(declarationsFor(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
});

test('the About open path is still the one host-owned popup', async () => {
  const shell = await readModule('shell/shell-value.ts');
  const app = await readModule('App.tsx');
  const overlay = await readModule('components/PopupOverlay.tsx');
  assert.ok(shell.includes("else if (action === 'about') requestOpenPopup('about');"));
  assert.ok(app.includes("openAbout: () => requestOpenPopup('about')"));
  assert.ok(overlay.includes("import { AboutDialog } from './AboutDialog.tsx';"));
  assert.ok(overlay.includes('<AboutDialog view={view} onClose={requestClose} failure={failure} />'));
});
