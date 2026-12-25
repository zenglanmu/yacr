(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1200);
    var internals = window.__TAURI_INTERNALS__;
    for (var i = 0; i < 12; i++) {
      await sleep(400);
      var s = await internals.invoke('cad_status');
      box.label = s.documentLabel;
      box.kind = s.documentKind;
      box.domain = s.applicationDomain;
      box.activeSpace = s.activeSpace ? JSON.stringify(s.activeSpace) : null;
      box.error = s.error;
      if (s.documentLabel) break;
    }
    var layoutTab = Array.from(document.querySelectorAll('.layout-tab')).filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!layoutTab;
    if (layoutTab) layoutTab.click();
    await sleep(900);
    var s2 = await internals.invoke('cad_status');
    box.label2 = s2.documentLabel;
    box.kind2 = s2.documentKind;
    box.activeSpace2 = s2.activeSpace ? JSON.stringify(s2.activeSpace) : null;
    var view = Array.from(document.querySelectorAll('.ribbon-menubar__item'))
      .filter(function (b) { return b.textContent.trim() === '视图'; })[0];
    box.viewMenu = !!view;
    if (view) view.click();
    await sleep(300);
    var ws = Array.from(document.querySelectorAll('.ribbon-menu__label'))
      .filter(function (el) { return el.textContent.trim() === '工作区'; })[0];
    box.workspaceItem = !!ws;
    if (ws) { var wsBtn = ws.closest('button'); if (wsBtn) wsBtn.click(); }
    await sleep(400);
    var item = Array.from(document.querySelectorAll('.ribbon-menu__label'))
      .filter(function (el) { return el.textContent.trim() === '简化界面'; })[0];
    box.simplifiedItem = !!item;
    if (item) { var b2 = item.closest('button'); if (b2) b2.click(); }
    await sleep(600);
    box.tabs = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); });
    box.buttons = Array.from(document.querySelectorAll('.ribbon-button')).map(function (b) { return (b.getAttribute('aria-label') || '').trim(); });
    return 'kind-probe';
  })();
})();
