// Audit contracts for the navigation rail and dock:
//
//   * the rail's hooks run unconditionally before the closed-rail early return
//     (the compact layout starts closed, so a hook-order change on expand would
//     crash React);
//   * the tools are the real catalog commands, dispatched through the shared
//     admission/refusal table, and the palette toggles are real shell actions;
//   * disabled tools explain themselves with the shared reason (ORBIT is a
//     gesture, not "unsupported"), and labels stay in `aria-label`/`title` so a
//     long catalog sentence cannot overflow the icon column;
//   * the vertical toolbar is announced and keyboard-operable (Up/Down/Home/End
//     roving over enabled buttons), the collapse control reports what it
//     controls, and focus styling exists for every control;
//   * touch targets stay at least 22px, the dock stays capped/scrolling inside
//     the drawing row so it cannot cover the canvas, and every selector/token in
//     the polish stylesheet stays scoped to the navigation components;
//   * the files add no i18n key, hard-coded CJK/product name, I/O or additional
//     host status write.
//
// Source-level assertions like the sibling style/audit suites: no DOM or CSS
// engine is loaded here.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule, readCatalog } from './helpers.ts';
import { commandById, unavailableReasonKey } from '../src/commands/commands.ts';

/** The declaration block of the first exact `selector {` rule in `css`. */
function ruleFor(css, selector) {
  const start = css.indexOf(`${selector} {`);
  assert.ok(start >= 0, `${selector} has a rule`);
  return css.slice(start, css.indexOf('}', start));
}

/** All selectors in a comment-free stylesheet (comma lists split apart). */
function selectorsOf(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const found = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(clean))) {
    for (const part of match[1].split(',')) {
      const selector = part.trim().replace(/\s+/g, ' ');
      if (selector) found.push(selector);
    }
  }
  return found;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function pxDeclaration(css, selector, property) {
  const block = ruleFor(css, selector);
  const match = new RegExp(`${property}:\\s*(\\d+)px`).exec(block);
  assert.ok(match, `${selector} declares ${property}`);
  return Number(match[1]);
}

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /AutoCAD|SolidWorks|SketchUp|Trimble|Revit|Inventor|Navisworks|yacr/i;
const RAIL_IDS = ['FIT', 'ZOOMIN', 'ZOOMOUT', 'PAN', 'ORBIT'];
const NAV_CATALOG_KEYS = [
  'shell.nav',
  'properties.panel',
  'layers.panel',
  'fileinfo.title',
  'diagnostics.title',
  'resources.references',
];
const NAVRAIL_KEYS = ['navrail.collapse', 'navrail.expand', 'navrail.hidden'];
const REFUSAL_KEYS = ['view.orbit.gesture', 'plot.no_document', 'linux.busy', 'command.unsupported', 'command.domain'];

test('the rail runs every hook before its closed-rail early return', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const body = rail.slice(rail.indexOf('export function NavRail'));
  const gate = body.indexOf('if (!open) return null;');
  assert.ok(gate > 0, 'the closed rail still returns null');
  for (const hook of [
    'useI18n(',
    'useShell(',
    'useRenderedDomain(',
    'useSidebarContributions(',
    'useActiveSidebarId(',
  ]) {
    const at = body.indexOf(hook);
    assert.ok(at > 0 && at < gate, `${hook} runs before the open gate`);
  }
  const afterGate = body.slice(gate);
  assert.equal(
    /\buse[A-Z][A-Za-z0-9]*\s*\(/.test(afterGate),
    false,
    'no hook call sits after the closed-rail early return',
  );
  assert.ok(afterGate.includes('palettesOffered(shell)'), 'the carrier gate is still read when open');
});

test('the rail exposes the real navigation commands in order and keeps the viewer subset', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const icons = await readModule('icons.tsx');
  const catalog = await readModule('commands/catalog-draw-annotate.ts');
  assert.ok(rail.includes("const NAV_ITEMS = ['FIT', 'ZOOMIN', 'ZOOMOUT', 'PAN', 'ORBIT'];"));
  assert.ok(rail.includes("const navItems = viewer ? ['FIT', 'ZOOMIN', 'ZOOMOUT'] : NAV_ITEMS;"));
  assert.ok(rail.includes('commandById(id)!'));
  assert.ok(rail.includes('shell.canCommand(id)'));
  assert.ok(rail.includes('onClick={() => shell.runCommand(id)}'));

  for (const id of RAIL_IDS) {
    const command = commandById(id);
    assert.ok(command, `${id} is a real catalog command`);
    assert.equal(command.id, id);
    assert.equal(typeof command.labelKey, 'string');
    assert.ok(command.icon, `${id} has an icon`);
    assert.match(icons, new RegExp(`\\n  ${command.icon}:`), `${id}'s icon exists in the icon set`);
    assert.ok(catalog.includes(`id: '${id}'`), `${id} is declared by the shared command catalog`);
  }
});

