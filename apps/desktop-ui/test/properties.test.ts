// Properties palette contract: the wire parser, the machine-key label set, the
// grouped inspector's structure, and every entry point that opens it.
//
// The pure view/write model has its own suite (`properties-view.test.mjs`).
// This file keeps the host-facing half: what `cad_status.selection` may contain,
// that no emitted key ships unlabeled, and that the rendered palette edits
// locally-until-commit instead of writing per keystroke.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { parseSelection } from '../src/cad/selection-wire.ts';
import { propertyGroupLabel, propertyRowLabel } from '../src/properties/property-labels.ts';
import { propertyRowView } from '../src/properties/properties-view.ts';
import { queueCadCommand } from '../src/cad/cad-command.ts';
import { admitCommandText, isSupportedCommand } from '../src/commands/commands.ts';
import { createTranslator } from '../src/i18n.ts';
import { isPropertiesCommand } from '../src/properties/properties.ts';
import { RIBBON_TABS } from '../src/ribbon/ribbon-model.ts';
import { readCatalog, readCss, readMobileCss, readModule, readShellSource } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const t = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

// --- labels ------------------------------------------------------------

test('an unknown machine key is shown by its raw key, never a fabricated label', () => {
  assert.equal(propertyRowLabel(t, 'future_key'), 'future_key');
});

test('property groups have catalog labels and unknown groups stay raw', () => {
  // The selected-object identity/display section is AutoCAD 2024's General.
  assert.equal(propertyGroupLabel(t, 'entity'), zh['properties.group.general']);
  assert.equal(propertyGroupLabel(tEn, 'entity'), en['properties.group.general']);
  assert.equal(zh['properties.group.general'], '常规');
  assert.equal(en['properties.group.general'], 'General');
  assert.equal(propertyGroupLabel(t, 'geometry'), zh['properties.group.geometry']);
  assert.equal(propertyGroupLabel(t, 'text'), zh['properties.group.text']);
  assert.equal(propertyGroupLabel(t, 'display'), zh['properties.group.display']);
  assert.equal(propertyGroupLabel(t, 'bim'), zh['properties.group.bim']);
  assert.equal(propertyGroupLabel(t, 'param'), zh['properties.group.param']);
  assert.equal(propertyGroupLabel(tEn, 'display'), en['properties.group.display']);
  assert.equal(propertyGroupLabel(tEn, 'bim'), en['properties.group.bim']);
  assert.equal(propertyGroupLabel(tEn, 'param'), en['properties.group.param']);
  assert.equal(propertyGroupLabel(t, 'future_group'), 'future_group');
});

test('linetype_scale has a catalog label for the General row', () => {
  assert.equal(propertyRowLabel(t, 'linetype_scale'), zh['properties.row.linetype_scale']);
  assert.equal(propertyRowLabel(tEn, 'linetype_scale'), en['properties.row.linetype_scale']);
});

test('the read-only text formatting rows are labeled in both catalogs', () => {
  // The five rows the selection extractor adds for a Text entity.
  const expected = {
    rotation: ['旋转', 'Rotation'],
    attachment: ['附着', 'Attachment'],
    width_factor: ['宽度因子', 'Width factor'],
    line_spacing: ['行距', 'Line spacing'],
    wrap_width: ['换行宽度', 'Wrap width'],
  };
  for (const [key, [zhLabel, enLabel]] of Object.entries(expected)) {
    assert.equal(propertyRowLabel(t, key), zh[`properties.row.${key}`], `${key} zh branch`);
    assert.equal(propertyRowLabel(tEn, key), en[`properties.row.${key}`], `${key} en branch`);
    assert.equal(zh[`properties.row.${key}`], zhLabel);
    assert.equal(en[`properties.row.${key}`], enLabel);
    // No commercial product name in the user-visible copy.
    assert.ok(!/AutoCAD|2024/i.test(zh[`properties.row.${key}`]));
    assert.ok(!/AutoCAD|2024/i.test(en[`properties.row.${key}`]));
  }
});

test('a dynamic row shows its source label verbatim instead of the machine key', () => {
  const view = propertyRowView({
    key: 'bim.pset.0.0',
    label: 'Pset_WallCommon.IsExternal',
    value: 'true',
    group: 'bim',
    mixed: false,
    editable: false,
    kind: 'bool',
    options: [],
  }, t);
  // Source data is never translated: the label is what the import declared.
  assert.equal(view.label, 'Pset_WallCommon.IsExternal');
  assert.notEqual(view.label, propertyRowLabel(t, 'bim.pset.0.0'));
});

