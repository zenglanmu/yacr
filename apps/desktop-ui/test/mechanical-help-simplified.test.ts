// Mechanical Help Center: the Simplified CommandManager row (round 42).
//
// The Help Center now also walks the real Simplified CommandManager tabs. The
// normal ribbon is visited first, so every shared command keeps its original
// occurrence (LINE/RECTANG/CIRCLE/POLYGON/ARC stay the Sketch-tab rows); the
// only simplified-only row is SKETCH from the Basic Modeling Tools tab. This
// suite pins that trim, the Basic category/hint/search behaviour, the real
// catalog counts and the shared-shell Run path without adding any command,
// IPC, storage or catalog key.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  MECHANICAL_HELP_ALL,
  MECHANICAL_HELP_ENTRIES,
  filterMechanicalHelpEntries,
  mechanicalHelpEntryEnabled,
  mechanicalHelpEntryFor,
  mechanicalHelpEntryMatches,
  mechanicalHelpHintText,
} from '../src/domains/mechanical/mechanical-help.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';

function localizer(catalog: Record<string, string>): (key: string) => string {
  return key => catalog[key] ?? key;
}

function allItems(tabs: readonly { panels: readonly { items: readonly any[] }[] }[]): any[] {
  return tabs.flatMap(tab => tab.panels.flatMap(panel => panel.items));
}

function sourceRows() {
  const rows: Array<{
    id: string;
    kind: string;
    value: string;
    hintKey: string;
    explicit: boolean;
    category: string;
  }> = [];
  const seen = new Set<string>();
  const visit = (item: any, category: string) => {
    if (item.pendingKey === undefined) {
      let kind: string | null = null;
      let value = '';
      if (typeof item.command === 'string' && item.command.trim() !== '') {
        kind = 'command';
        value = item.command.trim().toUpperCase();
      } else if (typeof item.action === 'string' && item.action.trim() !== '') {
        kind = 'action';
        value = item.action.trim();
      }
      if (kind !== null) {
        const key = `${kind}:${value}`;
        if (!seen.has(key)) {
          seen.add(key);
          const own = typeof item.hintKey === 'string' ? item.hintKey.trim() : '';
          rows.push({
            id: item.id,
            kind,
            value,
            explicit: own.length > 0,
            hintKey: own.length > 0
              ? own
              : (item.labelKey.endsWith('.hint') ? item.labelKey : `${item.labelKey}.hint`),
            category,
          });
        }
      }
    }
    for (const variant of item.variants ?? []) visit(variant, category);
  };
  for (const tab of [
    ...MECHANICAL_RIBBON_TABS,
    ...(['part', 'assembly', 'drawing'] as const).flatMap(
      kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
    ),
    ...MECHANICAL_MENU,
  ]) {
    for (const panel of tab.panels) {
      for (const item of panel.items) visit(item, tab.labelKey);
    }
  }
  return rows;
}

