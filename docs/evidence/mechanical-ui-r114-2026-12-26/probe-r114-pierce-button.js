(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var tab = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '草图'; })[0];
    if (tab) { tab.click(); await sleep(500); }
    var buttons = Array.from(document.querySelectorAll('button.ribbon-button'));
    box.pierce = buttons.filter(function (b) { return (b.getAttribute('aria-label') || '').indexOf('穿透') >= 0; })
      .map(function (b) { return { label: b.getAttribute('aria-label'), disabled: b.disabled }; });
    box.sketchButtonCount = buttons.length;
    box.panelTitles = Array.from(document.querySelectorAll('.ribbon-panel__title, .ribbon-panel__name')).map(function (e) { return e.textContent.trim(); });
    box.hasPierceLabel = buttons.some(function (b) { return (b.getAttribute('aria-label') || '') === '穿透'; });
    var pierce = buttons.filter(function (b) { return (b.getAttribute('aria-label') || '') === '穿透'; })[0];
    if (pierce) pierce.click();
    await sleep(700);
    var status = await window.__TAURI_INTERNALS__.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    return 'pierce-button-probe';
  })();
})();
