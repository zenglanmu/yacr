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
  function row() { return Array.from(document.querySelectorAll('.ribbon-menu__row')).find(function (x) { return (x.querySelector('.ribbon-menu__label') || {}).textContent === '简化界面'; }); }
  return (async function () {
    await sleep(1500);
    await openDisplay();
    var r = row();
    box.beforeRow = r ? r.getAttribute('aria-checked') : null;
    box.headsupBefore = document.querySelectorAll('.sw-headsup__button').length;
    var label = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '简化界面'; });
    if (label) label.closest('button').click();
    await sleep(500);
    box.headsupAfterOn = document.querySelectorAll('.sw-headsup__button').length;
    box.chip = (document.querySelector('.statusbar__mech-simplified') || {}).textContent || null;
    box.stored = localStorage.getItem('yacr.mechanical.simplifiedInterface');
    await openDisplay();
    var r2 = row();
    box.afterRowOn = r2 ? r2.getAttribute('aria-checked') : null;
    var label2 = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '简化界面'; });
    if (label2) label2.closest('button').click();
    await sleep(450);
    box.headsupAfterOff = document.querySelectorAll('.sw-headsup__button').length;
    return 'r39-a-probe';
  })();
})();
