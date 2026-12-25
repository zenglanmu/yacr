(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function fire(payload) { localStorage.setItem('yacr.mechanical.contextToolbar', JSON.stringify(payload)); window.dispatchEvent(new StorageEvent('storage', { key: 'yacr.mechanical.contextToolbar', newValue: JSON.stringify(payload) })); }
  function selectBody() { var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; }); if (row) row.click(); }
  return (async function () {
    await sleep(1500);
    selectBody(); await sleep(500);
    box.initial = { toolbar: !!document.querySelector('.sw-breadcrumbs__toolbar'), quick: !!document.querySelector('.sw-breadcrumbs__quick-configurations') };
    fire({ version: 1, showOnSelection: false, showQuickConfigurations: true });
    await sleep(450);
    box.off = { toolbar: !!document.querySelector('.sw-breadcrumbs__toolbar'), quick: !!document.querySelector('.sw-breadcrumbs__quick-configurations') };
    fire({ version: 1, showOnSelection: true, showQuickConfigurations: false });
    await sleep(450);
    box.quickOff = { toolbar: !!document.querySelector('.sw-breadcrumbs__toolbar'), quick: !!document.querySelector('.sw-breadcrumbs__quick-configurations') };
    return 'r67-a-probe';
  })();
})();
