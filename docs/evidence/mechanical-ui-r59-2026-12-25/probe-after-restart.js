(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function item(prefix) { return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf(prefix) >= 0; }); }
  return (async function () {
    await sleep(1500);
    var band = document.querySelector('.domain-ribbon');
    box.stored = localStorage.getItem('yacr.mechanical.ribbonFloat');
    box.className = band ? band.className : null;
    box.style = band ? { left: band.style.left, top: band.style.top } : null;
    box.handle = !!document.querySelector('.ribbon-float-handle');
    openMenu(); await sleep(250); box.dockItemEnabled = (function () { var d = item('停靠 CommandManager'); return d ? !(d.disabled || d.getAttribute('aria-disabled') === 'true') : null; })();
    var menu = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim() === '自定义 CommandManager...'; });
    if (menu) menu.click(); await sleep(400);
    var t = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; }); if (t) t.click(); await sleep(300);
    var l = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (el) { return el.textContent.trim().indexOf('锁定 CommandManager') >= 0; });
    var i = l ? l.querySelector('input') : null;
    box.lockChecked = i ? !!i.checked : null;
    return 'r59-p2';
  })();
})();
