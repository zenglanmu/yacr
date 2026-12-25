(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (row) row.click();
    await sleep(700);
    var root = document.querySelector('.sw-breadcrumbs__quick-configurations');
    box.present = !!root;
    var button = root ? (root.querySelector('button') || root) : null;
    box.title = button ? (button.getAttribute('title') || button.getAttribute('aria-label') || '') : null;
    box.disabled = button ? !!button.disabled : null;
    if (button && !button.disabled) { button.click(); await sleep(300); }
    box.items = Array.from(document.querySelectorAll('.context-menu__label')).map(function (e) { return e.textContent.trim(); });
    return 'r54-a-probe';
  })();
})();
