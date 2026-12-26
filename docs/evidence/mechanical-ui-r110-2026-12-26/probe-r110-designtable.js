(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  function setSelect(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('change', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 120)); }
      await sleep(600);
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    box.errors = errors;
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = document.querySelector('.sw-tray__more-item[data-manager-id="mechanical.configurations"]');
      if (!tab) {
        tab = Array.from(document.querySelectorAll('.sw-tray__more-item'))
          .filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
      }
    }
    box.managerTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    function rows() {
      return Array.from(document.querySelectorAll('.design-table__matrix tbody tr')).map(function (tr) {
        return Array.from(tr.querySelectorAll('.design-table__param-name, .design-table__cell')).map(function (cell) {
          return (cell.getAttribute('data-status') ? cell.getAttribute('data-status') + ':' : '') + cell.textContent.trim();
        });
      });
    }
    box.tableBefore = rows();
    var selects = Array.from(document.querySelectorAll('.design-table__form select'));
    box.selectCount = selects.length;
    if (selects.length >= 2) {
      setSelect(selects[0], 'small');
      setSelect(selects[1], 'r');
      await sleep(300);
    }
    var expr = document.querySelector('.design-table__form input');
    box.exprInput = !!expr;
    if (expr) { setInput(expr, '8'); await sleep(200); }
    var setBtn = Array.from(document.querySelectorAll('.design-table__form button'))
      .filter(function (b) { return b.textContent.trim() === '设置覆盖'; })[0];
    box.setButton = !!setBtn;
    if (setBtn) setBtn.click();
    await sleep(1100);
    box.tableAfterSet = rows();
    var list = await internals.invoke('cad_param_list');
    box.listAfterSet = (list.rows || []).map(function (row) {
      return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
    });
    var unsetBtn = Array.from(document.querySelectorAll('.design-table__form button'))
      .filter(function (b) { return b.textContent.trim() === '清除覆盖'; })[0];
    box.unsetButton = !!unsetBtn;
    if (unsetBtn) unsetBtn.click();
    await sleep(1100);
    var list2 = await internals.invoke('cad_param_list');
    box.listAfterUnset = (list2.rows || []).map(function (row) {
      return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
    });
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    return 'designtable-probe';
  })();
})();
