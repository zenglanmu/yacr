/*
 * Round-55 UI evidence probe: ViewCube edge/corner parts + small menu button.
 *
 * Synthetic IPC + synthetic DOM reads/clicks inside the real WebView (not an
 * OS mouse/keyboard). It waits for the document, reports the ViewCube DOM
 * contract (faces/edges/corners/home/menu), clicks Home and leaves the window
 * for `cad_capture_full`.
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
  await sleep(1500);

  var cube = document.querySelector('.viewcube');
  box.cubePresent = cube !== null;
  box.canvasPresent = document.querySelector('.viewcube__canvas') !== null;
  box.homePresent = document.querySelector('.viewcube__home') !== null;
  box.menuPresent = document.querySelector('.viewcube__menu') !== null;
  box.buttonCount = cube ? cube.querySelectorAll('button').length : 0;

  var home = document.querySelector('.viewcube__home');
  if (home) { home.click(); await sleep(600); }
  var status = await invoke('cad_status');
  box.error = status.error || null;
  box.done = true;
  return JSON.stringify(box);
})();
