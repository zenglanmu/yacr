(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var btn = Array.from(document.querySelectorAll('button.ribbon-button'))
      .filter(function (b) { return (b.getAttribute('aria-label') || '') === '焊件'; })[0];
    box.ribbonButton = !!btn;
    if (btn) btn.click();
    await sleep(800);
    var panel = document.querySelector('.weldment-panel');
    box.panel = !!panel;
    if (!panel) return 'weldment-probe';
    box.sections = Array.from(panel.querySelectorAll('fieldset.weldment-panel__section legend')).map(function (l) { return l.textContent.trim(); });
    box.buttons = Array.from(panel.querySelectorAll('button')).map(function (b) { return b.textContent.trim() || (b.getAttribute('aria-label') || ''); }).slice(0, 14);
    box.inputs = Array.from(panel.querySelectorAll('input')).length;
    box.selects = Array.from(panel.querySelectorAll('select')).length;
    var first = panel.querySelector('input');
    box.firstDisabled = first ? first.disabled : null;
    return 'weldment-probe';
  })();
})();
