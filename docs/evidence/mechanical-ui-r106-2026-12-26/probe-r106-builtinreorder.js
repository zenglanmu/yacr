(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var firstTab = document.querySelector('.ribbon-tab');
    if (firstTab) firstTab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 120 }));
    await sleep(350);
    var customize = Array.from(document.querySelectorAll('.context-menu__label'))
      .filter(function (l) { return l.textContent.trim().indexOf('自定义 CommandManager') >= 0; })[0];
    if (customize) customize.closest('button').click();
    await sleep(500);
    var tab = Array.from(document.querySelectorAll('.cm-customize__tab'))
      .filter(function (t) { return t.textContent.trim().indexOf('命令') >= 0; })[0];
    if (tab) tab.click();
    await sleep(400);
    var select = document.querySelector('#cm-customize-target-tab');
    if (select) {
      var sketch = Array.from(select.options).filter(function (o) { return o.textContent.trim() === '草图'; })[0];
      if (sketch) {
        var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
        setter.call(select, sketch.value);
        select.dispatchEvent(new Event('change', { bubbles: true }));
      }
    }
    await sleep(400);
    function addCommand(name) {
      var add = Array.from(document.querySelectorAll('button'))
        .filter(function (b) { return (b.getAttribute('aria-label') || '') === '添加到页签 ' + name; })[0];
      if (add && !add.disabled) add.click();
      return add ? !add.disabled : false;
    }
    box.addedFillet = addCommand('圆角边'); await sleep(500);
    box.addedRevolve = addCommand('旋转凸台/基体'); await sleep(500);
    function rows() {
      return Array.from(document.querySelectorAll('.cm-customize__builtin-additions .cm-customize__added-row'))
        .map(function (r) { return r.getAttribute('data-added-command') || r.textContent.trim().slice(0, 16); });
    }
    box.before = rows();
    var down = Array.from(document.querySelectorAll('.cm-customize__builtin-additions button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '').indexOf('下移 圆角边') >= 0; })[0];
    box.downButton = !!down;
    if (down) down.click();
    await sleep(500);
    box.after = rows();
    var close = Array.from(document.querySelectorAll('.cm-customize__backdrop button'))
      .filter(function (b) { return b.textContent.trim() === '关闭' || (b.getAttribute('aria-label') || '') === '关闭'; })[0];
    if (close) close.click();
    await sleep(500);
    var sketchTab = Array.from(document.querySelectorAll('.ribbon-tab'))
      .filter(function (t) { return t.textContent.trim() === '草图'; })[0];
    if (sketchTab) { sketchTab.click(); await sleep(500); }
    box.panelTitles = Array.from(document.querySelectorAll('.ribbon-panel__title, .ribbon-panel__name')).map(function (e) { return e.textContent.trim(); });
    var all = Array.from(document.querySelectorAll('button.ribbon-button')).map(function (b) { return b.getAttribute('aria-label') || b.textContent.trim(); });
    box.tailButtons = all.slice(-3);
    return 'builtinreorder-probe';
  })();
})();