test('the palette toggles are real shell actions and stay behind the carrier gate', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const context = await readModule('context.ts');
  const shellValue = await readModule('shell/shell-value.ts');
  assert.ok(rail.includes("import { palettesOffered } from '../cad/surface.ts';"));
  assert.ok(rail.includes('const palettes = palettesOffered(shell);'));
  assert.ok(rail.includes('{palettes ? ('));
  const gate = rail.indexOf('{palettes ? (');
  const gated = rail.slice(gate, rail.indexOf(') : null}', gate));
  for (const member of [
    ['toggleLayers', 'readonly toggleLayers: () => void;'],
    ['setFileInfoOpen', 'readonly setFileInfoOpen: Dispatch<SetStateAction<boolean>>;'],
    ['setDiagnosticsOpen', 'readonly setDiagnosticsOpen: Dispatch<SetStateAction<boolean>>;'],
    ['setReferencesOpen', 'readonly setReferencesOpen: Dispatch<SetStateAction<boolean>>;'],
    ['setPropertiesOpen', 'readonly setPropertiesOpen: Dispatch<SetStateAction<boolean>>;'],
  ]) {
    assert.ok(context.includes(member[1]), `${member[0]} is a real ShellValue action`);
    assert.ok(shellValue.includes(member[0]), `${member[0]} is wired into the shell value`);
  }
  for (const call of [
    'shell.toggleLayers()',
    'shell.setFileInfoOpen(!shell.fileInfoOpen)',
    'shell.setDiagnosticsOpen(!shell.diagnosticsOpen)',
    'shell.setReferencesOpen(!shell.referencesOpen)',
    'shell.setPropertiesOpen(!shell.propertiesOpen)',
  ]) {
    assert.ok(gated.includes(call), `${call} stays inside the carrier gate`);
  }
  assert.equal(gated.includes("shell.runCommand('LAYER')"), false, 'the layer toggle is not a command launcher');
});

test('disabled commands carry the shared refusal reason in their title', async () => {
  const rail = await readModule('components/NavRail.tsx');
  assert.ok(rail.includes("import { commandById, unavailableReasonKey } from '../commands/commands.ts';"));
  assert.ok(rail.includes('const domain = useRenderedDomain(shell.status);'));
  assert.ok(rail.includes('const enabled = shell.canCommand(id);'));
  assert.ok(rail.includes("const label = t(command.labelKey);"));
  assert.ok(rail.includes('unavailableReasonKey(id, { status: shell.status, pending: shell.pending, domain })'));
  assert.ok(rail.includes('disabled={!enabled}'));
  // The visible title is the reason while disabled and the plain label while
  // enabled; the accessible name stays the concise command label in both states.
  assert.ok(rail.includes('title={reason ?? label}'));
  assert.ok(rail.includes('aria-label={label}'));
  assert.equal(rail.includes("t('command.unsupported'"), false, 'the rail no longer hardcodes the generic refusal');

  // ORBIT is the rail's always-disabled gesture command: its real reason is the
  // drag hint, not the generic "not supported yet" claim.
  assert.equal(unavailableReasonKey('ORBIT', { status: null }), 'view.orbit.gesture');
  assert.equal(unavailableReasonKey('ORBIT', { status: { documentLabel: 'drawing' } }), 'view.orbit.gesture');
  // A busy host is a temporary state, worded as busy rather than unsupported.
  assert.equal(unavailableReasonKey('FIT', { status: { loading: true } }), 'linux.busy');

  for (const locale of ['en', 'zh-CN']) {
    const catalog = await readCatalog(locale);
    for (const key of REFUSAL_KEYS) {
      assert.equal(typeof catalog[key], 'string', `${locale} carries the existing refusal key ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key} is not empty`);
    }
  }
});

