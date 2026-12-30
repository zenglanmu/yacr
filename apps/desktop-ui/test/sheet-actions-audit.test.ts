// Audit of the shared sheet panel's row actions and confirmation flow
// (`domains/drawing/SheetList.tsx`, `style.css` `drawing-sheet*` rules).
//
// The panel is pure view over the host's `cad_status.layouts[]`: every write
// goes through the existing `sheet-actions.ts` builders and the one
// `cad_command` funnel, refusals stay the host's (or the shared
// `drawing.sheets.name_invalid` sentence) and nothing is patched optimistically.
// The tests here are text/CSS scans (plus direct calls of the shared builders),
// matching the other sheet suites; `.tsx` is never imported.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAX_SHEET_NAME_LENGTH,
  copySheetCommand,
  deleteSheetCommand,
  renameSheetCommand,
  safeSheetName,
} from '../src/domains/drawing/sheet-actions.ts';
import { readCatalog, readModule } from './helpers.ts';

const SHEETS = 'domains/drawing/SheetList.tsx';
const ACTIONS = 'drawing-sheets__action';
const SCOPE_MECHANICAL = ':root[data-domain="mechanical"] ';
const SCOPE_BIM = ':root[data-domain="bim"] ';
const SCOPES = [
  ['mechanical', SCOPE_MECHANICAL],
  ['bim', SCOPE_BIM],
];

function stripJsComments(source) {
  return source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function splitSelectors(selectorList) {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < selectorList.length; index += 1) {
    const char = selectorList[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") quote = char;
    else if (char === '(' || char === '[') depth += 1;
    else if (char === ')' || char === ']') depth -= 1;
    else if (char === ',' && depth === 0) {
      out.push(selectorList.slice(start, index).trim());
      start = index + 1;
    }
  }
  out.push(selectorList.slice(start).trim());
  return out.filter(selector => selector !== '');
}

/** Parsed declarations of every top-level rule whose selector list includes `selector`. */
function declarationsFor(css, selector) {
  const text = stripCssComments(css);
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  let head = '';
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (char === '{') {
      if (depth === 0) head = text.slice(start, index).trim();
      depth += 1;
    } else if (char === '}') {
      depth -= 1;
      if (depth === 0) {
        if (head !== '' && !head.startsWith('@') && splitSelectors(head).includes(selector)) {
          const body = text.slice(text.indexOf('{', start) + 1, index);
          const declarations = {};
          for (const part of body.split(';')) {
            const colon = part.indexOf(':');
            if (colon < 0) continue;
            declarations[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
          }
          out.push(declarations);
        }
        start = index + 1;
        head = '';
      }
    }
  }
  return out;
}

function singleRule(css, selector) {
  const rules = declarationsFor(css, selector);
  assert.equal(rules.length, 1, `expected exactly one rule for ${selector}, found ${rules.length}`);
  return rules[0];
}

/** Every individual selector of the stylesheet's top-level style rules. */
function topLevelSelectors(css) {
  const text = stripCssComments(css);
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < text.length; index += 1) {
    const char = text[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      continue;
    }
    if (char === '{') {
      if (depth === 0) {
        const head = text.slice(start, index).trim();
        if (head !== '' && !head.startsWith('@')) {
          for (const selector of splitSelectors(head)) out.push(selector);
        }
      }
      depth += 1;
    } else if (char === '}') {
      depth -= 1;
      if (depth === 0) start = index + 1;
    }
  }
  return out;
}

const px = value => Number.parseFloat(value ?? '0');

async function panelSource() {
  return readModule(SHEETS);
}

