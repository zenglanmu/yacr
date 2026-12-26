(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    try { await internals.invoke('cad_command', { command: 'MAKEDRAWING' }); }
    catch (e) { errors.push(String(e).slice(0, 140)); }
    await sleep(900);
    var strip = document.querySelector('[data-manager-id="drawing.sheets"]');
    if (!strip) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      strip = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.indexOf('图纸') >= 0; })[0];
    }
    box.sheetsTab = !!strip;
    if (strip) { strip.click(); await sleep(900); }
    var format = document.querySelector('.drawing-sheet-format');
    box.formatRow = !!format;
    box.label = format ? (format.querySelector('.drawing-sheet-format__label') || {}).textContent : null;
    var buttons = Array.from(document.querySelectorAll('.drawing-sheet-format__button'));
    box.buttons = buttons.map(function (b) { return { label: b.getAttribute('aria-label'), text: b.textContent.trim(), disabled: b.disabled }; });
    var a3 = buttons.filter(function (b) { return (b.getAttribute('aria-label') || '').indexOf('A3') >= 0; })[0];
    box.a3 = !!a3;
    if (a3) a3.click();
    await sleep(1100);
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    box.errors = errors;
    return 'sheetformat-tray-probe';
  })();
})();
