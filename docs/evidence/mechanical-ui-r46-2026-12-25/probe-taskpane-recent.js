(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.entries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    var recent = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '最近文件'; });
    box.found = !!recent;
    if (recent) recent.click();
    await sleep(800);
    box.drawerTitle = (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null;
    box.recentRoot = !!document.querySelector('.sw-taskpane__recent');
    box.recentText = (document.querySelector('.sw-taskpane__recent') || {}).innerText ? document.querySelector('.sw-taskpane__recent').innerText.replace(/\s+/g, ' ').trim().slice(0, 260) : null;
    return 'r46-a-probe';
  })();
})();
