(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  return (async function () {
    await sleep(1500);
    var tab = document.querySelector('.ribbon-tab');
    if (tab) tab.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 200, clientY: 180 }));
    await sleep(300);
    var cust = Array.from(document.querySelectorAll('.context-menu__item')).find(function (b) { return b.textContent.trim().indexOf('自定义 CommandManager') >= 0; });
    if (cust) cust.click();
    await sleep(450);
    box.tabs = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).map(function (b) { return { text: b.textContent.trim(), selected: b.getAttribute('aria-selected') }; });
    var tool = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; });
    if (tool) tool.click();
    await sleep(350);
    box.checks = Array.from(document.querySelectorAll('.cm-customize__check')).map(function (l) { var i = l.querySelector('input'); return { text: l.textContent.trim(), checked: i ? !!i.checked : null, disabled: i ? !!i.disabled : null }; });
    box.contextSection = document.body.innerText.indexOf('在选择时显示上下文工具栏') >= 0;
    box.qatSection = document.body.innerText.indexOf('快速访问工具栏') >= 0;
    return 'r53-a-probe';
  })();
})();
