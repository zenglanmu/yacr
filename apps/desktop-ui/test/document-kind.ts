// Split out of `mechanical-simplified-commandmanager.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS_BY_KIND,
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
  mechanicalDocumentKind,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HELP_ENTRIES } from '../src/domains/mechanical/mechanical-help.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonItem, RibbonTab } from '../src/ribbon/ribbon-model.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
} from '../src/domains/ui/ribbon-display-store.ts';
import { orderedRibbonTabs } from '../src/domains/ui/ribbon-tab-order.ts';
import { visibleRibbonTabs } from '../src/domains/ui/ribbon-tab-visibility.ts';
import {
  resetSimplifiedInterfaceState,
  setSimplifiedInterface,
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from '../src/domains/mechanical/simplified-interface-store.ts';


const RIBBON = 'domains/mechanical/ribbon.ts';
const CHROME = 'domains/chrome.tsx';
const BAND = 'domains/ui/DomainRibbonBand.tsx';
const DIALOG = 'domains/ui/CommandManagerCustomizeDialog.tsx';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const SIMPLIFIED_IDS = [
  'mechanical.basic_modeling_tools',
  'mechanical.features',
  'mechanical.sketch',
  'mechanical.evaluate',
];
const SIMPLIFIED_LABEL_KEYS = [
  'mechanical.tab.basic_modeling_tools',
  'mechanical.tab.features',
  'mechanical.tab.sketch',
  'mechanical.tab.evaluate',
];
const ASSEMBLY_SIMPLIFIED_IDS = [
  'mechanical.basic_assembly_tools',
  'mechanical.assembly',
  'mechanical.sketch',
  'mechanical.evaluate',
];
const ASSEMBLY_SIMPLIFIED_LABEL_KEYS = [
  'mechanical.tab.basic_assembly_tools',
  'mechanical.tab.assembly',
  'mechanical.tab.sketch',
  'mechanical.tab.evaluate',
];
const DRAWING_SIMPLIFIED_IDS = [
  'mechanical.basic_drawing_tools',
  'mechanical.drawing',
  'mechanical.sketch',
  'mechanical.evaluate',
];
const DRAWING_SIMPLIFIED_LABEL_KEYS = [
  'mechanical.tab.basic_drawing_tools',
  'mechanical.tab.drawing',
  'mechanical.tab.sketch',
  'mechanical.tab.evaluate',
];
const BASIC_COMMANDS = [
  ['SKETCH', 'draw.kind.sketch', 'spline'],
  ['LINE', 'draw.kind.line', 'line'],
  ['RECTANG', 'draw.kind.rectang', 'rectang'],
  ['CIRCLE', 'draw.kind.circle', 'circle'],
  ['POLYGON', 'draw.kind.polygon', 'polygon'],
  ['ARC', 'draw.kind.arc', 'arc'],
];

interface BasicRowSpec {
  readonly id: string;
  readonly labelKey: string;
  readonly icon: string;
  readonly command?: string;
  readonly action?: string;
  readonly hintKey?: string;
}

// Every Basic Assembly/Drawing row copies its normal tab row's dispatch token,
// label key, glyph and hint; only the id is simplified-local and `large` is on.
const BASIC_ASSEMBLY_ROWS: readonly BasicRowSpec[] = [
  {
    id: 'mechanical.basic.insert_component',
    labelKey: 'assembly.item.insert_component',
    icon: 'copy',
    action: SHELL_ACTIONS.insertComponent,
  },
  {
    id: 'mechanical.basic.mate_coincident',
    labelKey: 'assembly.item.mate_coincident',
    icon: 'align',
    command: 'MATE COINCIDENT',
  },
  {
    id: 'mechanical.basic.mate_parallel',
    labelKey: 'assembly.item.mate_parallel',
    icon: 'align',
    command: 'MATE PARALLEL',
  },
  {
    id: 'mechanical.basic.assembly_mates',
    labelKey: 'assembly.item.more_mates',
    icon: 'align',
    action: SHELL_ACTIONS.assemblyMates,
  },
  {
    id: 'mechanical.basic.component_pattern',
    labelKey: 'draw.kind.componentpattern',
    icon: 'arrayrect',
    action: SHELL_ACTIONS.componentPattern,
  },
  {
    id: 'mechanical.basic.replace_component',
    labelKey: 'draw.kind.replacecomponent',
    icon: 'copy',
    action: SHELL_ACTIONS.replaceComponent,
  },
];

const BASIC_DRAWING_ROWS: readonly BasicRowSpec[] = [
  {
    id: 'mechanical.basic.make_drawing',
    labelKey: 'drawing.item.make',
    icon: 'drawing',
    command: 'MAKEDRAWING',
  },
  {
    id: 'mechanical.basic.projected_view',
    labelKey: 'drawing.item.projected_view',
    icon: 'viewFront',
    command: 'DRAWVIEW FRONT',
  },
  {
    id: 'mechanical.basic.bom',
    labelKey: 'drawing.item.bom',
    icon: 'table',
    command: 'DRAWBOM',
  },
  {
    id: 'mechanical.basic.drawing_smart_dimension',
    labelKey: 'drawing.item.smart_dimension',
    icon: 'dimlinear',
    command: 'DRAWSMARTDIM',
    hintKey: 'drawing.item.smart_dimension.hint',
  },
  {
    id: 'mechanical.basic.view_palette',
    labelKey: 'drawing.panel.view_palette',
    icon: 'drawing',
    action: SHELL_ACTIONS.viewPalette,
  },
  {
    id: 'mechanical.basic.drawing_tables',
    labelKey: 'draw.kind.weldcutlist',
    icon: 'table',
    action: SHELL_ACTIONS.drawingTables,
  },
];

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function basicTab(kind: 'part' | 'assembly' | 'drawing' = 'part') {
  const tab = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind][0];
  assert.ok(tab, `the ${kind} Basic tab exists`);
  return tab;
}