test('the vertical toolbar is announced, keyboard-operable and focus-visible', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const dock = await readModule('components/NavigationDock.tsx');
  const css = await readModule('components/navigation-dock.css');

  assert.ok(rail.includes('id="navrail"'));
  assert.ok(rail.includes('role="toolbar"'));
  assert.ok(rail.includes('aria-orientation="vertical"'), 'the role defaults to horizontal without this');
  assert.ok(rail.includes("aria-label={t('shell.nav')}"));
  assert.ok(rail.includes('onKeyDown={moveRailFocus}'));
  // Arrow-key roving over the enabled buttons; Home/End are claimed so the
  // document accelerator for Home (FIT) does not also fire from the rail.
  assert.ok(rail.includes("if (key !== 'ArrowDown' && key !== 'ArrowUp' && key !== 'Home' && key !== 'End') return;"));
  assert.ok(rail.includes("querySelectorAll<HTMLButtonElement>('.navrail__button:not(:disabled)')"));
  assert.ok(rail.includes('event.preventDefault();'));
  assert.ok(rail.includes('event.stopPropagation();'));
  assert.ok(rail.includes('buttons[next]?.focus();'));
  // Every rail control is a real button.
  const buttons = (rail.match(/<button/g) ?? []).length;
  assert.ok(buttons >= 2, 'the rail renders real button elements');
  assert.equal((rail.match(/type="button"/g) ?? []).length, buttons, 'every rail button is type=button');

  // The collapse control names the region it opens only while that region exists.
  assert.ok(dock.includes('aria-expanded={open}'));
  assert.ok(dock.includes("aria-controls={open ? 'navrail' : undefined}"));
  assert.equal(dock.includes("aria-controls=\"navrail\""), false, 'a closed rail has no dangling aria-controls');
  assert.ok(dock.includes('aria-label={label}'));
  assert.ok(dock.includes('title={label}'));
  assert.ok(dock.includes('onClick={toggle}'));
  // The toggle lives in the head, outside the collapsed rail, so collapsing
  // leaves keyboard focus on a control that still exists.
  assert.ok(dock.indexOf('className="navdock__toggle"') < dock.indexOf('<NavRail open={open} />'));

  const focusStart = css.indexOf('.navdock__toggle.navdock__toggle:focus-visible,');
  assert.ok(focusStart >= 0, 'the toggle focus rule exists');
  const focusRule = css.slice(focusStart, css.indexOf('}', focusStart));
  assert.ok(focusRule.includes('.navrail__button.navrail__button:focus-visible'));
  assert.ok(focusRule.includes('outline: 2px solid var(--focus)'));
  assert.ok(focusRule.includes('outline-offset: 1px'));
});

test('labels stay catalog-driven and long text never becomes visible button copy', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const switcher = await readModule('components/DomainSwitcher.tsx');
  const theme = await readModule('components/ThemeToggle.tsx');
  // Command buttons: label in aria-label/title, Icon as the only child.
  assert.match(
    rail,
    /<button[\s\S]*?title=\{reason \?\? label\}[\s\S]*?aria-label=\{label\}[\s\S]*?>\s*<Icon name=\{command\.icon as IconName\} size=\{18\} \/>\s*<\/button>/,
  );
  // Plugin sidebar toggles follow the same pattern and report pressed state.
  assert.ok(rail.includes('const label = t(sidebar.labelKey);'));
  assert.ok(rail.includes('aria-pressed={open}'));
  assert.ok(rail.includes('onClick={() => toggleSidebar(sidebar.id)}'));
  assert.match(
    rail,
    /aria-label=\{label\}\s+title=\{label\}\s+aria-pressed=\{open\}[\s\S]*?<Icon name=\{sidebar\.icon as IconName\} size=\{18\} \/>/,
  );
  // The palette toggles expose pressed state and a title/aria-label pair.
  for (const state of [
    ['shell.propertiesOpen', "t('properties.panel')"],
    ['shell.layersOpen', "t('layers.panel')"],
    ['shell.fileInfoOpen', "t('fileinfo.title')"],
    ['shell.diagnosticsOpen', "t('diagnostics.title')"],
    ['shell.referencesOpen', "t('resources.references')"],
  ]) {
    assert.ok(rail.includes(`aria-pressed={Boolean(${state[0]})}`), `${state[0]} reports pressed state`);
    assert.ok(rail.includes(state[1]), `${state[1]} is the catalog label`);
  }
  // The head's compact controls are icon-only as well and keep their label in
  // attributes (the long text is a tooltip/accessible name, never a row).
  assert.ok(switcher.includes('aria-label={label}'));
  assert.ok(switcher.includes('title={label}'));
  assert.ok(theme.includes('label={label}'));
  assert.ok(theme.includes('title={failure || label}'));
});

