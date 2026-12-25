(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var btn = document.querySelector('.sw-headsup__button');
    if (btn) btn.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 800, clientY: 230 }));
    await sleep(300);
    box.menu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义…'; });
    if (cust) cust.click();
    await sleep(500);
    box.dialog = !!document.querySelector('.sw-headsup-customize');
    box.title = (document.querySelector('.sw-headsup-customize h2') || {}).textContent || null;
    box.rows = Array.from(document.querySelectorAll('.sw-headsup-customize__row')).map(function (r) { var i = r.querySelector('input'); return { id: r.getAttribute('data-headsup-id'), checked: i ? i.checked : null, disabled: i ? i.disabled : null }; });
    var zoomout = document.querySelector('.sw-headsup-customize__row[data-headsup-id="mechanical.headsup.zoomout"] input');
    if (zoomout) zoomout.click();
    await sleep(400);
    box.zoomoutAfter = zoomout ? zoomout.checked : null;
    box.count = document.querySelectorAll('.sw-headsup__button').length;
    box.stored = localStorage.getItem('yacr.mechanical.headsupHidden');
    return 'r34-a-probe';
  })();
})();
