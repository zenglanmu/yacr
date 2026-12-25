(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var entriesBefore = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    box.entriesBefore = entriesBefore;
    var btn = document.querySelector('.sw-taskpane__entries .sw-taskpane__button');
    if (btn) btn.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1570, clientY: 330 }));
    await sleep(300);
    box.menu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(500);
    box.dialog = !!document.querySelector('.sw-taskpane-customize');
    box.dialogTitle = (document.querySelector('.sw-taskpane-customize h2') || {}).textContent || null;
    box.checks = Array.from(document.querySelectorAll('.sw-taskpane-customize__row')).map(function (r) { var i = r.querySelector('input'); return { id: r.getAttribute('data-entry-id'), label: r.querySelector('.sw-taskpane-customize__check span').textContent.trim(), checked: i.checked, disabled: i.disabled }; });
    var diag = document.querySelector('.sw-taskpane-customize__row[data-entry-id="diagnostics"] input');
    if (diag) diag.click();
    await sleep(500);
    box.entriesAfter = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    box.diagAfter = document.querySelector('.sw-taskpane-customize__row[data-entry-id="diagnostics"] input') ? document.querySelector('.sw-taskpane-customize__row[data-entry-id="diagnostics"] input').checked : null;
    return 'r27-b-probe';
  })();
})();
