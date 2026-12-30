// Parametric-set grouping for the BIM Properties palette.
//
// The pure model splits the host's `groupSelectionRows` output (or a raw row
// list) into pset sub-blocks using the label's leading `{pset}.` prefix, while
// plain rows keep their group, order and position. Inside a pset block the
// visible row label omits the redundant prefix and keeps the full source name
// for the tooltip/accessible name. The component source contract pins that
// each pset renders its own data-text heading, editable rows and the Type
// Selector/type-parameter sections stay intact, and the CSS contract pins a
// compact scoped heading that leaves the 22px rows untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  EMPTY_BIM_PSET_COLLAPSED,
  bimPsetCollapseKey,
  bimPsetIsCollapsed,
  bimPsetSectionId,
  bimPsetSetCollapsed,
  bimPsetToggleCollapsed,
  bimPsetTitle,
  groupBimPsetRows,
  isBimPsetRow,
  psetParameterLabel,
} from '../src/domains/bim/properties-groups.ts';
import { groupSelectionRows } from '../src/domains/bim/dock-model.ts';
import { readCatalog, readModule } from './helpers.ts';

function row(overrides = {}) {
  return {
    key: 'bim.pset.0.0',
    label: 'Identity Data.Category',
    value: 'Wall',
    group: 'bim',
    mixed: false,
    editable: false,
    kind: 'text',
    options: [],
    ...overrides,
  };
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function declarations(css, selector) {
  const pattern = new RegExp(`(?:^|\\n)\\s*${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const out = {};
  let match;
  while ((match = pattern.exec(css)) !== null) {
    const body = match[1].replace(/\/\*[\s\S]*?\*\//g, '');
    for (const part of body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function propertiesBlock(css) {
  const start = css.indexOf('/* Properties');
  const end = css.indexOf('/* Project Browser');
  assert.ok(start >= 0 && end > start, 'the Properties block is delimited in dock.css');
  return css.slice(start, end);
}

test('pset rows are grouped under the label prefix while plain rows stay in place', () => {
  const rows = [
    row({ key: 'bim_category', label: undefined }),
    row({ key: 'bim_name', label: undefined }),
    row({ key: 'bim.pset.0.0', label: 'Identity Data.Category' }),
    row({ key: 'bim.pset.0.1', label: 'Identity Data.Name' }),
    row({ key: 'bim.pset.1.0', label: 'Dimensions.Thickness' }),
    row({ key: 'bim_evidence', label: undefined }),
  ];
  const groups = groupBimPsetRows([{ group: 'bim', rows }]);
  assert.equal(groups.length, 1);
  assert.equal(groups[0].group, 'bim');
  assert.deepEqual(
    groups[0].blocks.map(block => block.pset),
    [null, 'Identity Data', 'Dimensions', null],
  );
  assert.deepEqual(groups[0].blocks[0].rows.map(item => item.key), [
    'bim_category', 'bim_name',
  ]);
  assert.deepEqual(groups[0].blocks[1].rows.map(item => item.key), [
    'bim.pset.0.0', 'bim.pset.0.1',
  ]);
  assert.deepEqual(groups[0].blocks[2].rows.map(item => item.key), ['bim.pset.1.0']);
  assert.deepEqual(groups[0].blocks[3].rows.map(item => item.key), ['bim_evidence']);
  // The model returns the host row objects by reference, never rewritten.
  assert.equal(groups[0].blocks[1].rows[0], rows[2]);
  assert.equal(rows.length, 6);
});

test('rows of one pset stay contiguous and ordered when the host interleaves them', () => {
  const rows = [
    row({ key: 'a1', label: 'PsetA.One' }),
    row({ key: 'plain', label: undefined }),
    row({ key: 'a2', label: 'PsetA.Two' }),
    row({ key: 'b1', label: 'PsetB.One' }),
    row({ key: 'a3', label: 'PsetA.Three' }),
  ];
  const groups = groupBimPsetRows([{ group: 'bim', rows }]);
  assert.deepEqual(groups[0].blocks.map(block => block.pset), ['PsetA', null, 'PsetB']);
  assert.deepEqual(groups[0].blocks[0].rows.map(item => item.key), ['a1', 'a2', 'a3']);
  assert.deepEqual(groups[0].blocks[1].rows.map(item => item.key), ['plain']);
  assert.deepEqual(groups[0].blocks[2].rows.map(item => item.key), ['b1']);
});

test('non-pset groups keep their own order, headings and rows', () => {
  const groups = groupBimPsetRows([
    {
      group: 'entity',
      rows: [
        row({ key: 'type', group: 'entity', label: undefined }),
        row({ key: 'layer', group: 'entity', label: undefined }),
      ],
    },
    {
      group: 'geometry',
      rows: [row({ key: 'length', group: 'geometry', label: undefined, mixed: true, value: null })],
    },
  ]);
  assert.deepEqual(groups.map(group => group.group), ['entity', 'geometry']);
  assert.deepEqual(groups[0].blocks.map(block => block.pset), [null]);
  assert.deepEqual(groups[0].blocks[0].rows.map(item => item.key), ['type', 'layer']);
  assert.deepEqual(groups[1].blocks.map(block => block.pset), [null]);
  assert.deepEqual(groups[1].blocks[0].rows.map(item => item.key), ['length']);
});

test('pset rows without a usable label fall back to the original group', () => {
  const rows = [
    row({ key: 'bim.pset.0.0', label: undefined }),
    row({ key: 'bim.pset.0.1', label: '' }),
    row({ key: 'bim.pset.0.2', label: 'NoDot' }),
    row({ key: 'bim.pset.0.3', label: '.LeadingDot' }),
    row({ key: 'bim.pset.0.4', label: 'Pset.Name' }),
  ];
  const groups = groupBimPsetRows([{ group: 'bim', rows }]);
  assert.deepEqual(groups[0].blocks.map(block => block.pset), [null, 'Pset']);
  assert.deepEqual(groups[0].blocks[0].rows.map(item => item.key), [
    'bim.pset.0.0', 'bim.pset.0.1', 'bim.pset.0.2', 'bim.pset.0.3',
  ]);
  assert.deepEqual(groups[0].blocks[1].rows.map(item => item.key), ['bim.pset.0.4']);
});

test('a dotted source label without the pset key prefix still groups as a pset', () => {
  const rows = [
    row({ key: 'layer', group: 'entity', label: 'Pset.Wall' }),
    row({ key: 'color', group: 'entity', label: undefined }),
  ];
  const groups = groupBimPsetRows([{ group: 'entity', rows }]);
  assert.deepEqual(groups[0].blocks.map(block => block.pset), ['Pset', null]);
  assert.deepEqual(groups[0].blocks[0].rows.map(item => item.key), ['layer']);
  assert.deepEqual(groups[0].blocks[1].rows.map(item => item.key), ['color']);
});

test('empty inputs, empty groups and label parsing edge cases stay honest', () => {
  assert.deepEqual(groupBimPsetRows([]), []);
  assert.deepEqual(groupBimPsetRows([{ group: 'bim', rows: [] }]), []);
  assert.equal(bimPsetTitle({ key: 'x', label: 'A.B.C' }), 'A');
  assert.equal(bimPsetTitle({ key: 'x', label: 'Identity Data.Category' }), 'Identity Data');
  assert.equal(bimPsetTitle({ key: 'x', label: ' .Category' }), null);
  assert.equal(bimPsetTitle({ key: 'x', label: 'NoDot' }), null);
  assert.equal(bimPsetTitle({ key: 'x', label: '.Leading' }), null);
  assert.equal(bimPsetTitle({ key: 'x', label: '' }), null);
  assert.equal(bimPsetTitle({ key: 'x', label: null }), null);
  assert.equal(bimPsetTitle({ key: 'x' }), null);
  assert.equal(isBimPsetRow({ key: 'bim.pset.0.0' }), true);
  assert.equal(isBimPsetRow({ key: 'layer', label: 'Pset.Wall' }), true);
  assert.equal(isBimPsetRow({ key: 'layer' }), false);
});

test('pset parameter labels drop only the owning pset prefix and keep the full source name', () => {
  assert.deepEqual(
    psetParameterLabel({ label: 'Identity Data.Category' }, 'Identity Data'),
    { display: 'Category', full: 'Identity Data.Category' },
  );
  // Repeated dots: only the first matching prefix is removed.
  assert.deepEqual(
    psetParameterLabel({ label: 'Pset.A.B' }, 'Pset'),
    { display: 'A.B', full: 'Pset.A.B' },
  );
  // A pset name that itself contains a dot still matches its exact prefix.
  assert.deepEqual(
    psetParameterLabel({ label: 'A.B.C' }, 'A.B'),
    { display: 'C', full: 'A.B.C' },
  );
  // Empty remainder, no dot, another pset and a bare set name stay verbatim.
  for (const label of ['Pset.', 'NoDot', 'Other.Value', 'Pset']) {
    assert.deepEqual(
      psetParameterLabel({ label }, 'Pset'),
      { display: label, full: label },
    );
  }
  assert.deepEqual(
    psetParameterLabel({ label: '.Leading' }, 'Pset'),
    { display: '.Leading', full: '.Leading' },
  );
  // Non-pset rows keep their source label unchanged.
  for (const pset of [null, undefined, '']) {
    assert.deepEqual(
      psetParameterLabel({ label: 'Pset.Value' }, pset),
      { display: 'Pset.Value', full: 'Pset.Value' },
    );
  }
  // A missing source label stays missing; the component keeps the catalog fallback.
  assert.deepEqual(psetParameterLabel({}, 'Pset'), { display: null, full: null });
  assert.deepEqual(psetParameterLabel({ label: null }, 'Pset'), { display: null, full: null });
  assert.deepEqual(psetParameterLabel({ label: undefined }, 'Pset'), { display: null, full: null });
  // A row without a string label field (including non-object input) stays missing.
  assert.deepEqual(psetParameterLabel({ label: 42 }, 'Pset'), { display: null, full: null });
  assert.deepEqual(psetParameterLabel(null, 'Pset'), { display: null, full: null });
  assert.deepEqual(psetParameterLabel('Pset.Value', 'Pset'), { display: null, full: null });
  // The input row is never rewritten.
  const source = row({ key: 'bim.pset.0.0', label: 'Dimensions.Width' });
  assert.deepEqual(
    psetParameterLabel(source, 'Dimensions'),
    { display: 'Width', full: 'Dimensions.Width' },
  );
  assert.equal(source.label, 'Dimensions.Width');
  assert.equal(source.key, 'bim.pset.0.0');
});

test('the row-list input matches the grouped input and preserves mixed/editable rows', () => {
  const rows = [
    row({ key: 'bim_category', group: 'bim', label: undefined }),
    row({
      key: 'bim.pset.0.0',
      group: 'bim',
      label: 'Dimensions.Width',
      value: null,
      mixed: true,
      editable: true,
    }),
    row({
      key: 'bim.pset.0.1',
      group: 'bim',
      label: 'Dimensions.Height',
      value: '3.5',
      editable: true,
      kind: 'number',
    }),
    row({ key: 'layer', group: 'entity', label: undefined }),
  ];
  assert.deepEqual(groupBimPsetRows(rows), groupBimPsetRows(groupSelectionRows(rows)));
  const groups = groupBimPsetRows(rows);
  assert.deepEqual(groups.map(group => group.group), ['bim', 'entity']);
  const psetRows = groups[0].blocks[1].rows;
  assert.equal(psetRows[0], rows[1]);
  assert.equal(psetRows[0].mixed, true);
  assert.equal(psetRows[0].value, null);
  assert.equal(psetRows[0].editable, true);
  assert.equal(psetRows[1].editable, true);
  assert.equal(psetRows[1].kind, 'number');
});

test('the same pset across different host groups stays under its own group heading', () => {
  const groups = groupBimPsetRows([
    {
      group: 'entity',
      rows: [
        row({ key: 'layer', group: 'entity', label: undefined }),
        row({ key: 'bim.pset.0.0', group: 'entity', label: 'PsetA.X' }),
      ],
    },
    {
      group: 'bim',
      rows: [row({ key: 'bim.pset.1.0', group: 'bim', label: 'PsetA.Y' })],
    },
  ]);
  assert.deepEqual(groups.map(group => group.group), ['entity', 'bim']);
  assert.deepEqual(groups[0].blocks.map(block => block.pset), [null, 'PsetA']);
  assert.deepEqual(groups[1].blocks.map(block => block.pset), ['PsetA']);
  assert.notEqual(groups[0].blocks[1], groups[1].blocks[0]);
});

test('pset collapse state is per group and pset, defaulting to expanded', () => {
  const initial = EMPTY_BIM_PSET_COLLAPSED;
  assert.equal(bimPsetIsCollapsed(initial, 'bim', 'Identity Data'), false);
  assert.equal(bimPsetIsCollapsed(initial, 'entity', 'Identity Data'), false);
  const collapsed = bimPsetToggleCollapsed(initial, 'bim', 'Identity Data');
  assert.notEqual(collapsed, initial);
  assert.equal(bimPsetIsCollapsed(collapsed, 'bim', 'Identity Data'), true);
  // The same pset name under another host group keeps its own key.
  assert.equal(bimPsetIsCollapsed(collapsed, 'entity', 'Identity Data'), false);
  // Other psets in the same group stay expanded.
  assert.equal(bimPsetIsCollapsed(collapsed, 'bim', 'Dimensions'), false);
  const two = bimPsetToggleCollapsed(collapsed, 'bim', 'Dimensions');
  assert.equal(bimPsetIsCollapsed(two, 'bim', 'Identity Data'), true);
  assert.equal(bimPsetIsCollapsed(two, 'bim', 'Dimensions'), true);
  // Expanding one leaves the other folded, and repeats toggle it back.
  const expanded = bimPsetToggleCollapsed(two, 'bim', 'Identity Data');
  assert.equal(bimPsetIsCollapsed(expanded, 'bim', 'Identity Data'), false);
  assert.equal(bimPsetIsCollapsed(expanded, 'bim', 'Dimensions'), true);
  assert.equal(
    bimPsetIsCollapsed(bimPsetToggleCollapsed(expanded, 'bim', 'Dimensions'), 'bim', 'Dimensions'),
    false,
  );
  // Input states are never mutated.
  assert.equal(bimPsetIsCollapsed(initial, 'bim', 'Identity Data'), false);
  assert.equal(bimPsetIsCollapsed(collapsed, 'bim', 'Identity Data'), true);
  assert.equal(bimPsetIsCollapsed(two, 'bim', 'Dimensions'), true);
  // A request that changes nothing returns the same state reference.
  assert.equal(bimPsetSetCollapsed(initial, 'bim', 'Identity Data', false), initial);
  assert.equal(bimPsetSetCollapsed(collapsed, 'bim', 'Identity Data', true), collapsed);
  assert.equal(bimPsetIsCollapsed(
    bimPsetSetCollapsed(initial, 'bim', 'Identity Data', true),
    'bim',
    'Identity Data',
  ), true);
  // The NUL separator keeps punctuation-heavy names from colliding.
  assert.equal(bimPsetCollapseKey('g', 'P'), 'g\u0000P');
  assert.notEqual(
    bimPsetCollapseKey('a', 'b:c'),
    bimPsetCollapseKey('a:b', 'c'),
  );
});

test('pset parameter-list ids are deterministic, unique and id-safe', () => {
  const id = bimPsetSectionId('bim', 'Identity Data', 2);
  assert.match(id, /^[A-Za-z0-9_-]+$/);
  assert.notEqual(id, bimPsetSectionId('bim', 'Identity Data', 3));
  assert.notEqual(id, bimPsetSectionId('entity', 'Identity Data', 2));
  assert.notEqual(
    bimPsetSectionId('bim', 'Identity Data', 0),
    bimPsetSectionId('bim', 'Dimensions', 0),
  );
  // Names with spaces, quotes, angle brackets or non-ASCII stay id-safe.
  for (const pset of ['A B', 'A"B', 'Pset<1>', 'Ünïcode', '']) {
    const value = bimPsetSectionId('g', pset, 1);
    assert.match(value, /^[A-Za-z0-9_-]+$/);
  }
  // Distinct inputs stay distinct even after the encoding.
  assert.notEqual(bimPsetSectionId('g', 'a b', 0), bimPsetSectionId('g', 'a-b', 0));
  assert.equal(bimPsetSectionId('bim', 'P', -1), bimPsetSectionId('bim', 'P', 0));
});

test('the properties body renders pset headings as pure source data', async () => {
  const source = await readModule('domains/bim/properties-body.tsx');
  const model = await readModule('domains/bim/properties-groups.ts');

  for (const imported of [
    'EMPTY_BIM_PSET_COLLAPSED',
    'bimPsetIsCollapsed',
    'bimPsetSectionId',
    'bimPsetToggleCollapsed',
    'groupBimPsetRows',
    'psetParameterLabel',
  ]) {
    assert.ok(source.includes(imported), `the properties body imports ${imported}`);
  }
  assert.ok(source.includes("from './properties-groups.ts'"));
  assert.ok(source.includes('groupBimPsetRows(groupSelectionRows(selection.rows))'));
  assert.match(source, /group\.blocks\.map\(\(block, index\) =>/);
  assert.match(source, /<h5 className="bim-dock__pset-title">/);
  // The heading stays an h5 band but wraps a real toggle button with the
  // existing source-text title and a chevron that follows the state.
  assert.ok(source.includes('type="button"'));
  assert.ok(source.includes('className="bim-dock__pset-toggle"'));
  assert.ok(source.includes('aria-expanded={!collapsed}'));
  assert.ok(source.includes('aria-controls={listId}'));
  assert.ok(source.includes('<span className="bim-dock__pset-label">{pset}</span>'));
  assert.ok(source.includes("<Icon name={collapsed ? 'chevronRight' : 'chevronDown'} size={11} />"));
  // Default expanded: the local state starts empty and is only toggled on click.
  assert.ok(source.includes('useState<BimPsetCollapsedState>'));
  assert.ok(source.includes('EMPTY_BIM_PSET_COLLAPSED'));
  assert.ok(source.includes('bimPsetToggleCollapsed('));
  assert.ok(source.includes('setCollapsedPsets(current => bimPsetToggleCollapsed('));
  assert.ok(source.includes('const collapsed = bimPsetIsCollapsed(collapsedPsets, group.group, pset)'));
  assert.ok(source.includes('const listId = bimPsetSectionId(group.group, pset, index)'));
  // A collapsed block renders no parameter rows; expanding renders them again
  // under the list id the button controls.
  assert.ok(source.includes('collapsed ? null : ('));
  assert.ok(source.includes('<li className="bim-dock__pset-body">'));
  assert.ok(source.includes('<ul className="bim-dock__pset-rows" id={listId}>'));
  assert.equal(/hidden\s*=/.test(source), false, 'collapsed pset rows are unrendered, not hidden');
  assert.equal(source.includes('localStorage'), false, 'collapse state is not persisted');
  assert.equal(source.includes('sessionStorage'), false, 'collapse state is not persisted');
  assert.equal(/t\([^)]*block\.pset/.test(source), false, 'the pset heading is data, not a catalog key');
  assert.equal(/bim\.dock\.properties\.[a-z_]*pset/.test(source), false, 'no new pset catalog key');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /Autodesk|Revit|RVT|AutoCAD/i);

  // Rows under a pset heading show the property part of `Pset.Property` while
  // the full source label stays available as the label tooltip/accessible name.
  assert.match(source, /function renderRow\(row: CadSelectionRow, pset: string \| null\)/);
  assert.ok(source.includes('const psetLabel = psetParameterLabel(row, pset)'));
  assert.ok(source.includes(
    'const display = psetLabel.display !== null && psetLabel.display !== \'\'',
  ));
  assert.ok(source.includes('const title = pset === null ? undefined : (psetLabel.full ?? undefined)'));
  assert.ok(source.includes('title={title}>{display}</span>'));
  assert.ok(source.includes('title={title}>{display}</label>'));
  assert.ok(source.includes('{block.rows.map(row => renderRow(row, pset))}'));
  // Non-pset rows keep rendering their own block with a null pset.
  assert.ok(source.includes('{block.rows.map(row => renderRow(row, null))}'));
  assert.ok(source.includes('placeholder={display}'));
  assert.ok(source.includes("t('properties.value.edit', { property: label })"));
  assert.ok(source.includes('aria-label={editLabel}'));

  for (const text of [model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /Autodesk|Revit|RVT|AutoCAD/i);
  }
  assert.doesNotMatch(model, /(?:^|\n)\s*import\s/);
  assert.doesNotMatch(model, /require\(|fetch\(|invoke\(|XMLHttpRequest/);
  assert.doesNotMatch(model, /localStorage|sessionStorage|document\.|window\./);

  // Existing row editing, type selector, type-property editing and group title
  // hooks survive the block split unchanged.
  for (const snippet of [
    'className="bim-dock__group-title"',
    'className="bim-dock__group-label"',
    'className="bim-dock__row"',
    'className="bim-dock__row-label"',
    "'bim-dock__row-value',",
    'const label = bimPropertyLabel(t, row)',
    'const editor = bimPropertyEditor(row, t)',
    'const value = selectionValue(row)',
    'bim-dock__row-edit-field',
    'bim-dock__row-edit-error',
    '<select',
    '<input',
    'onBlur={() => blurRow(row)}',
    'void submitRow(row)',
    '<TypeSelector',
    'typeSelectorOptions(bimFamiliesOf(shell.status))',
    'typeSelectorCommand(selection.family, selection.type)',
    'typeInfo.parameters.map(parameter =>',
    'bim-dock__type-param-apply',
    "onClick={() => shell.runAction(SHELL_ACTIONS.properties)}",
  ]) {
    assert.ok(source.includes(snippet), `properties body keeps ${snippet}`);
  }

  // Existing catalog keys stay resolved; the pset heading adds none.
  const keys = [...new Set(
    [...source.matchAll(/t\('(bim\.dock\.properties\.[a-z_]+)'/g)].map(match => match[1]),
  )].sort();
  assert.deepEqual(keys, [
    'bim.dock.properties.count',
    'bim.dock.properties.instance',
    'bim.dock.properties.mixed',
    'bim.dock.properties.no_rows',
    'bim.dock.properties.no_selection',
    'bim.dock.properties.open',
    'bim.dock.properties.type',
    'bim.dock.properties.type_pending',
    'bim.dock.properties.type_selector',
    'bim.dock.properties.type_selector_pending',
    'bim.dock.properties.type_selector_value',
  ]);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} keeps ${key}`);
    }
  }
});

