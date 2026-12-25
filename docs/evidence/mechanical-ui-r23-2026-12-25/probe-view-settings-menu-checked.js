(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openViewDisplay() {
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    return sleep(300).then(function () {
      var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示'; });
      var btn = row ? row.closest('button') : null;
      if (btn) btn.click();
      return sleep(350);
    });
  }
  function menuRows() { return Array.from(document.querySelectorAll('.ribbon-menu__row')).map(function (b) { return { text: (b.querySelector('.ribbon-menu__label') || {}).textContent || '', checked: b.getAttribute('aria-checked'), role: b.getAttribute('role') }; }); }
  return (async function () {
    await sleep(1500);
    await openViewDisplay();
    box.rowsBefore = menuRows();
    var tp = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示/隐藏任务窗格'; });
    if (tp) tp.closest('button').click();
    await sleep(500);
    await openViewDisplay();
    box.rowsAfterOff = menuRows();
    var tp2 = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示/隐藏任务窗格'; });
    if (tp2) tp2.closest('button').click();
    await sleep(500);
    box.headsup = Array.from(document.querySelectorAll('.sw-headsup button')).map(function (b) { return { title: b.getAttribute('title'), disabled: !!b.disabled }; });
    var vs = Array.from(document.querySelectorAll('.sw-headsup button')).find(function (b) { return b.getAttribute('title') === '视图设置'; });
    box.viewSettingsFound = !!vs;
    if (vs) vs.click();
    await sleep(300);
    box.viewSettingsMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: b.disabled || b.getAttribute('aria-disabled') === 'true', icon: !!b.querySelector('.context-menu__icon') }; });
    return 'r23-a-probe';
  })();
})();
