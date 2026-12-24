// Load or Reload Linetypes dialog contract: the `.lin` loading surface opened
// by Select Linetype's Load... button.
//
// This build parses no `.lin` library and the host exposes no load/reload
// command, so the dialog is a real modal shell whose official fields (`File...`,
// `File Name`, `Available Linetypes` with Linetype / Description, `OK`,
// `Cancel`, `Help`) are all present. The file controls, list, OK and Help are
// disabled pending placeholders with `data-pending="true"`; only Cancel closes.
// No file name and no linetype row is fabricated.
//
// The source files are read as text (matching the other UI suites): no jsdom,
// no window. The bilingual catalogs are checked for the official labels and
// matching placeholders; the copy must stay neutral (no reference product name).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const NEW_KEYS = [
  'linetype_load_dialog.title',
  'linetype_load_dialog.file_button',
  'linetype_load_dialog.file_name',
  'linetype_load_dialog.file_placeholder',
  'linetype_load_dialog.file_pending',
  'linetype_load_dialog.available_linetypes',
  'linetype_load_dialog.column.linetype',
  'linetype_load_dialog.column.description',
  'linetype_load_dialog.list_empty',
  'linetype_load_dialog.pending',
  'linetype_load_dialog.ok_pending',
];

function occurrences(source, needle) {
  return source.split(needle).length - 1;
}

