(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var help = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (b) { return b.textContent.trim() === '帮助'; });
    box.helpMenu = !!help;
    if (help) help.click();
    await sleep(350);
    box.menu = Array.from(document.querySelectorAll('.ribbon-menu__label')).map(function (e) { return e.textContent.trim(); });
    var item = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (e) { return e.textContent.trim() === '帮助中心'; });
    box.clickedHelp = !!item;
    if (item) item.closest('button').click();
    await sleep(500);
    var dialog = document.querySelector('.sw-help-center');
    box.dialog = !!dialog;
    box.title = dialog && dialog.querySelector('.sw-help-center__title') ? dialog.querySelector('.sw-help-center__title').textContent.trim() : null;
    box.search = !!dialog && !!dialog.querySelector('.sw-help-center__search-input');
    box.categories = dialog ? Array.from(dialog.querySelectorAll('.sw-help-center__category')).map(function (b) { return b.textContent.trim(); }) : [];
    box.resultCount = dialog ? dialog.querySelectorAll('.sw-help-center__item').length : 0;
    var input = dialog && dialog.querySelector('.sw-help-center__search-input');
    if (input) {
      var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      setter.call(input, '拉伸');
      input.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(400);
    }
    box.filtered = dialog ? Array.from(dialog.querySelectorAll('.sw-help-center__row-label')).map(function (e) { return e.textContent.trim(); }) : [];
    return 'r21-a-probe';
  })();
})();
