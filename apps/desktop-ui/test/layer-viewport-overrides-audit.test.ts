// Layer viewport-overrides confirmation dialog audit: the real VPLAYER
// REMOVEOVERRIDES scope and payloads, availability before it opens, ARIA
// naming/description, button title/aria/disabled, busy close lock, focus
// ownership, catalog hygiene (no new keys, no CJK, no product names), no
// extra I/O or host-status writes, and scoped/narrow-safe/touch-sized CSS.
//
// This is a source/pure-model audit: it reads the dialog, hook, model and CSS
// as text and exercises the pure command/availability builders. No DOM mount,
// no host invoke and no compile/test command is run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  EMPTY_LAYER_VP_CONTEXT,
  layerVpContextFrom,
  layerVpUnavailableReason,
  removeViewportOverridesCommand,
} from '../src/layers/layer-vp-actions.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;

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

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('only the two real VPLAYER REMOVEOVERRIDES payloads are submitted', () => {
  assert.equal(removeViewportOverridesCommand('current', 0), 'VPLAYER REMOVEOVERRIDES [0]');
  assert.equal(removeViewportOverridesCommand('current', 3), 'VPLAYER REMOVEOVERRIDES [3]');
  // No CVPORT reported: the host's own active-viewport rule, not a guessed index.
  assert.equal(removeViewportOverridesCommand('current', null), 'VPLAYER REMOVEOVERRIDES');
  assert.equal(removeViewportOverridesCommand('all', null), 'VPLAYER REMOVEOVERRIDES ALL');
  assert.equal(removeViewportOverridesCommand('all', 2), 'VPLAYER REMOVEOVERRIDES ALL');
  for (const bad of [-1, 1.5, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.equal(removeViewportOverridesCommand('current', bad), null, `refuses index ${bad}`);
  }
  assert.equal(removeViewportOverridesCommand('bogus', 0), null);
});

test('the dialog opens only for a live paper viewport and an addressable layer', async () => {
  const live = {
    documentOpen: true,
    activeSpace: { kind: 'paper', id: 7 },
    layoutViewportCount: 2,
    liveViewport: true,
    cvportIndex: 0,
  };
  assert.equal(layerVpUnavailableReason({ name: 'WALLS' }, live), null);
  assert.equal(layerVpUnavailableReason({ name: 'WALLS' }, { ...live, documentOpen: false }),
    'layers.menu.vp_unavailable.no_document');
  assert.equal(layerVpUnavailableReason({ name: 'WALLS' }, { ...live, activeSpace: { kind: 'model' } }),
    'layers.menu.vp_unavailable.model_space');
  assert.equal(layerVpUnavailableReason({ name: 'WALLS' }, { ...live, liveViewport: false }),
    'layers.menu.vp_unavailable.no_viewport');
  assert.equal(layerVpUnavailableReason({ name: 'WALLS' }, { ...live, layoutViewportCount: 0 }),
    'layers.menu.vp_unavailable.no_viewport');
  assert.equal(layerVpUnavailableReason({ name: 'bad name' }, live),
    'layers.menu.vp_unavailable.name');

  const none = layerVpContextFrom(null, false);
  assert.equal(none, EMPTY_LAYER_VP_CONTEXT);
  assert.equal(none.documentOpen, false);
  assert.equal(none.liveViewport, false);
  assert.equal(none.cvportIndex, null);
  const noViewport = layerVpContextFrom({
    activeSpace: { kind: 'paper', id: 7 },
    layouts: [{ id: 7, name: 'Sheet', viewportCount: 0 }],
  }, true);
  assert.equal(noViewport.layoutViewportCount, 0);
  assert.equal(noViewport.liveViewport, false);
  assert.equal(noViewport.cvportIndex, null);

  const hook = await readModule('layers/use-layer-vp-actions.ts');
  assert.ok(hook.includes('const [removal, setRemoval] = useState<PendingRemoval | null>(null);'));
  assert.ok(hook.includes('const dialog = removal === null ? null : createElement(LayerViewportOverridesDialog, {'));
  // Opening the confirmation is gated by the same availability + single-flight
  // checks as the row actions; no inactive viewport reaches the dialog.
  assert.ok(hook.includes('if (layerVpUnavailableReason(layer, latest) !== null) return;'));
  assert.ok(hook.includes('if (store.getState().busy) return;'));
  assert.ok(hook.includes('viewportIndex: latest.cvportIndex,'));
  assert.ok(hook.includes('viewportCount: latest.layoutViewportCount,'));
  assert.ok(hook.includes('busy: state.busy,'));
  assert.ok(hook.includes("onClose: () => setRemoval(null),"));
});

test('the dialog names its alert, uses stable ids, traps focus/Escape and locks busy close', async () => {
  const source = await readModule('components/LayerViewportOverridesDialog.tsx');
  assert.ok(source.includes("import React, { useCallback, useId, useRef } from 'react';"));
  assert.ok(source.includes('const headingId = useId();'));
  assert.ok(source.includes('const messageId = useId();'));
  assert.ok(source.includes('const countId = useId();'));
  assert.ok(source.includes('const currentScopeId = useId();'));
  assert.ok(source.includes('const allScopeId = useId();'));
  assert.equal(source.includes('id="layer-vp-overrides'), false, 'no static colliding ids');
  assert.ok(source.includes('role="alertdialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes('aria-labelledby={headingId}'));
  assert.ok(source.includes('aria-describedby={`${messageId} ${countId}`}'));
  assert.ok(source.includes('aria-busy={busy || undefined}'));
  assert.ok(source.includes('tabIndex={-1}'));
  assert.ok(source.includes('<h2 id={headingId}>'));
  assert.ok(source.includes('id={messageId}'));
  assert.ok(source.includes('id={countId}'));
  assert.ok(source.includes('id={currentScopeId}'));
  assert.ok(source.includes('id={allScopeId}'));

  // Escape, the backdrop and Close/Cancel all go through the busy-guarded
  // handleClose; there is no direct onClose() escape hatch left in the card.
  assert.ok(source.includes('const handleClose = useCallback(() => {'));
  assert.ok(source.includes('if (busy) return;'));
  assert.ok(source.includes('onClose();'));
  assert.equal((source.match(/\bonClose\(\)/g) ?? []).length, 1);
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) handleClose(); }}'));
  assert.ok(source.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: cancelRef }, handleClose);'));
  assert.ok(source.includes('const cancelRef = useRef<HTMLButtonElement | null>(null);'));
  assert.ok(source.includes('ref={cancelRef}'));

  // Close (label/title via IconButton), Cancel and both remove actions are
  // disabled while the write lock is held; the remove labels carry the exact
  // command line as their tooltip and the scope paragraph as their description.
  assert.ok(source.includes('label={t(\'dialog.options.close\')}'));
  assert.ok(source.includes('disabled={busy}'));
  assert.ok(source.includes('disabled={busy || current === null}'));
  assert.ok(source.includes('disabled={busy || all === null}'));
  assert.ok(source.includes('title={current ?? undefined}'));
  assert.ok(source.includes('title={all ?? undefined}'));
  assert.ok(source.includes('aria-describedby={current === null ? undefined : currentScopeId}'));
  assert.ok(source.includes('aria-describedby={all === null ? undefined : allScopeId}'));
  assert.ok(source.includes('onClick={() => onRemove(\'current\')}'));
  assert.ok(source.includes('onClick={() => onRemove(\'all\')}'));
  // A long layer name stays readable in the wrapping message and keeps the
  // full name on hover.
  assert.ok(source.includes('title={layerName === \'\' ? undefined : layerName}'));

  const focus = await readModule('components/confirm-focus.ts');
  assert.ok(focus.includes("event.key === 'Escape'"));
  assert.ok(focus.includes('onCancel();'));
  assert.ok(focus.includes("event.key !== 'Tab'"));
  assert.ok(focus.includes('target.focus({ preventScroll: true })'));
});