function segment(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing start ${start}`);
  const to = source.indexOf(end, from + start.length);
  assert.ok(to >= 0, `missing end ${end}`);
  return source.slice(from, to);
}

function controlBefore(source, key, tag = '<Button') {
  const labelIndex = source.indexOf(key);
  assert.ok(labelIndex >= 0, `missing label ${key}`);
  const tagIndex = source.lastIndexOf(tag, labelIndex);
  assert.ok(tagIndex >= 0 && tagIndex < labelIndex, `missing ${tag} for ${key}`);
  return source.slice(tagIndex, labelIndex);
}

test('both catalogs carry the official Load or Reload Linetypes labels and neutral pending copy', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const shared = [
    'dialog.options.ok',
    'dialog.options.cancel',
    'dialog.options.help',
    'dialog.options.help_pending',
    'layers.linetype_dialog.pending_note',
    'layers.linetype_dialog.load',
  ];
  for (const key of [...NEW_KEYS, ...shared]) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.notEqual(en[key].trim(), '', `en ${key}`);
    assert.notEqual(zh[key].trim(), '', `zh ${key}`);
    const placeholders = source => [...String(source).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), `${key} placeholders`);
  }

  // Official English labels, verbatim and in the dialog's own order.
  assert.equal(en['linetype_load_dialog.title'], 'Load or Reload Linetypes');
  assert.equal(en['linetype_load_dialog.file_button'], 'File...');
  assert.equal(en['linetype_load_dialog.file_name'], 'File Name');
  assert.equal(en['linetype_load_dialog.available_linetypes'], 'Available Linetypes');
  assert.equal(en['linetype_load_dialog.column.linetype'], 'Linetype');
  assert.equal(en['linetype_load_dialog.column.description'], 'Description');
  assert.equal(en['dialog.options.ok'], 'OK');
  assert.equal(en['dialog.options.cancel'], 'Cancel');
  assert.equal(en['dialog.options.help'], 'Help');

  // The visible pending explanation names the real boundary: no .lin parsing,
  // real linetype viewing/selection stays in the Select Linetype list.
  assert.match(en['linetype_load_dialog.pending'], /^\.lin libraries are not parsed/);
  assert.match(en['linetype_load_dialog.pending'], /\.lin/);
  assert.match(en['linetype_load_dialog.pending'], /Select Linetype/);
  assert.match(en['linetype_load_dialog.pending'], /disabled/);
  assert.match(en['linetype_load_dialog.file_pending'], /^The \.lin file picker and parser are not available/);
  assert.match(en['linetype_load_dialog.list_empty'], /^\.lin libraries are not parsed/);
  assert.match(en['linetype_load_dialog.ok_pending'], /^Linetypes cannot be loaded or reloaded/);
  assert.match(en['layers.linetype_dialog.pending_note'], /Load or Reload Linetypes/);
  assert.match(en['layers.linetype_dialog.pending_note'], /\.lin linetype libraries cannot currently be parsed/);
  assert.equal(/not modelled|this build/i.test(en['layers.linetype_dialog.pending_note']), false,
    'the Select Linetype note carries no development wording');

  // No reference software product name (or "2024 官方") in any new/modified copy.
  for (const key of [...NEW_KEYS, ...shared]) {
    for (const value of [en[key], zh[key]]) {
      assert.equal(/AutoCAD/i.test(value), false, `${key} names the reference product`);
      assert.equal(/2024\s*官方/.test(value), false, `${key} claims an official 2024 source`);
    }
  }
});

test('the Load or Reload Linetypes dialog is a portalled modal with disabled pending placeholders', async () => {
  const source = await readModule('components/LoadLinetypesDialog.tsx');

  // Modal mechanics.
  assert.ok(source.includes("import { createPortal } from 'react-dom'"));
  assert.ok(source.includes('document.body'));
  assert.ok(source.includes('role="dialog"'));
  assert.ok(source.includes('aria-modal="true"'));
  assert.ok(source.includes('aria-labelledby={TITLE_ID}'));
  assert.ok(source.includes('aria-describedby={PENDING_ID}'));
  assert.ok(source.includes("event.key !== 'Escape'"));
  assert.ok(source.includes('event.target === event.currentTarget'));
  assert.ok(source.includes('focus?.({ preventScroll: true })'), 'initial focus and restore');
  assert.ok(source.includes('document.contains(target)'), 'focus is restored only to a live node');
  assert.ok(source.includes('onClose'));
  assert.equal(source.includes('host/invoke'), false, 'no direct invoke import');
  assert.equal(/\binvoke\s*\(/.test(source), false, 'no direct invoke call');
  assert.equal(/\b(?:window\.)?(?:alert|confirm|prompt)\s*\(/.test(source), false, 'no browser dialog');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(/AutoCAD/i.test(source), false, 'no reference product name in the source');
  assert.equal(source.includes('ACAD_ISO'), false, 'no fabricated linetype row');
  assert.equal(source.includes('acad.lin'), false, 'no fabricated .lin file name');
  assert.equal(source.includes('linetypeOptions'), false, 'the drawing table is not mislabeled as a .lin library');

  // Catalog-driven labels.
  for (const key of [
    'linetype_load_dialog.title',
    'linetype_load_dialog.file_button',
    'linetype_load_dialog.file_name',
    'linetype_load_dialog.file_placeholder',
    'linetype_load_dialog.file_pending',
    'linetype_load_dialog.available_linetypes',
    'linetype_load_dialog.column.linetype',
    'linetype_load_dialog.column.description',
    'linetype_load_dialog.list_empty',
    'linetype_load_dialog.pending',
    'linetype_load_dialog.ok_pending',
    'dialog.options.ok',
    'dialog.options.cancel',
    'dialog.options.help',
    'dialog.options.help_pending',
  ]) {
    assert.ok(source.includes(`t('${key}')`), `uses ${key}`);
  }

  // Every placeholder control is disabled + data-pending; nothing is fabricated.
  const fileBlock = controlBefore(source, "t('linetype_load_dialog.file_button')");
  assert.ok(fileBlock.includes('disabled'));
  assert.ok(fileBlock.includes('data-pending="true"'));
  assert.ok(fileBlock.includes("title={t('linetype_load_dialog.file_pending')}"));

  const inputStart = source.indexOf('<input');
  const inputBlock = source.slice(inputStart, source.indexOf('/>', inputStart) + 2);
  assert.ok(inputBlock.includes('disabled'));
  assert.ok(inputBlock.includes('readOnly'));
  assert.ok(inputBlock.includes('data-pending="true"'));
  assert.ok(inputBlock.includes("value=\"\""));
  assert.ok(inputBlock.includes("aria-label={t('linetype_load_dialog.file_name')}"));

  const listStart = source.indexOf('className="load-linetypes-dialog__list is-empty"');
  const listBlock = source.slice(listStart, source.indexOf('</div>', listStart) + 6);
  assert.ok(listBlock.includes('aria-disabled="true"'));
  assert.ok(listBlock.includes('data-pending="true"'));
  assert.ok(listBlock.includes('role="group"'));
  assert.ok(listBlock.includes("aria-label={t('linetype_load_dialog.available_linetypes')}"));
  assert.ok(listBlock.includes('linetype_load_dialog.list_empty'));

  const okBlock = controlBefore(source, "t('dialog.options.ok')");
  assert.ok(okBlock.includes('disabled'));
  assert.ok(okBlock.includes('data-pending="true"'));
  assert.ok(okBlock.includes("title={t('linetype_load_dialog.ok_pending')}"));

  const helpBlock = controlBefore(source, "t('dialog.options.help')");
  assert.ok(helpBlock.includes('disabled'));
  assert.ok(helpBlock.includes('data-pending="true"'));
  assert.ok(helpBlock.includes("title={t('dialog.options.help_pending')}"));

  const cancelBlock = controlBefore(source, "t('dialog.options.cancel')");
  assert.equal(cancelBlock.includes('disabled'), false, 'Cancel stays live');

  // Cancel is the one live footer action and closes the dialog.
  assert.ok(source.includes('<Button variant="ghost" size="sm" ref={cancelRef} onClick={onClose}>'));
  assert.ok(source.includes("t('dialog.options.cancel')"));

  // Exactly the File..., File Name, list, OK and Help placeholders are marked.
  assert.equal(occurrences(source, 'data-pending="true"'), 5);
  // Columns and visible pending note are present in the official order.
  assert.ok(source.indexOf('linetype_load_dialog.file_button') < source.indexOf('linetype_load_dialog.file_name'));
  assert.ok(source.indexOf('linetype_load_dialog.available_linetypes') <
    source.indexOf('linetype_load_dialog.column.linetype'));
  assert.ok(source.indexOf('linetype_load_dialog.column.linetype') <
    source.indexOf('linetype_load_dialog.column.description'));
  assert.ok(source.indexOf('linetype_load_dialog.list_empty') < source.indexOf('id={PENDING_ID}'));
  assert.ok(source.indexOf('id={PENDING_ID}') < source.indexOf('load-linetypes-dialog__footer'));
});

test('Select Linetype Load... opens the nested dialog with layered Escape and focus return', async () => {
  const source = await readModule('components/SelectLinetypeDialog.tsx');

  assert.ok(source.includes("import { LoadLinetypesDialog } from './LoadLinetypesDialog.tsx';"));
  assert.ok(source.includes('<LoadLinetypesDialog onClose={() => setLoadOpen(false)} />'));
  assert.ok(source.includes('onClick={() => setLoadOpen(true)}'));
  assert.ok(source.includes('aria-haspopup="dialog"'));
  assert.ok(source.includes('aria-expanded={loadOpen}'));
  assert.ok(source.includes('ref={loadRef}'));
  assert.equal(source.includes("t('layers.linetype_dialog.load_pending')"), false,
    'Load... no longer shows a disabled pending sentence');

  // Escape is layered: the nested dialog owns it while open.
  assert.ok(source.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(source.includes('if (loadOpen) return;'));
  assert.ok(source.includes('}, [loadOpen, onClose]);'));

  // Closing the nested dialog (Cancel, Escape or its backdrop) returns focus to Load...
  assert.ok(source.includes('loadReturnFocus.current = true;'));
  assert.ok(source.includes('loadRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(source.includes('}, [loadOpen]);'));

  // The nested portal is a sibling after the Select Linetype backdrop, so it
  // stacks above rather than being rendered inside the parent card.
  const nestedIndex = source.indexOf('<LoadLinetypesDialog');
  assert.ok(source.indexOf('</section>') < nestedIndex);
  assert.ok(source.indexOf('</div>', source.indexOf('layer-attr-dialog__backdrop')) < nestedIndex);
  assert.ok(source.includes('<>') && source.includes('</>'), 'portal fragment carries both surfaces');
});

test('the Load dialog backdrop stacks above Select Linetype and reuses chrome tokens', async () => {
  const css = await readModule('components/load-linetypes-dialog.css');
  const parentCss = await readModule('components/layer-attribute-dialogs.css');
  assert.ok(css.includes('.load-linetypes-dialog__backdrop'));
  assert.match(css, /\.load-linetypes-dialog__backdrop\s*\{[^}]*z-index:\s*61/);
  assert.match(parentCss, /\.layer-attr-dialog__backdrop\s*\{[^}]*z-index:\s*60/);
  for (const token of ['var(--field)', 'var(--line-soft)', 'var(--chrome-2)', 'var(--text-muted)', 'var(--shadow-rgb)']) {
    assert.ok(css.includes(token), token);
  }
  assert.equal(css.includes('pointer-events'), false, 'no pointer-transparent controls');
});
