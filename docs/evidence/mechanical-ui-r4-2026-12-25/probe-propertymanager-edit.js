(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    box.featureRowFound = !!row;
    if (row) {
      row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
      await sleep(900);
    }
    var pm = document.querySelector('.mechanical-property');
    box.pmOpen = !!pm;
    box.pmTitle = pm && pm.querySelector('.mechanical-property__title') ? pm.querySelector('.mechanical-property__title').textContent : null;
    var inputs = pm ? pm.querySelectorAll('input') : [];
    box.pmOrder = inputs[0] ? inputs[0].value : null;
    box.pmValue = inputs[1] ? inputs[1].value : null;
    box.activeManagerTitle = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    box.breadcrumbWhilePm = !!document.querySelector('.sw-breadcrumbs');
    box.statusText = (document.querySelector('.statusbar__state') || {}).textContent || null;
    var tabs = document.querySelector('.ribbon__tabs');
    var tabButton = document.querySelector('.ribbon-tab');
    var tabIcon = document.querySelector('.ribbon-tab .icon');
    box.tabStripHeight = tabs ? Math.round(tabs.getBoundingClientRect().height) : null;
    box.tabIconDisplay = tabIcon ? getComputedStyle(tabIcon).display : null;
    box.visibleTabText = tabButton ? tabButton.textContent.trim() : null;
    return 'round4-pm-open-done';
  })();
})();
