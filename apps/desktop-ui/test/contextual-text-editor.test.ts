// The "Text Editor" contextual tab's eight-panel contract.
//
// The tab keeps the eight documented panels, left to right, with each panel's
// documented controls in order. A live item carries a real router command (or a
// shell action); an unmodelled documented control is a disabled placeholder
// carrying the shared short status. Real controls with no documented row sit in
// an `Additional` subgroup at the end of the panel that owns the same concern.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TEXT_PANEL_IDS,
  CONTEXTUAL_TEXT_FORMATTING_ORDER,
  CONTEXTUAL_TEXT_TAB,
  CONTEXTUAL_TEXT_TAB_ID,
  TEXT_SELECTION_TYPES,
  contextualTextTab,
  textSelectionType,
} from '../src/ribbon/contextual-text.ts';
import { panelItems } from '../src/ribbon/ribbon-model.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { TEXT_STYLE_GALLERY } from '../src/ribbon/gallery.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const UNAVAILABLE = 'ribbon.pending.unavailable';

const panels = new Map(CONTEXTUAL_TEXT_TAB.panels.map(panel => [panel.id, panel]));
const allItems = CONTEXTUAL_TEXT_TAB.panels.flatMap(panel => panelItems(panel));

function item(id) {
  const found = allItems.find(candidate => candidate.id === id);
  assert.ok(found, `missing contextual item ${id}`);
  return found;
}

