(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    if (row) row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 420 }));
    await sleep(350);
    var del = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '删除特征'; });
    box.deleteMenuFound = !!del;
    if (del) del.click();
    await sleep(450);
    var dialog = document.querySelector('.sw-feature-delete');
    box.dialog = !!dialog;
    box.title = dialog && dialog.querySelector('.sw-feature-delete__title') ? dialog.querySelector('.sw-feature-delete__title').textContent.trim() : null;
    box.message = dialog && dialog.querySelector('.sw-feature-delete__message') ? dialog.querySelector('.sw-feature-delete__message').textContent.trim() : null;
    box.buttons = dialog ? Array.from(dialog.querySelectorAll('.sw-feature-delete__actions button')).map(function (b) { return { text: b.textContent.trim(), cls: b.className, disabled: !!b.disabled }; }) : [];
    box.menuOpen = !!document.querySelector('.context-menu');
    return 'r20-a-probe';
  })();
})();
