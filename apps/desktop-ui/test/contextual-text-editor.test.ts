// The "Text Editor" contextual tab's eight-panel contract.
//
// The tab keeps the reference editor's eight panels, left to right, and is
// honest about which controls this build can run: a live item carries a real
// router command (or a shell action) and a placeholder carries the stable
// `pendingKey` sentence naming the missing model. This suite pins the reference
// order, the reference control names, the live/placeholder split, the argument
// forms the host really parses, and the absence of reference-product copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TEXT_PANEL_IDS,
  CONTEXTUAL_TEXT_TAB,
  TEXT_EDITOR_PENDING_KEYS,
} from '../src/ribbon/contextual-text.ts';
import { TEXT_STYLE_GALLERY } from '../src/ribbon/gallery.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const panels = new Map(CONTEXTUAL_TEXT_TAB.panels.map(panel => [panel.id, panel]));
const allItems = CONTEXTUAL_TEXT_TAB.panels.flatMap(panel => panel.items);

function item(id) {
  const found = allItems.find(candidate => candidate.id === id);
  assert.ok(found, `missing contextual item ${id}`);
  return found;
}

/** The reference panel titles, in reference order. */
const PANEL_TITLES = ['Style', 'Formatting', 'Paragraph', 'Insert', 'Spell Check', 'Tools', 'Options', 'Close'];

/**
 * Every reference control of each panel, by label key, in reference order.
 *
 * The paragraph alignment words and the nine justification positions are their
 * own rows, so they are listed here as the controls they are.
 */
const PANEL_CONTROLS = {
  contextual_text_style: [
    'ribbon.text_editor.annotative',
    'ribbon.text_editor.background_mask',
  ],
  contextual_text_formatting: [
    'ribbon.text_editor.match_formatting',
    'ribbon.text_editor.bold',
    'ribbon.text_editor.italic',
    'ribbon.text_editor.strikethrough',
    'ribbon.text_editor.underline',
    'ribbon.text_editor.overline',
    'ribbon.text_editor.stack',
    'ribbon.text_editor.superscript',
    'ribbon.text_editor.subscript',
    'ribbon.text_editor.change_case',
    'ribbon.text_editor.font',
    'ribbon.text_editor.color',
    'ribbon.text_editor.clear_formatting',
    'ribbon.text_editor.oblique_angle',
    'ribbon.text_editor.tracking',
    'ribbon.text_editor.width_factor',
  ],
  contextual_text_paragraph: [
    'ribbon.text_editor.justification',
    'ribbon.text_editor.bullets',
    'ribbon.text_editor.line_spacing',
    'ribbon.text_editor.align_left',
    'ribbon.text_editor.align_center',
    'ribbon.text_editor.align_right',
    'ribbon.text_editor.align_justified',
    'ribbon.text_editor.align_distributed',
    'ribbon.text_editor.paragraph',
  ],
  contextual_text_insert: [
    'ribbon.text_editor.columns',
    'ribbon.text_editor.symbol',
    'ribbon.text_editor.field',
  ],
  contextual_text_spell: [
    'ribbon.text_editor.spell_check',
    'ribbon.text_editor.edit_dictionaries',
  ],
  contextual_text_tools: [
    'ribbon.text_editor.find_replace',
    'ribbon.text_editor.import_text',
    'ribbon.text_editor.allcaps',
  ],
  contextual_text_options: [
    'ribbon.text_editor.more',
    'ribbon.text_editor.ruler',
    'toolbar.undo',
    'toolbar.redo',
  ],
  contextual_text_close: ['ribbon.text_editor.close_editor'],
};

/** The router commands this tab is allowed to send (base name only). */
const LIVE_COMMANDS = [
  'TEXTMASK', 'TEXTUNMASK', 'SCALETEXT', 'TCASE', 'TEXTFIT',
  'JUSTIFYTEXT', 'TEXTALIGN', 'TEXTEDIT', 'TEXTTOFRONT', 'UNDO', 'REDO',
];
/** The chrome-local shell actions this tab is allowed to run. */
const LIVE_ACTIONS = ['findReplace', 'properties'];

test('the eight panels keep the reference titles, left to right', () => {
  assert.deepEqual(CONTEXTUAL_TEXT_TAB.panels.map(panel => panel.id), [...CONTEXTUAL_TEXT_PANEL_IDS]);
  assert.deepEqual(CONTEXTUAL_TEXT_TAB.panels.map(panel => en[panel.titleKey]), PANEL_TITLES);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    assert.equal(typeof zh[panel.titleKey], 'string', `zh ${panel.titleKey}`);
    assert.ok(zh[panel.titleKey].trim().length > 0, panel.titleKey);
  }
});

