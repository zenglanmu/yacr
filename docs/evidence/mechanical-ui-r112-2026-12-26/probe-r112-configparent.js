(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    async function send(command) {
      try { await internals.invoke('cad_command', { command: command }); }
      catch (e) { errors.push(command + ' => ' + String(e).slice(0, 140)); }
      await sleep(600);
    }
    async function state() {
      var list = await internals.invoke('cad_param_list');
      return {
        configs: (list.configurations || []).map(function (c) { return c.name + '<' + (c.parent === null || c.parent === undefined ? '-' : c.parent); }),
        rows: (list.rows || []).map(function (row) {
          return row.name + '=' + row.value + '[' + (row.configs || []).map(function (c) { return c.name + ':' + c.value + ':' + c.status; }).join(',') + ']';
        }),
      };
    }
    await send('-PARAMETERS NEW r length 20');
    await send('-PARAMETERS CONFIGNEW Base');
    await send('-PARAMETERS CONFIGNEW Child');
    await send('-PARAMETERS CONFIGSET Base r 12');
    box.beforeParent = await state();
    await send('-PARAMETERS CONFIGPARENT Child Base');
    box.afterParent = await state();
    var cycle = [];
    try { await internals.invoke('cad_command', { command: '-PARAMETERS CONFIGPARENT Base Child' }); }
    catch (e) { cycle.push(String(e).slice(0, 140)); }
    await sleep(600);
    box.cycleError = cycle;
    let status = await internals.invoke('cad_status');
    box.cycleStatusError = status.error ? String(status.error).slice(0, 160) : null;
    await send('-PARAMETERS CONFIGPARENT Child NONE');
    box.afterNone = await state();
    box.errors = errors;
    return 'configparent-probe';
  })();
})();