test('the dialog uses only the existing catalog keys and stays free of CJK/product/IO', async () => {
  const dialog = await readModule('components/LayerViewportOverridesDialog.tsx');
  const hook = await readModule('layers/use-layer-vp-actions.ts');
  const model = await readModule('layers/layer-vp-actions.ts');

  const used = [...new Set([...dialog.matchAll(/\bt\('([^']+)'/g)].map(match => match[1]))].sort();
  const expected = [
    'dialog.options.close',
    'layers.vp_overrides.all_action',
    'layers.vp_overrides.all_scope',
    'layers.vp_overrides.cancel',
    'layers.vp_overrides.current_action',
    'layers.vp_overrides.current_scope',
    'layers.vp_overrides.layout_viewports',
    'layers.vp_overrides.message',
    'layers.vp_overrides.title',
  ];
  assert.deepEqual(used, expected, 'no new or invented translation keys');
  // The catalog side was not extended either: exactly the existing eight
  // viewport-override keys exist (no total-count assertion).
  assert.deepEqual(Object.keys(en).filter(key => key.startsWith('layers.vp_overrides.')).sort(),
    expected.filter(key => key.startsWith('layers.vp_overrides.')));
  assert.deepEqual(Object.keys(zh).filter(key => key.startsWith('layers.vp_overrides.')).sort(),
    expected.filter(key => key.startsWith('layers.vp_overrides.')));

  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of used) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
    assert.equal(CJK.test(en[key]), false, `${key} en has no CJK`);
    assert.equal(PRODUCT.test(zh[key]), false, `${key} zh has no product name`);
    assert.equal(PRODUCT.test(en[key]), false, `${key} en has no product name`);
  }
  assert.deepEqual(placeholders(en['layers.vp_overrides.message']), ['name']);
  assert.deepEqual(placeholders(en['layers.vp_overrides.layout_viewports']), ['count']);

  for (const [name, source] of [
    ['LayerViewportOverridesDialog.tsx', dialog],
    ['use-layer-vp-actions.ts', hook],
    ['layer-vp-actions.ts', model],
  ]) {
    const code = stripComments(source);
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(source), false, `${name}: no TODO/FIXME`);
    assert.equal(DIRECT_IO.test(source), false, `${name}: no direct I/O`);
    // Comments may name the live cad_status read (the hook/model documents
    // what they project); executable code must never issue a status command or
    // write status/layer state.
    assert.equal(code.includes('cad_status'), false, `${name}: no status command/write`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('cad_set_layer'), false, `${name}: no layer-table write`);
  }
  // The hook is the one live-status reader: it projects the shared read-only
  // `shell.status` through the pure context builder to gate the row actions,
  // and keeps no local status mirror or writer.
  const hookCode = stripComments(hook);
  assert.ok(hookCode.includes('const status = (shell.status ?? null) as Partial<CadStatus> | null;'));
  assert.ok(hookCode.includes('layerVpContextFrom(status, shell.documentOpen)'));
  assert.ok(hookCode.includes('layerVpContextFrom('));
  assert.ok(hookCode.includes('(shell.status ?? null) as Partial<CadStatus> | null,'));
  assert.equal(/shell\.status\s*=/.test(hookCode), false, 'hook never writes shell.status');
  assert.equal(/useState[^\n]*status/i.test(hookCode), false, 'hook keeps no local status mirror');
  assert.equal(/setStatus|updateStatus|writeStatus/.test(hookCode), false,
    'hook has no status writer');
  assert.equal(dialog.includes('shell.status'), false, 'the dialog is pure props/copy');
  assert.equal(stripComments(model).includes('shell.status'), false, 'the model is pure');
  // Only the pure builders produce VPLAYER lines; the dialog never invents a
  // colour/linetype/lineweight/plot per-viewport payload.
  for (const word of ['FREEZE', 'THAW', 'color', 'linetype', 'lineweight', 'transparency', 'plot style']) {
    assert.equal(dialog.includes(word), false, `dialog does not mention ${word}`);
  }
  assert.ok(dialog.includes("removeViewportOverridesCommand('current', viewportIndex)"));
  assert.ok(dialog.includes("removeViewportOverridesCommand('all', null)"));
  assert.equal(dialog.includes('store.'), false, 'the dialog only calls its props');
});

