'use strict';

/*
 * The viewport, mobile-interaction and live-resize cases of
 * `scripts/web-ui-smoke.cjs`, kept in their own module so every code file stays
 * under the 500-line bound. Each case records into its own `checks` array and
 * returns the same result object the reporting prints.
 */

const { measureCanvasPixels } = require('../../canvas-pixels.cjs');
const {
  DESKTOP_VIEWPORT,
  MIN_SURFACE_AREA_RATIO,
  MOBILE_MAX_WIDTH,
  MOBILE_VIEWPORT,
  TYPED_COMMAND,
} = require('./config.cjs');
const {
  canvasSizing,
  checkCommon,
  checkNoErrorBanner,
  newPage,
  readErrorAlerts,
  readLayout,
  readRenderer,
  readSurface,
  record,
  regionInfo,
  takeScreenshot,
  waitForSession,
} = require('./page-helpers.cjs');

function checkMobileChrome(checks, surface, viewport) {
  record(checks, surface.surface !== null, 'CAD partition (.native-input) exists', surface.surface);
  if (surface.surface === null) return;
  const ratio = (surface.surface.width * surface.surface.height)
    / (viewport.width * viewport.height);
  record(
    checks,
    ratio >= MIN_SURFACE_AREA_RATIO,
    `CAD partition keeps >= ${Math.round(MIN_SURFACE_AREA_RATIO * 100)}% of the viewport area`,
    { ratio: Number(ratio.toFixed(3)), rect: surface.surface, viewport },
  );
  record(
    checks,
    Math.abs(surface.surface.x) <= 1 && Math.abs(surface.surface.width - viewport.width) <= 1,
    'CAD partition is full width',
    { x: surface.surface.x, width: surface.surface.width, viewportWidth: viewport.width },
  );
}

// --- the viewport case -----------------------------------------------------

async function runViewportCase(browser, options, spec) {
  const checks = [];
  const bucket = { pageErrors: [], failedRequests: [], consoleLines: [] };
  const expectedLayout = spec.width <= MOBILE_MAX_WIDTH ? 'mobile' : 'desktop';
  const name = `${spec.width}x${spec.height}`;
  const screenshots = [];
  const observations = [];
  const container = await browser.newContext({
    viewport: { width: spec.width, height: spec.height },
    deviceScaleFactor: 1,
  });
  const page = await newPage(container, bucket);
  let renderer = { webgl2: false, renderer: null };
  try {
    const response = await page.goto(options.url, { waitUntil: 'load', timeout: options.timeout });
    if (response === null || !response.ok()) {
      throw new Error(`the bundle URL did not load: ${options.url} -> ${response?.status() ?? 'no response'}`);
    }
    await waitForSession(page, options.timeout);

    const layoutInfo = await readLayout(page);
    const surface = await readSurface(page);
    renderer = await readRenderer(page);

    record(checks, layoutInfo.viewport.width === spec.width, `viewport reports ${spec.width} CSS px`, layoutInfo.viewport);
    checkCommon(checks, bucket, layoutInfo, surface, renderer, expectedLayout);

    // A healthy status is not a visible frame: the composited pixels are the
    // judge (a present that draws nothing still reports success).
    const presented = await measureCanvasPixels(page, options.evidence, `presented-${name}`);
    record(
      checks,
      presented.ok,
      'the presented CAD canvas is not a uniform colour (a frame is on screen)',
      presented.detail,
    );

    if (expectedLayout === 'mobile') {
      const topbar = await regionInfo(page, '.mobile-topbar');
      const commandbar = await regionInfo(page, '.mobile-commandbar');
      const toggle = await regionInfo(page, '.mobile-commandbar-toggle');
      const ribbon = await regionInfo(page, '.ribbon');
      const statusbar = await regionInfo(page, '.statusbar');
      record(checks, topbar.visible, '.mobile-topbar is visible', topbar.box);
      record(checks, toggle.visible, '.mobile-commandbar-toggle is visible', toggle.box);
      record(checks, commandbar.count === 0,
        '.mobile-commandbar starts hidden (the floating trigger reveals it)', { count: commandbar.count });
      record(checks, ribbon.count === 0, 'no .ribbon element on mobile', { count: ribbon.count });
      record(checks, statusbar.count === 0, 'no .statusbar element on mobile', { count: statusbar.count });
      record(checks, (await page.locator('.commandline').count()) === 0, 'no desktop .commandline on mobile', null);
      checkMobileChrome(checks, surface, layoutInfo.viewport);
    } else {
      const ribbon = await regionInfo(page, '.ribbon');
      const statusbar = await regionInfo(page, '.statusbar');
      const topbar = await regionInfo(page, '.mobile-topbar');
      const commandbar = await regionInfo(page, '.mobile-commandbar');
      const toggle = await regionInfo(page, '.mobile-commandbar-toggle');
      record(checks, ribbon.visible, '.ribbon is visible on desktop', ribbon.box ?? { count: ribbon.count });
      record(checks, statusbar.visible, '.statusbar is visible on desktop', statusbar.box ?? { count: statusbar.count });
      record(checks, topbar.count === 0, 'no .mobile-topbar on desktop', { count: topbar.count });
      record(checks, commandbar.count === 0, 'no .mobile-commandbar on desktop', { count: commandbar.count });
      record(checks, toggle.count === 0, 'no .mobile-commandbar-toggle on desktop', { count: toggle.count });
    }

    // Chrome evidence first: the interaction below opens the drawer and the
    // completion sheet, which would hide the composition this screenshot is for.
    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, `${spec.width}.png`);
      screenshots.push(shot);
      record(checks, shot.bytes > 0, `screenshot ${spec.width}.png written`, shot.file);
    }
    // The startup banner is asserted, not merely observed: no refusal may reach
    // `setError` on this carrier, so a visible `role="alert"` is a defect.
    const alerts = await readErrorAlerts(page);
    checkNoErrorBanner(checks, alerts, 'load and settle');
    observations.push(...alerts.map(text => `visible alert: ${text}`));

    if (spec.width === 390) {
      await checkMobileInteraction(page, checks, options, screenshots);
    }
  } catch (error) {
    record(checks, false, 'case ran to completion', error.message);
  } finally {
    await container.close();
  }
  return { name, expectedLayout, checks, bucket, renderer, screenshots, observations };
}

