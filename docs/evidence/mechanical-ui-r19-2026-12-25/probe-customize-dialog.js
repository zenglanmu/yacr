(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 170 }));
    await sleep(350);
    box.tabMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim().replace(/^✓/, '').trim(); });
    var item = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.indexOf('自定义 CommandManager') >= 0; });
    box.clickedCustomize = !!item;
    if (item) item.click();
    await sleep(500);
    var dialog = document.querySelector('.cm-customize');
    box.dialog = !!dialog;
    box.dialogTitle = dialog && dialog.querySelector('h2') ? dialog.querySelector('h2').textContent : null;
    box.dialogRows = dialog ? Array.from(dialog.querySelectorAll('.cm-customize__row')).map(function (r) { return r.getAttribute('data-tab-id'); }) : [];
    box.dialogChecks = dialog ? Array.from(dialog.querySelectorAll('.cm-customize__check')).map(function (l) { return l.textContent.trim(); }) : [];
    box.dialogFooter = dialog ? Array.from(dialog.querySelectorAll('.cm-customize__footer button')).map(function (b) { return { text: b.textContent.trim(), disabled: !!b.disabled }; }) : [];
    box.tabsBeforeToggle = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); });
    var first = dialog && dialog.querySelector('.cm-customize__row input[type="checkbox"]');
    if (first) first.click();
    await sleep(400);
    box.tabsAfterToggle = Array.from(document.querySelectorAll('.ribbon-tab')).map(function (t) { return t.textContent.trim(); });
    return 'r19-a-probe';
  })();
})();
