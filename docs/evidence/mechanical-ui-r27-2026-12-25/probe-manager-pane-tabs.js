(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.sw-tray__tab');
    box.mgrTabBefore = tab ? (tab.getAttribute('title') || '') : null;
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 100, clientY: 250 }));
    await sleep(300);
    box.menu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(500);
    box.dialog = !!document.querySelector('.sw-manager-tabs');
    box.dialogTitle = (document.querySelector('.sw-manager-tabs h2') || {}).textContent || null;
    box.checks = Array.from(document.querySelectorAll('.sw-manager-tabs__row')).map(function (r) { var i = r.querySelector('input'); return { id: r.getAttribute('data-manager-id'), label: r.querySelector('label').textContent.trim(), checked: i.checked, disabled: i.disabled }; });
    var cfg = document.querySelector('.sw-manager-tabs__row[data-manager-id="mechanical.configurations"] input');
    if (cfg) cfg.click();
    await sleep(500);
    box.tabsAfter = Array.from(document.querySelectorAll('.sw-tray__tab')).map(function (b) { return b.getAttribute('title') || ''; });
    box.cfgAfter = document.querySelector('.sw-manager-tabs__row[data-manager-id="mechanical.configurations"] input') ? document.querySelector('.sw-manager-tabs__row[data-manager-id="mechanical.configurations"] input').checked : null;
    return 'r27-a-probe';
  })();
})();
