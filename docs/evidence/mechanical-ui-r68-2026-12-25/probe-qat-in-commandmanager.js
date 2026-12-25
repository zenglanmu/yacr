(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function openMenu() { var tab = document.querySelector('.ribbon-tab'); if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 })); }
  function item(prefix) { return Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf(prefix) >= 0; }); }
  return (async function () {
    await sleep(1500);
    box.initialTitle = document.querySelectorAll('.titlebar .qat').length;
    box.initialBand = document.querySelectorAll('.domain-ribbon .qat').length;
    openMenu(); await sleep(250); var c = item('自定义 CommandManager'); if (c) c.click(); await sleep(400);
    var t = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; }); if (t) t.click(); await sleep(300);
    box.radios = Array.from(document.querySelectorAll('.cm-customize input[type="radio"]')).map(function (i) { var l = i.closest('label'); return { label: l ? l.textContent.trim() : '', checked: !!i.checked }; });
    var radio = Array.from(document.querySelectorAll('.cm-customize input[type="radio"]')).find(function (i) { var l = i.closest('label'); return l && l.textContent.trim().indexOf('CommandManager 中显示') >= 0; });
    box.foundRadio = !!radio;
    if (radio) radio.click();
    await sleep(300);
    var close = document.querySelector('.cm-customize__head button'); if (close) close.click(); await sleep(400);
    box.afterTitle = document.querySelectorAll('.titlebar .qat').length;
    box.afterBand = document.querySelectorAll('.domain-ribbon .qat').length;
    box.bandQatRow = !!document.querySelector('.ribbon__qat-row');
    return 'r68-a-probe';
  })();
})();
