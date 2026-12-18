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
  function galleryRowCenter(name) {
    var rows = document.querySelectorAll('.ribbon-gallery__row');
    for (var i = 0; i < rows.length; i += 1) {
      if (rows[i].getAttribute('aria-label') !== name) continue;
      var r = rows[i].getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) return null;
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
      // The main run opens the gallery with OSA current (after the layer-state
      // restore), which puts OSA first in the current-first gallery order. Match
      // that state before measuring the "0" row's real screen position.
      await window.__TAURI_INTERNALS__.invoke('cad_set_active_layer', { name: 'OSA' });
      await sleep(350);
      var trigger = document.querySelector('.ribbon-gallery__trigger');
      var galleryCenter = center('.ribbon-gallery__trigger');
      var galleryRowZero = null;
      var galleryRowOsa = null;
      if (trigger) {
        trigger.click();
        await waitFor(function () { return document.querySelectorAll('.ribbon-gallery__row').length >= 2; }, 3000);
        await sleep(250);
        galleryRowZero = galleryRowCenter('0');
        galleryRowOsa = galleryRowCenter('OSA');
        trigger.click();
        await sleep(200);
      }
      // Measure the Layer States Manager's Restore button with one saved state
      // in the list (the real dialog disables Restore while nothing is selected).
      var statesRow = null;
      var statesRestore = null;
      setCommand('LAYERSTATE SAVE GEOMA');
      await sleep(500);
      var stTrigger = document.querySelector('.layers__states-trigger');
      if (stTrigger) {
        stTrigger.click();
        await waitFor(function () { return document.querySelector('.layer-states'); }, 3000);
        await sleep(400);
        statesRow = center('.layer-states__row');
        var footerButtons = document.querySelectorAll('.layer-states__footer .ui-button');
        for (var bi = 0; bi < footerButtons.length; bi += 1) {
          var bt = (footerButtons[bi].textContent || '').trim();
          if (bt === '恢复' || bt === 'Restore') {
            var br = footerButtons[bi].getBoundingClientRect();
            statesRestore = { x: Math.round(br.left + br.width / 2), y: Math.round(br.top + br.height / 2) };
          }
        }
        var stClose = document.querySelector('.layer-states__head .ui-icon-button');
        if (stClose) stClose.click();
        await sleep(250);
      }
      // Measure the View tab + Visual Styles gallery on the same real layout.
      var tabButtons = document.querySelectorAll('.ribbon-tab');
      var viewTab = null;
      for (var ti = 0; ti < tabButtons.length; ti += 1) {
        var tabText = (tabButtons[ti].textContent || '').trim();
        if (tabText === '视图' || tabText === 'View') { viewTab = tabButtons[ti]; break; }
      }
      var viewTabCenter = null;
      var vstyleCenter = null;
      var vstyleWireframe = null;
      var vstyleShaded = null;
      if (viewTab) {
        var tabRect = viewTab.getBoundingClientRect();
        viewTabCenter = { x: Math.round(tabRect.left + tabRect.width / 2), y: Math.round(tabRect.top + tabRect.height / 2) };
        viewTab.click();
        await sleep(500);
        var vsTrigger = document.querySelector('.ribbon-vstyle__trigger');
        vstyleCenter = center('.ribbon-vstyle__trigger');
        if (vsTrigger) {
          vsTrigger.click();
          await waitFor(function () { return document.querySelectorAll('.ribbon-vstyle__card').length >= 2; }, 3000);
          await sleep(250);
          vstyleWireframe = center('.ribbon-vstyle__card[data-visual-style="wireframe"]');
          vstyleShaded = center('.ribbon-vstyle__card[data-visual-style="shaded"]');
          vsTrigger.click();
          await sleep(200);
        }
      }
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
        statesRow: statesRow,
        statesRestore: statesRestore,
        gallery: galleryCenter,
        galleryRowZero: galleryRowZero,
        galleryRowOsa: galleryRowOsa,
        viewTab: viewTabCenter,
        vstyle: vstyleCenter,
        vstyleWireframe: vstyleWireframe,
        vstyleShaded: vstyleShaded,
      };
    } catch (error) {
      box.geometryError = String(error && error.stack || error);
    }
  }, 800);
  return 'os-geometry-started';
})();
