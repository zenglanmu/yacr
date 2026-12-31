/*
 * Round-54 UI evidence probe: colored shared chrome icons.
 *
 * Synthetic IPC + synthetic DOM clicks inside the real WebView (not an OS
 * mouse/keyboard). It walks the ribbon tabs, counts the <svg> nodes whose
 * inline markup carries an explicit hex colour, clicks the tab with the most
 * coloured glyphs, and leaves the window there for `cad_capture_full`.
 */
return (async function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var internals = window.__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function') {
    box.failed = 'no-tauri-internals';
    return 'no-tauri-internals';
  }
  function invoke(command, args) { return internals.invoke(command, args || {}); }
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  async function waitFor(predicate, label, timeout) {
    var started = Date.now(); var last = null;
    while (Date.now() - started < (timeout || 15000)) {
      last = await invoke('cad_status');
      if (predicate(last)) return last;
      await sleep(150);
    }
    return last;
  }
  await waitFor(function (s) {
    return typeof s.documentLabel === 'string' && s.documentLabel.length > 0;
  }, 'document', 25000);
  await invoke('cad_set_application_domain', { domain: 'cad2d' });
  await waitFor(function (s) { return s.applicationDomain === 'cad2d'; }, 'cad2d domain', 10000);
  await sleep(1200);

  function counts() {
    var svgs = Array.from(document.querySelectorAll('svg'));
    var colored = 0;
    svgs.forEach(function (svg) {
      var markup = svg.outerHTML || '';
      if (/#[0-9a-fA-F]{6}/.test(markup)) colored++;
    });
    return { svgs: svgs.length, colored: colored };
  }

  var tabs = Array.from(document.querySelectorAll('.ribbon__tabs [role="tab"]'));
  box.tabCount = tabs.length;
  box.tabs = tabs.map(function (tab) { return (tab.textContent || '').trim(); });
  var best = null;
  var bestTab = null;
  for (var i = 0; i < tabs.length; i++) {
    tabs[i].click();
    await sleep(350);
    var current = counts();
    if (!best || current.colored > best.colored) {
      best = current;
      bestTab = tabs[i];
    }
  }
  if (bestTab) { bestTab.click(); await sleep(600); }
  var status = await invoke('cad_status');
  box.bestTab = bestTab ? (bestTab.textContent || '').trim() : null;
  box.bestCounts = best;
  box.finalCounts = counts();
  box.error = status.error || null;
  box.done = true;
  return JSON.stringify(box);
})();
