(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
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
    async function cells() {
      var list = await internals.invoke('cad_param_list');
      return (list.rows || []).map(function (row) {
        return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
      });
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW small');
    await send('-PARAMETERS CONFIGSET small r 12');
    box.errors = errors;
    var tab = document.querySelector('[data-manager-id="mechanical.configurations"]');
    if (!tab) {
      var more = document.querySelector('.sw-tray__more-toggle');
      if (more) { more.click(); await sleep(400); }
      tab = Array.from(document.querySelectorAll('.sw-tray__more-item'))
        .filter(function (item) { return item.textContent.indexOf('配置') >= 0; })[0];
    }
    box.managerTab = !!tab;
    if (tab) { tab.click(); await sleep(900); }
    var selects = Array.from(document.querySelectorAll('.design-table__form select'));
    if (selects.length >= 2) { setSelect(selects[0], 'small'); setSelect(selects[1], 'r'); await sleep(300); }
    box.before = await cells();
    function buttonByText(text) {
      return Array.from(document.querySelectorAll('.design-table__form button'))
        .filter(function (b) { return b.textContent.trim() === text; })[0];
    }
    var suppress = buttonByText('抑制');
    box.suppressButton = !!suppress;
    if (suppress) suppress.click();
    await sleep(1100);
    box.afterSuppress = await cells();
    box.matrixStatusAfterSuppress = Array.from(document.querySelectorAll('.design-table__cell')).map(function (c) { return c.getAttribute('data-status') || 'none'; });
    var unsuppress = buttonByText('取消抑制');
    box.unsuppressButton = !!unsuppress;
    if (unsuppress) unsuppress.click();
    await sleep(1100);
    box.afterUnsuppress = await cells();
    var cellAction = document.querySelector('.design-table__cell-action');
    box.cellAction = cellAction ? cellAction.textContent.trim() : null;
    if (cellAction) cellAction.click();
    await sleep(1100);
    box.afterCellAction = await cells();
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 160) : null;
    return 'designtable-actions-probe';
  })();
})();