test('normal ribbon rows win dedup and the simplified Basic tab adds only SKETCH', () => {
  const shared = [
    ['LINE', 'mechanical.line', 'draw.kind.line'],
    ['RECTANG', 'mechanical.rectang', 'draw.kind.rectang'],
    ['CIRCLE', 'mechanical.circle', 'draw.kind.circle'],
    ['POLYGON', 'mechanical.polygon', 'draw.kind.polygon'],
    ['ARC', 'mechanical.arc', 'draw.kind.arc'],
  ] as const;
  for (const [command, id, labelKey] of shared) {
    const entry = mechanicalHelpEntryFor('command', command);
    assert.ok(entry, `${command} is a real Help Center row`);
    assert.equal(entry.id, id, `${command} keeps the normal ribbon occurrence`);
    assert.equal(entry.labelKey, labelKey);
    assert.equal(entry.category, 'mechanical.tab.sketch', `${command} keeps its Sketch category`);
    assert.equal(
      MECHANICAL_HELP_ENTRIES.filter(item => item.kind === 'command' && item.command === command).length,
      1,
      `${command} appears once`,
    );
  }

  const normalSketch = allItems(MECHANICAL_RIBBON_TABS).filter(item => item.command === 'SKETCH');
  assert.equal(normalSketch.length, 0, 'the normal ribbon has no SKETCH row');
  const basic = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.part
    .find(tab => tab.id === 'mechanical.basic_modeling_tools');
  assert.ok(basic, 'the Basic Modeling Tools tab exists');
  const basicSketch = allItems([basic]).filter(item => item.command === 'SKETCH');
  assert.equal(basicSketch.length, 1, 'the Basic tab owns the one simplified-only SKETCH item');
  assert.equal(basicSketch[0].id, 'mechanical.basic.sketch');
  assert.equal(
    MECHANICAL_MENU.some(tab => tab.panels.some(panel => panel.items.some(item => item.command === 'SKETCH'))),
    false,
    'the menu gains no SKETCH row',
  );

  const entry = mechanicalHelpEntryFor('command', 'sketch');
  assert.ok(entry && entry.kind === 'command');
  assert.equal(entry.command, 'SKETCH');
  assert.equal(entry.id, basicSketch[0].id);
  assert.equal(entry.labelKey, basicSketch[0].labelKey);
  assert.equal(entry.icon, basicSketch[0].icon);
  assert.equal(entry.hintKey, 'draw.kind.sketch.hint', 'the Basic row gets the naming candidate');
  assert.equal(entry.category, 'mechanical.tab.basic_modeling_tools');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(item => item.kind === 'command' && item.command === 'SKETCH').length,
    1,
    'SKETCH appears exactly once',
  );

  // Basic Assembly/Drawing Tools only reuse normal Assembly/Drawing tokens, so
  // the Help Center keeps the first normal-ribbon occurrence and adds no row.
  for (const [command, id, labelKey] of [
    ['MATE COINCIDENT', 'mechanical.mate_coincident', 'assembly.item.mate_coincident'],
    ['MATE PARALLEL', 'mechanical.mate_parallel', 'assembly.item.mate_parallel'],
    ['MAKEDRAWING', 'mechanical.make_drawing', 'drawing.item.make'],
    ['DRAWVIEW FRONT', 'mechanical.projected_view', 'drawing.item.projected_view'],
    ['DRAWBOM', 'mechanical.bom', 'drawing.item.bom'],
    ['DRAWSMARTDIM', 'mechanical.drawing_smart_dimension', 'drawing.item.smart_dimension'],
  ] as const) {
    const row = mechanicalHelpEntryFor('command', command);
    assert.ok(row && row.kind === 'command', `${command} is a real Help Center row`);
    assert.equal(row.id, id, `${command} keeps the normal ribbon occurrence`);
    assert.equal(row.labelKey, labelKey);
  }
  for (const [action, id] of [
    [SHELL_ACTIONS.assemblyMates, 'mechanical.more_mates'],
    [SHELL_ACTIONS.insertComponent, 'mechanical.insert_component'],
    [SHELL_ACTIONS.componentPattern, 'mechanical.component_pattern'],
    [SHELL_ACTIONS.mirrorComponent, 'mechanical.mirror_component'],
    [SHELL_ACTIONS.replaceComponent, 'mechanical.replace_component'],
    [SHELL_ACTIONS.viewPalette, 'mechanical.view_palette'],
    [SHELL_ACTIONS.drawingTables, 'mechanical.weldcutlist'],
  ] as const) {
    const row = mechanicalHelpEntryFor('action', action);
    assert.ok(row && row.kind === 'action', `${action} is a real Help Center row`);
    assert.equal(row.id, id, `${action} keeps the normal ribbon occurrence`);
  }
  // Insert Component now opens its tray panel instead of firing a bare
  // command, so the Help Center carries the action row and no command row.
  assert.equal(mechanicalHelpEntryFor('command', 'INSERTCOMPONENT'), null);
});

test('SKETCH is category-scoped and searchable, and its missing hint stays hidden', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const tEn = localizer(en);
  const tZh = localizer(zh);
  const entry = mechanicalHelpEntryFor('command', 'SKETCH');
  assert.ok(entry);

  const basicRows = filterMechanicalHelpEntries(
    MECHANICAL_HELP_ENTRIES,
    'mechanical.tab.basic_modeling_tools',
    '',
    tEn,
  );
  assert.deepEqual(basicRows.map(row => row.id), ['mechanical.basic.sketch'],
    'the Basic category filters to the real SKETCH row');
  assert.deepEqual(
    filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, 'mechanical.tab.sketch', 'SKETCH', tEn).filter(
      row => row.kind === 'command' && row.command === 'SKETCH',
    ),
    [],
    'the normal Sketch category does not inherit the simplified-only row',
  );

  for (const query of ['SKETCH', 'sketch', 'draw.kind.sketch', 'mechanical.basic.sketch']) {
    assert.equal(mechanicalHelpEntryMatches(entry, query, tEn), true, `${query} finds SKETCH`);
    assert.ok(
      filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, query, tEn)
        .some(row => row.id === entry.id),
      `${query} finds SKETCH in the full list`,
    );
  }
  assert.equal(mechanicalHelpEntryMatches(entry, en['draw.kind.sketch'], tEn), true,
    'the English label is searchable');
  assert.equal(mechanicalHelpEntryMatches(entry, zh['draw.kind.sketch'], tZh), true,
    'the Chinese label is searchable');

  assert.equal(en['draw.kind.sketch.hint'], undefined, 'the catalog has no SKETCH hint');
  assert.equal(zh['draw.kind.sketch.hint'], undefined, 'both locales have no SKETCH hint');
  assert.equal(mechanicalHelpHintText(tEn, entry), null, 'the missing hint is hidden');
  assert.equal(mechanicalHelpHintText(tZh, entry), null);
  assert.equal(
    mechanicalHelpEntryMatches(entry, 'draw.kind.sketch.hint', tEn),
    false,
    'the raw missing hint key never matches',
  );
  assert.deepEqual(
    filterMechanicalHelpEntries(MECHANICAL_HELP_ENTRIES, MECHANICAL_HELP_ALL, 'draw.kind.sketch.hint', tEn),
    [],
  );
});

