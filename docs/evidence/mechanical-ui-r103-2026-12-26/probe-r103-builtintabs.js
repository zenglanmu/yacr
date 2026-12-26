(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var firstTab = document.querySelector('.ribbon-tab');
    if (firstTab) {
      firstTab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    }
    await sleep(350);
    var customize = Array.from(document.querySelectorAll('.context-menu__label'))
      .filter(function (l) { return l.textContent.trim().indexOf('自定义 CommandManager') >= 0; })[0];
    box.customizeEntry = !!customize;
    if (customize) customize.closest('button').click();
    await sleep(500);
    var tab = Array.from(document.querySelectorAll('.cm-customize__tab'))
      .filter(function (t) { return t.textContent.trim().indexOf('命令') >= 0; })[0];
    box.commandsTab = !!tab;
    if (tab) tab.click();
    await sleep(400);
    var select = document.querySelector('#cm-customize-target-tab');
    box.targetSelect = !!select;
    if (select) {
      box.options = Array.from(select.options).map(function (o) { return o.textContent.trim(); });
      var sketch = Array.from(select.options).filter(function (o) { return o.textContent.trim() === '草图'; })[0];
      box.sketchOption = !!sketch;
      if (sketch) {
        var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
        setter.call(select, sketch.value);
        select.dispatchEvent(new Event('change', { bubbles: true }));
      }
    }
    await sleep(300);
    var candidates = ['圆角边', '拉伸（EXTRUDE）', '旋转凸台/基体'];
    var add = null;
    for (var name of candidates) {
      var found = Array.from(document.querySelectorAll('button'))
        .filter(function (b) { return (b.getAttribute('aria-label') || '') === '添加到页签 ' + name; })[0];
      if (found) { add = found; box.chosen = name; break; }
    }
    box.addButton = !!add;
    box.addDisabled = add ? add.disabled : null;
    if (add) add.click();
    await sleep(500);
    box.addedRows = Array.from(document.querySelectorAll('.cm-customize__added-row')).map(function (r) { return r.textContent.trim().slice(0, 30); });
    var close = Array.from(document.querySelectorAll('.cm-customize__backdrop button'))
      .filter(function (b) { return b.textContent.trim() === '关闭' || (b.getAttribute('aria-label') || '') === '关闭'; })[0];
    if (close) close.click();
    await sleep(500);
    var sketchTab = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '草图'; })[0];
    if (sketchTab) sketchTab.click();
    await sleep(500);
    box.sketchButtons = Array.from(document.querySelectorAll('button.ribbon-button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); }).slice(0, 20);
    box.panelTitles = Array.from(document.querySelectorAll('.ribbon-panel__title, .ribbon-panel__name')).map(function (e) { return e.textContent.trim(); }).slice(0, 12);
    return 'builtintabs-probe';
  })();
})();
