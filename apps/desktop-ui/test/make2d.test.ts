// Concept Make2D contracts: the panel command line, the tray entry and the menu
// row. The host owns geometry and refusals; these tests pin the chrome half.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  MAKE2D_DIRECTIONS,
  make2dCommand,
  make2dDirection,
} from '../src/domains/concept/make2d.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  clearFocusedTrayPanel,
  domainStoreSnapshot,
  focusTrayPanel,
  resetDomainStore,
} from '../src/domains/store.ts';

test('MAKE2D exposes the six orthographic directions', () => {
  assert.deepEqual([...MAKE2D_DIRECTIONS], ['TOP', 'BOTTOM', 'FRONT', 'BACK', 'RIGHT', 'LEFT']);
  assert.equal(make2dDirection(' front '), 'FRONT');
  assert.equal(make2dDirection('ISOMETRIC'), null);
});

test('the panel writes the documented command line', () => {
  assert.equal(
    make2dCommand({ direction: 'TOP', cut: '', hidden: false }),
    'MAKE2D TOP VISIBLE',
  );
  assert.equal(
    make2dCommand({ direction: 'FRONT', cut: '2.5', hidden: true }),
    'MAKE2D FRONT CUT 2.5 HIDDEN',
  );
  assert.equal(
    make2dCommand({ direction: 'RIGHT', cut: '', hidden: true }),
    'MAKE2D RIGHT HIDDEN',
  );
  assert.equal(make2dCommand({ direction: 'SIDE', cut: '', hidden: false }), null);
  assert.equal(make2dCommand({ direction: 'TOP', cut: 'nope', hidden: false }), null);
});

test('the concept profile carries the Make2D tray panel and opens it from the menu', () => {
  assert.ok(CONCEPT_TRAY.some(panel => panel.kind === 'make2d'));
  const item = CONCEPT_MENUS.flatMap(tab => tab.panels)
    .flatMap(panel => [...panel.items])
    .find(entry => entry.id === 'MAKE2D');
  assert.equal(item?.action, SHELL_ACTIONS.make2d);
  assert.equal(item?.command, undefined, 'the menu must not fire the bare command');
});

test('the menu action shows the tray and focuses the Make2D panel', () => {
  resetDomainStore();
  focusTrayPanel('concept.make2d');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(domainStoreSnapshot().focusedPanel, 'concept.make2d');
  clearFocusedTrayPanel();
  assert.equal(domainStoreSnapshot().focusedPanel, null);
  resetDomainStore();
});
