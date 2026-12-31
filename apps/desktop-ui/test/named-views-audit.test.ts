// Named Views dialog audit (View Manager + New View / Shot Properties).
//
// Source and pure-model contracts (no DOM mount, no pixel evidence): the list
// and property rows project the real `cad_status.views[]` state, every write
// uses the existing quoted `VIEW SAVE/RESTORE/DELETE` grammar (there is no
// VIEW RENAME channel and the dialog does not invent one), empty/no-document/
// loading/error states and disabled reasons are honest, long view names keep
// an ellipsis plus title in the tree and wrap in the detail/confirm/notice
// rows, keyboard/focus/Escape/backdrop/busy-close semantics follow the shared
// modal dialog convention, touch targets are >=22px, narrow widths do not
// overflow, CSS stays scoped, and no CJK/product name/new catalog key/direct
// host I/O or status write is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  NAMED_VIEW_CURRENT,
  namedViewActionCommand,
  namedViewActionDisabledReason,
  namedViewActions,
  namedViewCurrentValueKey,
  namedViewDeleteCommand,
  namedViewNameErrorKey,
  namedViewPendingKey,
  namedViewPropertyValue,
  namedViewRestoreCommand,
  namedViewSaveCommand,
  namedViewSuccessKey,
  namedViewTree,
  quoteNamedViewName,
} from '../src/cad/named-views.ts';
import { en, rowByKey, views, zh } from './bare-dialog-selector-args.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|SketchUp|Trimble|Inventor|Navisworks|YACR)\b/i;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket|invoke)\b|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const FEATURE_KEY = /\b(?:named_views|new_view)\.[a-z0-9_.]+|\bfield\.loading\b/g;

function cssRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(clean)) !== null) {
    const selectors = match[1]
      .split(',')
      .map(part => part.replace(/\s+/g, ' ').trim())
      .filter(Boolean);
    rules.push({ selectors, body: match[2] });
  }
  return rules;
}

function bodyFor(rules, selector) {
  const bodies = rules
    .filter(rule => rule.selectors.includes(selector))
    .map(rule => rule.body);
  assert.ok(bodies.length > 0, `${selector} has a CSS rule`);
  return bodies.join('\n');
}

function keysIn(source) {
  // `named_views.prop.${key}` is a template prefix, not a catalog key.
  return [...new Set(source.match(FEATURE_KEY) ?? [])].filter(key => !key.endsWith('.'));
}

function occurrences(source, pattern) {
  return (source.match(pattern) ?? []).length;
}

test('the client only addresses the real quoted VIEW SAVE/RESTORE/DELETE commands', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const model = await readModule('cad/named-views.ts');
  const hook = await readModule('cad/use-named-view-actions.ts');
  const commandModel = await readModule('cad/dialog-command.ts');

  assert.equal(namedViewNameErrorKey(''), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('   '), 'named_views.error.name_required');
  assert.equal(namedViewNameErrorKey('a\nb'), 'named_views.error.name_invalid');
  assert.equal(namedViewNameErrorKey('Plan "A"'), 'named_views.error.name_quote');
  assert.equal(namedViewNameErrorKey('WINDOW frame'), null);
  assert.equal(quoteNamedViewName(' Plan A '), '"Plan A"');
  assert.equal(quoteNamedViewName('Plan "A"'), null);
  assert.equal(namedViewSaveCommand(' Plan A '), 'VIEW SAVE "Plan A"');
  assert.equal(namedViewRestoreCommand('Level 1'), 'VIEW RESTORE "Level 1"');
  assert.equal(namedViewDeleteCommand('Plan A'), 'VIEW DELETE "Plan A"');
  assert.equal(namedViewActionCommand('restore', 'Plan A'), 'VIEW RESTORE "Plan A"');
  assert.equal(namedViewActionCommand('delete', 'Plan A'), 'VIEW DELETE "Plan A"');
  assert.equal(namedViewActionCommand('save', 'Plan A'), 'VIEW SAVE "Plan A"');
  assert.equal(namedViewActionCommand('save', ''), null);
  assert.equal(namedViewActionCommand('restore', 'Plan "A"'), null);
  assert.equal(namedViewSuccessKey('restore'), 'named_views.notice.restored');
  assert.equal(namedViewSuccessKey('delete'), 'named_views.notice.deleted');
  assert.equal(namedViewSuccessKey('save'), 'named_views.notice.saved');

  // Save/restore/delete are the only action kinds; no fabricated rename path.
  assert.ok(model.includes("export type NamedViewActionKind = 'restore' | 'delete' | 'save';"));
  for (const source of [dialog, model, hook, commandModel]) {
    assert.equal(/rename/i.test(source), false, 'no fabricated rename command');
  }
  assert.ok(commandModel.includes('VIEW SAVE ${quoted}'));
  assert.ok(commandModel.includes('VIEW RESTORE ${quoted}'));
  assert.ok(commandModel.includes('VIEW DELETE ${quoted}'));
  assert.equal(commandModel.includes('VIEW RENAME'), false);

  // Every real action funnels through the one command channel.
  assert.ok(dialog.includes("controller.submit('restore', view.name)"));
  assert.ok(dialog.includes("controller.submit('delete', target)"));
  assert.ok(dialog.includes("controller.submit('save', name)"));
  assert.ok(hook.includes('namedViewActionCommand(action, name)'));
  assert.equal(occurrences(hook, /shell\.submitCommand\(command\)/g), 1);
});