test('a parameter row keeps its source name and stays editable', () => {
  const view = propertyRowView({
    key: 'param.r',
    label: 'r',
    value: '20',
    group: 'param',
    mixed: false,
    editable: true,
    kind: 'number',
    options: [],
  }, t);
  // The parameter name is document data, so it is shown verbatim, not by key.
  assert.equal(view.label, 'r');
  assert.equal(view.group, 'param');
  assert.equal(view.editor, 'number');
  assert.equal(view.editable, true);
  assert.notEqual(view.label, propertyRowLabel(t, 'param.r'));
});

test('a row without a label falls back to its catalog label', () => {
  const view = propertyRowView({
    key: 'layer',
    value: '0 (0)',
    group: 'entity',
    mixed: false,
    editable: true,
    kind: 'enum',
    options: ['0'],
  }, t);
  assert.equal(view.label, zh['properties.row.layer']);
});

test('a dynamic source label carries no CJK copy', () => {
  const cjk = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
  const view = propertyRowView({
    key: 'bim.pset.0.0',
    label: 'Pset_WallCommon.IsExternal',
    value: 'true',
    group: 'bim',
    mixed: false,
    editable: false,
    kind: 'bool',
    options: [],
  }, t);
  assert.ok(!cjk.test(view.label), 'the label is source data, not localized copy');
});

// --- wire --------------------------------------------------------------

// The wire block for two selected objects sharing a layer: `id` is mixed (no
// value), `layer` keeps its one real value and the real layer table as options.
const twoEntityWire = {
  count: 2,
  empty: false,
  rows: [
    { key: 'id', value: null, group: 'entity', mixed: true, editable: false, kind: 'text', options: [] },
    { key: 'layer', value: '0 (0)', group: 'entity', mixed: false, editable: true, kind: 'enum', options: ['0', 'WALLS'] },
  ],
  mixedKeys: ['id'],
  text: null,
  text_multiline: false,
};

test('parseSelection accepts a multi-selection wire sample and returns it unchanged', () => {
  assert.equal(parseSelection(twoEntityWire), twoEntityWire);
});

