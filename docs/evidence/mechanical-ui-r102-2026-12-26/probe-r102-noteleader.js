(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var tab = Array.from(document.querySelectorAll('.layout-tab'))
      .filter(function (t) { return t.textContent.trim() === 'Sheet1'; })[0];
    box.layoutTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var palette = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '视图调色板'; })[0];
    box.paletteButton = !!palette;
    if (palette) palette.click();
    await sleep(900);
    var summary = Array.from(document.querySelectorAll('.concept-tray__summary'))
      .filter(function (s) { return s.textContent.trim() === '注释'; })[0];
    box.noteSummary = !!summary;
    if (summary && summary.parentElement && !summary.parentElement.hasAttribute('open')) summary.click();
    await sleep(600);
    var scope = document.querySelector('.drawing-note');
    box.panel = !!scope;
    if (!scope) return 'note-probe';
    box.inputs = scope.querySelectorAll('input').length;
    var labels = Array.from(scope.querySelectorAll('label'));
    function setByLabel(text, value) {
      var label = labels.filter(function (l) { return l.textContent.indexOf(text) >= 0; })[0];
      if (!label) return false;
      var input = label.querySelector('input');
      if (!input) return false;
      setInput(input, value);
      return true;
    }
    setByLabel('X', '35');
    setByLabel('Y', '190');
    box.textSet = setByLabel('文字', 'SEE DETAIL');
    box.leaderXSet = setByLabel('引线目标 X', '80');
    box.leaderYSet = setByLabel('引线目标 Y', '160');
    await sleep(250);
    var before = await internals.invoke('cad_status');
    box.beforeEntities = before.entityCount;
    var add = Array.from(scope.querySelectorAll('button'))
      .filter(function (b) { return b.textContent.trim() === '添加注释'; })[0];
    if (add) add.click();
    await sleep(1000);
    var after = await internals.invoke('cad_status');
    box.afterEntities = after.entityCount;
    box.afterError = after.error;
    box.notice = (function () { var n = scope.querySelectorAll('.concept-panel__hint'); for (var i = 0; i < n.length; i++) { if (n[i].textContent.indexOf('DRAWNOTE') >= 0) return n[i].textContent.trim().slice(0, 80); } return null; })();
    var alert = scope.querySelector('[role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 160) : null;
    return 'note-probe';
  })();
})();