test('every reference control of each panel is present under its own label', () => {
  for (const [panelId, labelKeys] of Object.entries(PANEL_CONTROLS)) {
    const panel = panels.get(panelId);
    assert.ok(panel, `missing panel ${panelId}`);
    const present = panel.items.map(candidate => candidate.labelKey);
    for (const key of labelKeys) {
      assert.ok(present.includes(key), `${panelId} is missing ${key}`);
    }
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
  // The whole live set is used, not just part of it: a renamed selector would
  // otherwise silently drop a real capability.
  for (const command of LIVE_COMMANDS) {
    assert.ok(seenCommands.has(command), `no live item sends ${command}`);
  }
  for (const action of LIVE_ACTIONS) {
    assert.ok(seenActions.has(action), `no live item runs ${action}`);
  }
  // The commands that own an append-only catalog row really have one.
  const annotate = await readModule('commands/catalog-draw-annotate.ts');
  const viewLayout = await readModule('commands/catalog-view-layout.ts');
  const catalogued = annotate + viewLayout;
  for (const id of ['TEXTMASK', 'TEXTUNMASK', 'SCALETEXT', 'TCASE', 'TEXTFIT', 'JUSTIFYTEXT', 'TEXTALIGN', 'UNDO', 'REDO', 'TEXTTOFRONT']) {
    assert.ok(catalogued.includes(`id: '${id}'`), `${id} must stay a catalogued command`);
  }
});

test('unmodelled controls are placeholders with one stable sentence each', () => {
  for (const candidate of allItems) {
    if (candidate.pendingKey) {
      assert.equal(candidate.command, undefined, `${candidate.id} is a placeholder, not a command`);
      assert.equal(candidate.action, undefined, `${candidate.id} is a placeholder, not an action`);
      for (const [catalog, minLength] of [[en, 20], [zh, 8]]) {
        const sentence = catalog[candidate.pendingKey];
        assert.equal(typeof sentence, 'string', candidate.pendingKey);
        assert.ok(sentence.trim().length >= minLength, `${candidate.pendingKey} must word the gap`);
      }
    }
  }
  // The documented families are the ones really in use, and every one is used.
  const used = new Set(allItems.filter(candidate => candidate.pendingKey).map(candidate => candidate.pendingKey));
  for (const key of Object.values(TEXT_EDITOR_PENDING_KEYS)) {
    assert.ok(used.has(key), `pending family ${key} is declared but unused`);
  }
  // A rich-text control is never wired to a fake run: the Formatting panel's
  // character toggles are all placeholders.
  const formatting = panels.get('contextual_text_formatting');
  for (const candidate of formatting.items) {
    if (candidate.command) continue;
    assert.ok(candidate.pendingKey, `${candidate.id} must be a placeholder`);
  }
  for (const id of ['BOLD', 'ITALIC', 'STRIKETHROUGH', 'UNDERLINE', 'OVERLINE', 'STACK', 'SUPERSCRIPT', 'SUBSCRIPT']) {
    assert.equal(item(id).pendingKey, TEXT_EDITOR_PENDING_KEYS.richText, `${id} is the rich-text family`);
  }
  // The three panels this build cannot support at all stay fully pending.
  for (const panelId of ['contextual_text_insert', 'contextual_text_spell', 'contextual_text_close']) {
    for (const candidate of panels.get(panelId).items) {
      assert.ok(candidate.pendingKey, `${panelId}: ${candidate.id} must be a placeholder`);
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
  // The gallery is not an item and carries no dispatch token of its own.
  assert.equal(allItems.some(candidate => candidate.id === TEXT_STYLE_GALLERY.id), false);
  // No other panel borrows it: one style control, one place.
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    if (panel.id === 'contextual_text_style') continue;
    assert.equal(panel.gallery, undefined, `${panel.id} must not repeat the style gallery`);
  }
});

test('no catalog sentence of this family names the reference product or its year', () => {
  const keys = new Set(['ribbon.contextual.text']);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    keys.add(panel.titleKey);
    for (const candidate of panel.items) {
      keys.add(candidate.labelKey);
      if (candidate.pendingKey) keys.add(candidate.pendingKey);
      if (candidate.hintKey) keys.add(candidate.hintKey);
      for (const variant of candidate.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    for (const catalog of [zh, en]) {
      assert.equal(/autocad|2024/i.test(catalog[key]), false, `${key} must stay product-neutral`);
    }
  }
});

test('the module carries no hardcoded CJK', async () => {
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('ribbon/contextual-text.ts')), false);
});
