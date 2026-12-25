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
  function label() { return Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '视图工具栏'; }); }
  return (async function () {
    await sleep(1500);
    await openDisplay();
    var l1 = label(); box.before = !!l1; if (l1) l1.closest('button').click();
    await sleep(1500);
    var el = document.querySelector('.sw-headsup');
    box.afterCount = document.querySelectorAll('.sw-headsup').length;
    box.afterHtml = el ? el.outerHTML.slice(0, 160) : null;
    box.afterVisible = el ? el.getBoundingClientRect().width : null;
    await openDisplay();
    var r = Array.from(document.querySelectorAll('.ribbon-menu__row')).find(function (x) { return (x.querySelector('.ribbon-menu__label') || {}).textContent === '视图工具栏'; });
    box.rowChecked = r ? r.getAttribute('aria-checked') : null;
    var l2 = label(); if (l2) l2.closest('button').click();
    await sleep(800);
    box.restored = document.querySelectorAll('.sw-headsup').length;
    return 'r29-c-probe';
  })();
})();
