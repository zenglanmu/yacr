(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var view = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (b) { return b.textContent.trim() === '视图'; });
    if (view) view.click();
    await sleep(300);
    var std = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '标准视图'; });
    if (std) std.closest('button').click();
    await sleep(350);
    var orient = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '视图定向…'; });
    if (orient) orient.closest('button').click();
    await sleep(500);
    box.tiles = Array.from(document.querySelectorAll('.sw-view-orientation__view')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled, icon: !!b.querySelector('.icon') }; });
    var top = Array.from(document.querySelectorAll('.sw-view-orientation__view')).find(function (b) { return b.textContent.trim() === '顶'; });
    if (top) top.click();
    await sleep(350);
    return 'r44-b-probe';
  })();
})();
