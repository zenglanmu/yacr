// BIM domain status bar audit.
//
// `DomainStatusBar` is the shared renderer for any profile that registers a
// `statusBar` slot (BIM uses `BIM_STATUS_BAR`). This audit pins the audited
// contract: every readout is a real `cad_status` projection, the selection-filter
// entry stays a real `FILTER` command, disabled commands explain their real
// refusal rather than only a hint, background progress chips are announced,
// error/notice banners keep their roles and full message names, long/narrow text
// is ellipsized with a full `title`, and the stylesheets stay block-scoped with
// >=22px touch targets and no overflow. It is a source/pure-model audit: no DOM
// mount and no compile/test command is run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';
import { BUSY_KEY, NO_DOCUMENT_KEY, unavailableReasonKey } from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|YACR|SolidWorks|ArchiCAD|2024)\b/i;
const DIRECT_IO = /\b(?:fetch|XMLHttpRequest|localStorage|sessionStorage|indexedDB|WebSocket)\b|@tauri-apps|\binvoke\s*\(|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

function stripComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function rulesOf(css) {
  const code = stripComments(css);
  const out = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.replace(/\s+/g, ' ').trim();
      if (selector !== '') out.push({ selector, body: match[2] });
    }
  }
  return out;
}

function declarationsOf(css, selector) {
  const found = rulesOf(css).filter(rule => rule.selector === selector);
  assert.ok(found.length > 0, `missing CSS rule ${selector}`);
  return found.map(rule => rule.body).join('\n');
}

function px(value) {
  const match = /^([\d.]+)px$/.exec(String(value ?? '').trim());
  return match === null ? NaN : Number(match[1]);
}

function declaration(body, property) {
  const match = new RegExp(`(?:^|;)\\s*${property}\\s*:\\s*([^;]+)`, 'm').exec(body);
  return match === null ? null : match[1].trim();
}

test('the BIM bar keeps its live readouts and real projection seams', async () => {
  const spec = BIM_STATUS_BAR;
  assert.equal(spec.id, 'bim.statusbar');
  assert.equal(spec.ariaLabelKey, 'bim.status.aria');
  assert.deepEqual([...(spec.readouts ?? [])], [
    'toolStep', 'selection', 'viewMode', 'space', 'workset', 'designOption',
  ]);

  const source = await readModule('components/DomainStatusBar.tsx');
  assert.ok(source.includes('toolStepPromptKey(shell.status?.tool, shell.status?.selection)'), 'tool step reads the host tool');
  assert.ok(source.includes("t('status.hint.select')"), 'the idle hint is the shared Select sentence');
  assert.ok(source.includes('shell.status?.selection?.count ?? 0'), 'selection reads the host count');
  assert.ok(source.includes("t('status.selection', { count })"));
  assert.ok(source.includes('viewModeReadout(shell.status?.view ?? null)'));
  assert.ok(source.includes('activeSpaceOf(shell.status)'));
  assert.ok(source.includes('status.space.sheet') && source.includes('status.space.model'));
  assert.ok(source.includes('worksetSelectOptions({'));
  assert.ok(source.includes('worksets: shell.status?.worksets'));
  assert.ok(source.includes("shell.canCommand('WORKSETS')"));
  assert.ok(source.includes('worksetSwitchCommand(event.currentTarget.value)'));
  assert.ok(source.includes('designOptionSelectOptions({'));
  assert.ok(source.includes('designOptions: shell.status?.designOptions'));
  assert.ok(source.includes("shell.canCommand('DESIGNOPTIONS')"));
  assert.ok(source.includes('designOptionSwitchCommand(event.currentTarget.value)'));
  assert.equal(source.includes('useState'), false, 'no local mirror in the domain strip');
  assert.equal(STATUS_WRITE.test(source), false, 'the strip never writes host status');
});