test('every row action button is a real button with a readable title and aria-label', async () => {
  const source = await panelSource();
  // 3 row triggers (rename/copy/delete) + 2 editors + 1 delete confirm, each
  // with check/cross: 3 + 2*2 + 2 = 9 buttons share the row-action class.
  assert.equal(
    (source.match(/<button\s+type="button"\s+className="drawing-sheets__action"/g) ?? []).length,
    9,
    'every row action is a real type=button element',
  );
  const chunks = source.split(`className="${ACTIONS}"`).slice(1);
  assert.equal(chunks.length, 9, 'three row triggers plus check/cross for each mode');
  for (const chunk of chunks) {
    const head = chunk.slice(0, chunk.indexOf('>'));
    assert.ok(head.includes('title='), 'row action carries a tooltip title');
    assert.ok(head.includes('aria-label='), 'icon-only row action carries an aria-label');
  }

  // Row triggers.
  for (const key of ['rename', 'copy', 'delete']) {
    assert.ok(
      source.includes(`title={t('drawing.sheets.${key}')}`),
      `${key} trigger has its title`,
    );
    assert.ok(
      source.includes(`aria-label={t('drawing.sheets.${key}')}`),
      `${key} trigger has its aria-label`,
    );
  }
  // Editor confirm buttons reuse the mode label; every cancel is `tool.cancel`.
  assert.ok(source.includes("aria-label={t('drawing.sheets.copy_name')}"), 'copy input is labelled');
  assert.equal(source.split("t('tool.cancel')").length - 1, 6, 'three title/aria-label cancel pairs');
  // The delete confirmation names the sheet it will delete (same catalog key,
  // the host row label appended), so the confirm check is distinguishable from
  // the trigger and from another row's confirmation.
  assert.ok(
    source.includes('title={`${t(\'drawing.sheets.delete\')} ${sheetLabel}`}'),
    'delete confirm title names the target sheet',
  );
  assert.ok(
    source.includes('aria-label={`${t(\'drawing.sheets.delete\')} ${sheetLabel}`}'),
    'delete confirm aria-label names the target sheet',
  );
});

test('the row select exposes its pressed state and the sheet label fallback', async () => {
  const source = await panelSource();
  assert.ok(source.includes('aria-pressed={isActive}'), 'active sheet is exposed as pressed');
  assert.ok(
    source.includes("const sheetLabel = layout.name === '' ? `#${layout.id}` : layout.name;"),
    'empty host names keep the #id fallback in one place',
  );
  assert.ok(source.includes('<span className="drawing-sheets__name">{sheetLabel}</span>'));
  assert.ok(source.includes('onClick={() => void open(layout)}'), 'the row still switches with SPACE');
});

test('rename and copy checks are disabled until the shared builder yields a typed line', async () => {
  const source = await panelSource();
  assert.ok(
    source.includes(
      "editing?.kind === 'rename' && renameSheetCommand(layout.name, editing.value) !== null",
    ),
    'rename readiness is computed from the shared builder, not a second grammar',
  );
  assert.ok(
    source.includes(
      "editing?.kind === 'copy' && copySheetCommand(layout.name, editing.value) !== null",
    ),
    'copy readiness is computed from the shared builder',
  );
  assert.ok(source.includes('disabled={!renameReady}'), 'rename check is gated');
  assert.ok(source.includes('disabled={!copyReady}'), 'copy check is gated');

  // The gate matches the builders' own verdict, so no IPC is possible for a
  // draft the host grammar could not carry (and valid drafts stay enabled).
  const drafts = [
    ['Sheet2', true],
    ['  Sheet2  ', true],
    ['A-B_C.1', true],
    ['x'.repeat(MAX_SHEET_NAME_LENGTH), true],
    ['', false],
    ['   ', false],
    ['A B', false],
    [' Sheet2', true],
    ['A"B', false],
    ['A\tB', false],
    ['A\nB', false],
    ['A\u00a0B', false],
    ['x'.repeat(MAX_SHEET_NAME_LENGTH + 1), false],
  ];
  for (const [draft, expected] of drafts) {
    assert.equal(safeSheetName(draft) !== null, expected, JSON.stringify(draft));
    assert.equal(renameSheetCommand('Sheet1', draft) !== null, expected, `rename ${JSON.stringify(draft)}`);
    assert.equal(copySheetCommand('Sheet1', draft) !== null, expected, `copy ${JSON.stringify(draft)}`);
  }
  // An unusable source name disables the check even with a valid draft: the
  // builder returns null and the panel would refuse it anyway.
  assert.equal(renameSheetCommand('A B', 'Sheet2'), null);
  assert.equal(copySheetCommand('A B', 'Sheet2'), null);
  assert.equal(deleteSheetCommand('A B'), null);

  // The check chunks are the only disabled actions; the delete confirm stays
  // actionable because it has no typed input.
  const chunks = source.split(`className="${ACTIONS}"`).slice(1);
  const heads = chunks.map(chunk => chunk.slice(0, chunk.indexOf('>')));
  assert.equal(heads[3].includes('disabled={!renameReady}'), true, 'rename check disabled gate');
  assert.equal(heads[5].includes('disabled={!copyReady}'), true, 'copy check disabled gate');
  assert.equal(heads[7].includes('disabled='), false, 'delete confirm check is never disabled');
  for (const trigger of [0, 1, 2]) {
    assert.equal(heads[trigger].includes('disabled='), false, 'row trigger stays enabled');
  }
});