function selection(type, overrides = {}) {
  return {
    count: 1,
    empty: false,
    rows: [{ key: 'type', value: type, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
    mixedKeys: [],
    text: null,
    text_multiline: false,
    ...overrides,
  };
}

/** The documented panel titles, in documented order. */
const PANEL_TITLES = ['Style', 'Formatting', 'Paragraph', 'Insert', 'Spell Check', 'Tools', 'Options', 'Close'];

/** Every documented control of each panel, by English label, in documented order. */
const PANEL_CONTROLS = {
  contextual_text_style: ['Annotative', 'Background Mask'],
  contextual_text_formatting: [
    'Match Text Formatting', 'Bold', 'Italic', 'Strikethrough', 'Underline', 'Overline',
    'Stack', 'Superscript', 'Subscript', 'Change Case', 'Font', 'Color', 'Clear Formatting',
    'Oblique Angle', 'Tracking', 'Width Factor',
  ],
  contextual_text_paragraph: [
    'Text Justification', 'Bullets and Numbering', 'Line Spacing',
    'Left', 'Center', 'Right', 'Justified', 'Distributed', 'Paragraph',
  ],
  contextual_text_insert: ['Columns', 'Symbol', 'Field'],
  contextual_text_spell: ['Spell Check', 'Edit Dictionaries'],
  contextual_text_tools: ['Find and Replace', 'Import Text', 'AllCAPS'],
  contextual_text_options: ['More', 'Ruler', 'Undo', 'Redo'],
  contextual_text_close: ['Close Text Editor'],
};

/** The router commands this tab is allowed to send (base name only). */
const LIVE_COMMANDS = [
  'TEXTMASK', 'TEXTUNMASK', 'SCALETEXT', 'TCASE', 'TEXTFIT',
  'JUSTIFYTEXT', 'TEXTALIGN', 'TEXTEDIT', 'TEXTTOFRONT', 'UNDO', 'REDO',
];
/** The chrome-local shell actions this tab is allowed to run. */
const LIVE_ACTIONS = ['findReplace', 'properties'];

/** The real commands with no documented row: panel -> subgroup items. */
const EXTENSIONS = {
  contextual_text_style: ['TEXTMASK', 'TEXTUNMASK', 'SCALETEXT'],
  contextual_text_formatting: ['TEXTFIT'],
  contextual_text_paragraph: ['TEXTALIGN'],
  contextual_text_tools: ['TEXTEDIT', 'PROPERTIES', 'TEXTTOFRONT'],
};

test('only a single-unmixed text-family type row opens the contextual tab', () => {
  assert.equal(textSelectionType(null), null);
  assert.equal(textSelectionType(undefined), null);
  assert.equal(textSelectionType(selection('AcDbLine')), null);
  assert.equal(textSelectionType(selection('AcDbText', { count: 0, empty: true })), null);
  for (const type of TEXT_SELECTION_TYPES) {
    assert.equal(textSelectionType(selection(type)), type);
    assert.equal(contextualTextTab(selection(type)), CONTEXTUAL_TEXT_TAB);
  }
  assert.equal(textSelectionType(selection('acdbtext')), 'AcDbText');
  for (const rows of [
    [],
    [{ key: 'layer', value: '0', group: 'entity', mixed: false, editable: true, kind: 'enum', options: [] }],
    [{ key: 'type', value: 'AcDbText', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '  ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualTextTab({ ...selection('AcDbText'), rows }), null);
  }
});

test('the eight panels keep the documented titles, left to right', () => {
  assert.equal(CONTEXTUAL_TEXT_TAB.id, CONTEXTUAL_TEXT_TAB_ID);
  assert.equal(CONTEXTUAL_TEXT_TAB.contextual, true);
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_TEXT_TAB_ID), false);
  assert.deepEqual(CONTEXTUAL_TEXT_TAB.panels.map(panel => panel.id), [...CONTEXTUAL_TEXT_PANEL_IDS]);
  assert.deepEqual(CONTEXTUAL_TEXT_TAB.panels.map(panel => en[panel.titleKey]), PANEL_TITLES);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    assert.equal(typeof zh[panel.titleKey], 'string', `zh ${panel.titleKey}`);
    assert.ok(zh[panel.titleKey].trim().length > 0, panel.titleKey);
  }
});

test('every documented control of each panel is present, in order', () => {
  for (const [panelId, labels] of Object.entries(PANEL_CONTROLS)) {
    const panel = panels.get(panelId);
    assert.ok(panel, `missing panel ${panelId}`);
    assert.deepEqual(panel.items.map(candidate => en[candidate.labelKey]), labels, panelId);
  }
});

test('real commands with no documented row sit in each panel Additional subgroup', () => {
  for (const [panelId, ids] of Object.entries(EXTENSIONS)) {
    const panel = panels.get(panelId);
    const groups = panel.subgroups ?? [];
    assert.equal(groups.length, 1, `${panelId} has one additional subgroup`);
    assert.equal(en[groups[0].titleKey], 'Additional');
    assert.equal(zh[groups[0].titleKey], '附加');
    assert.deepEqual(groups[0].items.map(candidate => candidate.id), ids, panelId);
    // The documented rows do not carry these controls.
    const official = panel.items.map(candidate => candidate.id);
    for (const id of ids) assert.equal(official.includes(id), false, `${id} is not a documented row`);
  }
  // Every panel without extension rows has no empty subgroup.
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    if (EXTENSIONS[panel.id]) continue;
    assert.equal(panel.subgroups, undefined, `${panel.id} has no additional subgroup`);
  }
});

test('live items only use the catalogued text commands and shell actions', async () => {
  const seenCommands = new Set();
  const seenActions = new Set();
  for (const candidate of allItems) {
    if (candidate.command) {
      const base = candidate.command.split(/\s+/)[0];
      seenCommands.add(base);
      assert.ok(LIVE_COMMANDS.includes(base), `unexpected live command ${candidate.command}`);
    }
    if (candidate.action) {
      seenActions.add(candidate.action);
      assert.ok(LIVE_ACTIONS.includes(candidate.action), `unexpected live action ${candidate.action}`);
    }
    for (const variant of candidate.variants ?? []) {
      assert.ok(variant.command || variant.action, `${candidate.id}: variant ${variant.id} must dispatch`);
      if (!variant.command) continue;
      const base = variant.command.split(/\s+/)[0];
      assert.ok(LIVE_COMMANDS.includes(base), `unexpected variant command ${variant.command}`);
    }
  }
  // The whole live set is used, not just part of it.
  for (const command of LIVE_COMMANDS) {
    assert.ok(seenCommands.has(command), `no live item sends ${command}`);
  }
  for (const action of LIVE_ACTIONS) {
    assert.ok(seenActions.has(action), `no live item runs ${action}`);
  }
  const annotate = await readModule('commands/catalog-draw-annotate.ts');
  const viewLayout = await readModule('commands/catalog-view-layout.ts');
  const catalogued = annotate + viewLayout;
  for (const id of ['TEXTMASK', 'TEXTUNMASK', 'SCALETEXT', 'TCASE', 'TEXTFIT', 'JUSTIFYTEXT', 'TEXTALIGN', 'UNDO', 'REDO', 'TEXTTOFRONT']) {
    assert.ok(catalogued.includes(`id: '${id}'`), `${id} must stay a catalogued command`);
  }
});

test('unmodelled controls are disabled placeholders with the shared neutral status', () => {
  for (const candidate of allItems) {
    if (candidate.pendingKey) {
      assert.equal(candidate.command, undefined, `${candidate.id} is a placeholder, not a command`);
      assert.equal(candidate.action, undefined, `${candidate.id} is a placeholder, not an action`);
      assert.equal(candidate.pendingKey, UNAVAILABLE, `${candidate.id} carries the short status`);
      for (const catalog of [en, zh]) {
        assert.equal(typeof catalog[candidate.pendingKey], 'string', candidate.pendingKey);
        assert.ok(catalog[candidate.pendingKey].trim().length > 0, candidate.pendingKey);
      }
    }
  }
  // A rich-text control is never wired to a fake run: the Formatting panel's
  // character toggles are all placeholders.
  const formatting = panels.get('contextual_text_formatting');
  for (const candidate of formatting.items) {
    if (candidate.command) continue;
    assert.equal(candidate.pendingKey, UNAVAILABLE, `${candidate.id} must be a placeholder`);
  }
  for (const id of ['BOLD', 'ITALIC', 'STRIKETHROUGH', 'UNDERLINE', 'OVERLINE', 'STACK', 'SUPERSCRIPT', 'SUBSCRIPT']) {
    assert.equal(item(id).pendingKey, UNAVAILABLE, `${id} is a placeholder`);
  }
  // The three panels with no model behind any row stay fully pending.
  for (const panelId of ['contextual_text_insert', 'contextual_text_spell', 'contextual_text_close']) {
    for (const candidate of panels.get(panelId).items) {
      assert.equal(candidate.pendingKey, UNAVAILABLE, `${panelId}: ${candidate.id} must be a placeholder`);
      assert.equal(candidate.command, undefined, `${panelId}: ${candidate.id} sends nothing`);
    }
  }
});

test('text justification offers the nine typed JUSTIFYTEXT positions', () => {
  const justification = item('JUSTIFYTEXT');
  assert.equal(justification.command, 'JUSTIFYTEXT');
  const variants = justification.variants ?? [];
  assert.equal(variants.length, 9);
  const pattern = /^JUSTIFYTEXT (LEFT|CENTER|RIGHT) (TOP|MIDDLE|BOTTOM)$/;
  const combos = new Set();
  for (const variant of variants) {
    const match = pattern.exec(variant.command);
    assert.ok(match, `bad justification form ${variant.command}`);
    assert.equal(variant.id, variant.command, 'the row id is the typed line it sends');
    combos.add(match[1] + match[2]);
    assert.equal(typeof en[variant.labelKey], 'string', variant.labelKey);
    assert.equal(typeof zh[variant.labelKey], 'string', variant.labelKey);
  }
  assert.equal(combos.size, 9, 'nine distinct positions, no repeats');
});

test('change case offers the five typed TCASE conversions', () => {
  const changeCase = item('TCASE');
  assert.equal(changeCase.command, 'TCASE');
  const forms = (changeCase.variants ?? []).map(variant => variant.command);
  assert.deepEqual(forms, ['TCASE UPPER', 'TCASE LOWER', 'TCASE TITLE', 'TCASE SENTENCE', 'TCASE TOGGLE']);
  for (const variant of changeCase.variants ?? []) {
    assert.equal(typeof en[variant.labelKey], 'string', variant.labelKey);
    assert.equal(typeof zh[variant.labelKey], 'string', variant.labelKey);
  }
});

test('the Style panel leads with the live text-style gallery', () => {
  const style = panels.get('contextual_text_style');
  assert.equal(style.gallery, TEXT_STYLE_GALLERY, 'the real SETVAR TEXTSTYLE / TEXTSIZE / FIND control');
  assert.equal(allItems.some(candidate => candidate.id === TEXT_STYLE_GALLERY.id), false);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    if (panel.id === 'contextual_text_style') continue;
    assert.equal(panel.gallery, undefined, `${panel.id} must not repeat the style gallery`);
  }
});