test('empty, current, no-document, loading and error states stay explicit', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');

  // Real status projection and space-aware Current line.
  assert.ok(dialog.includes('viewsOf(shell.status)'));
  assert.ok(dialog.includes('activeSpaceOf(shell.status)'));
  assert.ok(dialog.includes('t(namedViewCurrentValueKey(activeSpace))'));
  assert.equal(namedViewCurrentValueKey({ kind: 'model' }), 'named_views.current_view.model');
  assert.equal(namedViewCurrentValueKey({ kind: 'paper', id: 2 }), 'named_views.current_view.paper');

  // Tree groups + honest empty tree / pending preset group.
  const tree = namedViewTree(views);
  assert.deepEqual(tree.groups.map(group => group.id), ['model', 'layout', 'block', 'preset']);
  assert.deepEqual(tree.groups[0].views.map(view => view.name), ['Plan', 'Iso']);
  assert.deepEqual(tree.groups[1].views.map(view => view.name), ['Sheet A']);
  assert.deepEqual(tree.groups[2].views.map(view => view.name), ['Block View']);
  assert.equal(tree.groups[3].pending, true);
  const empty = namedViewTree([]);
  assert.deepEqual(empty.groups.map(group => group.id), ['model', 'layout', 'preset']);
  assert.equal(empty.groups.every(group => group.views.length === 0), true);
  assert.ok(dialog.includes("t('named_views.tree.empty')"));
  assert.ok(dialog.includes("t('named_views.tree.preset_pending')"));
  assert.ok(dialog.includes('aria-selected={selection.kind === \'current\'}'));
  assert.ok(dialog.includes('aria-selected={namedViewSelectionIs(selection, view.name)}'));
  assert.ok(dialog.includes("onClick={() => selectRow({ kind: 'view', name: view.name })}"));
  assert.ok(dialog.includes("onClick={() => selectRow({ kind: 'current' })}"));
  assert.ok(dialog.includes("setSelection({ kind: 'current' })"));
  assert.ok(dialog.includes('setConfirmDelete(null);'));

  // A loading host is not reported as "no drawing"; both messages are real keys.
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.equal(occurrences(dialog, /const hasDocument = Boolean\(shell\.status\?\.documentLabel\) && !loading;/g), 2);
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'named_views.no_document')"));
  assert.ok(zh['field.loading'].trim().length > 0);
  assert.ok(en['field.loading'].trim().length > 0);
  assert.equal(
    namedViewActionDisabledReason('newView', {
      selection: NAMED_VIEW_CURRENT, hasDocument: false, busy: false, loading: true,
    }),
    'field.loading',
  );
  assert.equal(
    namedViewActionDisabledReason('newView', {
      selection: NAMED_VIEW_CURRENT, hasDocument: false, busy: false,
    }),
    'named_views.no_document',
  );
  assert.equal(
    namedViewActionDisabledReason('newView', {
      selection: NAMED_VIEW_CURRENT, hasDocument: false, busy: true, loading: true,
    }),
    'named_views.pending.busy',
  );

  // Real command states and their enablement.
  const saved = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: false,
  });
  assert.equal(saved.setCurrent, true);
  assert.equal(saved.newView, true);
  assert.equal(saved.delete, true);
  assert.equal(saved.updateLayers, false);
  assert.equal(saved.editBoundaries, false);
  assert.equal(saved.apply, false);
  assert.equal(saved.help, false);
  const current = namedViewActions({ selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false });
  assert.equal(current.setCurrent, false);
  assert.equal(current.delete, false);
  assert.equal(current.newView, true);
  const noDocument = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: false, busy: false,
  });
  assert.equal(noDocument.setCurrent, false);
  assert.equal(noDocument.newView, false);
  assert.equal(noDocument.delete, false);
  const busy = namedViewActions({
    selection: { kind: 'view', name: 'Iso' }, hasDocument: true, busy: true,
  });
  assert.equal(busy.setCurrent, false);
  assert.equal(busy.newView, false);
  assert.equal(busy.delete, false);

  // Disabled reasons are explicit for every blocked state.
  const view = { kind: 'view', name: 'Iso' };
  assert.equal(namedViewActionDisabledReason('setCurrent', { selection: view, hasDocument: true, busy: false }), null);
  assert.equal(namedViewActionDisabledReason('delete', { selection: view, hasDocument: true, busy: false }), null);
  assert.equal(namedViewActionDisabledReason('newView', { selection: view, hasDocument: true, busy: false }), null);
  assert.equal(
    namedViewActionDisabledReason('setCurrent', { selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false }),
    'named_views.pending.current_row',
  );
  assert.equal(
    namedViewActionDisabledReason('delete', { selection: NAMED_VIEW_CURRENT, hasDocument: true, busy: false }),
    'named_views.pending.select_view',
  );
  assert.equal(
    namedViewActionDisabledReason('delete', { selection: view, hasDocument: true, busy: true }),
    'named_views.pending.busy',
  );
  assert.equal(
    namedViewActionDisabledReason('setCurrent', {
      selection: { kind: 'view', name: 'Plan "A"' }, hasDocument: true, busy: false,
    }),
    'named_views.error.name_quote',
  );
  for (const [action, key] of [
    ['updateLayers', 'named_views.pending.update_layers'],
    ['editBoundaries', 'named_views.pending.edit_boundaries'],
    ['apply', 'named_views.pending.apply'],
    ['help', 'named_views.pending.help'],
  ]) {
    assert.equal(
      namedViewActionDisabledReason(action, { selection: view, hasDocument: true, busy: false }),
      key,
      action,
    );
    assert.equal(
      namedViewActionDisabledReason(action, { selection: view, hasDocument: true, busy: true }),
      key,
      `${action} stays pending while busy`,
    );
  }

  // Property rows project selected data and never invent unprojected camera values.
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('name'), { kind: 'view', name: 'Iso' }, views[1], { kind: 'model' }),
    { kind: 'text', text: 'Iso' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('name'), NAMED_VIEW_CURRENT, null, { kind: 'paper', id: 1 }),
    { kind: 'key', key: 'named_views.tree.current' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('space'), NAMED_VIEW_CURRENT, null, { kind: 'paper', id: 1 }),
    { kind: 'key', key: 'named_views.space.paper' },
  );
  assert.deepEqual(
    namedViewPropertyValue(rowByKey('camera_x'), { kind: 'view', name: 'Iso' }, views[1], { kind: 'model' }),
    { kind: 'pending', reason: 'not_projected' },
  );
  assert.equal(namedViewPendingKey('not_stored'), 'named_views.pending.not_stored');
  assert.equal(namedViewPendingKey('not_projected'), 'named_views.pending.not_projected');
  assert.equal(namedViewPendingKey('not_applicable'), 'named_views.pending.not_applicable');

  // Error/notice and delete confirmation surfaces are real alert/status regions.
  assert.ok(dialog.includes("t('named_views.error.failed', { reason: failure.detail })"));
  assert.ok(dialog.includes("t('named_views.delete_confirm', { name: confirmDelete })"));
  assert.ok(dialog.includes('className="named-views__notice" role="status"'));
  assert.ok(dialog.includes('className="named-views__error" role="alert"'));
  assert.ok(dialog.includes('<div className="named-views__confirm" role="alert">'));

  // The nested New dialog also states loading/no-document visibly.
  const newDialog = dialog.slice(dialog.indexOf('export function NewViewDialog'));
  assert.ok(newDialog.includes("t(loading ? 'field.loading' : 'named_views.no_document')"));
  assert.ok(newDialog.includes('const okDisabledReason = !hasDocument'));
});

