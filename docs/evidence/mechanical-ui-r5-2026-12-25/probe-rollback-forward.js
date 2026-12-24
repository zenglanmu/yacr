(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function rowsText() { return Array.from(document.querySelectorAll('.sw-tree__row')).map(function (r) { return r.innerText.replace(/\s+/g, ' ').trim(); }); }
  return (async function () {
    await sleep(1500);
    var bar = document.querySelector('.sw-tree__rollback');
    box.barPresent = !!bar;
    box.barBefore = bar ? { now: bar.getAttribute('aria-valuenow'), max: bar.getAttribute('aria-valuemax') } : null;
    box.rowsBefore = rowsText();
    if (bar) {
      bar.focus();
      bar.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }));
      await sleep(1400);
    }
    var bar2 = document.querySelector('.sw-tree__rollback');
    box.barAfter = bar2 ? { now: bar2.getAttribute('aria-valuenow'), max: bar2.getAttribute('aria-valuemax') } : null;
    box.rowsAfter = rowsText();
    box.statusError = (document.querySelector('.statusbar__error') || {}).textContent || null;
    return 'rollback2-done';
  })();
})();