test('the Formatting panel keeps the documented control order', () => {
  // Match Text Formatting, Bold, Italic, Strikethrough, Underline, Overline,
  // Stack, Superscript, Subscript, Change Case, Font, Color, Clear Formatting,
  // Oblique Angle, Tracking, Width Factor. Clear Formatting follows Font and
  // Color; Fit Text lives in the Additional subgroup.
  const panel = panels.get('contextual_text_formatting');
  assert.deepEqual(panel.items.map(candidate => candidate.id), [...CONTEXTUAL_TEXT_FORMATTING_ORDER]);
  const order = panel.items.map(candidate => candidate.id);
  assert.ok(order.indexOf('CLEAR_FORMATTING') > order.indexOf('FONT'), 'after Font');
  assert.ok(order.indexOf('CLEAR_FORMATTING') > order.indexOf('TEXT_COLOR'), 'after Color');
  assert.ok(order.indexOf('CLEAR_FORMATTING') < order.indexOf('OBLIQUE_ANGLE'), 'before Oblique Angle');
  assert.ok(order.indexOf('TCASE') < order.indexOf('FONT'), 'Change Case precedes Font');
  assert.equal(order.includes('TEXTFIT'), false, 'Fit Text is not a documented row');
  assert.equal(panel.subgroups[0].items[0].id, 'TEXTFIT');
});

