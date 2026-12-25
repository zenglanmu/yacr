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
  function clickSimplified() {
    var label = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '简化界面'; });
    if (label) label.closest('button').click();
  }
  function entries() { return Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; }); }
  return (async function () {
    await sleep(1500);
    var prop = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '属性'; });
    if (prop) prop.click();
    await sleep(400);
    box.drawerBefore = !!document.querySelector('.sw-taskpane__drawer');
    box.before = entries();
    await openDisplay();
    clickSimplified();
    await sleep(500);
    box.afterOn = entries();
    box.drawerAfterOn = !!document.querySelector('.sw-taskpane__drawer');
    await openDisplay();
    clickSimplified();
    await sleep(500);
    box.afterOff = entries();
    return 'r40-a-probe';
  })();
})();
