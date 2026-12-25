(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function clickViewToggle() {
    var b = Array.from(document.querySelectorAll('.ribbon-menubar__item')).find(function (x) { return x.textContent.trim() === '视图'; });
    if (!b) return Promise.resolve(false);
    b.click();
    return sleep(300).then(function () {
      var row = Array.from(document.querySelectorAll('.ribbon-menu__label')).find(function (x) { return x.textContent.trim() === '显示/隐藏任务窗格'; });
      var btn = row ? row.closest('button') : null;
      if (btn) btn.click();
      return sleep(450);
    });
  }
  return (async function () {
    await sleep(1500);
    var pane = document.querySelector('.sw-taskpane');
    box.taskPaneBefore = pane ? pane.className : null;
    await clickViewToggle();
    pane = document.querySelector('.sw-taskpane');
    box.taskPaneAfterOff = pane ? pane.className : null;
    await clickViewToggle();
    pane = document.querySelector('.sw-taskpane');
    box.taskPaneAfterOn = pane ? pane.className : null;
    var row = Array.from(document.querySelectorAll('.sw-tree__row')).find(function (r) { return r.getAttribute('data-row-key') === 'body:100'; });
    box.bodyRowFound = !!row;
    if (row) row.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 120, clientY: 500 }));
    await sleep(900);
    box.rowMenu = Array.from(document.querySelectorAll('.context-menu__item')).map(function (b) { return { text: b.textContent.trim(), ariaDisabled: b.getAttribute('aria-disabled'), icon: !!b.querySelector('.context-menu__icon') }; });
    box.selected = Array.from(document.querySelectorAll('.sw-tree__row.is-selected')).map(function (r) { return r.getAttribute('data-row-key'); });
    return 'r21-b-probe';
  })();
})();
