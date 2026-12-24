(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function rect(el) { if (!el) return null; var r = el.getBoundingClientRect(); return { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }; }
  function managerTab(title) { return Array.from(document.querySelectorAll('.sw-tray__tab')).find(function (b) { return b.getAttribute('title') === title; }); }
  return (async function () {
    await sleep(1500);
    var pane = document.querySelector('.sw-taskpane');
    box.taskpanePresent = !!pane;
    box.taskpaneButtons = pane ? Array.from(pane.querySelectorAll('button')).map(function (b) { return b.getAttribute('title'); }) : [];
    box.taskpaneRect = rect(pane);
    box.viewcubeRect = rect(document.querySelector('.viewcube'));
    box.headsupRect = rect(document.querySelector('.sw-headsup'));
    var taskProps = pane ? Array.from(pane.querySelectorAll('button')).find(function (b) { return b.getAttribute('title') === '属性'; }) : null;
    if (taskProps) { taskProps.click(); await sleep(500); }
    box.managerAfterTaskProps = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var fm = managerTab('FeatureManager');
    if (fm) { fm.click(); await sleep(500); }
    box.managerAfterFeature = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.textContent.indexOf('拉伸') >= 0; });
    box.featureRowFound = !!row;
    if (row) row.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
    await sleep(800);
    box.pmOpen = !!document.querySelector('.mechanical-property');
    box.activeManager = (document.querySelector('.sw-tray__tab.is-active') || {}).title || null;
    var corner = document.querySelector('.sw-confirmation-corner');
    box.cornerPresent = !!corner;
    box.cornerRect = rect(corner);
    box.cornerButtons = corner ? Array.from(corner.querySelectorAll('button')).map(function (b) { return b.getAttribute('title'); }) : [];
    box.breadcrumbWhileEdit = !!document.querySelector('.sw-breadcrumbs');
    return 'round5-probe-done';
  })();
})();
