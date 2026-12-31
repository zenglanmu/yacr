// Text Style dialog audit: rows/current/filter/empty/no-document/loading
// states, Font / Size / Effects fields and draft validation, one-command Apply,
// real STYLE/SETVAR channels, busy-close and focus/Escape/backdrop guards,
// disabled/title/aria wiring, long-name/font-name ellipsis + title, font-list
// honesty, scoped CSS with >=22px touch targets and narrow-window scrolling,
// catalog-key closure without hard-coded CJK/product copy or new keys, and no
// extra I/O or status writes.
//
// Source and pure-model assertions only: no DOM mount and no compile/test
// command is run by this suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  TEXT_STYLE_ATTRIBUTE_DEFAULTS,
  TEXT_STYLE_FIELD_GROUPS,
  TEXT_STYLE_LIST_FILTERS,
  TEXT_STYLE_PREVIEW_SAMPLE,
  filterTextStyleRows,
  isTextStyleDialogCommand,
  normalizeTextStyleKeys,
  textStyleApplyPlan,
  textStyleAttributeAssignments,
  textStyleAttributes,
  textStyleCurrentCommand,
  textStyleCurrentName,
  textStyleDeleteCommand,
  textStyleDraft,
  textStyleDraftEdit,
  textStyleDraftErrorKey,
  textStyleFieldChoices,
  textStyleFieldVisible,
  textStyleFontFields,
  textStyleFontList,
  textStyleFontTokenErrorKey,
  textStyleInitialName,
  textStyleIsCurrent,
  textStyleKeyErrorKey,
  textStyleKeysCommand,
  textStyleListFilterPending,
  textStyleModifyPlan,
  textStyleNameErrorKey,
  textStyleNewCommand,
  textStyleNumberText,
  textStyleRenameCommand,
  textStyleRows,
  textStyleSelectValues,
  textStyleSetCurrentPlan,
  textStyleUsageCountsKnown,
} from '../src/properties/text-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD|YACR|2024)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /\b(?:cad_status|setStatus|writeStatus|saveStatus)\b/;

const styleRow = { name: 'Standard', resourceKeys: [] };
const titled = { name: 'Title', resourceKeys: ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf'] };

const fontAnswer = (overrides = {}) => ({
  available: true,
  reason: null,
  fontsDir: '/opt/yacr/fonts',
  catalogEntries: 0,
  locale: 'latin',
  defaultFace: null,
  localeMissing: null,
  requested: [],
  textNeeded: false,
  faces: [],
  ...overrides,
});

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function selectorsOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '' && !selector.startsWith('@')) out.push(selector);
    }
  }
  return out;
}