test('parseSelection accepts a single-selection row set only with the full metadata', () => {
  const single = {
    count: 1,
    empty: false,
    rows: [
      { key: 'id', value: '1', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
      { key: 'layer', value: '0 (0)', group: 'entity', mixed: false, editable: true, kind: 'enum', options: ['0'] },
    ],
    mixedKeys: [],
    text: null,
    text_multiline: false,
  };
  assert.equal(parseSelection(single), single);
});

test('parseSelection carries an optional source label for dynamic rows', () => {
  const dynamic = {
    count: 1,
    empty: false,
    rows: [
      {
        key: 'bim.pset.0.0',
        label: 'Pset_WallCommon.IsExternal',
        value: 'true',
        group: 'bim',
        mixed: false,
        editable: false,
        kind: 'bool',
        options: [],
      },
    ],
    mixedKeys: [],
    text: null,
    text_multiline: false,
  };
  assert.equal(parseSelection(dynamic), dynamic);
  // A static row omits the key entirely; that is valid, not a missing field.
  assert.equal(parseSelection(twoEntityWire), twoEntityWire);
  // A blank label is a contract violation: it names nothing.
  assert.throws(
    () => parseSelection({
      ...dynamic,
      rows: [{ ...dynamic.rows[0], label: '' }],
    }),
    /CAD_STATUS_INVALID/,
  );
});

test('parseSelection rejects genuinely malformed selection payloads', () => {
  const clone = value => JSON.parse(JSON.stringify(value));
  const broken = [
    // A value and the mixed marker disagree.
    { ...clone(twoEntityWire), rows: [{ ...clone(twoEntityWire).rows[0], value: '1' }], mixedKeys: ['id'] },
    // `mixedKeys` drifts from the rows.
    { ...clone(twoEntityWire), mixedKeys: [] },
    // A mixed key on a single selection.
    { ...clone(twoEntityWire), count: 1 },
    // Rows without a selection.
    { ...clone(twoEntityWire), count: 0, empty: true },
    // Unknown editing kind.
    { ...clone(twoEntityWire), rows: [{ ...clone(twoEntityWire).rows[0], kind: 'color' }] },
    // Missing group.
    { ...clone(twoEntityWire), rows: [{ ...clone(twoEntityWire).rows[0], group: '' }] },
    // Non-string option.
    { ...clone(twoEntityWire), rows: [{ ...clone(twoEntityWire).rows[1], options: [0] }] },
  ];
  for (const value of broken) assert.throws(() => parseSelection(value), /CAD_STATUS_INVALID/);
  assert.throws(() => parseSelection(null), /CAD_STATUS_INVALID/);
});

test('every machine key emitted by cad-app::selection has a label in both catalogs', async () => {
  // Read the Rust sources of truth so a new row key cannot silently ship
  // unlabeled. The selection rows live in the `selection/` module directory
  // (identity/geometry/display) and the fixed BIM rows in `selection_bim.rs`, so
  // every file in both places is scanned — a further split must not let a key
  // escape this guard.
  const selectionDir = new URL('../../../crates/cad-app/src/selection/', import.meta.url);
  const selectionFiles = (await readdir(selectionDir)).filter(name => name.endsWith('.rs'));
  const sources = await Promise.all([
    ...selectionFiles.map(name => readFile(new URL(name, selectionDir), 'utf8')),
    readFile(new URL('../../../crates/cad-app/src/selection_bim.rs', import.meta.url), 'utf8'),
  ]);
  const keys = new Set(sources.flatMap(source => [...source.matchAll(/PropertyRow::new\(\s*"([a-z0-9_]+)"/g)].map(match => match[1])));
  assert.ok(keys.size > 30, `expected the selection modules to emit many row keys, saw ${keys.size}`);
  // The BIM keys are the reason the scan covers two files: assert they are here.
  for (const key of ['bim_category', 'bim_name', 'bim_level', 'bim_type', 'bim_material', 'bim_source', 'bim_evidence']) {
    assert.ok(keys.has(key), `the scan must cover ${key} (selection_bim.rs)`);
  }
  // Dynamic PSet rows build their key from a format string, not a literal, so
  // they are source data rather than a catalog key and never appear here.
  assert.ok(keys.has('bim_evidence'), 'static BIM rows are still scanned');
  assert.ok(!keys.has('bim_properties'), 'the PSet summary row is gone');
  for (const key of keys) {
    assert.equal(typeof zh[`properties.row.${key}`], 'string', `zh-CN missing properties.row.${key}`);
    assert.equal(typeof en[`properties.row.${key}`], 'string', `en missing properties.row.${key}`);
    // The switch must map the key to that catalog entry, not fall through to raw.
    assert.equal(propertyRowLabel(t, key), zh[`properties.row.${key}`], `no label mapped for ${key}`);
    assert.equal(propertyRowLabel(tEn, key), en[`properties.row.${key}`], `no en label mapped for ${key}`);
  }
});

// --- rendered palette --------------------------------------------------

test('the properties palette renders the real status block through the pure view', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('const selection = shell.status?.selection ?? null;'));
  assert.ok(source.includes('propertiesView(selection, t)'));
  assert.ok(source.includes("t('properties.panel')"));
  assert.ok(source.includes("t('properties.empty')"));
  assert.ok(source.includes("t('properties.close')"));
  assert.ok(source.includes("view.kind === 'empty'"));
  assert.ok(source.includes("view.kind === 'multi'"));
  assert.ok(source.includes('view.countLabel'));
  assert.ok(source.includes('view.mixedHelp'));
  // No fabricated rows: only the sections the view built are rendered.
  assert.ok(!source.includes('properties.clear_selection'));
  assert.ok(source.includes('section.label'));
});

test('a read-only row is a plain value, so no disabled input stands in for it', async () => {
  // The row editor (read-only value, inputs, select) is its own component.
  const source = await readModule('components/PropertiesRowEditor.tsx');
  const readonly = source.slice(
    source.indexOf("if (row.editor === 'value')"),
    source.indexOf("if (row.editor === 'select')"),
  );
  assert.ok(readonly.includes('properties__readonly'), 'read-only rows carry the value style');
  assert.ok(readonly.includes('{row.value}'), 'read-only rows show the host value');
  assert.ok(!readonly.includes('<input'), 'no input is rendered for a read-only row');
  assert.ok(!readonly.includes('<select'), 'no select is rendered for a read-only row');
  assert.ok(!readonly.includes('disabled'), 'a read-only row is not a disabled editor');
  assert.ok(
    source.indexOf('<input') > source.indexOf("if (row.editor === 'value')"),
    'every input lives below the read-only early return',
  );
  assert.ok(
    source.indexOf('<select') > source.indexOf("if (row.editor === 'value')"),
    'every select lives below the read-only early return',
  );
});

