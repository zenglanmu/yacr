(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    box.entries = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).map(function (b) { return b.getAttribute('title') || ''; });
    var res = Array.from(document.querySelectorAll('.sw-taskpane__entries .sw-taskpane__button')).find(function (b) { return b.getAttribute('title') === '资源'; });
    box.found = !!res;
    if (res) res.click();
    await sleep(500);
    box.drawerTitle = (document.querySelector('.sw-taskpane__drawer-title') || {}).textContent || null;
    box.resources = !!document.querySelector('.sw-taskpane__resources');
    box.buttons = Array.from(document.querySelectorAll('.sw-taskpane__resources button, .sw-taskpane__resources [role="button"]')).map(function (b) { return { text: b.textContent.trim(), title: b.getAttribute('title'), icon: !!b.querySelector('.icon') }; });
    box.text = (document.querySelector('.sw-taskpane__resources') || {}).innerText ? document.querySelector('.sw-taskpane__resources').innerText.replace(/\s+/g, ' ').trim().slice(0, 200) : null;
    return 'r50-a-probe';
  })();
})();