test('the selection-filter entry stays the real FILTER command', () => {
  const items = BIM_STATUS_BAR.items ?? [];
  const filter = items.find(item => item.id === 'bim.status.filter');
  assert.ok(filter, 'the BIM bar keeps its selection-filter button');
  assert.equal(filter.command, 'FILTER');
  assert.equal(filter.action, undefined);
  assert.equal(filter.pendingKey, undefined, 'the filter entry is not a pending placeholder');
  assert.equal(filter.icon, 'filter');
  assert.equal(filter.labelKey, 'selection_filter.group.select');
  assert.equal(filter.hintKey, 'selection_filter.title');

  // FILTER is document-scoped: with no drawing the disabled title must name the
  // catalog's own no-document sentence, not the generic hint or unsupported text.
  assert.equal(DOCUMENT_SCOPED_COMMANDS.includes('FILTER'), true);
  assert.equal(NO_DOCUMENT_KEY, 'plot.no_document');
  assert.equal(unavailableReasonKey('FILTER', { status: null, pending: false }), 'command.unsupported');
  assert.equal(
    unavailableReasonKey('FILTER', { status: { loading: true, documentLabel: 'Plan' }, pending: false }),
    BUSY_KEY,
  );
});

test('disabled command items carry the real refusal in their title', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const itemBlock = source.slice(source.indexOf('function Item('), source.indexOf('export function DomainStatusBar'));
  assert.ok(itemBlock.length > 0);
  assert.ok(itemBlock.includes('const admitted = item.command !== undefined ? shell.canCommand(item.command) : false;'));
  assert.ok(itemBlock.includes('const refusal ='));
  assert.ok(itemBlock.includes('DOCUMENT_SCOPED_COMMANDS.includes(item.command)'));
  assert.ok(itemBlock.includes('shell.status !== null && !shell.loading && !shell.documentOpen'));
  assert.ok(itemBlock.includes('t(NO_DOCUMENT_KEY, { command: label })'));
  assert.ok(itemBlock.includes('unavailableReasonKey(item.command, { status: shell.status, pending: shell.pending })'));
  assert.ok(itemBlock.includes('{ command: label }'), 'the reason interpolates the visible label');
  assert.ok(itemBlock.includes('item.pendingText ?? t(pendingKey)'), 'pending items keep their named capability');
  assert.ok(itemBlock.includes('const title = refusal ?? (item.hintKey !== undefined ? t(item.hintKey) : label);'),
    'the hint is used only for a live item; a disabled command uses its refusal');
  assert.ok(source.includes("import { NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';"));
  assert.ok(source.includes("import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';"));
});

test('background progress chips are polite status regions with full titles', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  assert.ok(source.includes('make2dProgressView(shell.status?.make2dProgress, t)'));
  assert.ok(source.includes('pointCloudAttachProgressView(shell.status?.pointCloudAttachProgress, t)'));
  assert.ok(source.includes('recoveryProgressView(shell.status?.recoveryProgress, t)'));

  const marker = 'className="domain-statusbar__progress"';
  let from = 0;
  const chips = [];
  while (true) {
    const start = source.indexOf(marker, from);
    if (start < 0) break;
    chips.push(source.slice(start, start + 320));
    from = start + marker.length;
  }
  assert.equal(chips.length, 3, 'all three background jobs render one chip each');
  for (const [index, label] of ['make2d.label', 'pointCloudAttach.label', 'recovery.label'].entries()) {
    const chip = chips[index];
    assert.ok(chip.includes('role="status"'), `${label} chip has status role`);
    assert.ok(chip.includes('aria-live="polite"'), `${label} chip is a polite live region`);
    assert.ok(chip.includes(`title={${label}}`), `${label} chip exposes its full label`);
  }
});

test('error and notice banners keep their roles and full message text', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  assert.ok(source.includes('role="alert"'), 'the error banner is announced as an alert');
  assert.ok(source.includes('role="status"'), 'notices are announced as status');
  assert.ok(source.includes("aria-label={`${t('error.status.open')}: ${bannerText}`}"),
    'the error trigger name includes the visible message it opens');
  assert.equal(source.includes("aria-label={t('error.status.open')}"), false,
    'the error trigger label must not drop the visible message');
  assert.ok(source.includes('title={shell.errorText ?? undefined}'), 'long banner text stays reachable by title');
  assert.ok(source.includes('statusBannerText(shell.errorText, t)'), 'notifications use the shared banner wording');
  assert.ok(source.includes("bannerTone(shell.errorText ?? '') === 'error'"));
  assert.ok(source.includes('className={`domain-statusbar__notice domain-statusbar__notice--${bannerTone(shell.errorText ?? \'\')}`}'));
  assert.ok(source.includes('reportError({'), 'clicking the error opens the report through the shared reporter');
});