test('the editors open focused and keep Enter/Escape wired to commit and cancel', async () => {
  const source = await panelSource();
  assert.equal(source.split('autoFocus').length - 1, 2, 'rename and copy inputs autofocus on mount');
  assert.equal(
    source.split('cancelEdit(layout)').length - 1,
    6,
    'Escape in both editors, the delete confirmation and all three cross buttons call the one cancel helper',
  );
  assert.ok(
    source.includes("if (event.key === 'Enter')") &&
      source.includes('void commitRename(layout);') &&
      source.includes('void commitCopy(layout);'),
    'Enter commits the open editor through the same functions as the check',
  );
  assert.ok(
    source.includes("} else if (event.key === 'Escape') {") &&
      source.includes('event.preventDefault();\n                        cancelEdit(layout);'),
    'Escape cancels without submitting',
  );
  // Both inputs are labelled with existing catalog keys.
  assert.ok(source.includes("aria-label={t('drawing.sheets.rename')}"));
  assert.ok(source.includes("aria-label={t('drawing.sheets.copy_name')}"));
});

test('closing an editor returns focus to the row, its neighbour or the new-sheet button', async () => {
  const source = await panelSource();
  assert.ok(source.includes("import React, { useEffect, useRef, useState } from 'react';"));
  assert.ok(
    source.includes('const restoreFocus = useRef<number | null>(null);'),
    'the pending focus target is local view state',
  );
  assert.ok(
    source.includes('const rowSelects = useRef(new Map<number, HTMLButtonElement>());'),
    'row select buttons are addressable by layout id',
  );
  assert.ok(source.includes('ref={newButtonRef}'), 'the new-sheet button is the last-resort target');
  assert.ok(
    source.includes(
      [
        '    if (edit !== null) return;',
        '    const targetId = restoreFocus.current;',
        '    if (targetId === null) return;',
        '    restoreFocus.current = null;',
        '    const own = rowSelects.current.get(targetId);',
        '    if (own !== undefined && own.isConnected) {',
        '      own.focus();',
        '      return;',
        '    }',
      ].join('\n'),
    ),
    'the restore effect runs after commit and focuses the same row when it still exists',
  );
  assert.ok(source.includes('if (fallback !== undefined && fallback.isConnected) fallback.focus();'));
  assert.ok(source.includes('else newButtonRef.current?.focus();'));

  // cancel/Escape record the row before clearing the editor.
  assert.ok(
    source.includes(
      '  const cancelEdit = (layout: CadLayoutTab) => {\n    restoreFocus.current = layout.id;\n    setEdit(null);\n  };',
    ),
  );
  // A stale row (deleted/document switch) closes its editor and still leaves a
  // focus target instead of dropping focus on the body.
  assert.ok(
    source.includes('if (restoreFocus.current === null) restoreFocus.current = edit.id;'),
    'a disappeared row records its id before closing the editor',
  );
  // Failed writes clear the pending target so a later render cannot steal focus.
  assert.equal(source.split('else restoreFocus.current = null;').length - 1, 3, 'rename/copy/delete clear on refusal');
});

test('a successful delete focuses the neighbouring row instead of the removed button', async () => {
  const source = await panelSource();
  assert.ok(
    source.includes('const index = layouts.findIndex(entry => entry.id === layout.id);'),
    'the deleted row position is resolved from the host rows',
  );
  assert.ok(
    source.includes('const neighbour = layouts[index + 1] ?? layouts[index - 1] ?? null;'),
    'the following row (or the previous one) is the replacement target',
  );
  assert.ok(
    source.includes('restoreFocus.current = neighbour === null ? layout.id : neighbour.id;'),
    'a lone row falls back through the missing-id path to the new-sheet button',
  );
  assert.ok(
    source.includes('if (await run(deleteSheetCommand(layout.name))) setEdit(null);'),
    'the editor closes only after the host accepts',
  );
});