test('the real Help Center entry, candidate and visible hint counts stay in sync', async () => {
  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const tEn = localizer(en);
  const tZh = localizer(zh);
  const rows = sourceRows();
  const explicit = rows.filter(row => row.explicit);
  const candidates = rows.filter(row => !row.explicit);
  const backed = candidates.filter(row => typeof en[row.hintKey] === 'string');
  const visible = MECHANICAL_HELP_ENTRIES.filter(entry => mechanicalHelpHintText(tEn, entry) !== null);
  const visibleZh = MECHANICAL_HELP_ENTRIES.filter(entry => mechanicalHelpHintText(tZh, entry) !== null);

  assert.equal(rows.length, 172, 'the real deduplicated source yields 172 rows');
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 172, 'the exported Help Center keeps all 172 rows');
  assert.equal(explicit.length, 37, '37 first rows carry their own hintKey');
  assert.equal(candidates.length, 135, '135 first rows fall back to their naming candidate');
  assert.equal(backed.length, 10, 'ten naming candidates are backed by the real catalog');
  assert.equal(visible.length, 47, '47 rows display a real hint (37 explicit + 10 fallback)');
  assert.equal(
    MECHANICAL_HELP_ENTRIES.filter(
      entry => entry.hintKey !== null && mechanicalHelpHintText(tEn, entry) === null,
    ).length,
    125,
    '125 candidates are absent and stay hidden',
  );
  assert.deepEqual(
    visibleZh.map(entry => entry.id),
    visible.map(entry => entry.id),
    'both locales show the same hints',
  );
  assert.equal(visible.some(entry => entry.kind === 'command' && entry.command === 'SKETCH'), false,
    'SKETCH contributes no visible hint row');
  assert.deepEqual(MECHANICAL_HELP_ENTRIES.map(entry => entry.id), rows.map(row => row.id),
    'the exported rows preserve the source traversal order');
});

test('SKETCH runs through the shared shell admission and adds no command, IPC, storage or i18n key', async () => {
  const entry = mechanicalHelpEntryFor('command', 'SKETCH');
  assert.ok(entry && entry.kind === 'command');
  assert.equal(mechanicalHelpEntryEnabled(entry, () => true), true,
    'SKETCH is enabled when the shared admission allows it');
  assert.equal(mechanicalHelpEntryEnabled(entry, command => command !== 'SKETCH'), false,
    'SKETCH is gated by the shared command admission');

  const dialog = await readModule('domains/mechanical/MechanicalHelpCenter.tsx');
  assert.ok(dialog.includes('shell.runCommand(entry.command)'),
    'Run dispatches the entry command through the shared shell');
  assert.ok(dialog.includes('mechanicalHelpEntryEnabled(entry, shell.canCommand)'),
    'Run remains behind the shared admission');
  assert.equal(dialog.includes('SKETCH'), false, 'the dialog hard-codes no SKETCH row');

  const catalogRow = COMMAND_CATALOG.find(item => item.id === 'SKETCH');
  assert.ok(catalogRow, 'SKETCH is a pre-existing real command');
  assert.equal(catalogRow.labelKey, 'draw.kind.sketch');
  assert.equal(catalogRow.icon, 'spline');

  const help = await readModule('domains/mechanical/mechanical-help.ts');
  const ribbon = await readModule('domains/mechanical/ribbon.ts');
  for (const [label, source] of [['mechanical-help.ts', help], ['ribbon.ts', ribbon]]) {
    for (const banned of [
      'invoke(',
      "'cad_command'",
      '@tauri-apps',
      'queueCadCommand',
      'localStorage',
      'sessionStorage',
      'indexedDB',
      'fetch(',
      'WebSocket',
    ]) {
      assert.equal(source.includes(banned), false, `${label} adds no ${banned}`);
    }
  }

  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  assert.equal(en['draw.kind.sketch'], 'Sketch (SKETCH)');
  assert.equal(zh['draw.kind.sketch'], '草图（SKETCH）');
  assert.equal(en['mechanical.tab.basic_modeling_tools'], 'Basic Modeling Tools');
  assert.equal(zh['mechanical.tab.basic_modeling_tools'], '基本建模工具');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort(), 'the catalog key sets stay aligned');
});
