(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.ribbon-tab.is-active') || document.querySelector('.ribbon-tab');
    box.tabBefore = tab ? tab.textContent.trim() : null;
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 170 }));
    await sleep(350);
    box.menuItems = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return b.textContent.trim(); });
    var toggle = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.indexOf('大按钮') >= 0; });
    if (toggle) toggle.click();
    await sleep(500);
    var root = document.querySelector('.domain-ribbon');
    box.compactClass = root ? root.className : null;
    var label = document.querySelector('.ribbon-panel__group.is-large .ribbon-button__label');
    box.largeLabelDisplay = label ? getComputedStyle(label).display : null;
    box.menuOpenAfter = !!document.querySelector('.context-menu');
    return 'cm-probe';
  })();
})();
