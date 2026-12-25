(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openDisplay() {
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    return sleep(250).then(function () {
      var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示'; });
      var btn = row ? row.closest('button') : null;
      if (btn) btn.click();
      return sleep(350);
    });
  }
  function rows() { return Array.from(document.querySelectorAll('.ribbon-menu__row')).map(function (b) { return { text: (b.querySelector('.ribbon-menu__label') || {}).textContent || '', role: b.getAttribute('role'), checked: b.getAttribute('aria-checked') }; }).filter(function (r) { return r.role === 'menuitemcheckbox' || r.text === '网格' || r.text === '显示/隐藏面板'; }); }
  function closeMenus() { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); }
  return (async function () {
    await sleep(1500);
    await openDisplay();
    box.viewRows = rows();
    closeMenus();
    await sleep(250);
    var vs = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '视图设置'; });
    if (vs) vs.click();
    await sleep(300);
    box.vsMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), checked: b.getAttribute('aria-checked'), role: b.getAttribute('role') }; });
    closeMenus();
    await sleep(200);
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }));
    await sleep(600);
    var input = document.querySelector('.sw-help-center__search-input');
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, '测量');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(400);
    }
    box.helpRows = Array.from(document.querySelectorAll('.sw-help-center__row-label')).map(function (e) { return e.textContent.trim(); });
    box.helpHints = Array.from(document.querySelectorAll('.sw-help-center__row-hint')).map(function (e) { return e.textContent.trim().slice(0, 140); });
    return 'r26-a-probe';
  })();
})();
