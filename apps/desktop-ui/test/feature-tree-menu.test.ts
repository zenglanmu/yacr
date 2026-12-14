// The FeatureManager feature row shortcut menu contract.
//
// The menu is the four commands this build already owns (suppress, unsuppress,
// rollback, roll-forward) plus the chrome-local `feature.edit` item. Every item
// is always present with a stable id; a row without a usable order disables all
// five and carries no command. This suite is pure: no DOM, no React, no host.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  FEATURE_MENU_ITEMS,
  FEATURE_MENU_SECTION,
  buildFeatureMenu,
  featureMenuCommand,
} from '../src/domains/mechanical/feature-menu.ts';

/** Build one mechanical row, defaulting to an applied EXTRUDE at order 2. */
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

function itemsOf(model) {
  return model.sections.flatMap(section => section.items);
}

function itemById(model, id) {
  const found = itemsOf(model).find(item => item.id === id);
  assert.ok(found, `menu is missing ${id}`);
  return found;
}

test('an applied feature offers suppress, rollback and roll-forward', () => {
  const menu = buildFeatureMenu(row({ status: 'applied', order: 2 }));

  const suppress = itemById(menu, FEATURE_MENU_ITEMS.suppress);
  assert.equal(suppress.enabled, true);
  assert.equal(suppress.command, 'FEATURESUPPRESS 2');

  const unsuppress = itemById(menu, FEATURE_MENU_ITEMS.unsuppress);
  assert.equal(unsuppress.enabled, false);

  const rollback = itemById(menu, FEATURE_MENU_ITEMS.rollback);
  assert.equal(rollback.enabled, true);
  assert.equal(rollback.command, 'ROLLBACK 2');

  const rollforward = itemById(menu, FEATURE_MENU_ITEMS.rollforward);
  assert.equal(rollforward.enabled, true);
  assert.equal(rollforward.command, 'ROLLFORWARD');
});

test('a suppressed feature offers unsuppress and disables suppress', () => {
  const menu = buildFeatureMenu(row({ status: 'suppressed', order: 2 }));

  const suppress = itemById(menu, FEATURE_MENU_ITEMS.suppress);
  assert.equal(suppress.enabled, false);

  const unsuppress = itemById(menu, FEATURE_MENU_ITEMS.unsuppress);
  assert.equal(unsuppress.enabled, true);
  assert.equal(unsuppress.command, 'FEATUREUNSUPPRESS 2');
});

test('a row without a usable order disables every item and carries no command', () => {
  const menu = buildFeatureMenu(row({ kind: 'body', order: null, status: 'ready' }));

  for (const id of Object.values(FEATURE_MENU_ITEMS)) {
    const item = itemById(menu, id);
    assert.equal(item.enabled, false, `${id} must be disabled`);
    assert.equal(item.command, null, `${id} must not coerce a null command`);
  }
});

test('every item id is stable and the section id is feature', () => {
  const menu = buildFeatureMenu(row());

  assert.deepEqual(menu.sections.map(section => section.id), [FEATURE_MENU_SECTION]);
  assert.equal(FEATURE_MENU_SECTION, 'feature');
  assert.deepEqual(
    itemsOf(menu).map(item => item.id),
    [
      'feature.suppress',
      'feature.unsuppress',
      'feature.rollback',
      'feature.rollforward',
      'feature.edit',
    ],
  );
  assert.deepEqual(FEATURE_MENU_ITEMS, {
    suppress: 'feature.suppress',
    unsuppress: 'feature.unsuppress',
    rollback: 'feature.rollback',
    rollforward: 'feature.rollforward',
    edit: 'feature.edit',
  });
});

test('edit is enabled only for a usable order and never carries a command', () => {
  const applied = itemById(buildFeatureMenu(row({ order: 2 })), FEATURE_MENU_ITEMS.edit);
  assert.equal(applied.id, 'feature.edit');
  assert.equal(applied.enabled, true);
  assert.equal(applied.command, null);

  const noOrder = itemById(
    buildFeatureMenu(row({ kind: 'body', order: null, status: 'ready' })),
    FEATURE_MENU_ITEMS.edit,
  );
  assert.equal(noOrder.enabled, false);
  assert.equal(noOrder.command, null);

  // A usability rule that mirrors the command items: non-integers and negative
  // orders are not addressable either.
  assert.equal(itemById(buildFeatureMenu(row({ order: -1 })), FEATURE_MENU_ITEMS.edit).enabled, false);
  assert.equal(itemById(buildFeatureMenu(row({ order: 2.5 })), FEATURE_MENU_ITEMS.edit).enabled, false);
});

test('featureMenuCommand returns the command only for an enabled item', () => {
  const applied = row({ status: 'applied', order: 2 });
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.suppress, applied), 'FEATURESUPPRESS 2');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.unsuppress, applied), null);
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.rollback, applied), 'ROLLBACK 2');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.rollforward, applied), 'ROLLFORWARD');
  assert.equal(featureMenuCommand(FEATURE_MENU_ITEMS.edit, applied), null);

  const body = row({ kind: 'body', order: null, status: 'ready' });
  for (const id of Object.values(FEATURE_MENU_ITEMS)) {
    assert.equal(featureMenuCommand(id, body), null);
  }
  assert.equal(featureMenuCommand('feature.delete', applied), null);
});
