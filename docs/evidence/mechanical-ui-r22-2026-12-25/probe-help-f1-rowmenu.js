(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'F1', bubbles: true, cancelable: true }));
    await sleep(600);
    var dialog = document.querySelector('.sw-help-center');
    box.f1Dialog = !!dialog;
    box.categories = dialog ? Array.from(dialog.querySelectorAll('.sw-help-center__category')).map(function (b) { return b.textContent.trim(); }) : [];
    box.results = dialog ? dialog.querySelectorAll('.sw-help-center__item').length : 0;
    if (dialog) {
      var close = dialog.querySelector('.sw-help-center__close');
      if (close) close.click();
      await sleep(400);
    }
    box.dialogClosed = !document.querySelector('.sw-help-center');
    var help = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (b) { return b.textContent.trim() === '帮助'; });
    if (help) help.click();
    await sleep(300);
    box.helpMenu = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    var search = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '搜索命令'; });
    box.clickedSearch = !!search;
    if (search) search.closest('button').click();
    await sleep(400);
    box.activeElement = document.activeElement ? document.activeElement.id : null;
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (row) row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 500 }));
    await sleep(900);
    box.rowMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), icon: !!b.querySelector('.context-menu__icon') }; });
    return 'r22-a-probe';
  })();
})();