test('no catalog sentence of this family names the reference product or carries development wording', () => {
  const keys = new Set(['ribbon.contextual.text']);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    keys.add(panel.titleKey);
    for (const group of panel.subgroups ?? []) {
      keys.add(group.titleKey);
      for (const candidate of group.items) {
        keys.add(candidate.labelKey);
        if (candidate.pendingKey) keys.add(candidate.pendingKey);
        if (candidate.hintKey) keys.add(candidate.hintKey);
        for (const variant of candidate.variants ?? []) keys.add(variant.labelKey);
      }
    }
    for (const candidate of panel.items) {
      keys.add(candidate.labelKey);
      if (candidate.pendingKey) keys.add(candidate.pendingKey);
      if (candidate.hintKey) keys.add(candidate.hintKey);
      for (const variant of candidate.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    for (const text of [en[key], zh[key]]) {
      assert.equal(/autocad|2024/i.test(text), false, `${key} must stay product-neutral`);
      assert.equal(/not model|this build|in-place editor|本构建|未建模|就地编辑/i.test(text), false,
        `${key} carries no development wording`);
    }
  }
  // The old long per-family pending sentences are gone.
  assert.equal(en['ribbon.text_editor.pending.rich_text'], undefined);
  assert.equal(en['ribbon.text_editor.pending.line_spacing'], undefined);
  assert.equal(en['ribbon.text_editor.pending.character_metrics'], undefined);
  assert.equal(en[UNAVAILABLE], 'Unavailable');
  assert.equal(zh[UNAVAILABLE], '当前不可用');
});

test('the module carries no hardcoded CJK', async () => {
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('ribbon/contextual-text.ts')), false);
});
