(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.stored = localStorage.getItem('yacr.mechanical.headsupToolbar');
    box.headsup = document.querySelectorAll('.sw-headsup').length;
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    await sleep(250);
    var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示'; });
    if (row) row.closest('button').click();
    await sleep(350);
    var r = Array.from(document.querySelectorAll('.ribbon-menu__row')).find(function (x) { return (x.querySelector('.ribbon-menu__label') || {}).textContent === '视图工具栏'; });
    box.rowChecked = r ? r.getAttribute('aria-checked') : null;
    return 'r30-p2';
  })();
})();
