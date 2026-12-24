// Mechanical top-bar contract: the reference stacks the menu bar above the
// Quick Access row, brands the menu row, and adds the real PLOT entry to that
// row's Quick Access group. The checks are source/style contracts (no DOM
// library and no browser), the same shape as the other chrome suites.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';
import { CAPABILITY_GATES } from '../src/commands/gating-capabilities.ts';

const CSS = 'domains/mechanical/mechanical-chrome.css';
const TITLEBAR = 'components/TitleBar.tsx';
const DOMAIN_MENU = 'domains/ui/DomainMenuBar.tsx';
const SCOPE = ':root[data-domain="mechanical"]';
const TOP = `${SCOPE} .shell >`;
const BANNED = /SolidWorks|SOLIDWORKS|Dassault|3DS|help\.solidworks\.com|SketchUp|Revit|AutoCAD|url\(|data:image|@import|未实现|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|\bTODO\b|\bplaceholder\b|2026|2027/i;

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

function blockFor(css, selector) {
  const found = rules(css).find(rule => rule.selector === selector);
  assert.ok(found, `missing rule: ${selector}`);
  return found.body;
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the mechanical menu bar renders above the Quick Access row, in the shared shell column', async () => {
  const style = await readModule('style.css');
  const shell = style.match(/\.shell\s*\{([^}]*)\}/);
  assert.ok(shell, 'the shared shell rule exists');
  assert.match(shell[1], /display:\s*flex;/);
  assert.match(shell[1], /flex-direction:\s*column;/, 'order only applies in the column shell');

  const shellChrome = await readModule('shell/ShellChrome.tsx');
  const mainOpen = shellChrome.indexOf('<main className={');
  const mainClose = shellChrome.indexOf('</main>');
  const titleAt = shellChrome.indexOf('<TitleBar />');
  const ribbonAt = shellChrome.indexOf('<DomainRibbon />');
  assert.ok(mainOpen > 0 && mainOpen < titleAt, 'TitleBar is a direct child of the shell');
  assert.ok(titleAt < ribbonAt && ribbonAt < mainClose, 'DomainRibbon follows TitleBar in the DOM');
  const chrome = await readModule('domains/chrome.tsx');
  assert.ok(
    chrome.includes("const menu = layout.menu && layout.menu.length > 0 ? <DomainMenuBar /> : null;"),
    'mechanical renders DomainMenuBar as a direct shell child (no wrapper)',
  );

  const css = await readModule(CSS);
  const menubar = blockFor(css, `${TOP} .domain-menubar`);
  assert.match(menubar, /order:\s*-2;/);
  assert.match(menubar, /background:\s*var\(--mech-band\);/);
  assert.match(menubar, /border-bottom:\s*1px solid var\(--mech-topbar-rule\);/);
  assert.match(menubar, /display:\s*flex;/);

  const titlebar = blockFor(css, `${TOP} .titlebar`);
  assert.match(titlebar, /order:\s*-1;/);
  assert.match(titlebar, /height:\s*var\(--mech-qat-h\);/);
  assert.match(titlebar, /background:\s*var\(--mech-band\);/);

  const orderRules = rules(css).filter(rule => /\border\s*:/.test(rule.body));
  assert.deepEqual(
    orderRules.map(rule => rule.selector),
    [`${TOP} .domain-menubar`, `${TOP} .titlebar`],
    'only the two mechanical shell children reorder',
  );
  for (const rule of orderRules) {
    for (const part of rule.selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped order rule: ${part.trim()}`);
    }
  }
});

test('the menu row carries the app brand for mechanical only, using the shared renderer', async () => {
  const menu = await readModule(DOMAIN_MENU);
  assert.ok(menu.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(menu.includes("import { RibbonMenuBar } from '../../components/RibbonMenuBar.tsx';"));
  assert.ok(menu.includes("const mechanical = domain === 'mechanical';"));
  assert.ok(menu.includes("t('app.title').split(' — ')[0]"), 'the brand is the app.title prefix');
  assert.ok(menu.includes('className="domain-menubar__brand"'));
  assert.ok(menu.includes('<Icon name="app" size={20} />'));
  assert.ok(menu.includes('{mechanical ? ('), 'brand rendering is gated to mechanical');
  assert.equal((menu.match(/<RibbonMenuBar/g) ?? []).length, 1, 'one shared menu renderer, not a copy');
  assert.equal(menu.includes('role="menubar"'), false, 'the menubar role stays in RibbonMenuBar');

  const renderer = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(renderer.includes('role="menubar"'));
  assert.equal(renderer.includes('app.title'), false, 'the shared renderer carries no profile brand');
  assert.equal(renderer.includes('domain-menubar__brand'), false);

  const css = await readModule(CSS);
  const brand = blockFor(css, `${TOP} .domain-menubar .domain-menubar__brand`);
  assert.match(brand, /font-weight:\s*600;/);
  assert.match(brand, /align-items:\s*center;/);
  assert.match(brand, /white-space:\s*nowrap;/);

  // The duplicated title-row mark/wordmark are hidden for mechanical only,
  // while the rest of the shared title row stays in the source.
  blockFor(css, `${TOP} .titlebar .app-mark`);
  blockFor(css, `${TOP} .titlebar .titlebar__brand`);
  const titlebar = await readModule(TITLEBAR);
  for (const marker of [
    '<QatCustomizeMenu />',
    '<ThemeToggle />',
    '<InfoCenter onOpenChange={setInfoCenterOpen} />',
    'className="titlebar__workspace"',
    'className="field-inline titlebar__language"',
    '<div className="titlebar__utilities">',
  ]) {
    assert.ok(titlebar.includes(marker), marker);
  }
});

test('the mechanical QAT appends PLOT after SAVE and before UNDO through shared admission', async () => {
  const titlebar = await readModule(TITLEBAR);
  assert.ok(titlebar.includes("const mechanical = useRenderedDomain(shell.status) === 'mechanical';"));
  assert.ok(titlebar.includes("import { useRenderedDomain } from '../domains/ui/use-domain.ts';"));
  assert.match(
    titlebar,
    /\.\.\.\(mechanical \? \[\{\s*id: 'PLOT',\s*icon: 'printer',\s*labelKey: 'file\.plot',\s*action: \(\) => shell\.runCommand\('PLOT'\),\s*group: 'file',?\s*\} satisfies QatItem\] : \[\]\)/,
    'PLOT is appended only behind the mechanical gate',
  );

  const saveAt = titlebar.indexOf("id: 'SAVE'");
  const plotAt = titlebar.indexOf("id: 'PLOT'");
  const undoAt = titlebar.indexOf("id: 'UNDO'");
  assert.ok(saveAt > 0 && saveAt < plotAt && plotAt < undoAt, 'PLOT sits between SAVE and UNDO');
  assert.equal((titlebar.match(/id: 'PLOT'/g) ?? []).length, 1, 'PLOT appears once');
  assert.ok(
    titlebar.indexOf('...(mechanical ?') < plotAt && titlebar.indexOf('] : [])', plotAt) > plotAt,
    'the PLOT entry lives inside the mechanical-only spread',
  );

  for (const id of ['NEW', 'OPEN', 'SAVE', 'UNDO', 'REDO']) {
    assert.ok(titlebar.includes(`id: '${id}'`), `base QAT entry ${id} remains`);
    assert.ok(titlebar.includes(`action: () => shell.runCommand('${id}')`), `base QAT ${id} keeps its shared dispatch`);
  }
  const enabled = titlebar.indexOf('const enabled = Boolean(item.action) && shell.canCommand(item.id);');
  const disabled = titlebar.indexOf('disabled={!enabled}');
  assert.ok(enabled > 0 && disabled > enabled, 'QAT enablement stays on shell.canCommand(item.id)');
  assert.equal(titlebar.includes("item.id === 'PLOT'"), false, 'no per-button local gate');
  assert.equal(CAPABILITY_GATES.PLOT, 'canPlot', 'PLOT stays behind the host capability gate');
});

test('the top rows take their heights from local mechanical tokens', async () => {
  const css = await readModule(CSS);
  const root = blockFor(css, SCOPE);
  assert.match(root, /--mech-menubar-h:\s*35px;/);
  assert.match(root, /--mech-qat-h:\s*31px;/);
  assert.match(blockFor(css, `${TOP} .domain-menubar .ribbon__menubar`), /height:\s*var\(--mech-menubar-h\);/);
  assert.match(blockFor(css, `${TOP} .titlebar`), /height:\s*var\(--mech-qat-h\);/);

  // The shared geometry vocabulary stays in style.css.
  const clean = stripComments(css);
  for (const token of ['--ribbon-h', '--ribbon-bar-h', '--navrail-w']) {
    assert.ok(!clean.includes(token), `${token} stays with the shared shell`);
  }
});

test('the top-bar stylesheet stays scoped, self-contained and free of working notes', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  assert.doesNotMatch(css, BANNED, 'no brand copy, external asset, data image, or working note');
  assert.ok(!/https?:|@import|url\(/.test(clean), 'no external resource references');
  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  assert.ok(!clean.includes('row-reverse'), 'no visual-reordering hack');
  assert.ok(!clean.includes('direction: rtl'), 'no visual-reordering hack');
  assert.ok(!/\b(cad_|runCommand|dispatchEvent|addEventListener|onclick)\b/.test(clean), 'presentation only');

  const suite = await readFile(new URL(import.meta.url), 'utf8');
  assert.ok(physicalLines(css) <= 1000, `mechanical-chrome.css has ${physicalLines(css)} lines`);
  assert.ok(physicalLines(suite) <= 1000, 'this suite stays under the 1000-line ceiling');
});