/** Requirement 4: drawer open / tab switch / Escape / command draft at 390px. */
async function checkMobileInteraction(page, checks, options, screenshots) {
  const menu = page.locator('.mobile-topbar__menu');
  const drawerId = await menu.getAttribute('aria-controls');
  const drawer = drawerId ? page.locator(`#${drawerId}`) : page.locator('.mobile-drawer');

  record(checks, (await menu.getAttribute('aria-expanded')) === 'false', 'drawer starts closed (aria-expanded="false")', null);
  await menu.click();
  await drawer.waitFor({ state: 'visible', timeout: options.timeout });
  // The drawer drops in with a 200ms fade/slide (`mobile.css`); its box and its
  // opacity are only the final ones once that animation ends, and a screenshot or
  // a geometry read of the first frame would describe neither state.
  await page.waitForFunction(
    () => {
      const drawer = document.querySelector('.mobile-drawer');
      return !!drawer && getComputedStyle(drawer).opacity === '1';
    },
    undefined,
    { timeout: options.timeout },
  );
  await page.waitForFunction(
    () => document.querySelector('.mobile-topbar__menu')?.getAttribute('aria-expanded') === 'true',
    undefined,
    { timeout: options.timeout },
  );
  record(checks, await drawer.isVisible(), 'menu button opens the drawer', drawerId);
  record(checks, (await menu.getAttribute('aria-expanded')) === 'true', 'aria-expanded flips to "true"', null);

  // The drawing tab on the `dom-canvas` carrier: the session executes the desktop
  // command set, so its cells are enabled and no panel-wide refusal note is painted.
  // Before the vocabulary was served here every cell was refused and the drawer
  // collapsed the panel into one "none of these tools can run yet" note; that note
  // is the regression this pins (the remaining per-cell refusals are real
  // preconditions — a selection, a 3D view — not a missing transport).
  const drawerCells = await page.evaluate(() => ({
    enabled: document.querySelectorAll('.mobile-drawer__item:not([disabled])').length,
    disabled: document.querySelectorAll('.mobile-drawer__item[disabled]').length,
    notes: [...document.querySelectorAll('.mobile-drawer__note')].map(node => node.textContent),
  }));
  record(
    checks,
    drawerCells.enabled >= 20,
    'the drawer enables the drawing tools the session executes',
    drawerCells,
  );
  // A no-document hint is legitimate on the start page; the regression this
  // pins is the old panel-wide "none of these tools can run" refusal.
  const panelRefusals = drawerCells.notes.filter(note =>
    typeof note === 'string' && !/(no drawing|未打开图纸|open drawing)/i.test(note));
  record(
    checks,
    panelRefusals.length === 0,
    'no panel-wide "none of these tools can run" note on the drawing tab',
    drawerCells.notes,
  );

  if (options.evidence) {
    const shot = await takeScreenshot(page, options.evidence, '390-drawer.png');
    screenshots.push(shot);
  }

  const panel = page.locator('.mobile-drawer__body');
  const chips = page.locator('.mobile-drawer__tabs [role="tab"]');
  const chipCount = await chips.count();
  const activeBefore = await page.locator('.mobile-drawer__tabs [role="tab"][aria-selected="true"]').first().textContent();
  const panelBefore = await panel.getAttribute('aria-label');
  const textBefore = (await panel.innerText()).trim();

  let otherIndex = -1;
  for (let index = 0; index < chipCount; index += 1) {
    if ((await chips.nth(index).getAttribute('aria-selected')) !== 'true') {
      otherIndex = index;
      break;
    }
  }
  record(checks, chipCount > 1 && otherIndex >= 0, 'drawer offers more than one tab chip', { chipCount });
  if (otherIndex >= 0) {
    await chips.nth(otherIndex).click();
    await page.waitForFunction(
      previous => document.querySelector('.mobile-drawer__body')?.getAttribute('aria-label') !== previous,
      panelBefore,
      { timeout: options.timeout },
    );
    const activeAfter = await page.locator('.mobile-drawer__tabs [role="tab"][aria-selected="true"]').first().textContent();
    const panelAfter = await panel.getAttribute('aria-label');
    const textAfter = (await panel.innerText()).trim();
    record(
      checks,
      activeAfter !== activeBefore,
      'clicking a chip moves the selected tab',
      { before: activeBefore, after: activeAfter },
    );
    record(
      checks,
      panelAfter !== panelBefore && textAfter !== textBefore,
      'the panel content changes with the tab',
      { before: panelBefore, after: panelAfter },
    );
  }

  await page.keyboard.press('Escape');
  await drawer.waitFor({ state: 'detached', timeout: options.timeout });
  await page.waitForFunction(
    () => document.querySelector('.mobile-topbar__menu')?.getAttribute('aria-expanded') === 'false',
    undefined,
    { timeout: options.timeout },
  );
  record(checks, (await page.locator('.mobile-drawer').count()) === 0, 'Escape closes the drawer', null);
  record(checks, (await menu.getAttribute('aria-expanded')) === 'false', 'aria-expanded returns to "false"', null);

  // The compact bar is hidden by default; its floating trigger is the only
  // always-on-screen part. Reveal it through a real click before reading the
  // shared command draft.
  const commandToggle = page.locator('.mobile-commandbar-toggle');
  record(checks, await commandToggle.isVisible(), 'the floating command trigger is visible', null);
  record(checks, (await commandToggle.getAttribute('aria-expanded')) === 'false',
    'the command bar starts collapsed (aria-expanded="false")', null);
  await commandToggle.click();
  const commandBar = page.locator('.mobile-commandbar');
  await commandBar.waitFor({ state: 'visible', timeout: options.timeout });
  record(checks, await commandBar.isVisible(), 'the trigger reveals the compact command bar', null);
  record(checks, (await commandToggle.getAttribute('aria-expanded')) === 'true',
    'aria-expanded flips to "true" when the bar opens', null);

  // The command draft lives in the shared shell state (`shell.command`), not in
  // the field: the field echoes it back, and the completion sheet is filtered by
  // it, which is the same draft the desktop command line would render.
  const field = page.locator('#cad-command');
  await field.waitFor({ state: 'visible', timeout: options.timeout });
  record(checks, await field.isEnabled(), 'the mobile command field accepts input (session ready)', null);
  await field.fill(TYPED_COMMAND);
  const echoed = await field.inputValue();
  record(checks, echoed === TYPED_COMMAND, 'typed text is reflected back from the shared draft', { typed: TYPED_COMMAND, echoed });

  const sheet = page.locator('.mobile-sheet [role="listbox"]');
  let filtered = [];
  try {
    await sheet.waitFor({ state: 'visible', timeout: 10000 });
    filtered = await page.locator('.mobile-sheet .completion__id').allTextContents();
  } catch (error) {
    filtered = [];
  }
  record(
    checks,
    filtered.some(id => id.trim().toUpperCase().startsWith(TYPED_COMMAND)),
    'the completion sheet is filtered by the same draft',
    { typed: TYPED_COMMAND, rows: filtered.slice(0, 8) },
  );
}

