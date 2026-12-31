// UCS Details dialog hardening audit.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite. The dialog is read-only: it shows the real
// plane basis (Name / Origin / X Axis / Y Axis / Z Axis) and Relative To =
// World, and has only Close controls (no staged edit, save, reset or command).
// The suite pins:
//
//   * the pure model's six fields, World/Unnamed tokens, the World Relative To
//     value and the em-dash fallback for malformed/missing vectors;
//   * read-only truth: no inputs, state, shell access or command dispatch from
//     the Details dialog, and no invented edit/reset/OK/Cancel actions;
//   * the manager only opens Details with a live document, passes the real
//     preset label and note key, and closes the snapshot when the document
//     closes or starts loading;
//   * long value titles + ellipsis, Close label/title wiring, enabled buttons
//     (there is no async work and therefore no busy close gate);
//   * initial focus on Close, opener focus restoration, capture-phase Escape
//     that does not close the UCS dialog underneath, IME guard and Tab
//     containment;
//   * catalog-key closure (no new keys, matched placeholders), no CJK,
//     product names or development notes, no extra I/O or status writes;
//   * a stylesheet scoped to the two UCS surfaces, viewport-bounded scrolling
//     on narrow windows and >=22px touch targets for the dialog actions.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  UCS_ORTHO_ROWS,
  UCS_WORLD_PLANE,
  formatUcsVector,
  ucsCurrentNameKey,
  ucsDetailsOf,
  ucsOrthoPlane,
} from '../src/cad/ucs-manager.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|Fusion 360|BricsCAD|ZWCAD|GstarCAD|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const EXTRA_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const DIRECT_INVOKE = /\binvoke\s*\(/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const FILES = {
  details: 'components/UcsDetailsDialog.tsx',
  manager: 'components/UcsManagerDialog.tsx',
  model: 'cad/ucs-manager.ts',
  rows: 'cad/dialog-command-rows.ts',
  css: 'components/ucs-manager.css',
};

