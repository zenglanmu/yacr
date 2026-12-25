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
    var tool = Array.from(document.querySelectorAll('.cm-customize__tabs [role="tab"]')).find(function (b) { return b.textContent.trim() === '工具栏'; });
    if (tool) tool.click();
    await sleep(350);
    var reset = Array.from(document.querySelectorAll('.cm-customize button')).find(function (b) { return b.textContent.trim() === '恢复默认值'; });
    box.resetInitial = reset ? { found: true, disabled: !!reset.disabled } : { found: false };
    var checks = Array.from(document.querySelectorAll('.cm-customize__check')).map(function (l) { var i = l.querySelector('input'); return { text: l.textContent.trim(), checked: i ? !!i.checked : null }; });
    box.checksInitial = checks;
    var ctx = Array.from(document.querySelectorAll('.cm-customize__check')).find(function (l) { return l.textContent.trim() === '在选择时显示上下文工具栏'; });
    var input = ctx ? ctx.querySelector('input') : null;
    if (input) input.click();
    await sleep(300);
    var reset2 = Array.from(document.querySelectorAll('.cm-customize button')).find(function (b) { return b.textContent.trim() === '恢复默认值'; });
    box.resetAfterUncheck = reset2 ? !!reset2.disabled : null;
    if (reset2 && !reset2.disabled) reset2.click();
    await sleep(350);
    box.checksAfterReset = Array.from(document.querySelectorAll('.cm-customize__check')).map(function (l) { var i = l.querySelector('input'); return { text: l.textContent.trim(), checked: i ? !!i.checked : null }; });
    return 'r55-a-probe';
  })();
})();
