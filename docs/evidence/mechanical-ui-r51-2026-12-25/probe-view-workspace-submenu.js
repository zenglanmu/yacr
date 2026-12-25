(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (b) b.click();
    await sleep(300);
    box.rootLabels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    var ws = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '工作区'; });
    box.foundWorkspace = !!ws;
    if (ws) ws.closest('button').click();
    await sleep(350);
    box.labels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    box.simplified = box.labels.indexOf('简化界面') >= 0;
    box.toolbar = box.labels.indexOf('快速访问工具栏') >= 0 || box.labels.indexOf('快速访问工具') >= 0;
    return 'r51-a-probe';
  })();
})();
