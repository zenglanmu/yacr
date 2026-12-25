(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var view = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (b) { return b.textContent.trim() === '视图'; });
    if (view) view.click();
    await sleep(300);
    box.rootLabels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    var std = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '标准视图'; });
    if (std) std.closest('button').click();
    await sleep(350);
    box.labels = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    var orient = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '视图定向…'; });
    box.found = !!orient;
    if (orient) orient.closest('button').click();
    await sleep(500);
    box.dialog = !!document.querySelector('.sw-view-orientation');
    box.dialogTitle = (document.querySelector('.sw-view-orientation h2') || {}).textContent || null;
    box.tiles = Array.from(document.querySelectorAll('.sw-view-orientation__tile')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled, icon: !!b.querySelector('.icon') }; });
    var top = Array.from(document.querySelectorAll('.sw-view-orientation__tile')).find(function (b) { return b.textContent.trim() === '顶'; });
    box.clickedTop = !!top;
    if (top) top.click();
    await sleep(500);
    return 'r44-a-probe';
  })();
})();
