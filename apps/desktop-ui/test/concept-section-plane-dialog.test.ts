// The View > Section Planes > Set Section Plane... dialog and its numeric
// SECTIONPLANE SET command construction. These are Node-only contract tests:
// they exercise the pure helpers and read the component source as text (no DOM).
import assert from 'node:assert/strict';
import test from 'node:test';

import {
  SECTION_PLANE_DEFAULT_FIELDS,
  closeConceptSectionPlaneDialog,
  conceptSectionPlaneDialogOpen,
  openConceptSectionPlaneDialog,
  sectionPlaneFailureText,
  sectionPlaneSetCommand,
  sectionSubmitBaseline,
  sectionSubmitTransition,
  subscribeConceptSectionPlaneDialog,
} from '../src/domains/concept/section-plane-dialog.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { isSectionPlaneArgument } from '../src/commands/argument-section-grammar.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { CONCEPT_HELP_ENTRIES } from '../src/domains/concept/help.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from '../src/domains/concept/shortcut-commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { BRAND_OR_DEV_COPY, DIALOG_KEYS, LOADED, OPTION_COMMANDS, SET_COMMANDS, baseStatus, fakeTranslator, fields, sectionRow } from "./defaults-editable.ts";

test('the dialog stylesheet is scoped, modal and has a disabled/invalid state', async () => {
  const css = await readModule('domains/concept/concept-section-plane-dialog.css');
  assert.match(css, /\.concept-section-layer\s*\{/);
  assert.match(css, /position:\s*fixed/);
  assert.match(css, /\.concept-section\s*\{/);
  assert.match(css, /\.concept-section__titlebar\s*\{/);
  assert.match(css, /\.concept-section__input/);
  assert.match(css, /\.concept-section__input\[aria-invalid="true"\]/);
  assert.match(css, /\.concept-section__button:disabled/);
  assert.match(css, /@media/);
  assert.doesNotMatch(css, /sketchup|trimble|2026|2027/i);
  assert.equal(/\.concept-section[^{]*\{[^}]*invoke/s.test(css), false);
});