test('delete requires an explicit second confirmation and never removes a row optimistically', async () => {
  const source = await panelSource();
  // The trash trigger only opens the confirmation; no command is sent.
  const begin = source.slice(source.indexOf('const beginDelete'), source.indexOf('/** Close the open editor'));
  assert.ok(begin.includes("setEdit({ kind: 'delete', id: layout.id });"));
  assert.equal(begin.includes('invoke('), false, 'opening the confirmation sends nothing');
  assert.equal(begin.includes('deleteSheetCommand'), false, 'opening the confirmation builds nothing');
  // The confirmation keeps the shared hint and asks for a check/cross choice.
  assert.ok(source.includes("t('drawing.sheets.delete_hint')"));
  assert.ok(source.includes('className="drawing-sheets__confirm"'));
  assert.ok(
    source.includes("className=\"drawing-sheets__confirm\"\n                  onKeyDown={event => {\n                    if (event.key === 'Escape') {"),
    'Escape on the confirmation cancels without deleting',
  );
  // The commit is guarded to the current row so a stale confirmation can never
  // delete a different sheet.
  assert.ok(
    source.includes(
      "const commitDelete = async (layout: CadLayoutTab) => {\n    if (edit?.kind !== 'delete' || edit.id !== layout.id) return;",
    ),
  );
  // Rows come from the host status and are never patched locally.
  assert.ok(source.includes('const layouts = layoutTabsOf(shell.status);'));
  for (const mutation of ['setLayouts', 'setStatus', 'shell.set', 'layoutTabsOf(']) {
    const occurrences = source.split(mutation).length - 1;
    if (mutation === 'layoutTabsOf(') assert.equal(occurrences, 1, 'rows are only read from the host');
    else assert.equal(occurrences, 0, `no local ${mutation}`);
  }
  // A host refusal leaves the confirmation open (`setEdit(null)` is inside the
  // accepted branch) so the user can retry or cancel.
  const commit = source.slice(source.indexOf('const commitDelete'), source.indexOf('// The queued native carrier'));
  assert.ok(commit.includes('if (await run(deleteSheetCommand(layout.name))) setEdit(null);'));
  assert.equal(commit.split('setEdit(null)').length - 1, 1, 'only the accepted branch closes the editor');
});

test('validation, refusals and host errors reuse the existing catalog keys only', async () => {
  const source = await panelSource();
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [...new Set([...source.matchAll(/t\('([^']+)'/g)].map(match => match[1]))].sort();
  const expected = [
    'drawing.sheet.apply_all',
    'drawing.sheet.format',
    'drawing.sheet.format_action',
    'drawing.sheet.format_action_all',
    'drawing.sheet.format_current',
    'drawing.sheet.refused',
    'drawing.sheets.copy',
    'drawing.sheets.copy_name',
    'drawing.sheets.count',
    'drawing.sheets.delete',
    'drawing.sheets.delete_hint',
    'drawing.sheets.empty',
    'drawing.sheets.format',
    'drawing.sheets.hint',
    'drawing.sheets.name_invalid',
    'drawing.sheets.new',
    'drawing.sheets.rename',
    'drawing.sheets.unsupported',
    'drawing.sheets.views',
    'tool.cancel',
  ];
  assert.deepEqual(keys, expected, 'the panel uses no catalog key beyond the existing set');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `both catalogs carry ${key}`);
  }
  assert.ok(
    source.includes("setError(t('drawing.sheets.name_invalid'))"),
    'an unbuildable line reports the shared invalid-name sentence before IPC',
  );
  assert.ok(
    source.includes("t('drawing.sheet.refused')"),
    'the SPACE switch keeps its refusal sentence',
  );
  assert.equal(source.split('role="alert"').length - 1, 2, 'local error and host error both announce');
  assert.ok(
    source.includes(
      "error === '' && (hostError.startsWith('layout.') || hostError.startsWith('drawing.'))",
    ),
    'queued host refusals (e.g. deleting the last sheet) are shown from cad_status.error',
  );
});

test('the panel adds no channel, storage, I/O, CJK or product name and stays within the line gate', async () => {
  const source = await panelSource();
  const code = stripJsComments(source);
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 2, 'SPACE switch and the one funnel');
  for (const forbidden of [
    'fetch(', 'XMLHttpRequest', 'WebSocket', '@tauri-apps',
    'localStorage', 'sessionStorage', 'indexedDB',
    'document.', 'window.',
  ]) {
    assert.equal(code.includes(forbidden), false, `no ${forbidden}`);
  }
  // Command lines are only built by the shared module, never spelled out here.
  for (const command of ["'LAYOUT ", "'SHEETFORMAT ", "'NEWSHEET", "`LAYOUT ", "`SHEETFORMAT "]) {
    assert.equal(code.includes(command), false, `SheetList does not spell out ${command}`);
  }
  assert.equal(/[\u4e00-\u9fff]/.test(code), false, 'no hard-coded CJK in the panel');
  assert.equal(
    /(?:Autodesk|Revit|AutoCAD|SolidWorks|SketchUp|Trimble|Inventor|RVT)/i.test(code),
    false,
    'no product name in the panel',
  );
  const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
  assert.ok(lines <= 1000, `SheetList.tsx has ${lines} lines`);
});

