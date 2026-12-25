(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var symBtn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '工程图符号'; })[0];
    box.symbolsButton = !!symBtn;
    if (symBtn) symBtn.click();
    await sleep(900);
    var weldBtn = Array.from(document.querySelectorAll('button'))
      .filter(function (b) { return b.textContent.trim() === '插入焊缝符号'; })[0];
    box.weldButton = !!weldBtn;
    box.weldDisabled = weldBtn ? weldBtn.disabled : null;
    try {
      box.direct = JSON.stringify(await internals.invoke('cad_command', { command: 'WELDSYMBOL FILLET 40 45' })).slice(0, 120);
    } catch (e) { box.directRefusal = String(e).slice(0, 200); }
    await sleep(300);
    var section = weldBtn ? weldBtn.closest('.drawing-fields') || document.body : null;
    var select = document.querySelector('.drawing-fields select');
    box.options = select ? Array.from(select.options).map(function (o) { return o.value; }) : [];
    var titleHints = Array.from(document.querySelectorAll('.concept-panel__hint'))
      .map(function (p) { return p.textContent.trim(); })
      .filter(function (t) { return t.indexOf('焊缝') >= 0; });
    box.hints = titleHints.slice(0, 4);
    if (weldBtn) weldBtn.click();
    await sleep(900);
    var alert = document.querySelector('.drawing-fields [role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 200) : null;
    return 'weld-probe';
  })();
})();
