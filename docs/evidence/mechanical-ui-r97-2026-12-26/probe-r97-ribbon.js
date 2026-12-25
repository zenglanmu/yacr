(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function stateText() {
    var el = document.querySelector('.statusbar__state');
    return el ? el.textContent.trim() : null;
  }
  function tabs() {
    return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); });
  }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    var s = await internals.invoke('cad_status');
    box.label = s.documentLabel;
    box.kind = s.documentKind;
    box.domain = s.applicationDomain;
    box.tabs = tabs();
    box.state = stateText();
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!layoutTab;
    if (layoutTab) {
      layoutTab.click();
      await sleep(900);
      var s2 = await internals.invoke('cad_status');
      box.kind2 = s2.documentKind;
      box.tabs2 = tabs();
      box.state2 = stateText();
    }
    return 'ribbon-probe';
  })();
})();