test('compact touch targets are at least 22px and the dock stays bounded over the drawing', async () => {
  const navCss = await readModule('components/navigation-dock.css');
  const style = await readModule('style.css');
  const mobile = await readModule('mobile.css');

  // Desktop polish sizes.
  for (const selector of ['.navrail__button.navrail__button', '.navdock__toggle.navdock__toggle']) {
    assert.ok(pxDeclaration(navCss, selector, 'width') >= 22, `${selector} width ≥ 22px`);
    assert.ok(pxDeclaration(navCss, selector, 'height') >= 22, `${selector} height ≥ 22px`);
  }
  // Base geometry and compact geometry.
  for (const selector of ['.navrail__button', '.navdock__toggle']) {
    assert.ok(pxDeclaration(style, selector, 'width') >= 22, `${selector} base width ≥ 22px`);
    assert.ok(pxDeclaration(style, selector, 'height') >= 22, `${selector} base height ≥ 22px`);
  }
  assert.ok(pxDeclaration(style, '.domain-switcher__button', 'width') >= 22, 'the head switcher is ≥ 22px');
  assert.ok(pxDeclaration(style, '.domain-switcher__button', 'height') >= 22, 'the head switcher is ≥ 22px tall');
  for (const selector of [
    ':root[data-layout="mobile"] .navrail__button',
    ':root[data-layout="mobile"] .navdock__toggle',
    ':root[data-layout="mobile"] .navdock__theme .ui-icon-button',
  ]) {
    assert.ok(pxDeclaration(mobile, selector, 'width') >= 44, `${selector} is a 44px touch target`);
    assert.ok(pxDeclaration(mobile, selector, 'height') >= 44, `${selector} is a 44px touch target`);
  }

  // Disabled buttons keep their dimmed affordance regardless of stylesheet order,
  // and the hover/active fills never paint on a disabled control.
  const disabled = ruleFor(navCss, '.navrail__button.navrail__button:disabled');
  assert.ok(disabled.includes('color: var(--text-disabled)'));
  assert.ok(disabled.includes('cursor: not-allowed'));
  assert.ok(ruleFor(navCss, '.navrail__button.navrail__button:hover:not(:disabled)').includes('background'));
  assert.ok(ruleFor(navCss, '.navrail__button.navrail__button:active:not(:disabled)').includes('background'));

  // The dock floats out of flow (it takes no width from the drawing and never
  // resizes the CAD surface), caps to the row, and only the rail scrolls.
  const dockRule = ruleFor(style, '.navdock');
  assert.ok(dockRule.includes('position: absolute'));
  assert.ok(dockRule.includes('max-height: calc(100% - 28px)'));
  assert.ok(dockRule.includes('overflow: hidden'));
  const railRule = ruleFor(style, '.navrail');
  assert.ok(railRule.includes('overflow-y: auto'));
  assert.ok(railRule.includes('overflow-x: hidden'));
  assert.ok(railRule.includes('min-height: 0'));
  const mobileCard = ruleFor(mobile, ':root[data-layout="mobile"] .navdock');
  assert.ok(mobileCard.includes('max-width: calc(100vw - 16px)'));
  assert.ok(mobileCard.includes('max-height: min(60dvh, calc(100% - 16px - env(safe-area-inset-top)))'));
  assert.ok(mobileCard.includes('overflow: hidden'));
});