test('the pset heading is a compact scoped band that leaves 22px rows intact', async () => {
  const css = await readModule('domains/bim/dock.css');
  const props = propertiesBlock(css);
  const title = declarations(props, '.bim-dock__pset-title');
  assert.equal(title['font-size'], '11px');
  assert.equal(title['font-weight'], '600');
  assert.equal(title.color, '#666666');
  assert.equal(title.margin, '0');
  assert.equal(title.padding, '0 6px 0 9px');
  assert.equal(title['border-left'], '2px solid var(--bim-dock-props-group-edge)');
  assert.equal(title.background, '#f7f7f7');
  assert.equal(title['line-height'], '1.4');
  assert.equal(title['text-overflow'], 'ellipsis');
  assert.equal(title['white-space'], 'nowrap');

  // The toggle fills the band, is transparent and keeps a >=22px hit area.
  const toggle = declarations(props, '.bim-dock__pset-toggle');
  assert.equal(toggle.display, 'flex');
  assert.equal(toggle['align-items'], 'center');
  assert.equal(toggle.width, '100%');
  assert.equal(toggle['min-height'], '22px');
  assert.equal(toggle.margin, '0');
  assert.equal(toggle.padding, '0');
  assert.equal(toggle.border, '0');
  assert.equal(toggle.background, 'transparent');
  assert.equal(toggle.color, 'inherit');
  assert.equal(toggle['font-size'], '11px');
  assert.equal(toggle['font-weight'], '600');
  assert.equal(toggle['text-align'], 'left');
  assert.equal(toggle.cursor, 'pointer');
  assert.equal(declarations(props, '.bim-dock__pset-toggle:hover').background, '#efefef');
  const focus = declarations(props, '.bim-dock__pset-toggle:focus-visible');
  assert.equal(focus.outline, '2px solid var(--focus)');

  // The chevron never shrinks; the title ellipsizes beside it.
  const chevron = declarations(props, '.bim-dock__pset-toggle .icon');
  assert.equal(chevron.flex, 'none');
  assert.equal(chevron.color, '#5c5c5c');
  const label = declarations(props, '.bim-dock__pset-label');
  assert.equal(label['flex'], '1 1 auto');
  assert.equal(label['min-width'], '0');
  assert.equal(label['overflow'], 'hidden');
  assert.equal(label['text-overflow'], 'ellipsis');
  assert.equal(label['white-space'], 'nowrap');

  // The controlled parameter list keeps the white column layout.
  const body = declarations(props, '.bim-dock__pset-body');
  assert.equal(body.margin, '0');
  assert.equal(body.padding, '0');
  assert.equal(body['list-style'], 'none');
  const list = declarations(props, '.bim-dock__pset-rows');
  assert.equal(list.display, 'flex');
  assert.equal(list['flex-direction'], 'column');
  assert.equal(list['list-style'], 'none');
  assert.equal(list.background, '#ffffff');

  const row = declarations(props, '.bim-dock__row');
  assert.equal(row['min-height'], '22px');
  assert.equal(row['grid-template-columns'], 'minmax(84px, 52%) minmax(0, 1fr)');
  assert.equal(/(?:Autodesk|Revit|RVT|AutoCAD)/i.test(props), false);
  assert.equal(/[\u4e00-\u9fff]/.test(props), false);
});