const named = {
  name: 'Wall',
  origin: [1, 2, 3],
  xAxis: [0.8660254, 0.5, 0],
  yAxis: [-0.5, 0.8660254, 0],
  zAxis: [0, 0, 1],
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

test('the Details model exposes only the real plane fields and tolerates missing or malformed input', () => {
  assert.deepEqual(ucsDetailsOf(named), {
    name: 'Wall',
    nameKey: null,
    origin: '1.000000, 2.000000, 3.000000',
    xAxis: '0.866025, 0.500000, 0.000000',
    yAxis: '-0.500000, 0.866025, 0.000000',
    zAxis: '0.000000, 0.000000, 1.000000',
    relativeToKey: 'ucs_manager.world',
  });
  assert.equal(ucsDetailsOf(null), null);
  assert.equal(ucsDetailsOf(undefined), null);
  assert.equal(ucsDetailsOf('Wall'), null, 'a non-plane token does not fabricate a plane');
  assert.equal(ucsDetailsOf(42), null);

  assert.equal(ucsDetailsOf(UCS_WORLD_PLANE).nameKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf(UCS_WORLD_PLANE).relativeToKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf({ ...named, name: ' world ' }).nameKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf({ ...named, name: '*UNNAMED*' }).nameKey, 'ucs_manager.unnamed');
  assert.equal(ucsDetailsOf({ ...named, name: '' }).nameKey, 'ucs_manager.unnamed');
  assert.equal(ucsCurrentNameKey('Unnamed'), 'ucs_manager.unnamed');
  assert.equal(ucsCurrentNameKey('Top'), null, 'a preset key is not invented as a catalog token');

  for (const row of UCS_ORTHO_ROWS) {
    const plane = ucsOrthoPlane(row);
    const details = ucsDetailsOf(plane);
    assert.equal(details.name, row.key);
    assert.equal(details.nameKey, null);
    assert.equal(details.relativeToKey, 'ucs_manager.world');
    assert.equal(details.origin, '0.000000, 0.000000, 0.000000');
    assert.equal(details.xAxis, formatUcsVector(row.xAxis));
    assert.equal(details.yAxis, formatUcsVector(row.yAxis));
    assert.equal(details.zAxis, formatUcsVector(row.zAxis));
  }

  // A malformed plane never renders NaN/Infinity/JSON garbage: each bad vector
  // becomes the same em-dash readout; negative zero is normalized.
  const broken = ucsDetailsOf({
    name: 'Broken',
    origin: [1, 2],
    xAxis: [Number.NaN, 0, 0],
    yAxis: [Number.POSITIVE_INFINITY, 0, 0],
    zAxis: [0, 0, 1, 2],
  });
  assert.equal(broken.origin, '—');
  assert.equal(broken.xAxis, '—');
  assert.equal(broken.yAxis, '—');
  assert.equal(broken.zAxis, '—');
  assert.equal(broken.name, 'Broken');
  assert.equal(broken.relativeToKey, 'ucs_manager.world');

  assert.equal(formatUcsVector([0, -0, -0]), '0.000000, 0.000000, 0.000000');
  assert.equal(formatUcsVector([-1.5, 2.25, 0]), '-1.500000, 2.250000, 0.000000');
  for (const bad of [null, undefined, '1,2,3', {}, [], [1, 2], [1, 2, 3, 4],
    [Number.NaN, 0, 0], [Number.NEGATIVE_INFINITY, 0, 0], ['1', 0, 0]]) {
    assert.equal(formatUcsVector(bad), '—', `vector ${JSON.stringify(bad)}`);
  }
});

test('the Details dialog is read-only: real fields, Close-only actions and no fabricated edit or command path', async () => {
  const source = await readModule(FILES.details);
  const code = stripComments(source);

  assert.ok(source.includes("import React, { useEffect, useRef } from 'react';"));
  assert.ok(source.includes("import { createPortal } from 'react-dom';"));
  assert.ok(source.includes('createPortal('));
  assert.ok(source.includes('document.body,'));
  assert.ok(source.includes('const details = ucsDetailsOf(plane);'));
  assert.ok(source.includes('if (details === null) return null;'),
    'a missing plane renders nothing, not an empty shell');

  // Modal naming/description and the six real read-only field pairs.
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes('aria-labelledby="ucs-details-heading"'));
  assert.ok(source.includes('aria-describedby="ucs-details-note"'));
  assert.match(source, /<h2\s+id="ucs-details-heading"[^>]*>/,
    'the labelled heading is the real h2, even when it carries a tooltip title');
  assert.ok(source.includes("title={t('ucs_manager.details_title')}"));
  assert.ok(source.includes('<p id="ucs-details-note" className="ucs-details__note">'));
  assert.ok(source.includes('tabIndex={-1}'));
  assert.ok(source.includes('data-testid="ucs-details-dialog"'));
  for (const key of ['ucs_manager.name', 'ucs_manager.origin', 'ucs_manager.x_axis',
    'ucs_manager.y_axis', 'ucs_manager.z_axis', 'ucs_manager.relative_to']) {
    assert.ok(source.includes(`t('${key}')`), key);
  }
  assert.ok(source.includes("t('ucs_manager.details_title')"));
  assert.ok(source.includes('t(noteKey)'));
  assert.ok(source.includes("noteKey = 'ucs_manager.details_relative_note'"));
  assert.ok(source.includes('t(details.relativeToKey)'));
  assert.ok(source.includes('details.nameKey !== null ? t(details.nameKey) : details.name'));
  assert.ok(source.includes('label ?? (details.nameKey !== null ? t(details.nameKey) : details.name)'),
    'a preset label overrides the plane name token');

  // Read-only: no input, form, state, shell channel or command dispatch. All
  // edits are meant to happen in the UCS manager, never from Details.
  for (const token of ['<input', '<select', '<textarea', '<form', 'contentEditable',
    'useState', 'useShell', 'submitCommand', 'invoke(', 'sendCadCommand',
    'stepToolParameter', 'onChange', 'onSubmit', 'role="alert"']) {
    assert.equal(code.includes(token), false, `Details must not contain ${token}`);
  }
  for (const key of ['ucs_manager.save', 'ucs_manager.save_current', 'ucs_manager.reset',
    'ucs_manager.delete', 'ucs_manager.rename', 'ucs_manager.set_current',
    'ucs_manager.world', 'ucs_manager.unnamed', 'ucs_manager.rotation',
    'dialog.options.ok', 'dialog.options.cancel', 'dialog.options.help']) {
    assert.equal(source.includes(`'${key}'`), false, `Details must not invent action/key ${key}`);
  }
  assert.equal(/UCS\s+(?:SAVE|WORLD|3POINT)|UCSMAN|UCSICON/.test(code), false,
    'Details never submits a typed UCS command');
});