// --- the live resize case --------------------------------------------------

/**
 * The threshold's own two edges, crossed live: `1025x900` is the first `desktop`
 * width, `1024x900` the last `mobile` one (`max-width` is inclusive). One pixel is
 * the whole difference, so this is the only check that catches a constant/query
 * disagreement; region presence is asserted too, because an attribute flip alone
 * does not prove the stylesheet switched with it.
 */
async function crossTightBreakpoint(page, options, checks) {
  const at = async (width, height) => {
    await page.setViewportSize({ width, height });
    await waitForSession(page, options.timeout);
    return readLayout(page);
  };
  const desktop = await at(MOBILE_MAX_WIDTH + 1, 900);
  record(checks, desktop.documentElement === 'desktop',
    `${MOBILE_MAX_WIDTH + 1}x900 stays desktop (1024 is the last mobile width)`,
    { documentElement: desktop.documentElement });
  record(checks, await page.locator('.ribbon').isVisible(), 'the desktop ribbon is present at 1025', null);

  const mobile = await at(MOBILE_MAX_WIDTH, 900);
  record(checks, mobile.documentElement === 'mobile',
    `${MOBILE_MAX_WIDTH}x900 flips to mobile (max-width is inclusive)`,
    { documentElement: mobile.documentElement });
  record(checks, await page.locator('.mobile-commandbar-toggle').isVisible(),
    'the compact command trigger is present at 1024', null);
  record(checks, (await page.locator('.mobile-commandbar').count()) === 0,
    'the compact command bar starts hidden at 1024', null);
  await page.locator('.mobile-commandbar-toggle').click();
  record(checks, await page.locator('.mobile-commandbar').isVisible(),
    'the trigger opens the compact command bar at 1024', null);
  await page.locator('.mobile-commandbar-toggle').click();
  record(checks, (await page.locator('.mobile-commandbar').count()) === 0,
    'the trigger closes the compact command bar again', null);
  // The bar took height from the flex column; wait for the drawing to get it
  // back (the backing store follows the next stable measurement) before sizing.
  await waitForSession(page, options.timeout);
  record(checks, (await page.locator('.ribbon').count()) === 0, 'the desktop ribbon is gone at 1024', null);
  const sizing = canvasSizing(await readSurface(page));
  record(checks, sizing.ok, 'the CAD canvas is resized again at the breakpoint crossing', sizing.detail);
  const pixels = await measureCanvasPixels(page, options.evidence, 'presented-resize-1024');
  record(checks, pixels.ok, 'the CAD canvas still shows a frame at 1024x900', pixels.detail);
  record(checks, (await page.evaluate(() => window.__yacrProbe)) === 1,
    'no reload across the 1px threshold crossing (marker survives)', null);
}

