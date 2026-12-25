(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (row) row.click();
    await sleep(500);
    var surface = document.querySelector('.native-input');
    box.surface = !!surface;
    if (surface) surface.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 700, clientY: 500 }));
    await sleep(500);
    box.menu = !!document.querySelector('.context-menu');
    box.leading = !!document.querySelector('.context-menu__leading');
    box.leadingTools = Array.from(document.querySelectorAll('.context-menu__leading .sw-breadcrumbs__tool')).map(function (b) { return b.getAttribute('title') || b.getAttribute('aria-label') || ''; });
    box.menuItems = Array.from(document.querySelectorAll('.context-menu__item')).slice(0, 4).map(function (b) { return b.textContent.trim(); });
    return 'r83-c-probe';
  })();
})();
