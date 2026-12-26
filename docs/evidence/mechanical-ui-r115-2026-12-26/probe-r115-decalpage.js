(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  return (async function () {
    await sleep(1400);
    var strip = document.querySelector('[data-manager-id="mechanical.display"]');
    if (strip) { strip.click(); await sleep(700); }
    box.stripButton = !!strip;
    var tabs = Array.from(document.querySelectorAll('.sw-display-manager__tabs [role="tab"]'));
    box.tabLabels = tabs.map(function (t) { return t.textContent.trim(); });
    var decals = tabs.filter(function (t) { return t.textContent.trim() === '贴花'; })[0];
    box.decalsTab = !!decals;
    if (decals) { decals.click(); await sleep(500); }
    var selected = document.querySelector('.sw-display-manager__tabs [role="tab"][aria-selected="true"]');
    box.selected = selected ? selected.textContent.trim() : null;
    var empty = document.querySelector('.display-decals__empty');
    box.emptyText = empty ? empty.textContent.trim() : null;
    box.emptyRole = empty ? empty.getAttribute('role') : null;
    box.decalInvoke = !!document.querySelector('.display-decals button');
    return 'decalpage-probe';
  })();
})();