test('editors stage a local draft and commit only on Enter, blur or select change', async () => {
  // The row editor (read-only value, inputs, select) is its own component.
  const source = await readModule('components/PropertiesRowEditor.tsx');
  // Typing only writes the draft; the two field kinds use the same handler.
  const staged = 'onChange={event => onChange(row, event.target.value)}';
  assert.equal(source.split(staged).length - 1, 2, 'number and text fields stage only');
  // A blur and Enter commit; Escape drops the draft instead of blur-committing.
  assert.equal(source.split('onBlur={() => onCommit(row)}').length - 1, 2);
  assert.ok(source.includes("if (event.key === 'Enter')"));
  assert.ok(source.includes("if (event.key === 'Escape')"));
  assert.ok(source.includes('event.stopPropagation()'), 'Escape must not reach the global blur handler');
  // A select commits its own change, and is never left as a silent local edit.
  assert.ok(source.includes('onChange(row, value);'));
  assert.ok(source.includes('onCommit(row);'));
  // The row disables itself while its write is queued, but nothing else does.
  assert.ok(source.includes('const saving = entry.sent !== null;'));
  assert.equal(source.split('disabled={saving}').length - 1, 1, 'the select disables itself while queued');
  assert.ok(source.includes('disabled: saving,'), 'both text fields share the queued-row flag');
});

test('the palette writes through the shell, never a private IPC', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('shell.applySelectedProperty(check.key, check.value)'));
  assert.ok(!source.includes('invoke('), 'the palette never calls Tauri directly');
  assert.ok(!source.includes('cad_set_selected_property'), 'the IPC name lives in properties.mjs only');
  // The text editor stays a separate mounted component in every state.
  assert.ok(source.includes('<SelectionTextEditor />'));
});

test('a refusal is catalog copy with the raw code kept in the title', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('propertyEditMessage(code, t)'));
  assert.ok(source.includes('title={message.code}'));
  assert.ok(source.includes('role="alert"'));
});

test('a multi-selection says above the sections that a change applies to all objects', async () => {
  // The section-level hint stays in the palette, the per-row tooltip/placeholder
  // in the row editor.
  const source = [
    await readModule('components/PropertiesPalette.tsx'),
    await readModule('components/PropertiesRowEditor.tsx'),
  ].join('\n');
  assert.ok(source.includes('view.mixedHelp ? <p className="properties__hint">{view.mixedHelp}</p> : null'));
  // Each mixed editor repeats the same sentence as its tooltip.
  assert.ok(source.includes('const mixedTitle = row.mixed ? row.mixedHelp : null;'));
  assert.ok(source.includes('title={mixedTitle ?? undefined}'));
  // A mixed text/number row shows the same placeholder as its value until the
  // user types a real one (the select uses a placeholder option instead).
  // The mixed row still falls back to the shared placeholder text; TS spells the
  // same fallback as `null ?? undefined` instead of a ternary `: undefined` branch.
  assert.match(source, /placeholder: \(row\.mixed && entry\.draft === null \? row\.mixedText : null\) \?\? undefined/);
});

test('the Object Type display is a read-only combobox, not a fake dropdown', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  assert.ok(source.includes('<output'), 'the Object Type display is an output element');
  assert.ok(source.includes("'properties__context'"));
  assert.ok(source.includes('view.contextLabel'));
  assert.ok(source.includes("aria-label={t('properties.topbar.object_type')}"));
  assert.ok(source.includes('properties__context-label'));
  // The empty state's own copy still lives in the strip when nothing is selected;
  // a multi-selection's count comes from `countLabel` there and is not printed a
  // second time in the band below.
  assert.ok(source.includes("view.contextLabel ?? view.countLabel ?? t('properties.empty')"));
  assert.equal(source.includes('properties__count'), false, 'the count is not duplicated under the strip');
  // The read-only combobox announces its static role and never pretends to open
  // a list: no popup, no options, no click handler and no dropdown chevron.
  const strip = source.slice(source.indexOf('<output'), source.indexOf('</output>'));
  assert.ok(strip.includes('role="combobox"'));
  assert.ok(strip.includes('aria-readonly="true"'));
  assert.ok(!strip.includes('aria-haspopup'), 'no popup is advertised');
  assert.ok(!strip.includes('<option'));
  assert.ok(!strip.includes('<select'));
  assert.ok(!strip.includes('<button'));
  assert.ok(!strip.includes('onClick'));
  assert.ok(!strip.includes('chevronDown'), 'a non-interactive strip draws no dropdown chevron');
});