function declarationsFor(css, selector) {
  // Media overrides are checked separately; here we read the base rules only.
  const code = stripComments(css).replace(/@media[^{]*\{[\s\S]*?\}\s*\}/g, '');
  const out = {};
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.replace(/\s+/g, ' ').trim());
    if (!selectors.includes(selector)) continue;
    for (const part of match[2].split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

function buttonSliceAt(dialog, index) {
  const start = dialog.lastIndexOf('<Button', index);
  const end = dialog.indexOf('</Button>', index);
  assert.ok(start >= 0 && end > start, 'expected a complete Button element');
  return dialog.slice(start, end + '</Button>'.length);
}

test('rows, current selection, list filters and empty/loading/no-document states stay host-driven', async () => {
  assert.deepEqual(textStyleRows(null), []);
  assert.deepEqual(textStyleRows({ textStyles: [styleRow, titled] }).map(row => row.name), ['Standard', 'Title']);
  assert.equal(textStyleCurrentName(null), null);
  assert.equal(textStyleCurrentName({}), null);
  assert.equal(textStyleCurrentName({ currentProperties: { textStyle: '  ' } }), null);
  assert.equal(textStyleCurrentName({ currentProperties: { textStyle: 'Title' } }), 'Title');
  assert.equal(textStyleIsCurrent('title', 'Title'), true);
  assert.equal(textStyleIsCurrent('Title', null), false);
  assert.equal(textStyleInitialName([styleRow, titled], 'Title'), 'Title');
  assert.equal(textStyleInitialName([styleRow, titled], 'Missing'), 'Standard');
  assert.equal(textStyleInitialName([], 'Title'), null);
  assert.equal(isTextStyleDialogCommand('STYLE'), true);
  assert.equal(isTextStyleDialogCommand(' style '), true);
  assert.equal(isTextStyleDialogCommand('STYLE NEW Title Standard'), false);

  const legacy = [styleRow, titled];
  assert.equal(textStyleUsageCountsKnown(legacy), false);
  assert.equal(textStyleListFilterPending('all', legacy), false);
  assert.equal(textStyleListFilterPending('inUse', legacy), true);
  assert.equal(filterTextStyleRows(legacy, 'inUse').length, 2, 'older host filter is a pending no-op');
  assert.equal(filterTextStyleRows(legacy, 'inUse').includes(styleRow), true);
  const counted = [
    { ...styleRow, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Note', inUse: true, usageCount: 3 },
    { ...styleRow, name: 'Title', inUse: false, usageCount: 0 },
  ];
  assert.equal(textStyleUsageCountsKnown(counted), true);
  assert.equal(textStyleListFilterPending('inUse', counted), false);
  assert.deepEqual(filterTextStyleRows(counted, 'all').map(row => row.name), ['Standard', 'Note', 'Title']);
  assert.deepEqual(filterTextStyleRows(counted, 'inUse').map(row => row.name), ['Note'],
    'the current style is not included without real usage');

  const dialog = await readModule('components/TextStyleDialog.tsx');
  assert.ok(dialog.includes('textStyleRows(shell.status)'));
  assert.ok(dialog.includes('textStyleCurrentName(shell.status)'));
  assert.ok(dialog.includes('filterTextStyleRows(styles, listFilter)'));
  assert.ok(dialog.includes("textStyleListFilterPending('inUse', styles)"));
  assert.ok(dialog.includes('textStyleInitialName(styles, current)'));
  assert.ok(dialog.includes('textStyleInitialName(visibleStyles, current)'));
  assert.ok(dialog.includes('textStyleIsCurrent(style.name, current)'));
  // Loading is a real state, not painted as "no drawing is open".
  assert.ok(dialog.includes('const loading = shell.status?.loading === true;'));
  assert.ok(dialog.includes('const hasDocument = Boolean(shell.status?.documentLabel) && !loading;'));
  assert.ok(dialog.includes("t(loading ? 'field.loading' : 'text_style.no_document')"));
  assert.ok(dialog.includes("t('text_style.empty')"));
  assert.ok(dialog.includes("'text_style.no_document'"));
  assert.ok(dialog.includes("t('text_style.filter.in_use_empty')"));
  assert.ok(dialog.includes('className="text-style__notice" role="status"'));
  assert.ok(dialog.includes('aria-pressed={style.name === selected}'));
  assert.ok(dialog.includes("data-current={isCurrent ? 'true' : undefined}"));
  assert.ok(dialog.includes("data-autofocus={style.name === selected ? 'true' : undefined}"));
  assert.ok(dialog.includes('title={style.name}'));
  assert.ok(dialog.includes('title={current.length > 0 ? current : title}'));
  assert.ok(dialog.includes('title={text.length > 0 ? text : title}'));
  assert.ok(dialog.includes("t('ribbon.current_text_style.current', { style: current })"));
  assert.ok(dialog.includes("t('text_style.current_unknown')"));
  assert.ok(dialog.includes('data-testid="text-style-current"'));
  assert.ok(dialog.includes('aria-label={t(\'text_style.filter.label\')}'));
  assert.ok(dialog.includes('aria-describedby={inUseFilterPending ? \'text-style-filter-note\' : undefined}'));
  assert.ok(dialog.includes("title={inUseFilterPending ? t('text_style.pending.filter') : undefined}"));
  assert.ok(dialog.includes("id=\"text-style-filter-note\""));
  assert.ok(dialog.includes("t('text_style.preview')"));
  assert.equal(TEXT_STYLE_PREVIEW_SAMPLE, 'AaBb123');
  // Both filter options stay declared with the real in-use option disabled on
  // an older host.
  assert.deepEqual(TEXT_STYLE_LIST_FILTERS.map(filter => filter.id), ['all', 'inUse']);
  assert.ok(dialog.includes('TEXT_STYLE_LIST_FILTERS.map(filter => {'));
  assert.ok(dialog.includes("disabled={pending}"));
  assert.ok(dialog.includes("data-pending={pending ? 'true' : undefined}"));
});

test('fields, draft validation, field dependencies and one-command Apply are closed', async () => {
  assert.deepEqual(TEXT_STYLE_FIELD_GROUPS.map(group => group.id), ['font', 'size', 'effects']);
  assert.deepEqual(
    TEXT_STYLE_FIELD_GROUPS.flatMap(group => group.fields.map(field => field.id)),
    ['fontName', 'useBigFont', 'fontStyle', 'bigFont', 'annotative', 'matchOrientation', 'height',
      'upsideDown', 'backwards', 'vertical', 'widthFactor', 'obliqueAngle'],
  );
  assert.deepEqual(
    TEXT_STYLE_FIELD_GROUPS.flatMap(group => group.fields.map(field => field.hostField)),
    ['FONTNAME', 'USE_BIG_FONT', 'FONTSTYLE', 'BIGFONT', 'ANNOTATIVE', 'MATCHORIENTATION',
      'HEIGHT', 'UPSIDEDOWN', 'BACKWARDS', 'VERTICAL', 'WIDTHFACTOR', 'OBLIQUE'],
  );
  assert.deepEqual(textStyleFontFields(false).map(field => field.id), ['fontName', 'useBigFont', 'fontStyle']);
  assert.deepEqual(textStyleFontFields(true).map(field => field.id), ['fontName', 'useBigFont', 'bigFont']);
  const bigField = TEXT_STYLE_FIELD_GROUPS[0].fields.find(field => field.id === 'bigFont');
  const styleField = TEXT_STYLE_FIELD_GROUPS[0].fields.find(field => field.id === 'fontStyle');
  assert.equal(textStyleFieldVisible(bigField, false), false);
  assert.equal(textStyleFieldVisible(bigField, true), true);
  assert.equal(textStyleFieldVisible(styleField, false), true);
  assert.equal(textStyleFieldVisible(styleField, true), false);

  const base = textStyleDraft(styleRow);
  assert.equal(base.fontName, '');
  assert.equal(base.useBigFont, false);
  assert.equal(base.height, '0');
  assert.equal(base.widthFactor, '1');
  assert.equal(base.obliqueAngle, '0');
  assert.equal(TEXT_STYLE_ATTRIBUTE_DEFAULTS.widthFactor, 1);
  assert.equal(textStyleNumberText(2.5), '2.5');
  assert.equal(textStyleNumberText(Number.NaN), '');
  assert.deepEqual(textStyleAttributes(styleRow), TEXT_STYLE_ATTRIBUTE_DEFAULTS);
  // Audit boundary values against the host's STYLE SET range mirror.
  const invalid = (extra, key) => assert.equal(textStyleDraftErrorKey({ ...base, ...extra }), key);
  invalid({}, null);
  invalid({ height: '-1' }, 'text_style.error.height_invalid');
  invalid({ height: '1000000' }, 'text_style.error.height_invalid');
  invalid({ height: 'abc' }, 'text_style.error.height_invalid');
  invalid({ height: '0' }, null);
  invalid({ widthFactor: '0' }, 'text_style.error.width_factor_invalid');
  invalid({ widthFactor: '100.1' }, 'text_style.error.width_factor_invalid');
  invalid({ widthFactor: '100' }, null);
  invalid({ obliqueAngle: '85' }, null);
  invalid({ obliqueAngle: '-85' }, null);
  invalid({ obliqueAngle: '85.1' }, 'text_style.error.oblique_invalid');
  invalid({ obliqueAngle: '-85.1' }, 'text_style.error.oblique_invalid');
  invalid({ fontName: 'fonts/arial.ttf' }, 'text_style.error.font_invalid');
  invalid({ fontName: 'fonts\\arial.ttf' }, 'text_style.error.font_invalid');
  invalid({ bigFont: 'big.shx' }, 'text_style.error.big_font_requires_font');
  invalid({ fontName: 'romans.shx', useBigFont: true }, 'text_style.error.use_big_font_requires_name');
  invalid({ matchOrientation: true }, 'text_style.error.match_orientation_requires_annotative');
  invalid({ annotative: true, matchOrientation: true }, null);
  assert.equal(textStyleFontTokenErrorKey(''), null);
  assert.equal(textStyleFontTokenErrorKey('romans.shx'), null);
  assert.equal(textStyleFontTokenErrorKey('x'.repeat(255)), null);
  assert.equal(textStyleFontTokenErrorKey('x'.repeat(256)), 'text_style.error.font_invalid');

  // A big-font toggle clears the hidden token when turned off and keeps it on.
  const storedBig = { name: 'Note', resourceKeys: [], fontName: 'romans.shx', bigFont: 'big.shx', useBigFont: true };
  const offBig = textStyleDraftEdit(textStyleDraft(storedBig), 'useBigFont', false);
  assert.equal(offBig.bigFont, '');
  assert.deepEqual(textStyleAttributeAssignments(storedBig, offBig), [['BIGFONT', ''], ['USE_BIG_FONT', 'OFF']]);
  assert.equal(textStyleDraftEdit(textStyleDraft(storedBig), 'useBigFont', true).bigFont, 'big.shx');

  // Apply is one STYLE SET line: ordered pairs + KEYS; re-stating sends nothing.
  const unchanged = textStyleApplyPlan(styleRow, textStyleDraft(styleRow), []);
  assert.equal(unchanged.changed, false);
  assert.equal(unchanged.command, null);
  assert.equal(unchanged.errorKey, null);
  const draft = {
    ...base,
    fontName: 'romans.shx',
    bigFont: 'big.shx',
    useBigFont: true,
    annotative: true,
    matchOrientation: true,
    height: '2.5',
    widthFactor: '0.8',
    obliqueAngle: '12',
    upsideDown: true,
  };
  const plan = textStyleApplyPlan(styleRow, draft, ['a.ttf']);
  assert.equal(plan.errorKey, null);
  assert.equal(plan.changed, true);
  assert.equal(
    plan.command,
    'STYLE SET Standard FONTNAME romans.shx BIGFONT big.shx USE_BIG_FONT ON ANNOTATIVE ON ' +
      'MATCHORIENTATION ON HEIGHT 2.5 WIDTHFACTOR 0.8 OBLIQUE 12 UPSIDEDOWN ON KEYS a.ttf',
  );
  const pairs = textStyleAttributeAssignments(styleRow, draft).map(pair => pair[0]);
  assert.ok(pairs.indexOf('BIGFONT') < pairs.indexOf('USE_BIG_FONT'));
  assert.ok(pairs.indexOf('ANNOTATIVE') < pairs.indexOf('MATCHORIENTATION'));
  const refused = textStyleApplyPlan(styleRow, { ...base, height: '-1' }, []);
  assert.equal(refused.command, null);
  assert.equal(refused.changed, false);
  assert.equal(refused.errorKey, 'text_style.error.height_invalid');
  const badKeys = textStyleApplyPlan(styleRow, { ...base, fontName: 'romans.shx' }, ['bad key']);
  assert.equal(badKeys.command, null);
  assert.equal(badKeys.errorKey, 'text_style.error.key_invalid');
  assert.equal(textStyleApplyPlan(null, base, []).errorKey, 'text_style.error.required');

  const dialog = await readModule('components/TextStyleDialog.tsx');
  assert.ok(dialog.includes('textStyleApplyPlan(selectedStyle, fields, keys)'));
  assert.ok(dialog.includes('textStyleDraft(selectedStyle)'));
  assert.ok(dialog.includes('textStyleDraftEdit(previous ?? textStyleDraft(selectedStyle), id, value)'));
  assert.ok(dialog.includes('textStyleFieldVisible(field, fields.useBigFont)'));
  assert.ok(dialog.includes("field.id === 'matchOrientation' && !draft.annotative"));
  assert.ok(dialog.includes('const fieldDisabled = disabled || dependencyKey !== null;'));
  assert.ok(dialog.includes('disabled={disabled || !selectedStyle}'), 'fields are inert without a selected row');
  assert.ok(dialog.includes('const options = textStyleSelectValues(current, choices);'));
  assert.ok(dialog.includes("data-font-source=\"host\""));
  assert.ok(dialog.includes("<option value=\"\">{t('text_style.fonts.none')}</option>"));
  // Validation errors stay visible next to Apply, not hidden in the collapsed
  // resource-key disclosure.
  const panelStart = dialog.indexOf('const resourceKeysPanel =');
  const portalStart = dialog.indexOf('return createPortal');
  assert.ok(panelStart > 0 && portalStart > panelStart);
  const resourcePanel = dialog.slice(panelStart, portalStart);
  assert.equal(resourcePanel.includes('plan.errorKey'), false,
    'a field validation error must not live inside the collapsed details');
  assert.ok(resourcePanel.includes('<details className="text-style__resources">'));
  assert.ok(resourcePanel.includes("t('text_style.set_current.no_selection')"),
    'filtered-empty selection is not reported as an empty style table');
  const bodyWindow = dialog.slice(portalStart);
  assert.ok(bodyWindow.includes('{plan !== null && plan.errorKey !== null ? ('));
  assert.ok(bodyWindow.includes('{t(plan.errorKey)}'));
  assert.ok(bodyWindow.includes('{error !== null ? <p className="text-style__error" role="alert">{error}</p> : null}'));
  // Apply blocks invalid/no-change drafts; new/rename validate names locally.
  assert.ok(dialog.includes('disabled={disabled || !selectedStyle || !plan || !plan.changed || plan.errorKey !== null}'));
  assert.ok(dialog.includes('if (!selectedStyle || !plan || plan.errorKey !== null) return;'));
  assert.ok(dialog.includes('textStyleNameErrorKey(newName, styles.map(style => style.name))'));
  assert.ok(dialog.includes('textStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name)'));
  assert.ok(dialog.includes('if (next === selectedStyle.name)'));
  assert.ok(dialog.includes('textStyleKeyErrorKey(newKey)'));
  assert.ok(dialog.includes('if (keys.includes(key))'));
  assert.ok(dialog.includes("t('text_style.error.key_duplicate')"));
  assert.ok(dialog.includes('keys.filter(candidate => candidate !== key)'));
});

test('host font report drives choices without fabricating faces', async () => {
  const absent = textStyleFontList({});
  assert.equal(absent.state, 'absent');
  assert.deepEqual(absent.names, []);
  assert.deepEqual(absent.bigFonts, []);
  assert.equal(absent.noteKey, 'text_style.fonts.note.absent');
  const unavailable = textStyleFontList({ fonts: fontAnswer({ available: false, reason: 'host.fonts_unavailable' }) });
  assert.equal(unavailable.state, 'unavailable');
  assert.equal(unavailable.reason, 'host.fonts_unavailable');
  assert.equal(unavailable.noteKey, 'text_style.fonts.note.unavailable');
  assert.deepEqual(unavailable.names, []);
  const empty = textStyleFontList({ fonts: fontAnswer() });
  assert.equal(empty.state, 'empty');
  assert.equal(empty.noteKey, 'text_style.fonts.note.empty');
  assert.deepEqual(empty.names, []);
  const loaded = textStyleFontList({
    fonts: fontAnswer({
      faces: [
        { key: 'osifont', file: 'osifont.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null },
        { key: 'bar', file: 'bar.shx', kind: 'shx', source: 'package', status: 'loaded', detail: null },
        { key: 'BAR', file: 'bar2.shx', kind: 'shx', source: 'explicit', status: 'loaded', detail: null },
        { key: '__yacr_default__', file: 'DejaVuSans.ttf', kind: 'system', source: 'system', status: 'loaded', detail: null },
        { key: 'missing', file: null, kind: 'unknown', source: 'package', status: 'unresolved', detail: null },
        { key: 'broken', file: 'broken.shx', kind: 'shx', source: 'package', status: 'failed', detail: 'bad bytes' },
        { key: 'unsupported', file: 'mesh.otf', kind: 'mesh', source: 'package', status: 'unsupported', detail: null },
        { key: 'fonts/evil.ttf', file: 'dir/evil.ttf', kind: 'mesh', source: 'package', status: 'loaded', detail: null },
      ],
    }),
  });
  assert.equal(loaded.state, 'available');
  assert.equal(loaded.noteKey, 'text_style.fonts.note.loaded');
  assert.deepEqual(loaded.names, ['osifont', 'bar', 'DejaVuSans.ttf'],
    'loaded only, case-deduped real tokens; failed/unresolved/unsupported/path tokens never offered');
  assert.deepEqual(loaded.bigFonts, ['bar'], 'only loaded SHX faces are Big Font candidates');
  assert.deepEqual(textStyleFieldChoices('fontName', loaded), loaded.names);
  assert.deepEqual(textStyleFieldChoices('bigFont', loaded), ['bar']);
  assert.equal(textStyleFieldChoices('fontStyle', loaded), null, 'no per-face style list is invented');
  assert.deepEqual(textStyleSelectValues('', loaded.names), loaded.names);
  assert.deepEqual(textStyleSelectValues('osifont', loaded.names), loaded.names);
  assert.deepEqual(textStyleSelectValues('OSIFONT', loaded.names), ['OSIFONT', ...loaded.names]);
  assert.deepEqual(textStyleSelectValues('Stored Font', loaded.names), ['Stored Font', ...loaded.names]);

  const dialog = await readModule('components/TextStyleDialog.tsx');
  assert.ok(dialog.includes('textStyleFontList(shell.status)'));
  assert.ok(dialog.includes('textStyleFieldChoices(field.id, fontList)'));
  assert.ok(dialog.includes('t(fontList.noteKey)'));
  assert.ok(dialog.includes('data-font-list={fontList.state}'));
  assert.ok(dialog.includes("t('text_style.fonts.note.big_font_fallback')"));
  assert.ok(dialog.includes("fontList.state === 'available' && fields.useBigFont"));
  assert.ok(dialog.includes('fontList.bigFonts.length === 0'));
  assert.ok(dialog.includes('type="text"'), 'the free-text fallback input remains');
  for (const key of [
    'text_style.fonts.none', 'text_style.fonts.note.absent', 'text_style.fonts.note.unavailable',
    'text_style.fonts.note.empty', 'text_style.fonts.note.loaded', 'text_style.fonts.note.big_font_fallback',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
});

test('every write travels through the one shell funnel as a real STYLE/SETVAR line', async () => {
  assert.equal(textStyleNewCommand('Title', 'Standard'), 'STYLE NEW Title Standard');
  assert.equal(textStyleNewCommand('My Style', 'Standard'), 'STYLE NEW "My Style" Standard');
  assert.equal(textStyleNewCommand('Title'), 'STYLE NEW Title');
  assert.equal(textStyleNewCommand('', 'Standard'), null);
  assert.equal(textStyleNewCommand('Bad"Name', 'Standard'), null);
  assert.equal(textStyleNewCommand('Title', 'Bad"Base'), null);
  assert.equal(textStyleRenameCommand('Title', 'Heading'), 'STYLE RENAME Title Heading');
  assert.equal(textStyleRenameCommand('My Style', 'Dash Copy'), 'STYLE RENAME "My Style" "Dash Copy"');
  assert.equal(textStyleRenameCommand('Title', 'Bad"Name'), null);
  assert.equal(textStyleDeleteCommand('Title'), 'STYLE DELETE Title');
  assert.equal(textStyleDeleteCommand('a"b'), null);
  assert.equal(textStyleNameErrorKey('', []), 'text_style.error.required');
  assert.equal(textStyleNameErrorKey('a"b', []), 'text_style.error.invalid_name');
  assert.equal(textStyleNameErrorKey('standard', ['Standard']), 'text_style.error.duplicate');
  assert.equal(textStyleNameErrorKey('Standard', ['Standard'], 'Standard'), null);
  assert.equal(textStyleKeyErrorKey(''), 'text_style.error.key_required');
  assert.equal(textStyleKeyErrorKey('fonts/a b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a,b.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/a\n.ttf'), 'text_style.error.key_invalid');
  assert.equal(textStyleKeyErrorKey('fonts/noto-sans.ttf'), null);
  assert.deepEqual(normalizeTextStyleKeys([' a ', 'b', 'a', '']), ['a', 'b']);
  const modify = textStyleModifyPlan(titled, ['fonts/noto-sans.ttf', 'fonts/noto-bold.ttf', 'fonts/extra.ttf']);
  assert.equal(modify.changed, true);
  assert.equal(modify.errorKey, null);
  assert.equal(textStyleKeysCommand('Title', modify.keys),
    'STYLE SET Title KEYS fonts/noto-sans.ttf,fonts/noto-bold.ttf,fonts/extra.ttf');
  assert.equal(textStyleKeysCommand('Title', []), 'STYLE SET Title KEYS ""');
  assert.equal(textStyleKeysCommand('My Style', ['fonts/a.ttf']), 'STYLE SET "My Style" KEYS fonts/a.ttf');
  assert.equal(textStyleKeysCommand('Title', ['fonts/a b.ttf']), null);

  const ready = textStyleSetCurrentPlan('Title', 'Standard');
  assert.equal(ready.enabled, true);
  assert.equal(ready.reasonKey, null);
  assert.equal(ready.command, 'SETVAR TEXTSTYLE Title');
  assert.equal(textStyleCurrentCommand('Title'), 'SETVAR TEXTSTYLE Title');
  assert.equal(textStyleCurrentCommand('  Title  '), 'SETVAR TEXTSTYLE Title');
  assert.equal(textStyleCurrentCommand(''), null);
  assert.equal(textStyleSetCurrentPlan('Standard', 'Standard').enabled, false);
  assert.equal(textStyleSetCurrentPlan('Standard', 'Standard').reasonKey, 'text_style.set_current.already_current');
  assert.equal(textStyleSetCurrentPlan('Title', null).enabled, false);
  assert.equal(textStyleSetCurrentPlan('Title', null).reasonKey, 'text_style.set_current.no_current');
  assert.equal(textStyleSetCurrentPlan('bad\nname', 'Standard').command, null);
  assert.equal(textStyleSetCurrentPlan(null, 'Standard').enabled, false);
  assert.equal(textStyleSetCurrentPlan(null, 'Standard').reasonKey, 'text_style.set_current.no_selection');

  const dialog = await readModule('components/TextStyleDialog.tsx');
  // Only the real command funnel plus the read-only status projection; no
  // second channel and no local current mirror.
  const shellMembers = [...dialog.matchAll(/\bshell\.([A-Za-z0-9_]+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(shellMembers)].sort(), ['status', 'submitCommand'].sort());
  assert.equal((dialog.match(/await shell\.submitCommand\(/g) ?? []).length, 2);
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('await shell.submitCommand(currentPlan.command)'));
  assert.ok(dialog.includes('await run(textStyleNewCommand(name, newBase || null), name)'));
  assert.ok(dialog.includes('await run(textStyleRenameCommand(selectedStyle.name, next), next)'));
  assert.ok(dialog.includes('await run(textStyleDeleteCommand(selectedStyle.name), null)'));
  assert.ok(dialog.includes('await run(plan.command)'));
  assert.ok(dialog.includes('textStyleSetCurrentPlan(selectedStyle?.name ?? null, current)'));
  assert.ok(dialog.includes('const currentPlan = textStyleSetCurrentPlan(selectedStyle?.name ?? null, current);'));
  // Keystrokes and key-list edits never write: only Apply/Set Current do.
  const addKeyStart = dialog.indexOf('function addKey');
  const editFieldStart = dialog.indexOf('function editField');
  const applyStart = dialog.indexOf('async function applyChanges');
  assert.ok(addKeyStart > 0 && editFieldStart > addKeyStart && applyStart > editFieldStart);
  for (const [label, slice] of [
    ['addKey/removeKey', dialog.slice(addKeyStart, editFieldStart)],
    ['editField', dialog.slice(editFieldStart, applyStart)],
  ]) {
    assert.equal(slice.includes('submitCommand'), false, `${label} must not submit`);
    assert.equal(slice.includes('run('), false, `${label} must not run a command`);
  }
});

test('modal focus, Tab containment, Escape/backdrop and busy-close stay guarded', async () => {
  const dialog = await readModule('components/TextStyleDialog.tsx');
  // Dialog semantics and modal card.
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="text-style-heading"'));
  assert.ok(dialog.includes('aria-busy={busy || undefined}'));
  assert.ok(dialog.includes('tabIndex={-1}'));
  assert.ok(dialog.includes('data-testid="text-style"'));

  // Tab is trapped inside the card (both directions, wrap from outside/last).
  assert.ok(dialog.includes('function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void'));
  for (const selector of [
    "'button:not([disabled])'", "'[href]'", "'input:not([disabled])'",
    "'select:not([disabled])'", "'textarea:not([disabled])'", '\'[tabindex]:not([tabindex="-1"])\'',
  ]) {
    assert.ok(dialog.includes(selector), `missing focusable selector ${selector}`);
  }
  assert.ok(dialog.includes("if (event.key === 'Tab') trapTabKey(event, dialogRef.current);"));
  assert.ok(dialog.includes('if (event.shiftKey && (!inside || activeElement === first))'));
  assert.ok(dialog.includes('last.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('first.focus({ preventScroll: true });'));

  // Escape closes only when not busy; the backdrop and Close/Cancel share the
  // same requestClose guard.
  assert.ok(dialog.includes('function requestClose(): void {'));
  assert.ok(dialog.includes('if (busy) return;'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}'));
  assert.ok(dialog.includes("if (event.key !== 'Escape') {"));
  assert.ok(dialog.includes('if (event.defaultPrevented) return;'));
  assert.ok(dialog.includes('requestClose();'));
  assert.ok(dialog.includes('}, [busy, onClose]);'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("window.removeEventListener('keydown', onKeyDown, true)"));

  const closeIndex = dialog.indexOf("label={t('dialog.options.close')}");
  assert.ok(closeIndex > 0);
  const closeSlice = dialog.slice(dialog.lastIndexOf('<IconButton', closeIndex), dialog.indexOf('/>', closeIndex) + 2);
  assert.ok(closeSlice.includes("title={busy ? t('linux.busy') : t('dialog.options.close')}"));
  assert.ok(closeSlice.includes('disabled={busy}'));
  assert.ok(closeSlice.includes('onClick={requestClose}'));

  const footerCancelIndex = dialog.lastIndexOf("t('dialog.options.cancel')");
  const footerCancel = buttonSliceAt(dialog, footerCancelIndex);
  assert.ok(footerCancel.includes('disabled={busy}'));
  assert.ok(footerCancel.includes('title={busyTitle}'));
  assert.ok(footerCancel.includes('onClick={requestClose}'));

  const applyIndex = dialog.indexOf("t('text_style.apply')");
  const apply = buttonSliceAt(dialog, applyIndex);
  assert.ok(apply.includes('disabled={disabled || !selectedStyle || !plan || !plan.changed || plan.errorKey !== null}'));
  assert.ok(apply.includes('aria-busy={busy || undefined}'));
  assert.ok(apply.includes('onClick={() => { void applyChanges(); }}'));
  assert.ok(apply.includes("title={busy"));
  assert.ok(apply.includes("t('linux.busy')"));
  assert.ok(apply.includes('plan?.errorKey != null'));

  // Side buttons: Set Current remains the only enabled state when the selected
  // row is not already current; New/Delete/Rename explain unavailable states.
  const setCurrentIndex = dialog.indexOf("{t('text_style.set_current')}");
  assert.ok(setCurrentIndex > 0);
  const setCurrent = buttonSliceAt(dialog, setCurrentIndex);
  assert.ok(setCurrent.includes('disabled={disabled || !currentPlan.enabled}'));
  assert.ok(setCurrent.includes('title={setCurrentTitle}'));
  assert.ok(setCurrent.includes('aria-pressed') === false);
  assert.ok(dialog.includes("const setCurrentTitle = busy"));
  assert.ok(dialog.includes("t('linux.busy')"));
  assert.ok(dialog.includes("? t(currentPlan.reasonKey)"));
  assert.ok(dialog.includes('(currentPlan.command ?? t(\'text_style.set_current\'))'));
  const newIndex = dialog.indexOf("t('text_style.new')", setCurrentIndex);
  const newButton = buttonSliceAt(dialog, newIndex);
  assert.ok(newButton.includes('disabled={disabled || styles.length === 0}'));
  assert.ok(newButton.includes('title={disabled ? busyTitle ?? notReadyTitle : undefined}'));
  const deleteIndex = dialog.indexOf("t('text_style.delete')", newIndex);
  const deleteButton = buttonSliceAt(dialog, deleteIndex);
  assert.ok(deleteButton.includes('disabled={disabled || !selectedStyle}'));
  assert.ok(deleteButton.includes('busyTitle'));
  assert.ok(deleteButton.includes("t('text_style.set_current.no_selection')"));
  const renameIndex = dialog.indexOf("t('text_style.rename')", deleteIndex);
  const renameButton = buttonSliceAt(dialog, renameIndex);
  assert.ok(renameButton.includes('disabled={disabled || !selectedStyle}'));
  assert.ok(renameButton.includes('busyTitle'));

  // Help stays a disabled pending placeholder with its catalog tooltip.
  assert.ok(dialog.includes("disabled data-pending=\"true\" title={t('text_style.pending.help')}"));

  // Inline forms: focus lands on the name input, rename selects the old name;
  // all inline buttons/inputs are locked while busy and Cancel is local.
  assert.ok(dialog.includes("if (mode === 'new') newNameRef.current?.focus?.({ preventScroll: true });"));
  assert.ok(dialog.includes("renameNameRef.current?.focus?.({ preventScroll: true });"));
  assert.ok(dialog.includes('renameNameRef.current?.select?.();'));
  assert.ok(dialog.includes('disabled={busy} title={busyTitle}'));
  assert.ok(dialog.includes("onClick={() => setMode('none')}"));
  assert.ok(dialog.includes('<form className="text-style__inline"'));
  assert.ok(dialog.includes('type="submit"'));
  assert.ok(dialog.includes("t('text_style.create')"));
  assert.ok(dialog.includes("t('text_style.apply_rename')"));
  assert.ok(dialog.includes("t('tool.cancel')"));

  // Delete confirmation is a real two-choice alert; its actions lock while busy.
  assert.ok(dialog.includes('<div className="text-style__confirm" role="alert">'));
  assert.ok(dialog.includes("t('text_style.delete_confirm', { name: selectedStyle.name })"));
  assert.ok(dialog.includes('onClick={() => { void confirmDelete(); }}'));

  // Initial focus prefers the selected row, then the first live control; the
  // opener gets focus back only when it is still connected.
  assert.ok(dialog.includes('[data-autofocus="true"]:not(:disabled)'));
  assert.ok(dialog.includes('[data-style-name]:not(:disabled)'));
  assert.ok(dialog.includes("button:not(:disabled)"));
  assert.ok(dialog.includes('previous.isConnected'));
  assert.ok(dialog.includes('previous.focus({ preventScroll: true })'));

  // Resource-key controls carry labels/titles and lock with busy/no-document.
  assert.ok(dialog.includes("label={t('text_style.remove_key')}"));
  assert.ok(dialog.includes("title={busy ? t('linux.busy') : t('text_style.remove_key')}"));
  assert.ok(dialog.includes('aria-label={t(\'text_style.key_placeholder\')}'));
  assert.ok(dialog.includes("if (event.key !== 'Enter' || event.nativeEvent.isComposing) return;"));
  assert.ok(dialog.includes('title={disabled ? busyTitle ?? notReadyTitle : undefined}'));
  assert.ok(dialog.includes('disabled={disabled || (draftKeys === null && draft === null)}'));
  assert.ok(dialog.includes('onClick={() => { setDraftKeys(null); setDraft(null); setError(null); }}'));
  // Field controls expose their label and disable/explain the dependency.
  assert.ok(dialog.includes('aria-label={label}'));
  assert.ok(dialog.includes('const title = dependencyKey === null ? label : t(dependencyKey);'));
});

test('sources stay free of CJK/product/dev notes, new keys, extra I/O and status writes', async () => {
  const modules = {
    dialog: await readModule('components/TextStyleDialog.tsx'),
    model: await readModule('properties/text-style.ts'),
    modify: await readModule('properties/modify-plan.ts'),
    css: await readModule('components/text-style.css'),
  };
  for (const [name, source] of Object.entries(modules)) {
    assert.equal(CJK.test(source), false, `${name}: hardcoded CJK`);
    assert.equal(DEV_NOTE.test(stripComments(source)), false, `${name}: development note`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${name}: product name`);
  }
  for (const name of ['dialog', 'model', 'modify']) {
    assert.equal(DIRECT_IO.test(stripComments(modules[name])), false, `${name}: direct I/O`);
    assert.equal(STATUS_WRITE.test(stripComments(modules[name])), false, `${name}: status write`);
  }
  // Every key the dialog/model reads exists in both catalogs, and the
  // text_style namespace agrees key-for-key between locales (no count pinned).
  const keys = new Set();
  for (const source of [modules.dialog, modules.model, modules.modify]) {
    for (const match of source.matchAll(/\bt\(\s*'([^']+)'/g)) keys.add(match[1]);
    for (const match of source.matchAll(/'(text_style\.[A-Za-z0-9_.]+)'/g)) keys.add(match[1]);
  }
  for (const filter of TEXT_STYLE_LIST_FILTERS) {
    keys.add(filter.labelKey);
    if (filter.pendingKey) keys.add(filter.pendingKey);
  }
  for (const group of TEXT_STYLE_FIELD_GROUPS) {
    keys.add(group.labelKey);
    for (const field of group.fields) keys.add(field.labelKey);
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.equal(PRODUCT.test(en[key]), false, `en product name in ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name in ${key}`);
  }
  const scoped = key => key.startsWith('text_style.');
  assert.deepEqual(
    Object.keys(en).filter(scoped).sort(),
    Object.keys(zh).filter(scoped).sort(),
    'text_style keys match between locales',
  );
  // This hardening pass reuses existing keys; the loading/busy wording is not
  // invented locally.
  for (const key of [
    'field.loading', 'linux.busy', 'dialog.options.close', 'dialog.options.cancel', 'tool.cancel',
    'ribbon.current_text_style.current', 'text_style.no_document', 'text_style.empty',
    'text_style.error.failed', 'text_style.set_current.no_selection',
  ]) {
    assert.ok(zh[key]?.trim(), `zh-CN missing ${key}`);
    assert.ok(en[key]?.trim(), `en missing ${key}`);
  }
});

test('CSS stays scoped, ellipsizes long names/fonts and keeps >=22px targets without overflow', async () => {
  const css = await readModule('components/text-style.css');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 40, 'the stylesheet was parsed');
  for (const selector of selectors) {
    assert.ok(selector.startsWith('.text-style'), `unscoped selector: ${selector}`);
  }

  // Dialog box is viewport-bounded with internal scrolling; the grid collapses
  // to one column on narrow windows.
  const root = declarationsFor(css, '.text-style');
  assert.equal(root.width, 'min(616px, calc(100vw - 32px))');
  assert.equal(root.overflow, 'hidden');
  const body = declarationsFor(css, '.text-style__body');
  assert.equal(body.flex, '1 1 auto');
  assert.equal(body['min-height'], '0');
  assert.equal(body['overflow-y'], 'auto');
  assert.equal(body['overscroll-behavior'], 'contain');
  const layout = declarationsFor(css, '.text-style__layout');
  assert.equal(layout['grid-template-columns'], '176px minmax(0, 1fr)');
  assert.equal(layout['min-height'], '0');
  assert.equal(declarationsFor(css, '.text-style__left')['min-width'], '0');
  assert.equal(declarationsFor(css, '.text-style__right')['min-width'], '0');
  assert.equal(declarationsFor(css, '.text-style__groups')['min-width'], '0');
  assert.equal(declarationsFor(css, '.text-style__group-body')['grid-template-columns'], 'minmax(0, 1fr) minmax(0, 1fr)');
  assert.equal(declarationsFor(css, '.text-style__list')['max-height'], '170px');
  assert.equal(declarationsFor(css, '.text-style__list')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.text-style__keys')['max-height'], '220px');
  assert.equal(declarationsFor(css, '.text-style__keys')['overflow-y'], 'auto');
  assert.equal(declarationsFor(css, '.text-style__inline')['min-width'], '0');
  assert.equal(declarationsFor(css, '.text-style__inline-field')['min-width'], '0');
  assert.equal(declarationsFor(css, '.text-style__filter')['min-width'], '0');
  assert.ok(css.includes('max-height: calc(100vh - 32px);'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.match(css, /@media \(max-width: 600px\) \{[\s\S]*\.text-style__layout \{ grid-template-columns: minmax\(0, 1fr\); \}/);

  // Every interactive surface meets the 22px floor (xs buttons included).
  const button = declarationsFor(css, '.text-style .ui-button');
  assert.ok(px(button['min-height']) >= 22, 'dialog buttons min-height');
  assert.ok(px(button['min-width']) >= 22, 'dialog buttons min-width');
  const icon = declarationsFor(css, '.text-style .ui-icon-button');
  assert.ok(px(icon['min-height']) >= 22, 'icon buttons min-height');
  assert.ok(px(icon['min-width']) >= 22, 'icon buttons min-width');
  assert.ok(px(declarationsFor(css, '.text-style__row')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.text-style__key-row')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.text-style__pending-check')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.text-style__resources > summary')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.text-style__filter select')['min-height']) >= 22);
  assert.ok(px(declarationsFor(css, '.text-style__pending-input')['min-height']) >= 22);
  for (const selector of [
    '.text-style__inline-field input', '.text-style__inline-field select', '.text-style__key-input',
  ]) {
    assert.ok(px(declarationsFor(css, selector)['min-height']) >= 22, selector);
  }

  // Long style names, keys, headings and font tokens ellipsize with a full
  // title in the component, and long error/name text wraps instead of widening.
  const rowName = declarationsFor(css, '.text-style__row-name');
  assert.equal(rowName.overflow, 'hidden');
  assert.equal(rowName['text-overflow'], 'ellipsis');
  assert.equal(rowName['white-space'], 'nowrap');
  const key = declarationsFor(css, '.text-style__key');
  assert.equal(key.overflow, 'hidden');
  assert.equal(key['text-overflow'], 'ellipsis');
  assert.equal(key['white-space'], 'nowrap');
  const head = declarationsFor(css, '.text-style__head h2');
  assert.equal(head.overflow, 'hidden');
  assert.equal(head['text-overflow'], 'ellipsis');
  assert.equal(head['white-space'], 'nowrap');
  const select = declarationsFor(css, '.text-style__pending-field select.text-style__pending-input');
  assert.equal(select.overflow, 'hidden');
  assert.equal(select['text-overflow'], 'ellipsis');
  assert.equal(select['white-space'], 'nowrap');
  assert.equal(declarationsFor(css, '.text-style__current')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.text-style__confirm span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.text-style__pending-check span')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.text-style__error')['overflow-wrap'], 'anywhere');
  assert.equal(declarationsFor(css, '.text-style__pending-input')['min-width'], '0');
});