test('long readout and command text is ellipsized with the full value in title', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  assert.ok(source.includes('className="domain-statusbar__hint" title={text}'));
  assert.ok((source.match(/className="domain-statusbar__readout" title=\{text\}/g) ?? []).length >= 4,
    'selection, space, workset and design-option readouts expose their full value');
  assert.ok(source.includes('className="domain-statusbar__readout" title={t(view.titleKey)}'));
  assert.ok(source.includes('title={`${t(\'bim.item.worksets\')}: ${name}`}'), 'the workset select titles the full name');
  assert.ok(source.includes('title={`${t(\'bim.designoptions.title\')}: ${name}`}'), 'the design-option select titles the full name');
  assert.ok(source.includes('title={title}'), 'command buttons title their label or refusal');
  assert.equal(source.includes('text-overflow'), false, 'ellipsis lives in CSS, not inline styles');
});

test('every catalog key the audited strip reads resolves in both locales', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const keys = new Set([...source.matchAll(/\bt\('([A-Za-z0-9_.]+)'/g)].map(match => match[1]));
  for (const item of BIM_STATUS_BAR.items ?? []) {
    keys.add(item.labelKey);
    if (item.hintKey !== undefined) keys.add(item.hintKey);
    if (item.pendingKey !== undefined) keys.add(item.pendingKey);
  }
  keys.add(NO_DOCUMENT_KEY);
  keys.add('command.unsupported');
  assert.ok(keys.size > 0, 'the scan found real catalog keys');
  for (const locale of [zh, en]) {
    for (const key of keys) {
      assert.equal(typeof locale[key], 'string', `missing catalog key ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty catalog key ${key}`);
    }
  }
});

test('the strip carries no hard-coded copy, product name, I/O or status write', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const spec = await readModule('domains/bim/statusbar.ts');
  for (const text of [source, spec]) {
    assert.equal(CJK.test(stripComments(text)), false, 'no hard-coded CJK');
    assert.doesNotMatch(stripComments(text), PRODUCT, 'no reference product name in shipped copy');
    assert.doesNotMatch(text, DIRECT_IO, 'no direct I/O or IPC');
    assert.equal(STATUS_WRITE.test(text), false, 'no host status write');
  }
  assert.equal(source.includes('useState'), false, 'no local state mirror');
  assert.equal(spec.includes('invoke('), false, 'the spec is pure data');
  assert.equal(CJK.test(spec), false);
});