test('the navigation stylesheet stays component-scoped and token-bounded', async () => {
  const css = await readModule('components/navigation-dock.css');
  const clean = stripComments(css);
  for (const selector of selectorsOf(css)) {
    if (selector.startsWith(':root')) continue;
    assert.match(selector, /^\.(navdock|navrail)/, `navigation selector is component-scoped: ${selector}`);
  }
  assert.equal(clean.includes('[data-domain'), false, 'the polish leaves domain rules to style.css');
  assert.equal(clean.includes('[data-layout'), false, 'the polish leaves compact rules to mobile.css');
  assert.equal(css.includes('url('), false, 'no external image in the navigation sheet');
  assert.equal(css.includes('content:'), false, 'the stylesheet carries no text content');
  assert.equal(css.includes('--cube-'), false, 'cube tokens never enter the navigation sheet');
  assert.equal(css.includes('.viewcube'), false, 'navigation CSS does not style the cube');

  const shared = new Set(['--shadow-rgb', '--on', '--on-text', '--focus', '--text-disabled']);
  for (const match of clean.matchAll(/var\(\s*(--[a-z0-9-]+)/g)) {
    const token = match[1];
    if (token.startsWith('--navdock-')) continue;
    assert.ok(shared.has(token), `var(${token}) is a shared design token, not a new global name`);
  }
  // Every `--navdock-` token read by a rule is declared by this sheet in both themes.
  for (const token of ['--navdock-bg', '--navdock-border', '--navdock-divider', '--navdock-icon',
    '--navdock-icon-hover', '--navdock-icon-hover-bg', '--navdock-icon-active-bg', '--navdock-shadow']) {
    assert.ok(clean.includes(`${token}:`), `${token} is declared`);
  }
});

test('navigation adds no i18n key, CJK, product name, I/O or status write', async () => {
  const rail = await readModule('components/NavRail.tsx');
  const dock = await readModule('components/NavigationDock.tsx');
  const css = await readModule('components/navigation-dock.css');
  const state = await readModule('layout/nav-rail-state.ts');
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');

  for (const [name, source] of [
    ['NavRail.tsx', rail],
    ['NavigationDock.tsx', dock],
    ['navigation-dock.css', css],
    ['nav-rail-state.ts', state],
  ]) {
    assert.equal(CJK.test(source), false, `${name} has no hard-coded CJK`);
    assert.doesNotMatch(stripComments(source), PRODUCT, `${name} has no product name`);
  }

  const railCode = stripComments(rail);
  const dockCode = stripComments(dock);
  const stateCode = stripComments(state);
  for (const [name, code] of [['NavRail.tsx', railCode], ['NavigationDock.tsx', dockCode]]) {
    assert.doesNotMatch(
      code,
      /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/,
      `${name} performs no I/O or storage`,
    );
    assert.doesNotMatch(code, /\bcad_[a-z][a-z0-9_]*\b/, `${name} calls no host IPC directly`);
    assert.doesNotMatch(
      code,
      /\b(?:setStatus|setPending|setError|setCommand|submitCommand|applySelectedProperty|applySelectedText|reportError|recordHistoryError|runStandardView|runOrbit|runAction|cancelImport)\s*\(/,
      `${name} writes no shell status of its own`,
    );
    assert.doesNotMatch(code, /from ['"]\.\.?\/(?:host|sql)\//, `${name} imports no I/O adapter`);
  }
  // The only command channel in the rail is the existing per-item dispatch;
  // the dock itself issues no command, and the state hook keeps its one NAVBAR
  // toggle through the same real command channel.
  assert.equal((railCode.match(/shell\.runCommand\(/g) ?? []).length, 1);
  assert.equal((dockCode.match(/shell\.runCommand\(/g) ?? []).length, 0);
  assert.equal((stateCode.match(/shell\.runCommand\(/g) ?? []).length, 1);
  assert.ok(stateCode.includes("shell.runCommand('NAVBAR')"));

  // Literal copy keys: the exact existing set, no additions.
  const literalKeys = [...rail.matchAll(/\bt\(\s*'([^']+)'/g)].map(match => match[1]);
  assert.deepEqual([...new Set(literalKeys)].sort(), [...NAV_CATALOG_KEYS].sort());
  assert.equal([...dock.matchAll(/\bt\(\s*'([^']+)'/g)].length, 0, 'the dock only translates hook labels');
  for (const key of [...NAV_CATALOG_KEYS, ...NAVRAIL_KEYS]) {
    assert.equal(typeof en[key], 'string', `en catalog carries ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN catalog carries ${key}`);
  }
  for (const key of NAVRAIL_KEYS) assert.ok(state.includes(`'${key}'`), `the state hook still uses ${key}`);
});
