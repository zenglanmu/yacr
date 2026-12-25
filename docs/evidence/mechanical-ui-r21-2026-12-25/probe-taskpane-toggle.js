(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function menuLabel(label) { return Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === label; }); }
  function clickLabel(label) { var e = menuLabel(label); if (e) { var b = e.closest('button'); if (b) b.click(); } return !!e; }
  return (async function () {
    await sleep(1500);
    var view = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (view) view.click();
    await sleep(300);
    box.rootLabels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (x) { return x.textContent.trim(); });
    box.clickedDisplaySubmenu = clickLabel('显示');
    await sleep(400);
    box.submenuLabels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (x) { return x.textContent.trim(); });
    box.clickedTaskPane = clickLabel('显示/隐藏任务窗格');
    await sleep(500);
    var pane = document.querySelector('.sw-taskpane');
    box.paneAfterOff = pane ? { cls: pane.className, w: Math.round(pane.getBoundingClientRect().width) } : null;
    if (view) view.click(); await sleep(300);
    clickLabel('显示'); await sleep(350);
    clickLabel('显示/隐藏任务窗格'); await sleep(500);
    pane = document.querySelector('.sw-taskpane');
    box.paneAfterOn = pane ? { cls: pane.className, w: Math.round(pane.getBoundingClientRect().width) } : null;
    return 'r21-d-probe';
  })();
})();