test('the drawing-sheet row action and editor rules are scoped, focus-visible and not squeezed', async () => {
  const css = await readModule('style.css');
  for (const [domain, scope] of SCOPES) {
    const action = singleRule(css, `${scope}.${ACTIONS}`);
    assert.equal(action['flex'], '0 0 auto', `row action keeps its size in ${domain}`);
    assert.ok(px(action.width) >= 22, `row action width >= 22px in ${domain}`);
    assert.ok(px(action.height) >= 22, `row action height >= 22px in ${domain}`);
    assert.ok(px(action['min-width']) >= 22, `row action min-width >= 22px in ${domain}`);

    const hover = singleRule(css, `${scope}.${ACTIONS}:hover:not(:disabled)`);
    assert.equal(hover.color, 'var(--text)', `disabled row actions do not hover in ${domain}`);
    const focus = singleRule(css, `${scope}.${ACTIONS}:focus-visible`);
    assert.equal(focus.outline, '1px solid var(--focus)', `row action focus is visible in ${domain}`);
    assert.equal(focus['outline-offset'], '-1px');
    const off = singleRule(css, `${scope}.${ACTIONS}:disabled`);
    assert.equal(off.cursor, 'default', `disabled check keeps the default cursor in ${domain}`);
    assert.ok(px(off.opacity) > 0 && px(off.opacity) < 1, `disabled check is dimmed in ${domain}`);

    const inputFocus = singleRule(css, `${scope}.drawing-sheets__editor input:focus-visible`);
    assert.equal(inputFocus.outline, '1px solid var(--focus)', `editor input focus is visible in ${domain}`);
    assert.equal(inputFocus['outline-offset'], '-1px');

    const lineSelect = singleRule(css, `${scope}.drawing-sheets__line .drawing-sheets__select`);
    assert.equal(lineSelect['min-width'], '0', `row select can shrink in ${domain}`);
    assert.equal(lineSelect.overflow, 'hidden', `row select never paints over the actions in ${domain}`);

    const editor = singleRule(css, `${scope}.drawing-sheets__editor`);
    assert.equal(editor.display, 'flex', `editor is a row in ${domain}`);
    assert.equal(editor['min-width'], '0', `editor can shrink in ${domain}`);
    const input = singleRule(css, `${scope}.drawing-sheets__editor input`);
    assert.equal(input['min-width'], '0', `editor input can shrink in ${domain}`);
    assert.equal(input['flex'], '1 1 auto', `editor input takes the remaining width in ${domain}`);

    const confirm = singleRule(css, `${scope}.drawing-sheets__confirm`);
    assert.equal(confirm.display, 'flex', `confirmation is a row in ${domain}`);
    assert.equal(confirm['min-width'], '0', `confirmation can shrink in ${domain}`);
    const hint = singleRule(css, `${scope}.drawing-sheets__confirm .concept-panel__hint`);
    assert.equal(hint['min-width'], '0', `confirmation hint can shrink in ${domain}`);
    assert.equal(hint['overflow-wrap'], 'anywhere', `confirmation hint wraps in a narrow tray in ${domain}`);
  }

  // No drawing-sheet rule escapes the mechanical/BIM scope or sneaks into the
  // drafting/concept profiles.
  assert.equal(
    /\[data-domain="(?:cad2d|concept)"\][^{]*\.drawing-sheets?/.test(stripCssComments(css)),
    false,
    'no drawing-sheet rule is keyed to cad2d or concept',
  );
  const unqualified = topLevelSelectors(css)
    .filter(selector => selector.includes('.drawing-sheet'));
  for (const selector of unqualified) {
    assert.ok(
      selector.startsWith(SCOPE_MECHANICAL) || selector.startsWith(SCOPE_BIM),
      `drawing-sheet selector escaped the mechanical/BIM scope: ${selector}`,
    );
  }
});
