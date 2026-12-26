(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function command(text) {
      try { await internals.invoke('cad_command', { command: text }); }
      catch (e) { errors.push(text + ' => ' + String(e).slice(0, 140)); }
      await sleep(800);
    }
    async function status() {
      var s = await internals.invoke('cad_status');
      return { sheetFormat: s.sheetFormat === undefined ? null : s.sheetFormat, error: s.error ? String(s.error).slice(0, 160) : null };
    }
    await command('MAKEDRAWING');
    box.before = await status();
    var more = document.querySelector('.sw-tray__more-toggle');
    if (more) { more.click(); await sleep(450); }
    var tab = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.trim() === '图纸'; })[0];
    if (tab) { tab.click(); await sleep(1000); }
    box.drawingTab = !!tab;
    function readDom() {
      var current = document.querySelector('.drawing-sheet-format__current');
      var buttons = Array.from(document.querySelectorAll('.drawing-sheet-format__button'));
      return {
        current: current ? current.textContent.trim() : null,
        pressed: buttons.map(function (b) { return { text: b.textContent.trim(), pressed: b.getAttribute('aria-pressed'), active: b.className.indexOf('is-active') >= 0 }; }),
      };
    }
    box.domBefore = readDom();
    var a3 = Array.from(document.querySelectorAll('.drawing-sheet-format__button')).filter(function (b) { return b.textContent.trim() === 'A3'; })[0];
    box.a3 = !!a3;
    if (a3) { a3.click(); await sleep(1300); }
    box.afterClick = await status();
    box.domAfter = readDom();
    box.errors = errors;
    return 'sheetformat-status-probe';
  })();
})();
