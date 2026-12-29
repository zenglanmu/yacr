// The mechanical PropertyManager feature-edit round.
//
// The design tree's double click / Edit feature item begins an edit in a
// chrome-local store, which switches the manager strip to the PropertyManager.
// This suite exercises the two pure stores directly (default, subscribe,
// switching, update, cancel, document mismatch), and pins the component,
// dispatcher, stylesheet and catalog wiring by reading the shipped source. No
// DOM, React or host is involved. The keyboard contract is pure and imported
// directly: Enter submits only from a number input, Escape cancels from the
// whole edit root, and busy / IME / handled events do nothing.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
  subscribeMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import {
  beginFeatureEdit,
  cancelFeatureEdit,
  clearFeatureEdit,
  discardFeatureEditForDocument,
  failFeatureEdit,
  featureEditForDocument,
  featureEditSnapshot,
  setFeatureEditBusy,
  setFeatureEditError,
  subscribeFeatureEdit,
  updateFeatureEdit,
} from '../src/domains/mechanical/feature-edit-store.ts';
import { propertyKeyboardAction } from '../src/domains/mechanical/property-keyboard.ts';
import { ACTIONS, COMPONENT, CSS, DOMAIN_TRAY, EDIT_STORE, KEYBOARD, MANAGER_STORE, SCOPE, SLOTS, TRAY, TRAY_BODY, TREE, blockFor, physicalLines, resetStores, scopedRules, stripComments } from "./store-defaults-design.ts";

test('the PropertyManager stylesheet is mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const rules = scopedRules(css);
  assert.ok(rules.length > 0, 'the stylesheet has rules');
  for (const { selector } of rules) {
    for (const part of selector.split(',')) {
      assert.ok(
        part.trim().startsWith(SCOPE),
        `${part.trim()} is not scoped to the mechanical domain`,
      );
    }
  }
  assert.match(blockFor(css, `${SCOPE} .mechanical-property__confirm`), /color:\s*var\(--ok\);/);
  assert.match(blockFor(css, `${SCOPE} .mechanical-property__cancel`), /color:\s*var\(--danger\);/);
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
});

test('the touched PropertyManager files stay under the code-file ceiling', async () => {
  const files = [
    ['MechanicalPropertyManager.tsx', await readModule(COMPONENT)],
    ['MechanicalToolPropertyManager.tsx', await readModule('domains/mechanical/MechanicalToolPropertyManager.tsx')],
    ['mechanical-tool-property.css', await readModule('domains/mechanical/mechanical-tool-property.css')],
    ['tool-manager-transition.ts', await readModule('domains/mechanical/tool-manager-transition.ts')],
    ['mechanical-property.css', await readModule(CSS)],
    ['feature-edit-actions.ts', await readModule(ACTIONS)],
    ['property-keyboard.ts', await readModule(KEYBOARD)],
    ['manager-store.ts', await readModule(MANAGER_STORE)],
    ['feature-edit-store.ts', await readModule(EDIT_STORE)],
    ['MechanicalTree.tsx', await readModule(TREE)],
    ['DomainTray.tsx', await readModule(DOMAIN_TRAY)],
    ['tray.ts', await readModule(TRAY)],
    ['slots.ts', await readModule(SLOTS)],
    ['tray-body.tsx', await readModule(TRAY_BODY)],
  ];
  for (const [name, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }
});