test('the topbar carries the official 2024 controls in order with a real PICKADD toggle', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  const topbarStart = source.indexOf('<div className="properties__topbar">');
  const topbarEnd = source.indexOf('className="palette__body properties__body"', topbarStart);
  assert.ok(topbarStart > 0 && topbarEnd > topbarStart, 'one topbar precedes the body');
  const topbar = source.slice(topbarStart, topbarEnd);
  // Official order: Object Type -> Toggle Value of PICKADD Sysvar -> Select
  // Objects -> Quick Select.
  const objectType = topbar.indexOf('<output');
  const pickadd = topbar.indexOf("t('properties.topbar.pickadd')");
  const selectObjects = topbar.indexOf("t('properties.topbar.select_objects')");
  const quickSelect = topbar.indexOf('onClick={openQuickSelect}');
  assert.ok(objectType > 0, 'Object Type first');
  assert.ok(pickadd > objectType, 'PICKADD follows Object Type');
  assert.ok(selectObjects > pickadd, 'Select Objects follows PICKADD');
  assert.ok(quickSelect > selectObjects, 'Quick Select last');
  // PICKADD is a real host-backed toggle: it reads the live systemVariables row,
  // writes the documented SETVAR line, shows the echoed value and only falls
  // back to pending/disabled when the host reports no valid value or the line
  // is not admitted.
  assert.ok(source.includes("import { pickAddAdds, pickAddStatus, pickAddToggleCommand } from '../properties/pickadd.ts';"));
  assert.ok(source.includes('const pickAdd = pickAddStatus(shell.status);'));
  assert.ok(source.includes('const pickAddCommand = pickAddToggleCommand(pickAdd);'));
  assert.ok(source.includes('const pickAddAdmitted = pickAddCommand !== null && shell.canCommand(pickAddCommand);'));
  const pickaddBlock = topbar.slice(pickadd, selectObjects);
  assert.ok(pickaddBlock.includes('onClick={pickAddCommand === null'));
  assert.ok(pickaddBlock.includes('shell.submitCommand(pickAddCommand)'), 'writes the real SETVAR line');
  assert.ok(pickaddBlock.includes('disabled={!pickAddAdmitted}'));
  assert.ok(pickaddBlock.includes('pressed={pickAdd === null ? undefined : pickAddAdds(pickAdd)}'));
  assert.ok(pickaddBlock.includes('title={pickAddTitle}'));
  assert.ok(pickaddBlock.includes("aria-describedby={pickAdd === null ? 'properties-topbar-pending' : undefined}"));
  assert.ok(source.includes("'properties.topbar.pickadd_on'"));
  assert.ok(source.includes("'properties.topbar.pickadd_off'"));
  // Select Objects stays an honest disabled placeholder: no palette selection
  // mode exists in this build, so no click handler pretends to select.
  const quickBlock = topbar.slice(quickSelect - 260, quickSelect + 120);
  const selectBlock = topbar.slice(selectObjects, quickSelect);
  assert.ok(selectBlock.includes('disabled'));
  assert.ok(!selectBlock.includes('onClick'), 'Select Objects never pretends to select');
  assert.ok(selectBlock.includes('aria-describedby="properties-topbar-pending"'));
  assert.ok(selectBlock.includes("title={t('properties.topbar.select_objects_pending')}"));
  // Exactly one real Quick Select trigger remains in the whole palette (no
  // duplicate button left behind in the header actions).
  assert.equal(source.split('onClick={openQuickSelect}').length - 1, 1);
  assert.equal(source.split("t('draw.kind.qselect')").length - 1, 1);
  assert.ok(quickBlock.includes('onClick={openQuickSelect}'));
  // The shared accessible pending description remains for the disabled control.
  assert.ok(topbar.includes('id="properties-topbar-pending"'));
  assert.ok(topbar.includes("t('properties.topbar.pending_note')"));
  const topbarKeys = [
    'properties.topbar.object_type',
    'properties.topbar.pickadd',
    'properties.topbar.pickadd_pending',
    'properties.topbar.pickadd_on',
    'properties.topbar.pickadd_off',
    'properties.topbar.select_objects',
    'properties.topbar.select_objects_pending',
    'properties.topbar.quick_select_tip',
    'properties.topbar.pending_note',
  ];
  for (const catalog of [zh, en]) {
    for (const key of topbarKeys) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
      assert.ok(!/AutoCAD|2024/i.test(catalog[key]), `${key} names no reference product/year`);
    }
  }
  assert.equal(en['properties.topbar.object_type'], 'Object Type');
  assert.equal(en['properties.topbar.pickadd'], 'Toggle Value of PICKADD Sysvar');
  assert.equal(en['properties.topbar.pickadd_on'], 'Adds to the current selection set (PICKADD = {value})');
  assert.equal(en['properties.topbar.pickadd_off'], 'Replaces the current selection set (PICKADD = {value})');
  assert.equal(en['properties.topbar.select_objects'], 'Select Objects');
  assert.equal(en['draw.kind.qselect'], 'Quick Select');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
});

