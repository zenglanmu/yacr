// Contract tests for the width-based layout switch and the compact chrome.
//
// Five contracts are locked here, none of them a screenshot:
//
//   * the breakpoint is one constant and the resolver agrees with it (`1024` is
//     mobile — phone portrait, phone landscape and every tablet — and `1025` is
//     the first desktop width; an unreadable width is desktop);
//   * the drawer's open/close transition is pure, including its no-op identity;
//   * the drawer's ribbon grouping is the real model minus exactly the items a
//     phone cannot offer (no docked palettes, no chrome-collapse switches), and
//     its refusals collapse **by reason key**, not by rendered sentence;
//   * the compact chrome is minimal: one **floating** menu button over the
//     drawing's top-left corner (no top strip takes height from the drawing), the
//     drawing's name and the theme switch live in the drawer and the navigation
//     rail, and the command bar is hidden by default behind a floating trigger
//     while still auto-revealing for a prompt, a text step, a host failure or the
//     history sheet;
//   * the app renders the compact regions on mobile only, keeps the desktop
//     regions gated on it, and hides — rather than unmounts — the docked chrome
//     inside `<Workspace />`, so a live breakpoint crossing never remounts the
//     CAD session.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readMobileCss, readModule } from './helpers.ts';
import {
  LAYOUT_ATTRIBUTE, MOBILE_MAX_WIDTH, MOBILE_MEDIA_QUERY, layoutForWidth, layoutFromMatches,
} from '../src/layout/layout-mode.ts';
import { MOBILE_DRAWER_CLOSED, mobileDrawerNext } from '../src/layout/mobile-drawer.ts';
import {
  MOBILE_COMMAND_BAR_CLOSED, commandBarMustShow, mobileCommandBarNext, mobileCommandBarVisible,
} from '../src/layout/mobile-commandbar.ts';
import {
  MOBILE_HIDDEN_ACTIONS, mobileRibbonDomId, mobileRibbonSections, mobileRibbonTabs, panelRefusalKey, sharedRefusal,
} from '../src/layout/mobile-ribbon.ts';
import {
  PALETTE_ACTIONS, PALETTE_COMMANDS, RIBBON_TABS, SHEET_PALETTE_ACTIONS, SHELL_ACTIONS,
} from '../src/ribbon/ribbon-model.ts';

