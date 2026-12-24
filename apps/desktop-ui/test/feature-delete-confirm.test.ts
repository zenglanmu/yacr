// The FeatureManager feature delete confirmation contract.
//
// The row shortcut menu and the floating context toolbar open a real modal
// before `FEATUREDELETE <order>` is sent. The pure target helper is exercised
// directly; the tree, dialog, stylesheet and catalogs are pinned by reading
// the shipped source. No DOM, React or host is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { featureDeleteTarget } from '../src/domains/mechanical/feature-delete-confirm.ts';

const TREE = 'domains/mechanical/MechanicalTree.tsx';
const DIALOG = 'domains/mechanical/FeatureDeleteConfirmDialog.tsx';
const HELPER = 'domains/mechanical/feature-delete-confirm.ts';
const CONFIRM_FOCUS = 'components/confirm-focus.ts';
const CSS = 'domains/mechanical/mechanical-delete-confirm.css';

function row(overrides = {}) {
  return {
    kind: 'feature',
    id: 7,
    token: 'extrude',
    status: 'applied',
    order: 2,
    inputs: 1,
    parameters: 2,
    value: 10,
    members: [],
    ...overrides,
  };
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

test('the delete target accepts only a usable feature order', () => {
  const applied = row({ order: 2 });
  assert.deepEqual(featureDeleteTarget(applied), {
    row: applied,
    order: 2,
    command: 'FEATUREDELETE 2',
  });
  assert.equal(featureDeleteTarget(row({ order: 0 })).command, 'FEATUREDELETE 0');
  assert.equal(featureDeleteTarget(row({ order: 7 })).order, 7);

  for (const order of [null, -1, 2.5, Number.NaN, Number.POSITIVE_INFINITY, 9007199254740992]) {
    assert.equal(
      featureDeleteTarget(row({ order })),
      null,
      `order ${String(order)} never opens a confirmation or fabricates a command`,
    );
  }
});

test('the confirmation dialog is a body portal with dialog semantics, focus and backdrop dismissal', async () => {
  const [dialog, focus] = await Promise.all([readModule(DIALOG), readModule(CONFIRM_FOCUS)]);
  const clean = stripComments(dialog);

  assert.ok(dialog.includes("import { createPortal } from 'react-dom';"));
  assert.match(clean, /createPortal\(\s*<div/);
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="feature-delete-heading"'));
  assert.ok(dialog.includes('aria-describedby="feature-delete-message"'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('data-feature-delete-dialog=""'));

  // Mount focuses the safe action, Tab stays in the card and unmount restores
  // the opener; Escape is handled by the shared confirmation hook.
  assert.ok(dialog.includes('useConfirmDialogFocus'));
  assert.ok(dialog.includes('const safeRef = useRef<HTMLButtonElement | null>(null);'));
  assert.ok(dialog.includes('useConfirmDialogFocus({ dialog: dialogRef, initial: safeRef }, onCancel);'));
  assert.ok(focus.includes("if (event.key === 'Escape')"));
  assert.ok(focus.includes('onCancel();'));
  assert.ok(focus.includes('target.focus({ preventScroll: true });'));
  assert.ok(focus.includes('document.contains(target)'));

  // A press that starts on the backdrop closes without dispatching.
  assert.ok(dialog.includes('className="sw-feature-delete__backdrop"'));
  assert.ok(dialog.includes('onPointerDown={event => {'));
  assert.ok(dialog.includes('if (event.target === event.currentTarget) onCancel();'));

  // The copy and actions reuse existing catalog keys; the feature name is the
  // operation label (or the raw token for an unknown operation).
  assert.ok(dialog.includes("const labelKey = featureOperationKey(row.token);"));
  assert.ok(dialog.includes('const name = labelKey === null ? row.token : t(labelKey);'));
  assert.ok(dialog.includes("t('feature.ops.delete')"));
  assert.ok(dialog.includes("t('mechanical.tree.delete_confirm', { name })"));
  assert.ok(dialog.includes("t('tool.cancel')"));
  assert.ok(dialog.includes("t('draw.kind.erase')"));
  assert.ok(dialog.includes('role="alert"'));

  // Busy disables both actions, reports aria-busy, and a repeated press cannot
  // reach the host from the modal itself.
  assert.ok(dialog.includes('aria-busy={busy}'));
  assert.equal((dialog.match(/disabled=\{busy\}/g) ?? []).length, 2);
  assert.doesNotMatch(clean, /invoke\(|'cad_[a-z_]+'|FEATUREDELETE/);
  assert.doesNotMatch(clean, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
  assert.doesNotMatch(clean, /onKeyDown|Escape/);
});

test('the tree opens the modal from the menu and toolbar and dispatches only on confirm', async () => {
  const [tree, helper] = await Promise.all([readModule(TREE), readModule(HELPER)]);
  const cleanHelper = stripComments(helper);

  assert.ok(tree.includes("import { FeatureDeleteConfirmDialog } from './FeatureDeleteConfirmDialog.tsx';"));
  assert.ok(tree.includes("import { featureDeleteTarget } from './feature-delete-confirm.ts';"));
  assert.ok(tree.includes("import type { FeatureDeleteTarget } from './feature-delete-confirm.ts';"));
  assert.ok(tree.includes("import { featureDeleteCommand } from './feature-ops.ts';"));
  assert.ok(tree.includes('const [pendingDelete, setPendingDelete] = useState<FeatureDeleteTarget | null>(null);'));
  assert.ok(tree.includes('const [deleteBusy, setDeleteBusy] = useState(false);'));
  assert.ok(tree.includes("const [deleteError, setDeleteError] = useState('');"));
  assert.ok(tree.includes('const deleteBusyRef = useRef(false);'));

  // The opener resolves a usable target before opening; an invalid order exits
  // before any modal state is set.
  const requestAt = tree.indexOf('const requestFeatureDelete');
  const requestEnd = tree.indexOf('const runFeatureMenu', requestAt);
  assert.ok(requestAt > 0 && requestEnd > requestAt);
  const request = tree.slice(requestAt, requestEnd);
  assert.ok(request.includes('const target = featureDeleteTarget(row);'));
  assert.ok(request.includes('if (target === null) return;'));
  assert.ok(request.includes('setPendingDelete(target);'));
  assert.ok(
    request.indexOf('if (target === null) return;') < request.indexOf('setPendingDelete(target);'),
    'an unusable order never opens the modal',
  );
  assert.doesNotMatch(request, /invoke\(|cad_command|featureDeleteCommand/);

  // Both the right-click menu and the context toolbar open the modal and
  // return before the direct command funnel.
  assert.ok(tree.includes('if (item.id === FEATURE_MENU_ITEMS.delete) {'));
  assert.ok(tree.includes('requestFeatureDelete(target.row);'));
  assert.ok(tree.includes('requestFeatureDelete(row);'));

  // Confirmation rebuilds the exact line with the existing builder and invokes
  // the one shared cad_command funnel behind a busy guard.
  const confirmAt = tree.indexOf('const confirmFeatureDelete');
  const cancelAt = tree.indexOf('const cancelFeatureDelete', confirmAt);
  assert.ok(confirmAt > 0 && cancelAt > confirmAt);
  const confirm = tree.slice(confirmAt, cancelAt);
  assert.ok(confirm.includes('if (deleteBusyRef.current) return;'));
  assert.ok(confirm.includes('const target = pendingDelete;'));
  assert.ok(confirm.includes('if (target === null) return;'));
  assert.ok(confirm.includes('const command = featureDeleteCommand(target.order);'));
  assert.ok(confirm.includes('if (command === null) {'));
  assert.ok(confirm.includes('setPendingDelete(null);'));
  assert.ok(confirm.includes("const answer = await invoke('cad_command', { command });"));
  assert.ok(confirm.includes('accepted !== true'));
  assert.ok(confirm.includes('throw new Error(command);'));
  assert.ok(confirm.includes('setNonce(current => current + 1);'));
  assert.ok(confirm.includes('setDeleteError(reason instanceof Error ? reason.message : String(reason));'));
  assert.ok(confirm.includes('finally {'));
  assert.ok(confirm.includes('deleteBusyRef.current = false;'));
  assert.ok(confirm.includes('setDeleteBusy(false);'));
  assert.ok(
    confirm.indexOf('deleteBusyRef.current = true;') < confirm.indexOf("await invoke('cad_command'"),
    'the busy guard closes before the dispatch settles',
  );
  assert.ok(
    confirm.indexOf('if (command === null) {') < confirm.indexOf("await invoke('cad_command'"),
    'a malformed target never dispatches',
  );

  // Cancel, Escape and backdrop all use this handler: it clears state without
  // touching the host, and it refuses to close while the command is in flight.
  const cancelEnd = tree.indexOf('const dispatchRollbackCommand', cancelAt);
  assert.ok(cancelEnd > cancelAt);
  const cancel = tree.slice(cancelAt, cancelEnd);
  assert.ok(cancel.includes('if (deleteBusyRef.current) return;'));
  assert.ok(cancel.includes('setPendingDelete(null);'));
  assert.ok(cancel.includes("setDeleteError('');"));
  assert.doesNotMatch(cancel, /invoke\(|cad_command|featureDeleteCommand|FEATUREDELETE/);

  // The tree renders the modal from its pending target and hides the toolbar
  // while it is open.
  assert.ok(tree.includes('<FeatureDeleteConfirmDialog'));
  assert.ok(tree.includes('row={pendingDelete.row}'));
  assert.ok(tree.includes('busy={deleteBusy}'));
  assert.ok(tree.includes('error={deleteError}'));
  assert.ok(tree.includes('onConfirm={() => { void confirmFeatureDelete(); }}'));
  assert.ok(tree.includes('onCancel={cancelFeatureDelete}'));
  assert.ok(tree.includes('hidden={menu !== null || barMenu !== null || pendingDelete !== null}'));

  // No new command, IPC, storage or literal delete line in the tree/helper.
  const commands = [...new Set([...tree.matchAll(/invoke\('([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(commands, ['cad_command', 'cad_select_entities'], 'no new IPC command');
  assert.equal(tree.includes('FEATUREDELETE'), false, 'no literal delete command in the tree');
  assert.doesNotMatch(cleanHelper, /invoke\(|cad_command|FEATUREDELETE/);
  assert.doesNotMatch(cleanHelper, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
  assert.doesNotMatch(tree, /localStorage|sessionStorage|indexedDB|fetch\(|@tauri-apps/);
});

test('the title, message, confirm and cancel keys exist in both catalogs', async () => {
  const [dialog, zh, en] = await Promise.all([
    readModule(DIALOG),
    readCatalog('zh-CN'),
    readCatalog('en'),
  ]);

  assert.equal(zh['mechanical.tree.delete_confirm'], '将删除特征“{name}”？此操作可以通过撤销恢复。');
  assert.equal(en['mechanical.tree.delete_confirm'], 'Delete feature “{name}”? You can undo this operation.');
  assert.equal(zh['feature.ops.delete'], '删除特征');
  assert.equal(en['feature.ops.delete'], 'Delete feature');
  assert.equal(zh['draw.kind.erase'], '删除');
  assert.equal(en['draw.kind.erase'], 'Erase');
  assert.equal(zh['tool.cancel'], '取消');
  assert.equal(en['tool.cancel'], 'Cancel');

  const keys = [...dialog.matchAll(/t\('([^']+)'/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(keys)].sort(),
    ['draw.kind.erase', 'feature.ops.delete', 'mechanical.tree.delete_confirm', 'tool.cancel'],
  );
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN is missing ${key}`);
    assert.equal(typeof en[key], 'string', `en is missing ${key}`);
    assert.equal(zh[key].includes('{name}'), key === 'mechanical.tree.delete_confirm');
    assert.equal(en[key].includes('{name}'), key === 'mechanical.tree.delete_confirm');
  }
});

test('the confirmation stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = stripped
    .split('}')
    .map(block => block.split('{')[0].trim())
    .filter(Boolean);

  assert.ok(selectors.length > 0, 'the stylesheet has rules');
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(stripped, /\.sw-feature-delete__backdrop\s*\{[^}]*position:\s*fixed;/);
  assert.match(stripped, /\.sw-feature-delete__backdrop\s*\{[^}]*inset:\s*0;/);
  assert.match(stripped, /\.sw-feature-delete__backdrop\s*\{[^}]*z-index:\s*\d+;/);
  assert.match(stripped, /\.sw-feature-delete\s*\{[^}]*background:\s*var\(--panel\);/);
  assert.match(stripped, /\.sw-feature-delete__title\s*\{/);
  assert.match(stripped, /\.sw-feature-delete__message\s*\{/);
  assert.match(stripped, /\.sw-feature-delete__error\s*\{[^}]*color:\s*var\(--danger\);/);
  assert.match(stripped, /\.sw-feature-delete__actions\s*\{/);
  assert.match(stripped, /\.sw-feature-delete__cancel,\s*:root\[data-domain="mechanical"\] \.sw-feature-delete__confirm\s*\{/);
  assert.match(stripped, /\.sw-feature-delete__cancel:disabled,\s*:root\[data-domain="mechanical"\] \.sw-feature-delete__confirm:disabled\s*\{/);
  assert.match(stripped, /\.sw-feature-delete__cancel:focus-visible,\s*:root\[data-domain="mechanical"\] \.sw-feature-delete__confirm:focus-visible\s*\{/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|dassault|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched confirmation files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['FeatureDeleteConfirmDialog.tsx', await readModule(DIALOG)],
    ['feature-delete-confirm.ts', await readModule(HELPER)],
    ['mechanical-delete-confirm.css', await readModule(CSS)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