function panelItems(tab: RibbonTab): readonly RibbonItem[] {
  return tab.panels.flatMap(panel => [...panel.items]);
}

function simplifiedTabs(): readonly RibbonTab[] {
  return (['part', 'assembly', 'drawing'] as const).flatMap(
    kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
  );
}

beforeEach(() => {
  resetRibbonDisplayState();
  resetSimplifiedInterfaceState();
});

afterEach(() => {
  resetRibbonDisplayState();
  resetSimplifiedInterfaceState();
});

test('each mechanical document kind selects its simplified CommandManager tab set and reuses the real tabs', () => {
  const sets = [
    {
      kind: 'part' as const,
      ids: SIMPLIFIED_IDS,
      labelKeys: SIMPLIFIED_LABEL_KEYS,
      basicId: 'mechanical.basic_modeling_tools',
      otherIds: ['mechanical.features', 'mechanical.sketch', 'mechanical.evaluate'],
    },
    {
      kind: 'assembly' as const,
      ids: ASSEMBLY_SIMPLIFIED_IDS,
      labelKeys: ASSEMBLY_SIMPLIFIED_LABEL_KEYS,
      basicId: 'mechanical.basic_assembly_tools',
      otherIds: ['mechanical.assembly', 'mechanical.sketch', 'mechanical.evaluate'],
    },
    {
      kind: 'drawing' as const,
      ids: DRAWING_SIMPLIFIED_IDS,
      labelKeys: DRAWING_SIMPLIFIED_LABEL_KEYS,
      basicId: 'mechanical.basic_drawing_tools',
      otherIds: ['mechanical.drawing', 'mechanical.sketch', 'mechanical.evaluate'],
    },
  ];
  assert.equal(Object.isFrozen(MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND), true);
  assert.deepEqual(
    Object.keys(MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND),
    ['part', 'assembly', 'drawing'],
    'the host document kinds map to one tab set each',
  );
  assert.equal(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.part,
    MECHANICAL_SIMPLIFIED_RIBBON_TABS,
    'the legacy export stays the part tab set',
  );
  for (const { kind, ids, labelKeys, basicId, otherIds } of sets) {
    const tabs = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind];
    assert.equal(Object.isFrozen(tabs), true, `${kind}: the simplified tab list is frozen`);
    assert.deepEqual(tabs.map(tab => tab.id), ids, `${kind}: tab order`);
    assert.deepEqual(tabs.map(tab => tab.labelKey), labelKeys, `${kind}: tab labels`);
    assert.equal(tabs.every(tab => Object.isFrozen(tab)), true, `${kind}: tabs are frozen`);
    assert.equal(tabs.length, 4, `${kind}: four reference tabs`);
    assert.equal(new Set(tabs.map(tab => tab.id)).size, 4, `${kind}: distinct tab ids`);
    assert.equal(tabs[0].id, basicId, `${kind}: the Basic tab leads`);
    assert.equal(tabs[0].accent, undefined, `${kind}: the Basic tab is not an accented File tab`);
    assert.equal(
      tabs.find(tab => !tab.accent)?.id,
      basicId,
      `${kind}: the band opens on the first non-accented tab (the Basic tools)`,
    );
    for (const id of otherIds) {
      const full = MECHANICAL_RIBBON_TABS.find(tab => tab.id === id);
      const simplified = tabs.find(tab => tab.id === id);
      assert.ok(full, `${id} is a registered full tab`);
      assert.equal(simplified, full, `${kind}: ${id} reuses the exact registered tab object`);
      assert.equal(simplified.panels, full.panels, `${kind}: ${id} keeps the registered panel references`);
    }
  }
  for (const kind of ['part', 'assembly', 'drawing'] as const) {
    assert.equal(
      MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind].some(tab => tab.id === 'mechanical.view'),
      false,
      `${kind}: the View tab is not in the simplified set`,
    );
  }
  assert.equal(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.assembly.some(tab => tab.id === 'mechanical.drawing'),
    false,
    'the assembly set does not show the Drawing tab',
  );
  assert.equal(
    MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.drawing.some(tab => tab.id === 'mechanical.assembly'),
    false,
    'the drawing set does not show the Assembly tab',
  );
  assert.equal(MECHANICAL_RIBBON_TABS.length, 9, 'the normal CommandManager keeps its nine tabs');
  assert.deepEqual(
    MECHANICAL_RIBBON_TABS.map(tab => tab.id),
    [
      'mechanical.features',
      'mechanical.sketch',
      'mechanical.assembly',
      'mechanical.drawing',
      'mechanical.markup',
      'mechanical.layout',
      'mechanical.evaluate',
      'mechanical.view',
      'mechanical.options',
    ],
    'the off-state tabs keep their reference order',
  );
  assert.equal(zh['mechanical.tab.basic_modeling_tools'], '基本建模工具');
  assert.equal(en['mechanical.tab.basic_modeling_tools'], 'Basic Modeling Tools');
  assert.equal(zh['mechanical.tab.basic_assembly_tools'], '基本装配体工具');
  assert.equal(en['mechanical.tab.basic_assembly_tools'], 'Basic Assembly Tools');
  assert.equal(zh['mechanical.tab.basic_drawing_tools'], '基本工程图工具');
  assert.equal(en['mechanical.tab.basic_drawing_tools'], 'Basic Drawing Tools');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('each mechanical document kind selects its ordinary CommandManager tab set and reuses the real tabs', () => {
  const normalById = new Map(MECHANICAL_RIBBON_TABS.map(tab => [tab.id, tab]));
  const sets = [
    {
      kind: 'part' as const,
      ids: ['mechanical.features', 'mechanical.sketch', 'mechanical.evaluate', 'mechanical.view', 'mechanical.options'],
      absent: ['mechanical.assembly', 'mechanical.drawing', 'mechanical.markup', 'mechanical.layout'],
    },
    {
      kind: 'assembly' as const,
      ids: ['mechanical.assembly', 'mechanical.sketch', 'mechanical.evaluate', 'mechanical.view', 'mechanical.options'],
      absent: ['mechanical.features', 'mechanical.drawing', 'mechanical.markup', 'mechanical.layout'],
    },
    {
      kind: 'drawing' as const,
      ids: [
        'mechanical.drawing',
        'mechanical.markup',
        'mechanical.layout',
        'mechanical.sketch',
        'mechanical.evaluate',
        'mechanical.view',
        'mechanical.options',
      ],
      absent: ['mechanical.features', 'mechanical.assembly'],
    },
  ];
  assert.equal(Object.isFrozen(MECHANICAL_RIBBON_TABS_BY_KIND), true);
  assert.deepEqual(
    Object.keys(MECHANICAL_RIBBON_TABS_BY_KIND),
    ['part', 'assembly', 'drawing'],
    'only the three known document kinds have ordinary tab sets',
  );
  for (const { kind, ids, absent } of sets) {
    const tabs = MECHANICAL_RIBBON_TABS_BY_KIND[kind];
    assert.equal(Object.isFrozen(tabs), true, `${kind}: the ordinary tab list is frozen`);
    assert.deepEqual(tabs.map(tab => tab.id), ids, `${kind}: ordinary tab order`);
    assert.equal(tabs.length, ids.length, `${kind}: ordinary tab count`);
    assert.equal(new Set(tabs.map(tab => tab.id)).size, ids.length, `${kind}: distinct tab ids`);
    assert.equal(tabs[0].accent, undefined, `${kind}: no accented File tab`);
    assert.equal(
      tabs.find(tab => !tab.accent)?.id,
      ids[0],
      `${kind}: the band opens on the document-context tab`,
    );
    for (const tab of tabs) {
      const full = normalById.get(tab.id);
      assert.ok(full, `${kind}: ${tab.id} is a registered full tab`);
      assert.equal(tab, full, `${kind}: ${tab.id} reuses the exact registered tab object`);
      assert.equal(tab.panels, full.panels, `${kind}: ${tab.id} keeps the registered panel references`);
    }
    for (const id of absent) {
      assert.equal(tabs.some(tab => tab.id === id), false, `${kind}: ${id} is not in this ordinary set`);
    }
  }
  assert.equal(
    MECHANICAL_RIBBON_TABS.length,
    9,
    'the full nine-tab list stays the registration/Help Center/legacy-host set',
  );
  const kinds = ['part', 'assembly', 'drawing'] as const;
  assert.deepEqual(
    new Set(kinds.flatMap(kind => MECHANICAL_RIBBON_TABS_BY_KIND[kind].map(tab => tab.id))),
    new Set(MECHANICAL_RIBBON_TABS.map(tab => tab.id)),
    'the three ordinary sets together cover exactly the nine registered tabs',
  );
});