test('the layout breakpoint is one constant, and the resolver agrees with it', () => {
  // 1024 is the last phone/tablet width; the layout is chosen by width only.
  assert.equal(MOBILE_MAX_WIDTH, 1024);
  assert.equal(MOBILE_MEDIA_QUERY, '(max-width: 1024px)');
  assert.equal(LAYOUT_ATTRIBUTE, 'data-layout');
  assert.equal(layoutForWidth(390), 'mobile', 'a phone in portrait');
  assert.equal(layoutForWidth(768), 'mobile', 'a tablet in portrait');
  assert.equal(layoutForWidth(1024), 'mobile', 'max-width is inclusive');
  assert.equal(layoutForWidth(914), 'mobile', 'a phone in landscape (2400x1080 class screen)');
  assert.equal(layoutForWidth(1025), 'desktop', 'the first desktop width');
  assert.equal(layoutForWidth(1280), 'desktop');
  assert.equal(layoutForWidth(914.5), 'mobile', 'a fractional landscape width is still a phone');
  // An unreadable measurement never invents the compact chrome.
  for (const width of [null, undefined, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.equal(layoutForWidth(width), 'desktop', String(width));
  }
  // Only a `true` match is mobile.
  assert.equal(layoutFromMatches(true), 'mobile');
  for (const matches of [false, null, undefined]) assert.equal(layoutFromMatches(matches), 'desktop');
});

test('the layout hook subscribes to the one query and writes the one attribute', async () => {
  const hook = await readModule('layout/use-layout-mode.ts');
  assert.ok(hook.includes('matchMedia(MOBILE_MEDIA_QUERY)'), 'one query, from the constant');
  assert.ok(hook.includes("query.addEventListener('change'"), 'a live resize flips the layout');
  assert.ok(hook.includes("query.removeEventListener('change'"), 'and the subscription is removed');
  // WebKitGTK builds that only ship the deprecated form still update.
  assert.ok(hook.includes('query.addListener(onChange)'));
  assert.ok(hook.includes('document.documentElement.setAttribute(LAYOUT_ATTRIBUTE, next)'));
  // The first paint already has the right layout (no desktop flash on a phone).
  assert.ok(hook.includes('useState<LayoutMode>(initialLayoutMode)'));
  assert.ok(hook.includes('export function initialLayoutMode()'));
  // No reload path: the hook never touches `location` or the document's content.
  assert.equal(hook.includes('location.reload'), false);
  assert.equal(hook.includes('location.'), false);
});

test('the drawer transition is pure and returns the same state when nothing changes', () => {
  const closed = MOBILE_DRAWER_CLOSED;
  assert.equal(closed.open, false);
  const opened = mobileDrawerNext(closed, 'toggle');
  assert.equal(opened.open, true);
  assert.notEqual(opened, closed, 'a real change is a new object');
  assert.equal(mobileDrawerNext(opened, 'toggle').open, false);
  assert.equal(mobileDrawerNext(opened, 'close').open, false);
  assert.equal(mobileDrawerNext(closed, 'open').open, true);
  // No-ops keep identity, so a redundant close (Escape after an item ran) does
  // not re-render the tree.
  assert.equal(mobileDrawerNext(closed, 'close'), closed);
  assert.equal(mobileDrawerNext(opened, 'open'), opened);
});

test('the command bar starts hidden, toggles purely, and reveals for must-see facts', () => {
  // Default closed: the drawing gets the row below the top bar.
  assert.equal(MOBILE_COMMAND_BAR_CLOSED.open, false);
  const opened = mobileCommandBarNext(MOBILE_COMMAND_BAR_CLOSED, 'toggle');
  assert.equal(opened.open, true);
  assert.notEqual(opened, MOBILE_COMMAND_BAR_CLOSED, 'a real change is a new object');
  assert.equal(mobileCommandBarNext(opened, 'toggle').open, false);
  assert.equal(mobileCommandBarNext(opened, 'close').open, false);
  assert.equal(mobileCommandBarNext(MOBILE_COMMAND_BAR_CLOSED, 'open').open, true);
  // No-ops keep identity, so a redundant close does not re-render the tree.
  assert.equal(mobileCommandBarNext(MOBILE_COMMAND_BAR_CLOSED, 'close'), MOBILE_COMMAND_BAR_CLOSED);
  assert.equal(mobileCommandBarNext(opened, 'open'), opened);

  const quiet = { promptMode: false, textMode: false, notice: false, sheet: false };
  assert.equal(commandBarMustShow(quiet), false);
  assert.equal(mobileCommandBarVisible(MOBILE_COMMAND_BAR_CLOSED, quiet), false, 'hidden with nothing to say');
  assert.equal(mobileCommandBarVisible(opened, quiet), true, 'the user\'s own open wins');
  // Every must-see fact reveals the bar on its own, without the user asking, and
  // none of them can be closed away while it holds.
  for (const condition of ['promptMode', 'textMode', 'notice', 'sheet']) {
    const reveal = { ...quiet, [condition]: true };
    assert.equal(commandBarMustShow(reveal), true, `${condition} must show the bar`);
    assert.equal(mobileCommandBarVisible(MOBILE_COMMAND_BAR_CLOSED, reveal), true, `${condition} reveals it while closed`);
    assert.equal(
      mobileCommandBarVisible(mobileCommandBarNext(opened, 'close'), reveal),
      true,
      `${condition} keeps it revealed after a close`,
    );
  }
});

test('the compact surface owns the bar state and wires the trigger to the bar it controls', async () => {
  // The region is rendered by the chrome seam, the drawer state owned by `App`.
  const app = `${await readModule('App.tsx')}\n${await readModule('shell/ShellChrome.tsx')}`;
  // One region renders both halves; nothing else reads the flag.
  assert.ok(app.includes('{mobile ? <DomainMobileCommandSurface /> : commandLineOpen ? <DomainCommandLine /> : null}'));
  const surface = await readModule('components/MobileCommandSurface.tsx');
  assert.ok(surface.includes('{bar.open ? <MobileCommandBar /> : null}'), 'the bar is mounted only while revealed');
  assert.ok(surface.includes('barId={MOBILE_COMMAND_BAR_ID}'), 'one bar id, shared by element and trigger');
  assert.ok(surface.includes('MOBILE_COMMAND_BAR_ID') && surface.includes("from './MobileCommandBar.tsx'"), 'the id is the bar\'s export');

  const hook = await readModule('layout/use-mobile-commandbar.ts');
  assert.ok(hook.includes('useState<MobileCommandBarState>(MOBILE_COMMAND_BAR_CLOSED)'), 'hidden by default');
  assert.ok(
    hook.includes("mobileCommandBarNext(value, mobileCommandBarVisible(value, reveal) ? 'close' : 'open')"),
    'the trigger acts on what is on screen, not on the stale flag',
  );
  // The reveal facts are the bar's own: the same text-step/prompt readers, the
  // host banner and the history sheet this bar owns.
  assert.ok(hook.includes('shell.pluginPrompt !== null'));
  assert.ok(hook.includes('awaitingToolText(shell.status)'));
  assert.ok(hook.includes("notice: shell.displayedError !== ''"));
  assert.ok(hook.includes('sheet: shell.historyOpen'));
  assert.ok(hook.includes('mobileCommandBarVisible(state, reveal)'));
  // Closing the bar dismisses the sheet it owns (the sheet is shell state).
  assert.ok(hook.includes('setHistoryOpen(false);'));
  // No reset effect: the region itself unmounts on a breakpoint crossing.
  assert.equal(hook.includes('useEffect'), false, 'the state resets by unmounting');

  const bar = await readModule('components/MobileCommandBar.tsx');
  assert.ok(bar.includes("export const MOBILE_COMMAND_BAR_ID = 'cad-mobile-commandbar';"));
  // Mounted means open, so the class is constant and the reserved column engages;
  // without it the fixed trigger would sit on top of Send.
  assert.ok(bar.includes('className="mobile-commandbar is-open app-region"'));

  const toggle = await readModule('components/MobileCommandBarToggle.tsx');
  assert.ok(toggle.includes('aria-expanded={expanded}'), 'the trigger reports what is on screen');
  assert.ok(toggle.includes('aria-controls={barId}'), 'and names the bar it reveals');
  assert.ok(toggle.includes("t(expanded ? 'mobile.commandbar.hide' : 'mobile.commandbar.show')"), 'catalog copy');
  assert.ok(toggle.includes("expanded ? 'chevronDown' : 'terminal'"), 'down when open, a terminal when hidden');
  assert.ok(toggle.includes("t('mobile.commandbar.pinned')"), 'a forced reveal says why it stays');
  assert.ok(toggle.includes('className={[\'mobile-commandbar-toggle\''), 'one class family');
  // A chrome overlay: the button is the only painted node (no wrapper, no
  // full-size layer that would swallow the drawing's presses around it).
  assert.equal((toggle.match(/className=/g) ?? []).length, 1, 'exactly one painted node');
  assert.ok(toggle.includes('<button'), 'the trigger is a real button');
  const css = await readMobileCss();
  const trigger = css.slice(css.indexOf('.mobile-commandbar-toggle {'), css.indexOf('.mobile-commandbar-toggle:hover'));
  assert.ok(trigger.includes('position: fixed'), 'it takes no flex space from the drawing');
  assert.ok(trigger.includes('width: 44px') && trigger.includes('height: 44px'), 'a 44px touch target');
  assert.ok(trigger.includes('--yacr-safe-bottom'), 'it clears the host gesture bar like the bar');
  assert.ok(css.includes('.mobile-commandbar-toggle.is-pinned'), 'a forced reveal has its own state');
  assert.ok(css.includes('.mobile-commandbar.is-open'), 'the open bar reserves the trigger\'s column');
});

test('the drawer offers the real ribbon model minus the two chrome-collapse switches', () => {
  // The hidden switches are exactly the two that collapse desktop chrome; both
  // are documented in `layout/mobile-ribbon.ts`.
  assert.deepEqual([...MOBILE_HIDDEN_ACTIONS], [SHELL_ACTIONS.cleanScreen, SHELL_ACTIONS.commandLine]);
  // The chips are the ribbon's own tabs, in ribbon order; a tab whose panels are
  // all pending has nothing to tap and is not a chip.
  const expectedTabs = RIBBON_TABS
    .filter(tab => mobileRibbonSections(tab.id, false).length > 0)
    .map(tab => tab.id);
  assert.deepEqual(mobileRibbonTabs().map(tab => tab.id), expectedTabs);
  // Parametric is no longer pending-only: its Geometric/Dimensional panels now
  // carry the real constraint commands and its Manage panel carries the
  // Parameters Manager, so the tab is a real chip.
  assert.equal(expectedTabs.includes('parametric'), true, 'the Parameters Manager reaches the drawer');

  for (const tab of mobileRibbonTabs()) {
    const sections = mobileRibbonSections(tab.id);
    assert.ok(sections.length > 0, `${tab.id} must offer something to tap`);
    for (const section of sections) {
      assert.ok(section.items.length > 0, `${tab.id}/${section.id} must not be a titled empty box`);
      assert.equal(typeof section.titleKey, 'string');
    }
    // Section order is the ribbon's panel order: the drawer never reorders tools.
    const order = sections.map(section => section.id);
    const expected = tab.panels.map(panel => panel.id).filter(id => order.includes(id));
    assert.deepEqual(order, expected, `${tab.id} keeps its panel order`);
    // No dead affordance: nothing that opens a *docked* palette (never rendered on
    // mobile), nothing that collapses chrome sizes the drawer does not have. The
    // properties inspector is the one palette action with a compact surface (its
    // own sheet), so it is the only palette action allowed through — and it must
    // really be there, or the sheet would have no entry from the drawer.
    for (const section of sections) {
      for (const item of section.items) {
        if (typeof item.action === 'string') {
          if (PALETTE_ACTIONS.includes(item.action)) {
            assert.ok(SHEET_PALETTE_ACTIONS.includes(item.action), `${tab.id}: ${item.action} has no compact surface`);
          }
          assert.equal(MOBILE_HIDDEN_ACTIONS.includes(item.action), false, `${tab.id}: hidden action ${item.action}`);
        }
        if (typeof item.command === 'string') {
          assert.equal(PALETTE_COMMANDS.includes(item.command), false, `${tab.id}: palette command ${item.command}`);
        }
      }
    }
  }

  // The Home tab keeps its tool panels and drops the two palette-only ones.
  assert.deepEqual(mobileRibbonSections('home').map(section => section.id), ['draw', 'modify', 'annotation', 'block', 'properties', 'groups', 'utilities', 'clipboard', 'bim']);
  // The one palette action with a compact surface is actually reachable there:
  // the properties entry survives the carrier filter, as an action token (never a
  // router command).
  assert.deepEqual([...SHEET_PALETTE_ACTIONS], [SHELL_ACTIONS.properties]);
  const propertiesEntries = RIBBON_TABS
    .flatMap(tab => mobileRibbonSections(tab.id).flatMap(section => section.items))
    .filter(item => item.action === SHELL_ACTIONS.properties);
  assert.ok(propertiesEntries.length > 0, 'the properties inspector is reachable from the drawer');
  for (const item of propertiesEntries) assert.equal(item.command, undefined, 'a sheet entry is chrome-local');
  // Every other palette action is still dropped, whatever panel it lives in: the
  // drawer keeps no toggle for a window the compact layout cannot render.
  const drawerItems = RIBBON_TABS.flatMap(tab => mobileRibbonSections(tab.id).flatMap(section => section.items));
  for (const obsolete of [SHELL_ACTIONS.fileinfo, SHELL_ACTIONS.diagnostics]) {
    assert.equal(drawerItems.some(item => item.action === obsolete), false, `${obsolete} has no compact surface`);
  }
  // The File tab keeps both reference panels and the one-row domain entry: the
  // utilities cluster still offers Audit, the recovery report, the Purge dialog,
  // About, Options and the direct Plugins page after its palette and chrome
  // switches are gone.
  // Plugins is a dialog entry, so the compact layout keeps it too, and the domain
  // switcher is reachable from the drawer as it is from the dock.
  assert.deepEqual(mobileRibbonSections('file').map(section => section.id), ['file', 'utilities', 'domain']);
  assert.deepEqual(
    mobileRibbonSections('file').at(-2).items.map(item => item.id),
    ['audit', 'recover', 'PURGE', 'DWGPROPS', 'about', 'options', 'plugins', 'sql'],
  );
  assert.deepEqual(mobileRibbonSections('file').at(-1).items.map(item => item.id), ['DOMAIN']);
  // The View tab keeps its `palettes` panel only because STATUS is a router
  // command; the palette toggles, the chrome-collapse switches and the
  // workspace words are dropped from the interface panel, leaving the two
  // surfaces a phone can really use (the layout overview and QuickCalc).
  // Coordinates/Viewports now hold real router commands (UCSICON, VPORTS…) and
  // stay in the drawer like every other wired panel.
  assert.deepEqual(mobileRibbonSections('view').map(section => section.id), ['navigate', 'view3d', 'coordinates', 'viewports', 'standard', 'viewstate', 'display', 'palettes', 'interface']);
  assert.deepEqual(
    mobileRibbonSections('view').find(section => section.id === 'palettes').items.map(item => item.id),
    ['STATUS'],
  );
  assert.deepEqual(
    mobileRibbonSections('view').find(section => section.id === 'interface').items.map(item => item.id),
    ['QVLAYOUT', 'QUICKCALC'],
  );
  // An unknown tab id resolves like `ribbonTab` (Home), never to an empty drawer.
  assert.deepEqual(mobileRibbonSections('nope').map(section => section.id), ['draw', 'modify', 'annotation', 'block', 'properties', 'groups', 'utilities', 'clipboard', 'bim']);
});

test('drawer DOM ids survive multi-word ribbon ids', () => {
  assert.equal(mobileRibbonDomId('CHAMFER POLYLINE'), 'mobile-ribbon-CHAMFER-POLYLINE');
  assert.equal(mobileRibbonDomId('  ZOOM WINDOW '), 'mobile-ribbon-ZOOM-WINDOW');
  assert.ok(!mobileRibbonDomId('AREA OBJECT').includes(' '), 'an id is never a token list');
});

test('one shared refusal is printed once per panel, and mixed reasons stay per cell', () => {
  // The comparison is over **reason keys**, never over rendered sentences: the
  // sentence names the command it belongs to, so on the web carrier (empty
  // vocabulary) every cell used to read differently and nothing ever collapsed.
  assert.equal(sharedRefusal(['command.unsupported', 'command.unsupported']), 'command.unsupported');
  // One enabled tool: the cells explain themselves (an enabled cell has no reason).
  assert.equal(sharedRefusal(['command.unsupported', null]), null);
  // Different reasons: never collapsed into a sentence that is only half true.
  assert.equal(sharedRefusal(['linux.busy', 'command.unsupported']), null);
  // An all-enabled panel needs no note.
  assert.equal(sharedRefusal([null, null]), null);
  assert.equal(sharedRefusal([]), null);
});

test('a shared refusal gets command-free panel wording, or keeps the per-cell copy', () => {
  // The catalog sentence for an unsupported command carries `{command}`, so a
  // panel-level note needs its own words.
  assert.equal(panelRefusalKey('command.unsupported'), 'mobile.refusal.unsupported');
  // These two already read as panel sentences and are reused verbatim.
  assert.equal(panelRefusalKey('plot.no_document'), 'plot.no_document');
  assert.equal(panelRefusalKey('linux.busy'), 'linux.busy');
  // A reason with no panel wording falls back to the per-cell sentences; an
  // absent reason is not a reason.
  assert.equal(panelRefusalKey('view.orbit.gesture'), null);
  assert.equal(panelRefusalKey(null), null);
  assert.equal(panelRefusalKey(undefined), null);
});

test('App renders the compact regions on mobile only and keeps the desktop regions gated', async () => {
  const app = `${await readModule('App.tsx')}\n${await readModule('shell/ShellChrome.tsx')}`;
  // The single layout source. The hook owns the only `data-layout` write (on the
  // document element), so the shell element carries no second copy.
  assert.ok(app.includes('const layout = useLayoutMode();'));
  assert.ok(app.includes("const mobile = layout === 'mobile';"));
  assert.equal(app.includes('data-layout={'), false, 'one writer, on the document element');
  // Compact regions.
  // The chrome seam receives the drawer as a prop, so it names it `drawer`.
  assert.ok(app.includes('<MobileMenuButton menuOpen={drawer.open}'));
  assert.ok(app.includes('<MobileRibbonDrawer open={drawer.open}'));
  assert.ok(app.includes('{mobile ? <DomainMobileCommandSurface /> : commandLineOpen ? <DomainCommandLine /> : null}'));
  // Desktop regions are gated on the compact layout, not rendered alongside it.
  // The ribbon and the drawing tabs carry the finer-grained chrome visibility on
  // top of the layout/clean-screen gates; LayoutTabs and the status bar keep the
  // layout-only gate.
  assert.ok(app.includes('{mobile || cleanScreen || !chromeVisibility.ribbon ? null : <DomainRibbon />}'));
  assert.ok(app.includes('{mobile || cleanScreen || !chromeVisibility.fileTabs ? null : <DocTabs />}'));
  assert.ok(app.includes('{mobile || cleanScreen ? null : <LayoutTabs />}'));
  assert.ok(app.includes('{mobile ? null : <StatusBarRegion />}'));
  // One CAD partition in the tree, at the same position in both layouts: the
  // session must never be remounted by a breakpoint crossing.
  assert.equal((app.match(/^\s*<Workspace \/>$/gm) ?? []).length, 1, 'exactly one Workspace element');
  // Leaving the compact layout closes the drawer instead of leaving it latched.
  assert.ok(app.includes("setMobileDrawer(state => mobileDrawerNext(state, 'close'));"));
});

test('the compact menu is one floating button: no bar, no reserved height, no second control', async () => {
  const menu = await readModule('components/MobileMenuButton.tsx');
  // One control: the menu button. The drawing's name moved into the drawer, and
  // the theme switch moved into the navigation dock's head, so neither competes
  // with the drawing for a strip of its height.
  assert.equal((menu.match(/<button\b/g) ?? []).length, 1, 'exactly one button in the menu region');
  assert.equal(menu.includes('role="banner"'), false, 'no whole-row banner is announced or rendered');
  assert.equal(menu.includes('mobile-topbar__title'), false, 'no document label in the button');
  assert.equal(menu.includes('documentLabel'), false, 'the button does not read the document label');
  assert.equal(menu.includes('ThemeToggle'), false, 'no theme switch beside the button');
  assert.ok(menu.includes('aria-expanded={menuOpen}'));
  assert.ok(menu.includes('aria-controls={drawerId}'));
  assert.ok(menu.includes('aria-label={t(\'mobile.menu\')}'));
  assert.ok(menu.includes('shell.openProgress'), 'the host open-progress strip stays');
  // The wrapper is the button's own anchored box. `.mobile-topbar` stays as the
  // compact chrome's selector for the web smoke harness and the Android layout log;
  // it no longer paints a row.
  assert.ok(menu.includes('className="mobile-topbar app-region"'), 'one anchored region, tagged for metrics');

  const css = await readMobileCss();
  const rule = selector => {
    const start = css.indexOf(`${selector} {`);
    assert.ok(start > 0, `${selector} must exist`);
    return css.slice(start, css.indexOf('}', start));
  };
  // No top strip: the anchor is fixed over the drawing, paints nothing, and is
  // never wider than the button, so the drawing keeps every pixel around it.
  const anchor = rule('.mobile-topbar');
  assert.ok(anchor.includes('position: fixed'), 'it takes no flex height from the drawing');
  assert.equal(/\bflex:/.test(anchor), false, 'a fixed anchor reserves no flex basis');
  assert.equal(/min-height/.test(anchor), false, 'no strip height survives');
  assert.equal(anchor.includes('background'), false, 'nothing is painted behind the button');
  assert.equal(anchor.includes('border'), false, 'and no divider separates the drawing from a bar');
  assert.ok(anchor.includes('top: calc(8px + env(safe-area-inset-top))'), 'clear of the cutout');
  assert.ok(anchor.includes('left: max(8px, env(safe-area-inset-left))'), 'and of the left inset');
  // The button itself: a 44px target with its own surface, because it now floats
  // over the drawing instead of over a chrome fill.
  const button = rule('.mobile-topbar__menu');
  assert.ok(button.includes('width: 44px') && button.includes('height: 44px'), 'a 44px touch target');
  assert.ok(button.includes('background: var(--chrome-2)'), 'it carries its own surface');
  assert.ok(button.includes('box-shadow:'), 'and floats above the drawing');
  assert.ok(button.includes('border-radius: 999px'), 'round like the other compact floating controls');
  // The import strip reports on the drawing's own top edge and takes no press.
  const progress = rule('.mobile-topbar__progress');
  assert.ok(progress.includes('position: fixed') && progress.includes('pointer-events: none'), 'a report, never a hit area');
  assert.ok(progress.includes('top: env(safe-area-inset-top, 0px)'), 'pinned below the cutout');
  // The drawer starts below the button band (8 + 44 + 8), so the button stays
  // visible and tappable while the drawer is open — the band is the overlay's
  // padding, not a row in the shell.
  const layer = rule('.mobile-drawer-layer');
  assert.ok(
    layer.includes('padding-top: calc(var(--mobile-menubar-h) + env(safe-area-inset-top))'),
    'the drawer clears the floating button',
  );
  assert.ok(css.includes('--mobile-menubar-h: 60px'), 'one band height, 8 + 44 + 8');

  const drawer = await readModule('components/MobileRibbonDrawer.tsx');
  assert.ok(drawer.includes('role="dialog"'));
  assert.ok(drawer.includes('aria-modal="true"'));
  assert.ok(drawer.includes('mobileRibbonSections('), 'the real model, reduced for touch');
  assert.ok(drawer.includes('mobileRibbonTabs()'), 'the real tab list');
  assert.ok(drawer.includes('MOBILE_DRAWER_ID'));
  // The drawer's header carries the label the removed strip used to show, one
  // line, with the full name in `title`.
  assert.ok(drawer.includes("const documentLabel = shell.documentLabel ?? t('start.title');"), 'the label lives here now');
  assert.ok(drawer.includes('className="mobile-drawer__title" title={documentLabel}'), 'one ellipsized line with the full name');
  // Same gating and same dispatch as the band: imported, never re-spelled.
  assert.ok(drawer.includes("import { itemEnabled, runItem, unavailable } from './Ribbon.tsx';"));
  assert.ok(drawer.includes('runItem(shell, item)'));
  // Close paths: the close button, the backdrop and Escape.
  assert.ok(drawer.includes("className=\"mobile-drawer__backdrop\""), 'a backdrop tap closes');
  assert.ok(drawer.includes("window.addEventListener('keydown', onKeyDown)"));
  assert.ok(drawer.includes("event.key !== 'Escape'"));
  assert.ok(drawer.includes('runItem(shell, item); onClose();'), 'running an item closes it');
  // The refusal collapse is by **reason key**: the same gate (`itemEnabled` +
  // `unavailable`) is read through a key-only translator, and the panel note is
  // the one command-free sentence from `panelRefusalKey`.
  assert.ok(drawer.includes('const keyOnly = ((key: string) => key) as Translator;'));
  assert.ok(drawer.includes('unavailable(keyOnly, item, shell)'), 'the key is read through the one gate');
  assert.ok(drawer.includes('panelRefusalKey(sharedRefusal('), 'the panel note comes from the shared helper');
  assert.ok(drawer.includes('showReason={note === null}'), 'a shared reason is printed once, per cell otherwise');

  const bar = await readModule('components/MobileCommandBar.tsx');
  assert.ok(bar.includes('const line = useCommandLine();'), 'the shared command-line controller');
  assert.ok(bar.includes('<CommandField id="cad-command"'), 'the shared field');
  assert.ok(bar.includes('mobileHistoryRows(shell.historyEntries)'), 'a capped history of the one log');
  assert.ok(bar.includes('role="alert"'), 'refusals stay visible without a status bar');
  assert.ok(bar.includes('shell.displayedError'), 'the status bar\'s error slot moved here');
  assert.ok(bar.includes("releaseFocusOnOutsidePress("), 'the same focus hand-off as the docked field');
  assert.ok(bar.includes('id={MOBILE_COMMAND_BAR_ID}'), 'the trigger\'s aria-controls names this element');
});
