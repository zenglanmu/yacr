// Mechanical selection context toolbar Quick Mates control.
//
// The pure model, the existing command/action tables and the catalogs are
// imported and executed; the component, its stylesheet and the mount in the
// selection toolbar are read as text, like the existing toolbar contracts
// (there is no JSX loader in the Node test runner).
//
// The control adds no command, IPC channel or storage key: it lists the five
// existing `MATE COINCIDENT` / `MATE CONCENTRIC` / `MATE PARALLEL` /
// `MATE SYMMETRIC` / `MATE TANGENT` commands and the existing
// `SHELL_ACTIONS.assemblyMates` panel
// action, and dispatches through the shared shell. Its show/hide preference
// comes from the shared persisted `context-toolbar-store`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createTranslator } from '../src/i18n.ts';
import { readCatalog, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MATE_TYPE_COMMANDS } from '../src/domains/assembly/mate-types.ts';
import {
  QUICK_MATES_LABEL_KEY,
  SELECTION_QUICK_MATES_ENTRIES,
  quickMateEntryEnabled,
} from '../src/domains/mechanical/selection-quick-mates.ts';
import {
  QUICK_MATE_FLIP_ALIGNMENT_ENTRY,
  QUICK_MATE_LOCK_ROTATION_ENTRY,
  nextQuickMateFollowUp,
  quickMateFollowUps,
  quickMateKindOfCommand,
  quickMateSelectionIdentity,
} from '../src/domains/mechanical/selection-quick-mate-options.ts';
import { COMPONENT, CSS, FOLLOW_UP_MODEL, MODEL, TOOLBAR, en, physicalLines, selectorsOf, stripComments, tEn, tZh, zh } from "./menu-has.ts";

test('the stylesheet is mechanical-scoped, self-contained and keeps the wrapper pointer-transparent', async () => {
  const css = await readModule(CSS);
  const component = await readModule(COMPONENT);
  assert.ok(component.includes("import './mechanical-selection-quick-mates.css';"));
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length >= 2);
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(':root[data-domain="mechanical"]'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  assert.ok(selectors.some(selector => selector.includes('.sw-breadcrumbs__quick-mates')));
  assert.ok(clean.includes('pointer-events: none;'));
  assert.ok(clean.includes('pointer-events: auto;'));
  assert.doesNotMatch(
    clean,
    /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i,
  );
  assert.doesNotMatch(clean, /https?:|@media|@font-face|@keyframes|\b(cad_|runCommand|addEventListener|onclick)\b/);
});

test('the new files and this suite stay within the code-file size gate', async () => {
  for (const [name, text] of [
    ['selection-quick-mates.ts', await readModule(MODEL)],
    ['selection-quick-mate-options.ts', await readModule(FOLLOW_UP_MODEL)],
    ['SelectionQuickMates.tsx', await readModule(COMPONENT)],
    ['mechanical-selection-quick-mates.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ]) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} has ${lines} lines`);
  }
});