test('Basic Modeling Tools owns one panel with the six real large text buttons', () => {
  const tab = basicTab();
  assert.equal(tab.panels.length, 1, 'Basic Modeling Tools has one panel');
  const panel = tab.panels[0];
  assert.equal(panel.titleKey, 'mechanical.tab.basic_modeling_tools', 'the panel title reuses the tab key');
  assert.equal(Object.isFrozen(panel), true);
  assert.equal(Object.isFrozen(panel.items), true);
  assert.equal(panel.items.length, 6, 'exactly the six reference buttons');
  assert.deepEqual(
    panel.items.map(item => ({
      command: item.command,
      labelKey: item.labelKey,
      icon: item.icon,
      large: item.large,
      action: item.action,
      pendingKey: item.pendingKey,
      standardView: item.standardView,
      viewPreset: item.viewPreset,
      variants: item.variants,
    })),
    BASIC_COMMANDS.map(([command, labelKey, icon]) => ({
      command,
      labelKey,
      icon,
      large: true,
      action: undefined,
      pendingKey: undefined,
      standardView: undefined,
      viewPreset: undefined,
      variants: undefined,
    })),
    'each button is one real command with large text, no action/pending/variants',
  );
  assert.equal(new Set(panel.items.map(item => item.id)).size, 6, 'the six row ids are distinct');
  for (const [command, labelKey, icon] of BASIC_COMMANDS) {
    const catalogRow = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(catalogRow, `${command} is a real command in the shared catalog`);
    assert.equal(catalogRow.labelKey, labelKey, `${command} reuses its catalog label key`);
    assert.equal(catalogRow.icon, icon, `${command} reuses its catalog glyph`);
    const owners = commandOwnerDomains(command);
    assert.ok(
      owners.length === 0 || owners.includes('mechanical'),
      `${command} is admitted in the mechanical domain`,
    );
  }
});

