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
    await sleep(550);
    box.tabs = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (b) { return b.textContent.trim(); });
    box.active = Array.from(document.querySelectorAll('.ribbon-tab.is-active')).map(function (b) { return b.textContent.trim(); });
    box.buttons = Array.from(document.querySelectorAll('.ribbon-panel__item')).map(function (b) { return (b.getAttribute('title') || b.textContent || '').trim().slice(0, 40); });
    return 'r41-b-probe';
  })();
})();
