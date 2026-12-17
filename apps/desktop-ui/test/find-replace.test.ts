// Find and Replace Text dialog contract: the host FIND line builder, the bare
// FIND local selector / Annotate Text ribbon entry, and the modal source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  DEFAULT_FIND_REPLACE_DRAFT,
  findCommand,
  findReplaceErrorKey,
  isFindReplaceDialogCommand,
  replaceAllCommand,
} from '../src/search/find-replace.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ANNOTATE_TEXT_PANEL } from '../src/ribbon/panel-items.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  chromeSurfaceSnapshot,
  closeFindReplace,
  openFindReplace,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the FIND line builder mirrors the host needle/replacement grammar', () => {
  assert.deepEqual({ ...DEFAULT_FIND_REPLACE_DRAFT }, { needle: '', replacement: '' });
  assert.equal(findCommand(''), null);
  assert.equal(findCommand('   '), null);
  assert.equal(findReplaceErrorKey(''), 'find_replace.needle_required');
  assert.equal(findCommand(' alpha '), 'FIND alpha');
  assert.equal(findCommand('hello world'), 'FIND hello world');
  assert.equal(replaceAllCommand('alpha', 'beta'), 'FIND alpha => beta');
  assert.equal(replaceAllCommand(' alpha ', ' beta '), 'FIND alpha => beta');
  // Empty replacement is the documented explicit delete (the arrow stays).
  assert.equal(replaceAllCommand('alpha', ''), 'FIND alpha =>');
  assert.equal(replaceAllCommand('alpha', '  x => y  '), 'FIND alpha => x => y');
  // Needle cannot carry the separator; control characters are refused.
  assert.equal(findReplaceErrorKey('a => b'), 'find_replace.needle_arrow');
  assert.equal(replaceAllCommand('a => b', 'c'), null);
  assert.equal(findReplaceErrorKey('a\nb'), 'find_replace.control_char');
  assert.equal(replaceAllCommand('a', 'b\tc'), null);
  assert.equal(findCommand('alpha'), 'FIND alpha');
});

test('bare FIND opens the dialog locally while FIND <arg> stays a router line', () => {
  assert.equal(isFindReplaceDialogCommand('FIND'), true);
  assert.equal(isFindReplaceDialogCommand(' find '), true);
  assert.equal(isFindReplaceDialogCommand('FIND alpha'), false);
  assert.equal(isFindReplaceDialogCommand('FINDER'), false);
  assert.deepEqual(localSelectorFor('FIND', 'desktop'), { kind: 'findReplace' });
  assert.deepEqual(localSelectorFor('find', 'mobile'), { kind: 'findReplace' });
  assert.equal(localSelectorFor('FIND alpha', 'desktop'), null);
  assert.equal(localSelectorFor('FIND alpha => beta', 'mobile'), null);
});

test('the dialog stacks Find/Replace All over the host FIND command', async () => {
  const dialog = await readModule('components/FindReplaceDialog.tsx');
  assert.ok(dialog.includes('createPortal'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes('id="find-replace-needle"'));
  assert.ok(dialog.includes('id="find-replace-replacement"'));
  assert.ok(dialog.includes('findCommand(draft.needle)'));
  assert.ok(dialog.includes('replaceAllCommand(draft.needle, draft.replacement)'));
  assert.ok(dialog.includes('shell.canCommand(line)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("submit('find')"));
  assert.ok(dialog.includes("submit('replace')"));
  assert.ok(dialog.includes('find-replace__preview'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');

  const annotate = ANNOTATE_TEXT_PANEL.items.find(item => item.id === 'FIND');
  assert.ok(annotate, 'Annotate > Text carries the Find entry');
  assert.equal(annotate.action, SHELL_ACTIONS.findReplace);
  assert.equal(annotate.command, undefined, 'the dialog entry is chrome-local, not a bare router token');
  assert.equal(annotate.labelKey, 'draw.kind.find');
  assert.equal(annotate.icon, 'search');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly findReplace: boolean'));
  assert.ok(surfaces.includes('export function openFindReplace()'));
  assert.ok(surfaces.includes('export function closeFindReplace()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes("import { FindReplaceDialog } from './FindReplaceDialog.tsx'"));
  assert.ok(chrome.includes('<FindReplaceDialog onClose={closeFindReplace} />'));
  const panelActions = await readModule('chrome/panel-actions.ts');
  assert.ok(panelActions.includes('findReplace: openFindReplace'));
});

test('the surfaces store opens and closes the Find dialog idempotently', () => {
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
  closeFindReplace();
  openFindReplace();
  assert.equal(chromeSurfaceSnapshot().findReplace, true);
  // Opening another float resets it (one chrome surface at a time).
  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
  closeFindReplace();
  assert.equal(chromeSurfaceSnapshot().findReplace, false);
});

test('all Find dialog copy is in both catalogs and the CSS uses shared tokens', async () => {
  const keys = [
    'find_replace.hint', 'find_replace.needle', 'find_replace.replacement',
    'find_replace.needle_placeholder', 'find_replace.replacement_placeholder',
    'find_replace.find_action', 'find_replace.replace_action', 'find_replace.preview',
    'find_replace.preview_empty', 'find_replace.preview_find', 'find_replace.preview_replace',
    'find_replace.needle_required', 'find_replace.needle_arrow',
    'find_replace.control_char', 'find_replace.submit_failed',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), key);
  }
  const css = `${await readCss()}\n${await readModule('components/find-replace.css')}`;
  assert.match(css, /\.find-replace\s*\{[^}]*background:\s*var\(--chrome-2\)/);
  assert.match(css, /\.find-replace__control\s*\{[^}]*background:\s*var\(--field\)/);
  assert.match(css, /\.find-replace__error\s*\{[^}]*color:\s*var\(--danger\)/);
});