test('the Basic Assembly Tools and Basic Drawing Tools panels reuse six real large rows each', () => {
  const shellActions = new Set<string>(Object.values(SHELL_ACTIONS));
  const specs = [
    {
      kind: 'assembly' as const,
      tabId: 'mechanical.basic_assembly_tools',
      titleKey: 'mechanical.tab.basic_assembly_tools',
      normalTabId: 'mechanical.assembly',
      rows: BASIC_ASSEMBLY_ROWS,
    },
    {
      kind: 'drawing' as const,
      tabId: 'mechanical.basic_drawing_tools',
      titleKey: 'mechanical.tab.basic_drawing_tools',
      normalTabId: 'mechanical.drawing',
      rows: BASIC_DRAWING_ROWS,
    },
  ];
  for (const spec of specs) {
    const tab = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[spec.kind]
      .find(entry => entry.id === spec.tabId);
    assert.ok(tab, `${spec.kind}: the Basic tab exists`);
    assert.equal(tab.labelKey, spec.titleKey);
    assert.equal(tab.accent, undefined, 'the Basic tab is not accented');
    assert.equal(tab.panels.length, 1, `${spec.kind}: one panel`);
    const panel = tab.panels[0];
    assert.equal(panel.id, `${spec.tabId}.panel`);
    assert.equal(panel.titleKey, spec.titleKey, 'the panel title reuses the tab key');
    assert.equal(Object.isFrozen(panel), true);
    assert.equal(Object.isFrozen(panel.items), true);
    assert.equal(panel.items.length, 6, 'exactly six Basic buttons');
    assert.deepEqual(
      panel.items.map(item => item.id),
      spec.rows.map(row => row.id),
      'the six simplified row ids are distinct and in reference order',
    );
    assert.equal(new Set(panel.items.map(item => item.id)).size, 6);
    const normalTab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === spec.normalTabId);
    assert.ok(normalTab, `${spec.normalTabId} is a registered full tab`);
    const normalItems = panelItems(normalTab);
    for (const [index, item] of panel.items.entries()) {
      const expected = spec.rows[index];
      assert.equal(item.labelKey, expected.labelKey);
      assert.equal(item.icon, expected.icon);
      assert.equal(item.command, expected.command, `${expected.id}: command or absence`);
      assert.equal(item.action, expected.action, `${expected.id}: action or absence`);
      assert.equal(item.hintKey, expected.hintKey);
      assert.equal(item.large, true, `${expected.id} is a large text button`);
      assert.equal(item.pendingKey, undefined, `${expected.id} is not pending`);
      assert.equal(item.variants, undefined);
      assert.equal(item.standardView, undefined);
      assert.equal(item.viewPreset, undefined);
      assert.equal(
        (typeof item.command === 'string') !== (typeof item.action === 'string'),
        true,
        `${expected.id} dispatches exactly one of command/action`,
      );
      const normal = normalItems.find(row =>
        (item.command !== undefined ? row.command === item.command : row.action === item.action));
      assert.ok(normal, `${expected.id} reuses a normal ribbon row`);
      assert.equal(item.labelKey, normal.labelKey, `${expected.id} keeps the normal label`);
      assert.equal(item.icon, normal.icon, `${expected.id} keeps the normal glyph`);
      assert.equal(item.hintKey, normal.hintKey, `${expected.id} keeps the normal hint`);
      if (typeof item.action === 'string') {
        assert.ok(shellActions.has(item.action), `${expected.id}: ${item.action} is a real shell action`);
      }
    }
  }
});
export { ASSEMBLY_SIMPLIFIED_IDS, ASSEMBLY_SIMPLIFIED_LABEL_KEYS, BAND, BASIC_ASSEMBLY_ROWS, BASIC_COMMANDS, BASIC_DRAWING_ROWS, CHROME, DIALOG, DRAWING_SIMPLIFIED_IDS, DRAWING_SIMPLIFIED_LABEL_KEYS, RIBBON, SIMPLIFIED_IDS, SIMPLIFIED_LABEL_KEYS, basicTab, en, panelItems, physicalLines, simplifiedTabs, zh };
export type { BasicRowSpec };
