(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    await sleep(250);
    var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示'; });
    if (row) row.closest('button').click();
    await sleep(300);
    var label = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '简化界面'; });
    if (label) label.closest('button').click();
    await sleep(500);
    box.entries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return { title: b.getAttribute('title') || '', disabled: !!b.disabled, ariaDisabled: b.getAttribute('aria-disabled') }; });
    return 'r48-a-probe';
  })();
})();
