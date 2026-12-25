(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    if (row) row.click();
    await sleep(600);
    var btn = Array.from(document.querySelectorAll('.sw-breadcrumbs__quick-mates button')).find(function (b) { return b.getAttribute('title') === '快速配合'; }) || document.querySelector('.sw-breadcrumbs__quick-mates button');
    box.found = !!btn;
    if (btn) btn.click();
    await sleep(400);
    box.menu = !!document.querySelector('.sw-breadcrumbs__quick-mates-menu');
    box.rows = Array.from(document.querySelectorAll('[data-quick-mate]')).map(function (b) { return { id: b.getAttribute('data-quick-mate'), text: b.textContent.trim(), disabled: b.getAttribute('aria-disabled') === 'true', icon: !!b.querySelector('.icon') }; });
    return 'r93-a-probe';
  })();
})();
