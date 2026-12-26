(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    box.tabs = tabs.map(function (t) { return t.textContent.trim(); }).slice(0, 6);
    var partTab = tabs.filter(function (t) { return t.textContent.indexOf('零件') >= 0 || t.textContent.trim() === 'Features'; })[0] || tabs[0];
    if (partTab) { partTab.click(); await sleep(700); }
    var buttons = Array.from(document.querySelectorAll('button.ribbon-button'));
    box.buttonCount = buttons.length;
    var loft = buttons.filter(function (b) { return b.textContent.indexOf('闭合放样') >= 0; })[0] || null;
    box.loftClosedButton = loft ? loft.textContent.trim().slice(0, 40) : null;
    if (loft) { loft.click(); await sleep(900); }
    var status = await internals.invoke('cad_status');
    box.error = status.error ? String(status.error).slice(0, 200) : 'no error';
    return 'loft-closed-ribbon-probe';
  })();
})();