test('the selected palette states the unmodelled official rows below the sections', async () => {
  const view = await readModule('properties/properties-view.ts');
  assert.ok(view.includes("t('properties.selected.unmodelled_note')"));
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes('{view.unmodelledNote ? ('));
  assert.ok(palette.includes('properties__unmodelled-note'));
  assert.ok(palette.includes('{view.unmodelledNote}</p>'));
  // The note sits after the selected sections (`properties__groups`), not
  // inside the empty state's current-properties body.
  assert.ok(palette.indexOf('properties__unmodelled-note') > palette.indexOf('className="properties__groups"'));
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['properties.selected.unmodelled_note'], 'string');
    assert.ok(catalog['properties.selected.unmodelled_note'].trim().length > 0);
  }
  const css = await readModule('properties-palette.css');
  assert.match(css, /\.properties__unmodelled-note\s*\{[^}]*padding:/);
});

test('the palette styles match the chrome tokens and add no positioning of their own', async () => {
  const css = await readCss();
  const block = css.slice(css.indexOf('/* Properties palette'), css.indexOf('.start-panel'));
  for (const token of ['var(--hover)', 'var(--line-soft)', 'var(--focus)', 'var(--field)']) {
    assert.ok(block.includes(token), `properties block uses ${token}`);
  }
  assert.ok(block.includes('.properties__input:focus-visible'));
  assert.ok(block.includes('.properties__select:focus-visible'));
  assert.ok(block.includes('.properties__row'));
  // Flat AutoCAD-style table: 42% label column, 22px rows, right hairline on dt.
  assert.ok(block.includes('grid-template-columns: 42% minmax(0, 1fr)'));
  assert.ok(block.includes('min-height: 22px'));
  assert.ok(block.includes('border-right: 1px solid var(--line)'));
  assert.ok(block.includes('background: transparent'), 'read-only values are flat cells, not rounded wells');
  assert.ok(!block.includes('position: fixed'), 'placement belongs to PaletteWindow, never to the inspector body');
});