test('the status bar stylesheets stay scoped, bounded and touch-sized', async () => {
  const sheets = [
    ['components/domain-statusbar.css', ['components/domain-statusbar.css']],
    ['components/workset-select.css', ['components/workset-select.css']],
    ['components/design-option-select.css', ['components/design-option-select.css']],
  ];
  const read = {};
  for (const [name] of sheets) {
    const css = await readModule(name);
    read[name] = css;
    const code = stripComments(css);
    assert.equal(CJK.test(code), false, `${name} has no hard-coded CJK`);
    assert.doesNotMatch(code, PRODUCT, `${name} has no reference product name`);
    const allRules = rulesOf(css);
    assert.ok(allRules.length > 0, `${name} defines at least one rule`);
    for (const entry of allRules) {
      assert.ok(entry.selector.startsWith('.domain-statusbar'), `${name} selector ${entry.selector} is scoped`);
      assert.equal(/(^|[\s,])\.statusbar(?!__|--)/.test(entry.selector), false, `${entry.selector} must not hit the drafting bar`);
      assert.equal(/^(\*|body|html|button|select|:root)/.test(entry.selector), false, `${entry.selector} is not global`);
    }
  }

  const barCss = read['components/domain-statusbar.css'];
  const bar = declarationsOf(barCss, '.domain-statusbar');
  assert.equal(declaration(bar, 'overflow'), 'hidden', 'the row clips at its own edge');
  assert.equal(declaration(bar, 'white-space'), 'nowrap');
  assert.equal(declaration(bar, 'height'), '24px');

  const group = declarationsOf(barCss, '.domain-statusbar__group');
  assert.equal(declaration(group, 'min-width'), '0');
  assert.equal(declaration(group, 'flex'), '0 1 auto');

  for (const selector of ['.domain-statusbar__hint', '.domain-statusbar__readout']) {
    const rule = declarationsOf(barCss, selector);
    assert.equal(declaration(rule, 'min-width'), '0', `${selector} can shrink`);
    assert.equal(declaration(rule, 'overflow'), 'hidden', `${selector} clips`);
    assert.equal(declaration(rule, 'text-overflow'), 'ellipsis', `${selector} ellipsizes`);
    assert.equal(declaration(rule, 'white-space'), 'nowrap', `${selector} stays one line`);
  }

  const item = declarationsOf(barCss, '.domain-statusbar__item');
  assert.ok(px(declaration(item, 'min-height')) >= 22, 'command touch target is >=22px');
  assert.equal(declaration(item, 'min-width'), '0');
  assert.equal(declaration(item, 'flex'), '0 1 auto');
  const itemLabel = declarationsOf(barCss, '.domain-statusbar__item > span');
  assert.equal(declaration(itemLabel, 'min-width'), '0');
  assert.equal(declaration(itemLabel, 'overflow'), 'hidden');
  assert.equal(declaration(itemLabel, 'text-overflow'), 'ellipsis');

  const error = declarationsOf(barCss, '.domain-statusbar__error');
  assert.ok(px(declaration(error, 'min-height')) >= 22, 'error trigger touch target is >=22px');
  assert.ok(declaration(error, 'max-width') !== null, 'error chip is bounded');
  assert.ok(declaration(error, 'color').includes('--danger'));

  for (const selector of [
    '.domain-statusbar__error',
    '.domain-statusbar__notice',
    '.domain-statusbar__progress',
  ]) {
    const chip = declarationsOf(barCss, selector);
    assert.equal(declaration(chip, 'min-width'), '0', `${selector} can shrink`);
    assert.ok(declaration(chip, 'max-width') !== null, `${selector} is bounded`);
    assert.equal(declaration(chip, 'overflow'), 'hidden', `${selector} clips`);
  }
  const notice = declarationsOf(barCss, '.domain-statusbar__notice');
  assert.ok(declaration(notice, 'max-width') !== null);
  const progress = declarationsOf(barCss, '.domain-statusbar__progress');
  assert.ok(declaration(progress, 'max-width') !== null);
  assert.ok(declaration(progress, 'color').includes('--accent-text'));

  for (const selector of [
    '.domain-statusbar__error span',
    '.domain-statusbar__notice span',
    '.domain-statusbar__progress > span',
  ]) {
    const inner = declarationsOf(barCss, selector);
    assert.equal(declaration(inner, 'min-width'), '0');
    assert.equal(declaration(inner, 'overflow'), 'hidden');
    assert.equal(declaration(inner, 'text-overflow'), 'ellipsis');
    assert.equal(declaration(inner, 'white-space'), 'nowrap');
  }

  const worksetCss = read['components/workset-select.css'];
  const workset = declarationsOf(worksetCss, '.domain-statusbar__workset-select');
  assert.ok(px(declaration(workset, 'height')) >= 22, 'the workset select is a 22px touch target');
  assert.ok(px(declaration(workset, 'min-height')) >= 22);
  assert.ok(declaration(workset, 'max-width') !== null, 'the workset select is bounded');
  assert.equal(declaration(workset, 'min-width'), '0');

  const designOptionCss = read['components/design-option-select.css'];
  const designOption = declarationsOf(designOptionCss, '.domain-statusbar__designoption-select');
  assert.ok(px(declaration(designOption, 'height')) >= 22, 'the design-option select is a 22px touch target');
  assert.ok(px(declaration(designOption, 'min-height')) >= 22);
  assert.ok(declaration(designOption, 'max-width') !== null, 'the design-option select is bounded');
  assert.equal(declaration(designOption, 'min-width'), '0');
});
