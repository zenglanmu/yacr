(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function setInput(el, value) {
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(el, value);
    el.dispatchEvent(new Event('input', { bubbles: true }));
  }
  return (async function () {
    await sleep(1400);
    var internals = window.__TAURI_INTERNALS__;
    var errors = [];
    try { await internals.invoke('cad_command', { command: 'MAKEDRAWING' }); }
    catch (e) { errors.push(String(e).slice(0, 140)); }
    await sleep(900);
    var more = document.querySelector('.sw-tray__more-toggle');
    if (more) { more.click(); await sleep(450); }
    var strip = Array.from(document.querySelectorAll('.sw-tray__more-item')).filter(function (item) { return item.textContent.trim() === '图纸'; })[0];
    box.detailTab = !!strip;
    if (strip) { strip.click(); await sleep(1000); }
    var fieldset = document.querySelector('.drawing-detail__rect');
    box.block = !!fieldset;
    var inputs = fieldset ? Array.from(fieldset.querySelectorAll('input')) : [];
    box.inputCount = inputs.length;
    box.labels = fieldset ? Array.from(fieldset.querySelectorAll('.drawing-fields__coord')).map(function (c) { return c.textContent.trim(); }) : [];
    var button = fieldset ? Array.from(fieldset.querySelectorAll('button')).filter(function (b) { return b.textContent.indexOf('矩形局部视图') >= 0; })[0] : null;
    box.button = button ? button.textContent.trim() : null;
    if (inputs.length === 4) {
      ['30', '30', '90', '80'].forEach(function (v, i) { setInput(inputs[i], v); });
      await sleep(250);
      button.click();
      await sleep(1100);
    }
    var alert = document.querySelector('.drawing-detail [role="alert"]');
    box.alert = alert ? alert.textContent.trim().slice(0, 180) : null;
    var status = await internals.invoke('cad_status');
    box.statusError = status.error ? String(status.error).slice(0, 180) : null;
    box.errors = errors;
    return 'detailrect-panel-probe';
  })();
})();