test('the stylesheet stays scoped, scrolls on narrow windows and keeps targets >=22px', async () => {
  const css = await readModule('components/layer-vp-overrides.css');
  const source = await readModule('components/LayerViewportOverridesDialog.tsx');
  assert.ok(source.includes("import './layer-vp-overrides.css'"));
  assert.ok(source.includes('className="layer-vp-overrides__backdrop"'));
  assert.ok(source.includes('className="layer-vp-overrides__body"'));
  assert.ok(source.includes('className="layer-vp-overrides__foot"'));

  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.layer-vp-overrides'),
      `selector is out of the dialog scope: ${selector}`);
  }
  assert.equal(CJK.test(css), false, 'no hardcoded CJK in CSS');
  assert.equal(PRODUCT.test(css), false, 'no product names in CSS');
  assert.equal(css.includes('@import'), false, 'no global import');

  const backdrop = declarationsFor(css, '.layer-vp-overrides__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  assert.equal(backdrop.display, 'flex');

  // Narrow windows: the card clamps to the backdrop, the body owns scrolling
  // and the footer wraps instead of pushing buttons out of the card.
  const dialog = declarationsFor(css, '.layer-vp-overrides');
  assert.equal(dialog.width, 'min(460px, 100%)');
  assert.equal(dialog['max-height'], '100%');
  assert.equal(dialog['min-width'], '0');
  assert.equal(dialog['min-height'], '0');
  assert.equal(dialog.overflow, 'hidden');
  const head = declarationsFor(css, '.layer-vp-overrides__head');
  assert.equal(head.flex, '0 0 auto');
  assert.equal(head['min-width'], '0');
  const body = declarationsFor(css, '.layer-vp-overrides__body');
  assert.equal(body.overflow, 'auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['min-width'], '0');
  assert.equal(body['overscroll-behavior'], 'contain');
  assert.equal(body.flex, '1 1 auto');
  const foot = declarationsFor(css, '.layer-vp-overrides__foot');
  assert.equal(foot['flex-wrap'], 'wrap');
  assert.equal(foot['min-width'], '0');
  assert.equal(foot['justify-content'], 'flex-end');
  const note = declarationsFor(css, '.layer-vp-overrides__note');
  assert.equal(note['overflow-wrap'], 'anywhere');
  assert.equal(note['min-width'], '0');
  const scope = declarationsFor(css, '.layer-vp-overrides__scope');
  assert.equal(scope['overflow-wrap'], 'anywhere');
  const code = declarationsFor(css, '.layer-vp-overrides__scope code');
  assert.equal(code['word-break'], 'break-all');

  // Touch targets: the dialog's own footer buttons and its header close icon
  // (the shared xs icon button is only 18px wide, so the dialog raises it).
  const touch = [
    ['.layer-vp-overrides .ui-icon-button', 'min-width'],
    ['.layer-vp-overrides .ui-icon-button', 'min-height'],
    ['.layer-vp-overrides__remove', 'min-width'],
    ['.layer-vp-overrides__remove', 'min-height'],
    ['.layer-vp-overrides__cancel', 'min-width'],
    ['.layer-vp-overrides__cancel', 'min-height'],
  ];
  for (const [selector, prop] of touch) {
    const value = px(declarationsFor(css, selector)[prop]);
    assert.ok(value >= 22, `${selector} ${prop} is ${value}px, expected >=22px`);
  }
  const remove = declarationsFor(css, '.layer-vp-overrides__remove');
  assert.equal(remove['white-space'], 'normal');
  assert.equal(remove['max-width'], '100%');
  assert.equal(remove['overflow-wrap'], 'anywhere');
  assert.ok(css.includes('.layer-vp-overrides__remove:disabled,'));
  assert.ok(css.includes('.layer-vp-overrides__cancel:disabled'));
  assert.ok(css.includes('.layer-vp-overrides__cancel:focus-visible'));
});
