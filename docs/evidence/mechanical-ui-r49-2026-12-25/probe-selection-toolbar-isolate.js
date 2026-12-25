(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (row) row.click();
    await sleep(600);
    box.tools = Array.from(document.querySelectorAll('.sw-breadcrumbs__tool')).map(function (b) { return { title: b.getAttribute('title') || b.getAttribute('aria-label') || '', disabled: !!b.disabled, ariaDisabled: b.getAttribute('aria-disabled') }; });
    return 'r49-a-probe';
  })();
})();
