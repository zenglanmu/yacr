(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function esc() { document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true })); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.sw-tray__tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 100, clientY: 250 }));
    await sleep(300);
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(450);
    var cfg = document.querySelector('.sw-manager-tabs__row[data-manager-id="mechanical.configurations"] input');
    if (cfg) cfg.click();
    await sleep(300);
    esc(); await sleep(300);
    var entry = document.querySelector('.sw-taskpane__entries .sw-taskpane__button');
    if (entry) entry.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 1570, clientY: 330 }));
    await sleep(300);
    var cust2 = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust2) cust2.click();
    await sleep(450);
    var diag = document.querySelector('.sw-taskpane-customize__row[data-entry-id="diagnostics"] input');
    if (diag) diag.click();
    await sleep(300);
    esc(); await sleep(300);
    box.managerStored = localStorage.getItem('yacr.mechanical.managerPaneTabs');
    box.taskStored = localStorage.getItem('yacr.mechanical.taskPaneTabs');
    box.managerTabs = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || ''; });
    box.taskEntries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    return 'r28-p1';
  })();
})();