test('the section band is a real disclosure, not a decorative chevron', async () => {
  const source = await readModule('components/PropertiesPalette.tsx');
  // The band labels itself from the catalog and the state is on the button.
  assert.ok(source.includes('className="properties__group-toggle"'));
  assert.ok(source.includes('aria-expanded={open}'));
  assert.ok(source.includes('{section.label}'));
  // Pressing it folds the section: local state only, no host round trip.
  assert.ok(source.includes('onClick={() => toggleSection(section.group)}'));
  assert.ok(source.includes('const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});'));
  // One identifier decides what is announced, which way the chevron points, and
  // whether the rows exist at all — so the glyph can never drift from the state.
  assert.ok(source.includes('const open = !collapsed[section.group];'));
  assert.ok(source.includes("name={open ? 'chevronDown' : 'chevronRight'}"));
  // AutoCAD 2024's group bands keep title case and put the collapse arrow at
  // the far right, after the label.
  const toggle = source.slice(source.indexOf('className="properties__group-toggle"'), source.indexOf('</button>', source.indexOf('className="properties__group-toggle"')));
  assert.ok(toggle.indexOf('properties__group-label') < toggle.indexOf('properties__group-chevron'),
    'the group label precedes the right-aligned chevron');
  const propertiesPanelCss = await readModule('properties-palette.css');
  const bandStart = propertiesPanelCss.indexOf('.properties__group-title {');
  const bandRule = propertiesPanelCss.slice(bandStart, propertiesPanelCss.indexOf('}', bandStart));
  assert.equal(bandRule.includes('uppercase'), false,
    'section bands keep AutoCAD 2024 title case instead of all-caps');
  assert.ok(propertiesPanelCss.includes('padding: 0 6px 0 8px'),
    'the band keeps the label inset while the chevron sits at the right edge');
  for (const key of ['properties.group.general', 'properties.group.geometry', 'properties.group.text', 'properties.group.display', 'properties.group.bim', 'properties.group.param']) {
    assert.equal(en[key], en[key][0].toUpperCase() + en[key].slice(1), `${key} is title case`);
  }
  const rowsStart = source.indexOf('{open ? (');
  const rows = source.slice(rowsStart, source.indexOf('</dl>', rowsStart));
  assert.ok(rows.includes('className="properties__rows"'), 'the open branch is the row list');
  // A folded section keeps its drafts: they live in `edits`, keyed by row, not in
  // the unmounted editors.
  assert.ok(source.includes('const [edits, setEdits] = useState<Record<string, EditEntry>>({});'));
});

// --- entry points ------------------------------------------------------

test('the typed PROPERTIES selector is chrome-local and never reaches the router', async () => {
  assert.equal(isPropertiesCommand('properties'), true);
  assert.equal(isSupportedCommand('PROPERTIES'), true, 'the chrome answers it, so autocomplete may offer it');
  assert.equal(admitCommandText('PROPERTIES', { status: null, pending: true }).kind, 'admitted');
  // LAYER is untouched: still a router name, not a local selector.
  assert.equal(isPropertiesCommand('LAYER'), false);
  const calls = [];
  const result = await queueCadCommand(text => calls.push(text), 'PROPERTIES', null, false);
  assert.deepEqual(result, { kind: 'local', command: 'PROPERTIES' });
  assert.deepEqual(calls, [], 'no cad_command is sent for a chrome-local selector');
});

test('Ctrl+1 toggles the palette after the defaultPrevented guard', async () => {
  // The keydown handler moved to the shortcuts seam.
  const app = await readModule('shell/use-shell-shortcuts.ts');
  const runner = await readModule('layout/shell-shortcuts.ts');
  assert.ok(app.includes("event.key === '1'"));
  assert.ok(
    app.includes("shortcutAction(layout, 'properties') === 'toggle-properties'"),
    'Ctrl+1 asks the layout table, never toggles inline',
  );
  assert.ok(
    app.includes('else openProperties();'),
    'opening asks the plugin property providers first (one provider-aware path)',
  );
  assert.ok(runner.includes('setPropertiesOpen(value => !value)'));
  assert.ok(
    app.indexOf("event.key === '1'") > app.indexOf('event.defaultPrevented'),
    'a webview-default chord must win before Ctrl+1 is claimed',
  );
});

test('typed PROPERTIES is intercepted before the in-flight command guard', async () => {
  const app = await readShellSource();
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes('isPropertiesCommand(text)'));
  assert.ok(app.indexOf('runLocalSelector(text') < app.indexOf('submitting.current = true'), 'a second Enter must still open the palette');
  assert.ok(app.includes('requestProperties(status?.selection ?? null)'), 'the plugin chain is asked before the dock opens');
  assert.ok(app.includes('openProperties,'), 'the local selector and the action share the one open path');
});

test('the shell exposes the one property write and the palette action', async () => {
  const app = await readShellSource();
  assert.ok(app.includes('applySelectedProperty: (key, value) => setSelectedProperty(invoke, key, value)'));
  assert.ok(app.includes("action === 'properties'"));
  assert.ok(app.includes('setPropertiesOpen(true)'));
});

