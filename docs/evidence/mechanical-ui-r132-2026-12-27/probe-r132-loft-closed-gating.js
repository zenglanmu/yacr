(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tabs = Array.from(document.querySelectorAll('.ribbon-tab'));
    var partTab = tabs.filter(function (t) { return t.textContent.indexOf('特征') >= 0; })[0] || tabs[0];
    if (partTab) { partTab.click(); await sleep(700); }
    var buttons = Array.from(document.querySelectorAll('button.ribbon-button'));
    var loft = buttons.filter(function (b) { return b.textContent.indexOf('闭合放样') >= 0; })[0] || null;
    box.found = !!loft;
    if (loft) {
      box.disabled = loft.disabled === true;
      box.title = (loft.getAttribute('title') || '').slice(0, 120);
      box.text = (loft.textContent || '').trim().slice(0, 40);
      try { loft.click(); } catch (e) { /* ignore */ }
      await sleep(500);
    }
    var status = await internals.invoke('cad_status');
    box.errorAfterClick = status.error ? String(status.error).slice(0, 120) : 'no error';
    return 'loft-closed-gating-probe';
  })();
})();
