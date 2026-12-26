(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    await internals.invoke('cad_command', { command: 'MAKEDRAWING' });
    await sleep(1000);
    box.stripIds = Array.from(document.querySelectorAll('[data-manager-id]')).map(function (e) { return e.getAttribute('data-manager-id'); });
    box.moreToggles = Array.from(document.querySelectorAll('.sw-tray__more-toggle')).map(function (e) { return e.textContent.trim(); });
    var toggles = Array.from(document.querySelectorAll('.sw-tray__more-toggle'));
    if (toggles.length) { toggles[0].click(); await sleep(500); }
    box.moreItems = Array.from(document.querySelectorAll('.sw-tray__more-item')).map(function (e) { return e.textContent.trim(); });
    box.allTexts = Array.from(document.querySelectorAll('.sw-tray__more-menu')).map(function (e) { return e.textContent.trim().slice(0, 200); });
    return 'debug-probe';
  })();
})();