test('long view names ellipsize with a title and wrap in detail/confirm/notice rows', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const css = await readModule('components/named-views.css');
  const rules = cssRules(css);

  // Tree row: the visible label is ellipsized and carries the full name as title.
  assert.ok(dialog.includes('data-view-name={view.name}'));
  assert.ok(dialog.includes('<span className="named-views__node-label" title={view.name}>{view.name}</span>'));
  const label = bodyFor(rules, '.named-views__node-label');
  assert.match(label, /overflow:\s*hidden/);
  assert.match(label, /text-overflow:\s*ellipsis/);
  assert.match(label, /white-space:\s*nowrap/);
  assert.match(label, /min-width:\s*0/);
  const node = bodyFor(rules, '.named-views__node');
  assert.match(node, /min-height:\s*24px/);

  // Detail table, confirmation and notice/error text can wrap any unbroken name.
  const table = bodyFor(rules, '.named-views__table');
  assert.match(table, /table-layout:\s*fixed/);
  assert.match(table, /width:\s*100%/);
  for (const selector of [
    '.named-views__table tbody th',
    '.named-views__table tbody td',
    '.named-views__confirm span',
    '.named-views__notice',
    '.named-views__error',
  ]) {
    assert.match(bodyFor(rules, selector), /overflow-wrap:\s*anywhere/, selector);
  }
  const confirm = bodyFor(rules, '.named-views__confirm');
  assert.match(confirm, /flex-wrap:\s*wrap/);
});