test('the UCS manager opens Details only with a live document and closes the snapshot when it goes away', async () => {
  const manager = await readModule(FILES.manager);

  assert.ok(manager.includes('const loading = shell.status?.loading === true;'));
  assert.ok(manager.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'),
    'hasDocument still requires a document label and excludes loading');
  assert.ok(manager.includes('const shellBusy = busy || shell.pending;'));
  assert.ok(manager.includes('const disabled = shellBusy || !hasDocument;'));
  assert.ok(manager.includes('const [details, setDetails] = useState<UcsDetailsState | null>(null);'));
  const detailsButtonAt = manager.indexOf('onClick={() => openDetails(selectedRow)}');
  assert.ok(detailsButtonAt >= 0, 'the Named Details action exists');
  const detailsButton = manager.slice(manager.lastIndexOf('<Button', detailsButtonAt), detailsButtonAt);
  assert.ok(detailsButton.includes('disabled={disabled || selectedRow === null}'),
    'the Named Details entry is disabled without a live document or selection');
  assert.ok(detailsButton.includes('title={disabledTitle}'),
    'the Named Details entry exposes its disabled reason');
  assert.equal((manager.match(/if \(row === null \|\| !hasDocument \|\| shellBusy\) return;/g) ?? []).length, 2,
    'both Named and Orthographic openers refuse without a live document');
  assert.ok(manager.includes('setDetails({ plane: row });'));
  assert.ok(manager.includes("setDetails({ plane: ucsOrthoPlane(row), label: t(row.labelKey) });"));

  // A document that closes or starts loading must not leave a stale read-only
  // snapshot above the no-document notice.
  assert.ok(manager.includes('if (!hasDocument && details !== null) setDetails(null);'));
  assert.ok(manager.includes('}, [hasDocument, details]);'));

  // Empty/loading/error states stay distinct in the manager.
  assert.ok(manager.includes("t(loading ? 'field.loading' : 'ucs_manager.no_document')"),
    'loading and no-document are distinct sentences on the shared notice');
  assert.ok(manager.includes('role="status"'));
  assert.ok(manager.includes('role="alert"'));
  assert.ok(manager.includes('ucs_manager.error.failed'));
  assert.ok(manager.includes('ucsNameErrorKey('));

  // The preset receives its already-localized label and its own note key; the
  // real row keeps the Relative To note.
  assert.ok(manager.includes('<UcsDetailsDialog'));
  assert.equal((manager.match(/<UcsDetailsDialog/g) ?? []).length, 1);
  assert.ok(manager.includes('plane={details.plane}'));
  assert.ok(manager.includes('label={details.label}'));
  assert.ok(manager.includes('onClose={() => setDetails(null)}'));
  assert.ok(manager.includes("'ucs_manager.details_relative_note'"));
  assert.ok(manager.includes("'ucs_manager.details_preset_note'"));

  // The nested dialog owns Escape/Tab while open; its capture handler stops the
  // UCS manager's bubble handler, never the other way around.
  assert.ok(manager.includes('if (details !== null || menu !== null) return;'));

  // Existing real UCS channels are unchanged (no command semantics changed).
  for (const call of ['ucsSetCurrentCommand(', 'ucsOrthoSetCurrentCommand(', 'ucsSaveCommand(',
    'ucsDeleteCommand(', 'ucsIconCommand(', 'await shell.submitCommand(line)']) {
    assert.ok(manager.includes(call), call);
  }
  assert.equal(/submitCommand\(\s*['"`]UCS/.test(stripComments(manager)), false,
    'the manager still submits model-built lines');
});

test('long values ellipsize with full titles and Close buttons carry labels; no busy gate exists', async () => {
  const source = await readModule(FILES.details);
  const css = await readModule(FILES.css);
  const code = stripComments(source);

  // Every read-only value carries its complete text as the hover title.
  assert.ok(source.includes('title={nameText}'));
  assert.ok(source.includes('title={details.origin}'));
  assert.ok(source.includes('title={details.xAxis}'));
  assert.ok(source.includes('title={details.yAxis}'));
  assert.ok(source.includes('title={details.zAxis}'));
  assert.ok(source.includes('title={relativeTo}'));
  assert.equal((source.match(/<dd title=\{/g) ?? []).length, 6,
    'exactly the six read-only value rows have full-text titles');

  // The header IconButton label is its accessible name and default tooltip; the
  // footer Close text button carries the same title.
  assert.ok(source.includes('<IconButton icon="close" size="xs" label={t(\'dialog.options.close\')} onClick={onClose} />'));
  assert.ok(source.includes("title={t('dialog.options.close')}"));
  assert.ok(source.includes("<Button ref={closeRef} title={t('dialog.options.close')} onClick={onClose}>"));
  assert.ok(source.includes('{t(\'dialog.options.close\')}'));

  // Read-only means no async action, no busy state and no disabled Close path:
  // every close trigger (Close, header icon, backdrop, Escape) calls onClose.
  assert.equal(code.includes('disabled='), false, 'Close actions stay enabled');
  assert.equal(code.includes('aria-disabled'), false);
  assert.equal(code.includes('aria-busy'), false);
  assert.equal(/\bbusy\b/.test(code), false, 'there is no busy gate to block closing');
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));

  // Long values truncate visually instead of stretching the narrow dialog; the
  // title still exposes the full value.
  const dd = declarationsFor(css, '.ucs-details__fields dd');
  assert.equal(dd['min-width'], '0');
  assert.equal(dd.overflow, 'hidden');
  assert.equal(dd['text-overflow'], 'ellipsis');
  assert.equal(dd['white-space'], 'nowrap');
  assert.equal(dd['overflow-wrap'], undefined, 'no wrapping that would fight the ellipsis');
  const heading = declarationsFor(css, '.ucs-details__head h2');
  assert.equal(heading['min-width'], '0');
  assert.equal(heading['text-overflow'], 'ellipsis');
  assert.equal(heading['white-space'], 'nowrap');
});

test('focus starts on Close, returns to the opener, traps Tab and owns Escape with an IME guard', async () => {
  const source = await readModule(FILES.details);
  const manager = await readModule(FILES.manager);

  for (const selector of [
    "'button:not([disabled])'", "'[href]'", "'input:not([disabled])'",
    "'select:not([disabled])'", "'textarea:not([disabled])'", "'[tabindex]:not([tabindex=\"-1\"])'",
  ]) {
    assert.ok(source.includes(selector), `focusable query keeps ${selector}`);
  }
  assert.ok(source.includes('const previous = document.activeElement;'));
  assert.ok(source.includes('const restore = previous instanceof HTMLElement ? previous : null;'));
  assert.ok(source.includes('closeRef.current?.focus({ preventScroll: true });'),
    'initial focus lands on the footer Close action');
  assert.ok(source.includes('if (restore && document.contains(restore)) {'));
  assert.ok(source.includes('restore.focus({ preventScroll: true });'));
  assert.ok(source.includes('window.addEventListener(\'keydown\', onKeyDown, true);'),
    'capture phase keeps Escape/Tab ahead of the UCS manager');
  assert.ok(source.includes('window.removeEventListener(\'keydown\', onKeyDown, true);'));
  assert.ok(source.includes('if (event.isComposing || event.keyCode === 229) return;'),
    'IME composition keeps its keys');
  assert.ok(source.includes("if (event.key === 'Escape') {"));
  assert.ok(source.includes('if (event.defaultPrevented) return;'));
  assert.ok(source.includes('event.preventDefault();'));
  assert.ok(source.includes('event.stopImmediatePropagation();'),
    'Escape closes only the Details dialog, not the UCS dialog underneath');
  assert.ok(source.includes('onClose();'));

  // Tab containment wraps at both ends, and handles focus that starts outside.
  assert.ok(source.includes("if (event.key !== 'Tab' || !node) return;"));
  assert.ok(source.includes('Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))'));
  assert.ok(source.includes('.filter(element => element.getClientRects().length > 0);'));
  assert.ok(source.includes('if (focusable.length === 0) {'));
  assert.ok(source.includes('node.focus();'));
  assert.ok(source.includes('const active = document.activeElement;'));
  assert.ok(source.includes('const index = active instanceof HTMLElement ? focusable.indexOf(active) : -1;'));
  assert.ok(source.includes('(index <= 0 ? focusable.length - 1 : index - 1)'));
  assert.ok(source.includes('(index < 0 || index === focusable.length - 1 ? 0 : index + 1)'));
  assert.ok(source.includes('event.stopPropagation();'));
  assert.ok(source.includes('focusable[next]?.focus({ preventScroll: true });'));

  assert.equal((source.match(/role="dialog"/g) ?? []).length, 1, 'one modal dialog level');
  assert.ok(source.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  // The manager's own bubble Escape is suppressed while the Details dialog is open.
  assert.ok(manager.includes('if (details !== null || menu !== null) return;'));
});

test('catalog keys are existing rows with matched placeholders; no CJK, product copy, extra I/O or status writes', async () => {
  const details = await readModule(FILES.details);
  const manager = await readModule(FILES.manager);
  const model = await readModule(FILES.model);
  const rows = await readModule(FILES.rows);
  const css = await readModule(FILES.css);

  const sources = [
    [FILES.details, details],
    [FILES.manager, manager],
    [FILES.model, model],
    [FILES.rows, rows],
    [FILES.css, css],
  ];
  for (const [name, source] of sources) {
    assert.equal(CJK.test(source), false, `${name}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${name}: no product names`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: no development notes`);
  }
  for (const [name, source] of sources.slice(0, 4)) {
    const code = stripComments(source);
    assert.equal(EXTRA_IO.test(code), false, `${name}: no extra I/O`);
    assert.equal(DIRECT_INVOKE.test(code), false, `${name}: no direct invoke()`);
    assert.equal(STATUS_WRITE.test(code), false, `${name}: never writes shell.status`);
    assert.equal(code.includes('sendCadCommand'), false, `${name}: no raw command send`);
    assert.equal(code.includes('stepToolParameter'), false, `${name}: no tool-parameter write`);
  }
  // The Details dialog has no shell access at all.
  const detailsCode = stripComments(details);
  assert.equal(/\bshell\b/.test(detailsCode), false, 'Details never reaches the shell');
  assert.equal(detailsCode.includes('useShell'), false);

  // The model and the split rows module stay pure data (no React/DOM).
  for (const [name, source] of [[FILES.model, model], [FILES.rows, rows]]) {
    const code = stripComments(source);
    assert.equal(/from ['"]react/.test(code), false, `${name}: pure model`);
    assert.equal(/\b(?:document|window)\./.test(code), false, `${name}: no DOM access`);
  }
  assert.equal(/submitCommand\(\s*['"`]UCS/.test(stripComments(manager)), false,
    'the manager keeps model-built command lines');

  // No new key: Details' literal t() keys are exactly the reviewed rows.
  const literalKeys = [...new Set(
    [...detailsCode.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(literalKeys, [
    'dialog.options.close',
    'ucs_manager.details_title',
    'ucs_manager.name',
    'ucs_manager.origin',
    'ucs_manager.relative_to',
    'ucs_manager.x_axis',
    'ucs_manager.y_axis',
    'ucs_manager.z_axis',
  ].sort());

  // Every static `ucs_manager.*` / `dialog.options.*` key these files mention
  // exists in both catalogs with the same placeholders; the World/Unnamed and
  // note keys flow from the model/manager and must exist too.
  const keys = new Set();
  for (const source of [details, manager, model, rows]) {
    for (const match of stripComments(source).matchAll(/'([a-z][a-z0-9_]*\.[A-Za-z0-9_.]+)'/g)) {
      const key = match[1];
      if (key.startsWith('ucs_manager.') || key.startsWith('dialog.options.')) keys.add(key);
    }
  }
  assert.ok(keys.size >= 30, 'the source really references the UCS catalog rows');
  for (const key of ['ucs_manager.details_title', 'ucs_manager.name', 'ucs_manager.origin',
    'ucs_manager.x_axis', 'ucs_manager.y_axis', 'ucs_manager.z_axis', 'ucs_manager.relative_to',
    'ucs_manager.details_relative_note', 'ucs_manager.details_preset_note',
    'ucs_manager.world', 'ucs_manager.unnamed', 'dialog.options.close']) {
    assert.ok(keys.has(key), `reviewed key ${key} is referenced`);
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en catalog has ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog has ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.equal(PRODUCT.test(en[key]), false, `en ${key} names no product`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh ${key} names no product`);
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
});

test('the stylesheet stays scoped, scrolls on narrow windows and keeps >=22px touch targets', async () => {
  const details = await readModule(FILES.details);
  const manager = await readModule(FILES.manager);
  const css = await readModule(FILES.css);

  assert.ok(manager.includes("import './ucs-manager.css'"));
  for (const className of ['ucs-details__backdrop', 'ucs-details', 'ucs-details__head',
    'ucs-details__body', 'ucs-details__fields', 'ucs-details__note',
    'ucs-details__footer', 'ucs-details__spacer']) {
    assert.ok(details.includes(`"${className}"`), className);
  }

  // Every selector is scoped to one of the two UCS surfaces; the Details block
  // is scoped to `.ucs-details` only and imports no global stylesheet.
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.ucs-manager') || selector.startsWith('.ucs-details'),
      `scoped selector ${selector}`);
  }
  const start = css.indexOf('.ucs-details__backdrop');
  const end = css.indexOf('@media (max-width: 620px)');
  assert.ok(start >= 0 && end > start, 'the Details stylesheet block exists');
  const detailsSelectors = selectorsOf(css.slice(start, end));
  assert.ok(detailsSelectors.length > 0);
  for (const selector of detailsSelectors) {
    assert.ok(selector.startsWith('.ucs-details'), `Details selector ${selector}`);
  }
  assert.equal(css.includes('@import'), false, 'no global import');
  assert.equal(CJK.test(css), false, 'no CJK in the stylesheet');
  assert.equal(PRODUCT.test(css), false, 'no product names in the stylesheet');
  assert.equal(DEV_NOTE.test(stripComments(css)), false, 'no development notes');

  // Viewport-bounded card; the body owns vertical scrolling and never forces
  // horizontal overflow on a narrow window.
  const backdrop = declarationsFor(css, '.ucs-details__backdrop');
  assert.equal(backdrop.position, 'fixed');
  assert.equal(backdrop.inset, '0');
  assert.equal(backdrop.padding, '16px');
  assert.equal(backdrop['z-index'], '64');
  const card = declarationsFor(css, '.ucs-details');
  assert.equal(card.width, 'min(380px, calc(100vw - 32px))');
  assert.equal(card['max-height'], 'calc(100dvh - 32px)');
  assert.equal(card['min-height'], '0');
  assert.equal(card.overflow, 'hidden');
  const body = declarationsFor(css, '.ucs-details__body');
  assert.equal(body['min-width'], '0');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const fields = declarationsFor(css, '.ucs-details__fields');
  assert.equal(fields['min-width'], '0');
  assert.equal(fields['grid-template-columns'], '92px minmax(0, 1fr)');

  // Touch targets: the footer button and the xs header IconButton are >=22px
  // inside the Details dialog scope.
  for (const [selector, property] of [
    ['.ucs-details .ui-button', 'min-height'],
    ['.ucs-details .ui-icon-button', 'min-width'],
    ['.ucs-details .ui-icon-button', 'min-height'],
  ]) {
    const value = px(declarationsFor(css, selector)[property]);
    assert.ok(value >= 22, `${selector} ${property} is ${value}px, expected >=22px`);
  }
});
