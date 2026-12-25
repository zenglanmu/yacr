(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function cls() { return ((document.querySelector('.domain-ribbon') || {}).className || ''); }
  function style() { var b = document.querySelector('.domain-ribbon'); return b ? { left: b.style.left, top: b.style.top } : null; }
  function fire(payload) { localStorage.setItem('yacr.mechanical.ribbonFloat', JSON.stringify(payload)); window.dispatchEvent(new StorageEvent('storage', { key: 'yacr.mechanical.ribbonFloat', newValue: JSON.stringify(payload) })); }
  return (async function () {
    await sleep(1500);
    openMenu(); await sleep(250); var f = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('浮动 CommandManager') >= 0; }); if (f) f.click(); await sleep(350);
    box.before = { floating: cls().indexOf('domain-ribbon--floating') >= 0, style: style() };
    fire({ version: 1, floating: false, locked: false, position: { x: 100, y: 150 } });
    await sleep(400);
    box.afterDock = { floating: cls().indexOf('domain-ribbon--floating') >= 0, style: style(), handle: !!document.querySelector('.ribbon-float-handle') };
    fire({ version: 1, floating: true, locked: false, position: { x: 100, y: 150 } });
    await sleep(400);
    box.afterFloat = { floating: cls().indexOf('domain-ribbon--floating') >= 0, style: style(), handle: !!document.querySelector('.ribbon-float-handle') };
    return 'r62-a-probe';
  })();
})();
