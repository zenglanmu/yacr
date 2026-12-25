(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function tabs() { return Array.from(document.querySelectorAll('.ribbon-tab')).map(function (b) { return { text: b.textContent.trim(), active: b.classList.contains('is-active') }; }); }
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
  function toggleSimplified() {
    var label = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '简化界面'; });
    if (label) label.closest('button').click();
  }
  return (async function () {
    await sleep(1500);
    box.tabsBefore = tabs();
    await openDisplay(); toggleSimplified(); await sleep(550);
    box.tabsOn = tabs();
    box.activeOn = tabs().filter(function (t) { return t.active; }).map(function (t) { return t.text; });
    box.buttons = Array.from(document.querySelectorAll('.ribbon-panel__item')).map(function (b) { return (b.getAttribute('title') || b.textContent || '').trim().slice(0, 40); });
    await openDisplay(); toggleSimplified(); await sleep(550);
    box.tabsOff = tabs();
    return 'r41-a-probe';
  })();
})();