async function runResizeCase(browser, options) {
  const checks = [];
  const bucket = { pageErrors: [], failedRequests: [], consoleLines: [] };
  const name = 'live-resize 1280x800 <-> 390x844 and 1025x900 <-> 1024x900';
  const screenshots = [];
  const observations = [];
  const container = await browser.newContext({ viewport: { ...DESKTOP_VIEWPORT }, deviceScaleFactor: 1 });
  const page = await newPage(container, bucket);
  let renderer = { webgl2: false, renderer: null };
  try {
    const response = await page.goto(options.url, { waitUntil: 'load', timeout: options.timeout });
    if (response === null || !response.ok()) {
      throw new Error(`the bundle URL did not load: ${options.url} -> ${response?.status() ?? 'no response'}`);
    }
    await waitForSession(page, options.timeout);
    record(checks, (await readLayout(page)).documentElement === 'desktop', 'starts in the desktop layout', null);
    const alertsAtLoad = await readErrorAlerts(page);

    // The marker is the proof that no navigation happened: a reload would drop it.
    await page.evaluate(() => { window.__yacrProbe = 1; });

    await page.setViewportSize({ width: MOBILE_VIEWPORT.width, height: MOBILE_VIEWPORT.height });
    await waitForSession(page, options.timeout);
    const mobileLayout = await readLayout(page);
    const mobileSurface = await readSurface(page);
    record(
      checks,
      mobileLayout.documentElement === 'mobile',
      'resizing to 390x844 flips data-layout to mobile (live)',
      { documentElement: mobileLayout.documentElement },
    );
    record(checks, await page.locator('.mobile-topbar').isVisible(), 'mobile top bar appears after the resize', null);
    record(checks, await page.locator('.mobile-commandbar-toggle').isVisible(),
      'mobile command trigger appears after the resize', null);
    record(checks, (await page.locator('.mobile-commandbar').count()) === 0,
      'the compact command bar starts hidden after the resize', null);
    record(checks, (await page.locator('.ribbon').count()) === 0, 'the desktop ribbon is gone after the resize', null);
    record(checks, (await page.locator('.statusbar').count()) === 0, 'the desktop status bar is gone after the resize', null);
    record(
      checks,
      (await page.evaluate(() => window.__yacrProbe)) === 1,
      'no reload: the __yacrProbe marker survives the resize',
      null,
    );
    checkMobileChrome(checks, mobileSurface, mobileLayout.viewport);
    const mobileSizing = canvasSizing(mobileSurface);
    record(checks, mobileSizing.ok, 'the CAD canvas was resized with the layout', mobileSizing.detail);
    // The resize re-renders at the new size; a present that draws nothing would
    // leave a uniform band here even though every size is correct.
    const resizedPixels = await measureCanvasPixels(page, options.evidence, 'presented-resize-390');
    record(
      checks,
      resizedPixels.ok,
      'the CAD canvas still shows a frame after the resize to 390x844',
      resizedPixels.detail,
    );
    renderer = await readRenderer(page);
    const alertsAfterMobile = await readErrorAlerts(page);

    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'resize-390.png');
      screenshots.push(shot);
    }

    await page.setViewportSize({ ...DESKTOP_VIEWPORT });
    await waitForSession(page, options.timeout);
    const backLayout = await readLayout(page);
    record(
      checks,
      backLayout.documentElement === 'desktop',
      'resizing back to 1280x800 restores the desktop layout',
      { documentElement: backLayout.documentElement },
    );
    record(checks, await page.locator('.ribbon').isVisible(), 'the desktop ribbon is back', null);
    record(checks, await page.locator('.statusbar').isVisible(), 'the desktop status bar is back', null);
    record(checks, (await page.locator('.mobile-topbar').count()) === 0, 'no mobile top bar after resizing back', null);
    record(checks, (await page.locator('.mobile-commandbar').count()) === 0, 'no mobile command bar after resizing back', null);
    record(
      checks,
      (await page.evaluate(() => window.__yacrProbe)) === 1,
      'no reload: the __yacrProbe marker survives both crossings',
      null,
    );
    const restoredPixels = await measureCanvasPixels(page, options.evidence, 'presented-resize-back');
    record(
      checks,
      restoredPixels.ok,
      'the CAD canvas shows a frame again after the resize back to desktop',
      restoredPixels.detail,
    );
    record(checks, bucket.pageErrors.length === 0, 'no uncaught page error during the resizes', bucket.pageErrors);

    // The banner must be absent at the load and stay absent across both
    // crossings: the carrier does not change, so nothing may start refusing
    // `probe_input` mid-session either.
    const alertsAfterRestore = await readErrorAlerts(page);
    record(
      checks,
      alertsAtLoad.length === 0 && alertsAfterMobile.length === 0 && alertsAfterRestore.length === 0,
      'no visible error banner after load/settle and after both resizes',
      { load: alertsAtLoad, mobile: alertsAfterMobile, restored: alertsAfterRestore },
    );
    for (const text of alertsAtLoad) observations.push(`visible alert (load): ${text}`);
    for (const text of alertsAfterMobile) observations.push(`visible alert (390): ${text}`);
    for (const text of alertsAfterRestore) observations.push(`visible alert (restored): ${text}`);

    // The wide crossing above cannot see an off-by-one in the constant: at 1025 the
    // layout is desktop and at 1024 it is mobile, and one pixel is the whole
    // difference. Both crossings are live (the marker is asserted again at the end).
    await crossTightBreakpoint(page, options, checks);
    await page.setViewportSize({ ...DESKTOP_VIEWPORT });
    await waitForSession(page, options.timeout);
    record(
      checks,
      (await readLayout(page)).documentElement === 'desktop',
      'and back to 1280x800 leaves the desktop layout in place',
      null,
    );

    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'resize-back-1280.png');
      screenshots.push(shot);
    }
  } catch (error) {
    record(checks, false, 'resize case ran to completion', error.message);
  } finally {
    await container.close();
  }
  return { name, checks, bucket, renderer, screenshots, observations };
}

module.exports = { runViewportCase, runResizeCase };
