(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var entry = document.querySelector('.sw-taskpane__entries .sw-taskpane__button');
    if (entry) entry.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1570, clientY: 330 }));
    await sleep(300);
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(500);
    var row = document.querySelector('.sw-taskpane-customize__row[data-entry-id="properties"]');
    var btn = row ? row.querySelector('.sw-taskpane-customize__default') : null;
    box.defaultBefore = btn ? btn.getAttribute('aria-pressed') : null;
    if (btn) btn.click();
    await sleep(400);
    box.defaultAfter = btn ? btn.getAttribute('aria-pressed') : null;
    box.stored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    box.optionsDisabled = (function () { var r = document.querySelector('.sw-taskpane-customize__row[data-entry-id="options"] .sw-taskpane-customize__default'); return r ? r.disabled : null; })();
    document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    await sleep(400);
    return 'r31-p1';
  })();
})();