test('every button exposes its disabled reason and busy/aria state', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const main = dialog.slice(0, dialog.indexOf('export interface NewViewDialogProps'));
  const newDialog = dialog.slice(dialog.indexOf('export function NewViewDialog'));

  assert.ok(main.includes('const actionInput = { selection, hasDocument, busy, loading };'));
  assert.ok(main.includes("title={actionReason('setCurrent')}"));
  assert.ok(main.includes("title={actionReason('newView')}"));
  assert.ok(main.includes("title={actionReason('delete')}"));
  assert.ok(main.includes('disabled={!actions.setCurrent}'));
  assert.ok(main.includes('disabled={!actions.newView}'));
  assert.ok(main.includes('disabled={!actions.delete}'));
  assert.ok(main.includes("title={t('named_views.pending.update_layers')}"));
  assert.ok(main.includes("title={t('named_views.pending.edit_boundaries')}"));
  assert.ok(main.includes("title={t('named_views.pending.apply')}"));
  assert.ok(main.includes("title={t('named_views.pending.help')}"));
  for (const id of [
    'named-views-update-layers-pending',
    'named-views-edit-boundaries-pending',
    'named-views-apply-pending',
    'named-views-help-pending',
  ]) {
    assert.ok(main.includes(`aria-describedby="${id}"`), id);
    assert.ok(main.includes(`id="${id}"`), id);
  }

  // Every closable/confirm/footer control blocks on busy with the busy reason.
  assert.ok(main.includes("title={busy ? t('named_views.pending.busy') : t('dialog.options.close')}"));
  assert.ok(main.includes("disabled={busy}"));
  assert.ok(occurrences(main, /disabled=\{busy\}/g) >= 5, 'close, confirm pair and footer OK/Cancel');
  assert.ok(occurrences(main, /title=\{busy \? t\('named_views\.pending\.busy'\) : undefined\}/g) >= 4);
  assert.ok(main.includes('aria-busy={busy || undefined}'));
  assert.ok(main.includes('aria-labelledby="named-views-title"'));
  assert.ok(main.includes('id="named-views-title"'));

  // New dialog: the name field is the only enabled control, and OK explains why
  // it is disabled (loading/no document/busy/invalid name).
  assert.ok(newDialog.includes("title={busy ? t('named_views.pending.busy') : t('dialog.options.cancel')}"));
  assert.ok(newDialog.includes("disabled={busy || !hasDocument || nameErrorKey !== null}"));
  assert.ok(newDialog.includes('title={okDisabledReason}'));
  assert.ok(newDialog.includes("okDisabledReason = !hasDocument"));
  assert.ok(newDialog.includes("? t(loading ? 'field.loading' : 'named_views.no_document')"));
  assert.ok(newDialog.includes("? t('named_views.pending.busy')"));
  assert.ok(newDialog.includes('nameErrorKey === null ? undefined : t(nameErrorKey)'));
  assert.ok(newDialog.includes('aria-busy={busy || undefined}'));
  assert.ok(newDialog.includes('aria-labelledby="new-view-title"'));
  assert.ok(newDialog.includes('id="new-view-title"'));
  assert.ok(newDialog.includes('id="new-view-name-error"'));
  assert.ok(newDialog.includes('id="new-view-name-note"'));
  assert.ok(newDialog.includes("'new-view-name-note new-view-name-error'"));
  assert.ok(newDialog.includes('aria-invalid='));
  assert.ok(occurrences(newDialog, /disabled=\{busy\}/g) >= 2, 'close and Cancel block while busy');
  assert.ok(newDialog.includes("title={t('named_views.pending.help')}"));
});

