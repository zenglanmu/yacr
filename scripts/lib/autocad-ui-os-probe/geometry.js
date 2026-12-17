// Geometry discovery for the OS-level input probe (runs once under the same
// 1600x1000 Xvfb layout as the main run). It uses DOM synthetic commands only to
// open the layer palette and create the same two probe layers so the runner can
// address real X11 controls by their actual rendered centers in the next run.
(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function setCommand(text) {
    var input = document.querySelector('#cad-command');
    if (!input) throw new Error('no #cad-command');
    input.focus();
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, text);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true }));
  }
  function center(selector, root) {
    var el = (root || document).querySelector(selector);
    if (!el) return null;
    var r = el.getBoundingClientRect();
    if (r.width <= 0 || r.height <= 0) return null;
    return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) };
  }
  function waitFor(fn, timeout) {
    var deadline = Date.now() + (timeout || 3000);
    return new Promise(function (resolve) {
      (function poll() {
        var value = fn();
        if (value || Date.now() >= deadline) { resolve(value); return; }
        setTimeout(poll, 80);
      })();
    });
  }
  function rowCenter(name, selector) {
    var rows = document.querySelectorAll('.layers__row');
    for (var i = 0; i < rows.length; i += 1) {
      var label = rows[i].querySelector('.layers__name');
      if (!label || label.textContent !== name) continue;
      var el = selector ? rows[i].querySelector(selector) : rows[i];
      if (!el) return null;
      var r = el.getBoundingClientRect();
      return { x: Math.round(r.left + r.width / 2), y: Math.round(r.top + r.height / 2) };
    }
    return null;
  }
  setTimeout(async function () {
    try {
      await sleep(600);
      setCommand('-LAYER NEW OSA,OSB');
      await sleep(350);
      setCommand('LAYER');
      await waitFor(function () { return document.querySelector('.layers__states-trigger') && rowCenter('OSA', '.layers__cell--status'); }, 3500);
      await sleep(250);
      box.geometry = {
        viewport: { w: window.innerWidth, h: window.innerHeight },
        cmd: center('#cad-command'),
        qat: center('.qat-customize__trigger'),
        info: center('.infocenter__input'),
        states: center('.layers__states-trigger'),
        rowOsaStatus: rowCenter('OSA', '.layers__cell--status'),
        rowZeroStatus: rowCenter('0', '.layers__cell--status'),
        rowOsaColor: rowCenter('OSA', '.color-field__trigger'),
        palette: center('.layers'),
      };
    } catch (error) {
      box.geometryError = String(error && error.stack || error);
    }
  }, 800);
  return 'os-geometry-started';
})();
