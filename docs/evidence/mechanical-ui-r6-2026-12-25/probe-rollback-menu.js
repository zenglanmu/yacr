(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var bar = document.querySelector('.sw-tree__rollback');
    box.barPresent = !!bar;
    box.barBefore = bar ? bar.getAttribute('aria-valuenow') + '/' + bar.getAttribute('aria-valuemax') : null;
    if (bar) {
      bar.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 80, clientY: 430 }));
      await sleep(400);
    }
    box.menu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), disabled: b.disabled }; });
    return 'rollback-menu-probe';
  })();
})();