test('keyboard, focus, Escape, backdrop and busy-close follow the modal convention', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');

  // Two modal traps (manager + nested New) with the same focusable set.
  assert.equal(occurrences(dialog, /window\.addEventListener\('keydown', onKeyDown, true\)/g), 2);
  assert.equal(occurrences(dialog, /if \(event\.isComposing \|\| event\.keyCode === 229\) return;/g), 2);
  assert.equal(occurrences(dialog, /if \(event\.key === 'Tab'\) trapTabKey\(event, dialogRef\.current\);/g), 2);
  assert.ok(dialog.includes("const FOCUSABLE = ["));
  assert.ok(dialog.includes('getClientRects().length > 0'));
  assert.ok(dialog.includes('event.shiftKey'));
  assert.ok(dialog.includes('preventScroll: true'));

  // Escape is owned, stops the shell, and blocks close while busy without
  // leaking the key (the dialog still calls preventDefault/stopPropagation first).
  assert.equal(
    occurrences(
      dialog,
      /event\.preventDefault\(\);\s*event\.stopPropagation\(\);\s*if \(busy\) return;\s*onClose\(\);/g,
    ),
    2,
    'both dialogs claim Escape, then refuse to close while busy',
  );
  assert.ok(dialog.includes('if (event.defaultPrevented) return;'));
  assert.ok(dialog.includes('if (newOpen) return;'));
  assert.equal(occurrences(dialog, /function requestClose\(\): void \{\s*if \(busy\) return;\s*onClose\(\);\s*\}/g), 2);
  assert.equal(
    occurrences(dialog, /if \(event\.target === event\.currentTarget\) requestClose\(\)/g),
    2,
  );

  // The nested dialog owns focus while open; the parent is hidden from AT.
  assert.ok(dialog.includes('aria-hidden={newOpen || undefined}'));
  assert.ok(dialog.includes('{newOpen ? <NewViewDialog controller={controller} onClose={() => setNewOpen(false)} /> : null}'));
  assert.equal(occurrences(dialog, /currentRowRef\.current\?\.focus\?\.\(\{ preventScroll: true \}\)/g), 1);
  assert.equal(occurrences(dialog, /nameRef\.current\?\.focus\?\.\(\{ preventScroll: true \}\)/g), 1);
  assert.equal(occurrences(dialog, /const previous = document\.activeElement;/g), 2);
  assert.equal(occurrences(dialog, /return \(\) => restoreFocus\(restore\);/g), 2);
  assert.ok(dialog.includes('document.contains(target)'));
  assert.ok(dialog.includes('target.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('newViewTabStep(current, event.key)'));

  // One shared controller so a save success shows the manager's saved notice.
  assert.equal(occurrences(dialog, /useNamedViewActionController\(\)/g), 1);
  assert.ok(dialog.includes("controller.clearOutcome();\n                      setNewOpen(true);"));
  assert.ok(dialog.includes("t(namedViewSuccessKey(outcome.action), { name: outcome.targetName })"));
});

test('copy stays neutral and no new catalog key is introduced', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const model = await readModule('cad/named-views.ts');
  const hook = await readModule('cad/use-named-view-actions.ts');
  const commandModel = await readModule('cad/dialog-command.ts');
  const css = await readModule('components/named-views.css');

  const sources = [
    ['NamedViewsDialog.tsx', dialog],
    ['named-views.ts', model],
    ['use-named-view-actions.ts', hook],
    ['dialog-command.ts', commandModel],
    ['named-views.css', css],
  ];
  for (const [label, source] of sources) {
    assert.equal(CJK.test(source), false, `${label}: no hardcoded CJK`);
    assert.equal(PRODUCT.test(source), false, `${label}: no reference product name`);
  }
  for (const [key, value] of Object.entries(en)) {
    if (!key.startsWith('named_views.') && !key.startsWith('new_view.')) continue;
    assert.equal(PRODUCT.test(value), false, `${key}: neutral copy`);
    assert.equal(CJK.test(value), false, `${key}: English copy`);
  }

  // Every catalog key this feature names already exists in both catalogs. The
  // loading state reuses the existing generic `field.loading` key, not a new
  // named-views key.
  const used = new Set();
  for (const source of [dialog, model, hook, commandModel]) {
    for (const key of keysIn(source)) used.add(key);
  }
  assert.ok(used.has('field.loading'));
  assert.ok(used.has('named_views.no_document'));
  assert.ok(used.has('named_views.notice.saved'));
  for (const key of used) {
    assert.equal(typeof zh[key], 'string', `zh-CN has ${key}`);
    assert.equal(typeof en[key], 'string', `en has ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
  }
  assert.equal('named_views.loading' in zh, false);
  assert.equal('new_view.loading' in zh, false);
});

test('the dialog adds no direct host I/O, status write or second command funnel', async () => {
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  const model = await readModule('cad/named-views.ts');
  const hook = await readModule('cad/use-named-view-actions.ts');
  const commandModel = await readModule('cad/dialog-command.ts');

  for (const [label, source] of [
    ['NamedViewsDialog.tsx', dialog],
    ['named-views.ts', model],
    ['use-named-view-actions.ts', hook],
    ['dialog-command.ts', commandModel],
  ]) {
    assert.equal(DIRECT_IO.test(source), false, `${label}: no direct I/O`);
  }
  assert.equal(dialog.includes('shell.status ='), false);
  assert.equal(dialog.includes('shell.status?.'), true, 'only reads host status');
  assert.equal(model.includes('submitCommand'), false);
  assert.equal(commandModel.includes('submitCommand'), false);
  assert.equal(hook.includes('shell.submitCommand(command)'), true);
  assert.equal(occurrences(hook, /submitCommand\(/g), 1);
  assert.ok(hook.includes('namedViewActionTransition'));
  assert.ok(hook.includes('baselineRef.current'));
  assert.equal(hook.includes('localStorage'), false);
  assert.equal(model.includes('Date.now'), false);
  assert.equal(dialog.includes('Date.now'), false);
});

test('CSS is feature-scoped, touch targets are >=22px and narrow layouts do not overflow', async () => {
  const css = await readModule('components/named-views.css');
  const rules = cssRules(css);
  assert.ok(rules.length >= 30);

  // Every selector belongs to this feature; no global element or token leaks.
  for (const rule of rules) {
    for (const selector of rule.selectors) {
      assert.ok(selector.startsWith('.named-views'), `scoped selector: ${selector}`);
      assert.equal(/^(?::root|html|body|button|input|select|textarea)\b/.test(selector), false, selector);
    }
  }
  const dialog = await readModule('components/NamedViewsDialog.tsx');
  assert.ok(dialog.includes("import './named-views.css'"));

  // Manager and nested shell sizes stay inside the viewport.
  const manager = bodyFor(rules, '.named-views');
  assert.match(manager, /width:\s*min\(587px, calc\(100vw - 32px\)\)/);
  assert.match(manager, /max-height:\s*min\(388px, calc\(100vh - 32px\)\)/);
  assert.match(manager, /max-height:\s*min\(388px, calc\(100dvh - 32px\)\)/);
  assert.match(manager, /overflow:\s*hidden/);
  const nested = bodyFor(rules, '.named-views__new');
  assert.match(nested, /width:\s*min\(480px, calc\(100vw - 32px\)\)/);
  assert.match(nested, /max-height:\s*calc\(100dvh - 32px\)/);
  const backdrop = bodyFor(rules, '.named-views__backdrop');
  assert.match(backdrop, /position:\s*fixed/);
  assert.match(backdrop, /inset:\s*0/);

  // Touch targets: icon buttons, action/confirm/footer buttons, rows, tabs,
  // radios, checks and fields all reach 22px (rows/fields are 24px).
  const touch = [
    ['.named-views__head .ui-icon-button', /min-width:\s*22px/, /min-height:\s*22px/],
    ['.named-views__new .ui-icon-button.ui-button--xs', /min-width:\s*22px/, /min-height:\s*22px/],
    ['.named-views__actions .ui-button', /min-height:\s*22px/],
    ['.named-views__confirm .ui-button', /min-height:\s*22px/],
    ['.named-views__footer .ui-button', /min-height:\s*22px/],
    ['.named-views__node', /min-height:\s*24px/],
    ['.named-views__tab', /min-height:\s*22px/],
    ['.named-views__radio', /min-height:\s*22px/],
    ['.named-views__check', /min-height:\s*22px/],
    ['.named-views__new-field input', /min-height:\s*24px/],
    ['.named-views__new-field select', /min-height:\s*24px/],
    ['.named-views__background-row select', /min-height:\s*24px/],
  ];
  for (const [selector, ...patterns] of touch) {
    const body = bodyFor(rules, selector);
    for (const pattern of patterns) assert.match(body, pattern, selector);
  }

  // Narrow window: one-column stack, scrollable body and wrapping cells/tabs.
  const narrowStart = css.indexOf('@media (max-width: 700px)');
  assert.ok(narrowStart >= 0);
  const narrow = css.slice(narrowStart);
  assert.match(narrow, /\.named-views\s*\{[\s\S]*?max-height:\s*calc\(100dvh - 32px\);/);
  assert.match(narrow, /\.named-views__body\s*\{\s*overflow-y:\s*auto;\s*\}/);
  assert.match(narrow, /\.named-views__top\s*\{\s*grid-template-columns:\s*minmax\(0, 1fr\);/);
  assert.match(narrow, /\.named-views__new-field\s*\{\s*grid-template-columns:\s*minmax\(0, 1fr\);/);
  assert.match(bodyFor(rules, '.named-views__tabs'), /overflow-x:\s*auto/);
  assert.match(bodyFor(rules, '.named-views__footer'), /flex-wrap:\s*wrap/);
  assert.match(bodyFor(rules, '.named-views__props'), /overflow-y:\s*auto/);
  assert.match(bodyFor(rules, '.named-views__tree'), /overflow-y:\s*auto/);
});
