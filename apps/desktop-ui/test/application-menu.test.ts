// One application menu for every profile.
//
// File, file info, diagnostics, options, plugins, the SQL console and the
// application-domain switcher are cross-domain functions: they must have exactly
// one definition and one place in the chrome, not one copy per profile. These
// contracts pin that the four File surfaces are the same shared panels and that
// the common actions do not reappear in a domain's other tabs/menus.
import test from 'node:test';
import assert from 'node:assert/strict';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { FILE_PANEL, FILE_UTILITIES_PANEL } from '../src/ribbon/panel-items.ts';
import { DOMAIN_PANEL } from '../src/ribbon/domain-entry.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonTab } from '../src/ribbon/ribbon-model.ts';

function fileTab(tabs: readonly RibbonTab[], id: string): RibbonTab {
  const tab = tabs.find(entry => entry.id === id);
  assert.ok(tab, `missing File surface ${id}`);
  return tab;
}

const FILE_SURFACES: readonly (readonly [string, RibbonTab])[] = [
  ['cad2d', fileTab(RIBBON_TABS, 'file')],
  ['bim', fileTab(BIM_RIBBON_TABS, 'bim.file')],
  ['mechanical menu', fileTab(MECHANICAL_MENU, 'mechanical.menu.file')],
  ['concept', fileTab(CONCEPT_MENUS, 'file')],
];

test('every profile File surface is the same shared panels in the same order', () => {
  for (const [profile, tab] of FILE_SURFACES) {
    assert.deepEqual(
      tab.panels.map(panel => panel.id),
      ['file', 'utilities', 'domain'],
      `${profile}: File must be the shared file / utilities / domain panels`,
    );
    assert.equal(tab.panels[0], FILE_PANEL, `${profile}: file actions are the shared panel`);
    assert.equal(tab.panels[1], FILE_UTILITIES_PANEL, `${profile}: utilities are the shared panel`);
    assert.equal(tab.panels[2], DOMAIN_PANEL, `${profile}: the domain switcher is the shared panel`);
  }
});

test('the shared File panels reach every cross-domain action exactly once', () => {
  const commonActions = [
    SHELL_ACTIONS.fileinfo,
    SHELL_ACTIONS.diagnostics,
    SHELL_ACTIONS.options,
    SHELL_ACTIONS.plugins,
    SHELL_ACTIONS.sqlConsole,
    SHELL_ACTIONS.domainSwitcher,
  ] as const;
  const commonCommands = ['NEW', 'OPEN', 'SAVE', 'EXPORT', 'PLOT', 'CLOSE'] as const;

  for (const [profile, tab] of FILE_SURFACES) {
    const fileItems = tab.panels.flatMap(panel => [...panel.items]);
    for (const action of commonActions) {
      assert.equal(fileItems.filter(item => item.action === action).length, 1, `${profile}: ${action}`);
    }
    for (const command of commonCommands) {
      assert.equal(fileItems.filter(item => item.command === command).length, 1, `${profile}: ${command}`);
    }
  }
});

test('the mechanical CommandManager has no File tab; the menu bar keeps the shared File surface', () => {
  assert.equal(
    MECHANICAL_RIBBON_TABS.some(tab => tab.id === 'mechanical.file'),
    false,
    'File is not a CommandManager tab (the drafting ribbon keeps its own File tab)',
  );
  assert.equal(
    MECHANICAL_RIBBON_TABS.some(tab => tab.accent),
    false,
    'there is no accented application-menu tab in the mechanical tab strip',
  );
  assert.equal(MECHANICAL_MENU[0].id, 'mechanical.menu.file', 'File still leads the menu bar');
  assert.deepEqual(
    MECHANICAL_MENU[0].panels.map(panel => panel.id),
    ['file', 'utilities', 'domain'],
  );
});

test('no domain puts a common action back into its other tabs or menus', () => {
  const commonActions: readonly string[] = [
    SHELL_ACTIONS.fileinfo,
    SHELL_ACTIONS.diagnostics,
    SHELL_ACTIONS.options,
    SHELL_ACTIONS.plugins,
    SHELL_ACTIONS.sqlConsole,
    SHELL_ACTIONS.domainSwitcher,
  ];
  const surfaces: readonly (readonly [string, readonly RibbonTab[], string | null])[] = [
    ['cad2d', RIBBON_TABS, 'file'],
    ['bim', BIM_RIBBON_TABS, 'bim.file'],
    // Mechanical has no File tab, so every CommandManager tab is checked.
    ['mechanical ribbon', MECHANICAL_RIBBON_TABS, null],
    ['mechanical menu', MECHANICAL_MENU, 'mechanical.menu.file'],
    ['concept', CONCEPT_MENUS, 'file'],
  ];
  for (const [profile, tabs, fileId] of surfaces) {
    for (const tab of tabs) {
      if (fileId !== null && tab.id === fileId) continue;
      for (const item of tab.panels.flatMap(panel => [...panel.items])) {
        // Help > About keeps its conventional place; the listed common actions
        // do not.
        assert.equal(
          commonActions.includes(item.action ?? ''),
          false,
          `${profile}/${tab.id}: ${item.id} duplicates a shared File action`,
        );
      }
    }
  }
});

test('the shared File panels give every distinct function its own glyph', () => {
  for (const panel of [FILE_PANEL, FILE_UTILITIES_PANEL, DOMAIN_PANEL]) {
    const icons = panel.items.map(item => item.icon);
    assert.equal(new Set(icons).size, icons.length, `${panel.id}: duplicate icon in ${icons.join(', ')}`);
  }
});

test('the rigid shared panels are not mutated through the per-profile models', () => {
  assert.ok(Object.isFrozen(FILE_PANEL));
  assert.ok(Object.isFrozen(FILE_UTILITIES_PANEL));
  assert.ok(Object.isFrozen(DOMAIN_PANEL));
});
