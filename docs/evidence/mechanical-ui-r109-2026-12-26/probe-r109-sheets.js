(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var status0 = await internals.invoke('cad_status');
    box.beforeLayouts = (status0.layouts || []).map(function (l) { return l.name; });
    var tab = document.querySelector('[data-manager-id="drawing"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = document.querySelector('.sw-tray__more-item[data-manager-id="drawing"]');
      if (!tab) {
        tab = Array.from(document.querySelectorAll('.sw-tray__more-item'))
          .filter(function (item) { return item.textContent.indexOf('图纸') >= 0; })[0];
      }
    }
    box.managerTab = !!tab;
    if (tab) { tab.click(); await sleep(700); }
    var select = document.querySelector('.drawing-sheets__format');
    box.formatSelect = !!select;
    if (select) {
      box.options = Array.from(select.options).map(function (o) { return o.value; });
      box.defaultFormat = select.value;
      var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
      setter.call(select, 'A3');
      select.dispatchEvent(new Event('change', { bubbles: true }));
      await sleep(300);
    }
    var button = document.querySelector('.drawing-sheets__new');
    box.newButton = !!button;
    if (button) { button.click(); await sleep(1100); }
    var status1 = await internals.invoke('cad_status');
    box.afterUiLayouts = (status1.layouts || []).map(function (l) { return l.name; });
    box.afterUiError = status1.error ? String(status1.error).slice(0, 160) : null;
    try {
      await internals.invoke('cad_command', { command: 'NEWSHEET A2' });
    } catch (e) { box.typedError = String(e).slice(0, 160); }
    await sleep(1000);
    var status2 = await internals.invoke('cad_status');
    box.afterTypedLayouts = (status2.layouts || []).map(function (l) { return l.name; });
    box.typedStatusError = status2.error ? String(status2.error).slice(0, 160) : null;
    return 'sheets-probe';
  })();
})();