test('both ribbon PROPERTIES entries dispatch the shell action, and LAYER stays a command', () => {
  const items = RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => panel.items))
    .filter(item => item.id === 'PROPERTIES');
  assert.equal(items.length, 1, 'Home > Properties is the one ribbon entry');
  for (const item of items) {
    assert.equal(item.action, 'properties');
    assert.equal(item.command, undefined, 'the ribbon must not send cad_command for PROPERTIES');
  }
  const layers = RIBBON_TABS.flatMap(tab => tab.panels.flatMap(panel => panel.items))
    .filter(item => item.id === 'LAYER');
  for (const item of layers) {
    assert.equal(item.command, 'LAYER', 'LAYER is untouched');
    assert.equal(item.action, undefined);
  }
});

test('the properties palette floats in the palette layer and is toggled from the status bar', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(workspace.includes('PropertiesDock'));
  assert.match(workspace, /<PaletteWindow windowKey="properties"[^>]*>\s*<PropertiesDock \/>\s*<\/PaletteWindow>/);
  assert.ok(workspace.includes('shell.propertiesOpen'));
  assert.ok(statusbar.includes('shell.setPropertiesOpen'));
  // The window is desktop-only: the compact layout mounts the same dock as a
  // sheet, and two instances of one edit state machine must never exist.
  assert.ok(workspace.includes('{showProperties && !shell.mobile ? ('));
  // The native CAD partition stays a childless node whose rect never changes;
  // the palette is a sibling overlay in `.palette-layer`, not a dock column.
  assert.ok(workspace.includes("'native-input'"));
  assert.ok(!workspace.includes('const leftOpen = showStart ||'));
});

test('the compact sheet keeps the inspector readable at 390px', async () => {
  const css = await readMobileCss();
  const block = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  // The sheet is one of the compact bottom sheets: full width, bottom-aligned,
  // capped near three quarters of the screen, and clear of the gesture bar. It
  // joins the shared frame rule (references/fonts/BIM), which is why the selector
  // is the first item in that list.
  const sheetStart = css.indexOf(':root[data-layout="mobile"] .properties--floating,');
  assert.ok(sheetStart > 0, 'the sheet joins the shared compact sheet frame');
  const sheet = css.slice(sheetStart, css.indexOf('}', sheetStart));
  assert.ok(sheet.includes('width: 100%'));
  assert.ok(sheet.includes('max-height: min(72dvh, 620px)'));
  assert.ok(sheet.includes('border-radius: 8px 8px 0 0'));
  assert.ok(
    sheet.includes('padding-bottom: max(env(safe-area-inset-bottom, 0px), var(--yacr-safe-bottom, 0px))'),
    'the sheet clears the host gesture bar',
  );
  // Head and close control are finger-sized, not the desktop 26px row. The head
  // rule is shared with the other sheets, so it is read from its own list item.
  const headStart = css.indexOf(':root[data-layout="mobile"] .properties--floating .palette__head,');
  assert.ok(headStart > 0, 'the sheet head joins the shared 44px header rule');
  assert.ok(css.slice(headStart, css.indexOf('}', headStart)).includes('height: 44px'));
  const close = block(':root[data-layout="mobile"] .properties--floating .palette__head .ui-icon-button');
  assert.ok(close.includes('width: 44px') && close.includes('height: 44px'));
  // The row never overflows 390px: a narrower label column and a value column
  // that takes what is left (both columns already ellipsize/wrap).
  const row = block(':root[data-layout="mobile"] .properties--floating .properties__row');
  assert.ok(row.includes('grid-template-columns: 88px minmax(0, 1fr)'), 'one flexible value column');
  assert.ok(row.includes('min-height: 36px'), 'a finger-sized row');
  const fieldStart = css.indexOf(':root[data-layout="mobile"] .properties--floating .properties__readonly,');
  assert.ok(fieldStart > 0, 'the sheet grows every value well in one rule');
  const fields = css.slice(fieldStart, css.indexOf('}', fieldStart));
  assert.ok(fields.includes('min-height: 30px'), 'values are tappable high');
  // The desktop grid is AutoCAD's flat two-column table; the narrow-window media
  // query in style.css may narrow the label column further below 640px.
  const desktop = await readCss();
  assert.ok(
    desktop.includes('grid-template-columns: 42% minmax(0, 1fr)'),
    'the desktop grid is a two-column table within the window width',
  );
});
