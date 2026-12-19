// Reproducible in-app pointer/keyboard probe for the AutoCAD-style UI.
//
// Executed by the real Linux native host through `YACR_PROBE_CAD_SCRIPT_FILE`
// (synthetic DOM PointerEvent/MouseEvent/KeyboardEvent through the real WebView,
// NOT an OS device). It clicks real controls, checks their DOM state and reads
// the host's own `cad_status` / `cad_layers` answers back.
(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var checks = box.checks = [];
  var observed = box.observed = {};

  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function invoke(name, args) { return window.__TAURI_INTERNALS__.invoke(name, args); }
  function status() { return invoke('cad_status'); }
  function stage(name) { box.stage = name; }
  function record(id, ok, detail) { checks.push({ id: id, ok: !!ok, observed: detail === undefined ? null : detail }); }

  function center(el) {
    var r = el.getBoundingClientRect();
    return { x: r.left + r.width / 2, y: r.top + r.height / 2, rect: r };
  }

  function pointerClick(el, label) {
    if (!el) throw new Error('missing element: ' + label);
    var point = center(el);
    var base = {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      clientX: point.x, clientY: point.y, bubbles: true, cancelable: true,
      button: 0, buttons: 1
    };
    el.dispatchEvent(new PointerEvent('pointerdown', base));
    el.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, base, { buttons: 0 })));
    el.dispatchEvent(new MouseEvent('click', {
      clientX: point.x, clientY: point.y, bubbles: true, cancelable: true, button: 0
    }));
  }

  function pointerContextMenu(el, label) {
    if (!el) throw new Error('missing element: ' + label);
    var point = center(el);
    var base = {
      pointerId: 1, pointerType: 'mouse', isPrimary: true,
      clientX: point.x, clientY: point.y, bubbles: true, cancelable: true,
      button: 2, buttons: 2
    };
    el.dispatchEvent(new PointerEvent('pointerdown', base));
    el.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, base, { buttons: 0 })));
    el.dispatchEvent(new MouseEvent('contextmenu', {
      clientX: point.x, clientY: point.y, bubbles: true, cancelable: true, button: 2
    }));
  }

  function pressKey(el, key, options) {
    var opts = Object.assign({ key: key, code: key, bubbles: true, cancelable: true }, options || {});
    el.dispatchEvent(new KeyboardEvent('keydown', opts));
    el.dispatchEvent(new KeyboardEvent('keyup', opts));
  }

  function setCommandText(text) {
    var input = document.querySelector('#cad-command');
    if (!input) throw new Error('no #cad-command');
    input.focus();
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, text);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    pressKey(input, 'Enter');
  }

  async function typeLine(text, wait) {
    setCommandText(text);
    await sleep(wait || 280);
  }

  function rowByName(name) {
    var rows = document.querySelectorAll('.layers__row');
    for (var i = 0; i < rows.length; i += 1) {
      var label = rows[i].querySelector('.layers__name');
      if (label && label.textContent === name) return rows[i];
    }
    return null;
  }

  function layerStateRow(name) {
    var rows = document.querySelectorAll('.layer-states__row');
    for (var i = 0; i < rows.length; i += 1) {
      var label = rows[i].querySelector('.layer-states__row-name');
      if (label && label.textContent === name) return rows[i];
    }
    return null;
  }

  function rowNames() {
    return Array.prototype.map.call(document.querySelectorAll('.layers__row .layers__name'), function (node) {
      return node.textContent;
    });
  }

  function menuItemByText(selector, text) {
    var items = document.querySelectorAll(selector);
    for (var i = 0; i < items.length; i += 1) {
      if ((items[i].textContent || '').indexOf(text) !== -1) return items[i];
    }
    return null;
  }

  async function waitFor(find, timeout) {
    var deadline = Date.now() + (timeout || 3000);
    while (Date.now() < deadline) {
      var value = find();
      if (value) return value;
      await sleep(80);
    }
    return null;
  }

  (async function () {
    try {
      await sleep(500);
      var notice = document.querySelector('.format-notice__actions button');
      if (notice) pointerClick(notice, 'format notice dismiss');
      await sleep(250);

      // Create layers through the real command funnel.
      await typeLine('-LAYER NEW PROBE_A,PROBE_B');
      await typeLine('-LAYER COLOR 1 PROBE_A');
      await typeLine('-LAYER LOCK PROBE_B');
      await sleep(500);

      stage('open-layers-via-ribbon');
      // 1. Open Layer Properties Manager by clicking the Home ribbon button.
      var ribbon = document.querySelector('.ribbon-panel[aria-label="图层"]');
      if (!ribbon) ribbon = document.querySelector('.ribbon-panel[aria-label="Layers"]');
      var layerButton = null;
      if (ribbon) {
        var candidates = ribbon.querySelectorAll('.ribbon-button');
        for (var c = 0; c < candidates.length; c += 1) {
          var aria = candidates[c].getAttribute('aria-label') || '';
          if (aria === '图层' || aria === 'Layers' || aria === 'Layer Properties Manager') {
            layerButton = candidates[c];
            break;
          }
        }
      }
      if (!layerButton && ribbon) layerButton = ribbon.querySelector('.ribbon-button');
      pointerClick(layerButton, 'ribbon layers button');
      var palette = await waitFor(function () { return document.querySelector('.layers'); }, 2500);
      record('ribbon-click-opens-layer-palette', !!palette, { palette: !!palette });
      if (!palette) throw new Error('layer palette did not open');
      var loadedSort = await waitFor(function () { return document.querySelector('.layers__sort'); }, 3500);
      await waitFor(function () { return rowByName('PROBE_A'); }, 3500);
      record('layer-palette-loaded-sortable-rows', !!loadedSort && !!rowByName('PROBE_A'), {
        sortable: !!loadedSort, rows: rowNames()
      });

      stage('sort-name');
      // 2. Click the Name header cell to sort ascending; verify row order.
      var sortButtons = document.querySelectorAll('.layers__sort');
      var nameSort = null;
      for (var s = 0; s < sortButtons.length; s += 1) {
        var text = sortButtons[s].textContent || '';
        if (text.indexOf('名称') !== -1 || text.toLowerCase().indexOf('name') !== -1) {
          nameSort = sortButtons[s];
          break;
        }
      }
      observed.sortButtonCount = sortButtons.length;
      pointerClick(nameSort, 'name sort header');
      await sleep(250);
      var names = rowNames();
      observed.sortedNames = names;
      record('layer-header-click-sorts-ascending', !!nameSort && nameSort.getAttribute('data-sort') === 'asc'
        && names.indexOf('PROBE_A') !== -1 && names.indexOf('PROBE_A') < names.indexOf('PROBE_B'), {
        dataSort: nameSort ? nameSort.getAttribute('data-sort') : null,
        names: names
      });

      stage('context-menu');
      // 3. Right-click PROBE_A, choose "set current" from the portalled menu.
      var probeA = rowByName('PROBE_A');
      pointerContextMenu(probeA, 'PROBE_A row');
      var contextMenu = await waitFor(function () { return document.querySelector('.context-menu'); }, 1500);
      record('row-right-click-opens-context-menu', !!contextMenu, { menu: !!contextMenu });
      var setCurrent = menuItemByText('.context-menu__item', '置为当前')
        || menuItemByText('.context-menu__item', 'Set Current')
        || menuItemByText('.context-menu__item', '设为当前')
        || menuItemByText('.context-menu__item', 'Set current');
      pointerClick(setCurrent, 'context set-current item');
      await sleep(700);
      var layersAfterCurrent = await invoke('cad_layers');
      var activeLayer = layersAfterCurrent && layersAfterCurrent.active;
      record('context-menu-set-current-writes-host', activeLayer === 'PROBE_A', { active: activeLayer });

      stage('color-chooser');
      // 4. Open the color chooser on PROBE_A and pick ACI 5 (blue).
      var rowForColor = rowByName('PROBE_A');
      var colorTrigger = rowForColor && rowForColor.querySelector('.color-field__trigger');
      pointerClick(colorTrigger, 'PROBE_A color trigger');
      var chooser = await waitFor(function () { return document.querySelector('.color-chooser'); }, 1500);
      if (chooser) {
        var cr = chooser.getBoundingClientRect();
        observed.colorChooserRect = { x: Math.round(cr.left), y: Math.round(cr.top), w: Math.round(cr.width), h: Math.round(cr.height) };
      }
      record('color-trigger-opens-visible-chooser', !!chooser && crSafeVisible(chooser), {
        chooser: !!chooser,
        visible: !!chooser && crSafeVisible(chooser)
      });
      var swatches = document.querySelectorAll('.color-chooser__swatch');
      // Standard grid index order is ACI 1..255; index 4 is ACI 5.
      var blueSwatch = swatches[4];
      pointerClick(blueSwatch, 'ACI 5 swatch');
      await sleep(700);
      var layersAfterColor = await invoke('cad_layers');
      var probeRow = (layersAfterColor.layers || []).filter(function (l) { return l.name === 'PROBE_A'; })[0];
      record('color-swatch-click-writes-layer-aci', !!probeRow && probeRow.color && probeRow.color.aci === 5, {
        color: probeRow ? probeRow.color : null
      });

      // 4b. Layer States Manager (existing LAYERSTATE backend via cad_layer_states).
      stage('layer-states');
      var statesTrigger = document.querySelector('.layers__states-trigger');
      pointerClick(statesTrigger, 'layer states trigger');
      var statesDialog = await waitFor(function () { return document.querySelector('.layer-states'); }, 2500);
      record('layer-states-dialog-opens-from-toolbar', !!statesDialog, { dialog: !!statesDialog });
      var stateInput = document.querySelector('#layer-states-name');
      if (!stateInput) throw new Error('no layer states name field');
      var stateSetter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      stateSetter.call(stateInput, 'PLAN A');
      stateInput.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(120);
      pointerClick(document.querySelector('.layer-states__new button[type="submit"]'), 'save layer state');
      var savedStateRow = await waitFor(function () { return layerStateRow('PLAN A'); }, 3000);
      var hostStates = await invoke('cad_layer_states');
      var savedHost = (hostStates.states || []).filter(function (row) { return row.name === 'PLAN A'; })[0] || null;
      record('layer-states-save-writes-host', !!savedStateRow && !!savedHost && savedHost.layerCount >= 3, {
        row: !!savedStateRow, host: savedHost
      });
      pointerClick(document.querySelector('.layer-states__head .ui-icon-button'), 'close layer states');
      await sleep(300);

      // Switch to layer 0 (unlocked) via the row context menu, then restore
      // PLAN A from the manager. PROBE_B is locked on purpose above and the
      // host refuses making a locked layer current.
      var zeroRow = rowByName('0');
      pointerContextMenu(zeroRow, 'layer 0 row');
      await waitFor(function () { return document.querySelector('.context-menu'); }, 1500);
      var setCurrentZero = menuItemByText('.context-menu__item', '置为当前')
        || menuItemByText('.context-menu__item', 'Set Current')
        || menuItemByText('.context-menu__item', '设为当前')
        || menuItemByText('.context-menu__item', 'Set current');
      pointerClick(setCurrentZero, 'context set-current layer 0');
      await sleep(800);
      var layersBeforeRestore = await invoke('cad_layers');
      statesTrigger = document.querySelector('.layers__states-trigger');
      pointerClick(statesTrigger, 'layer states trigger reopen');
      await waitFor(function () { return document.querySelector('.layer-states'); }, 2500);
      var planRow = await waitFor(function () { return layerStateRow('PLAN A'); }, 2500);
      pointerClick(planRow, 'select PLAN A row');
      await sleep(150);
      var restoreButton = menuItemByText('.layer-states__footer .ui-button', '恢复')
        || menuItemByText('.layer-states__footer .ui-button', 'Restore')
        || menuItemByText('.layer-states__footer .ui-button', '恢复状态')
        || menuItemByText('.layer-states__footer .ui-button', 'Restore state');
      pointerClick(restoreButton, 'restore layer state');
      await sleep(1000);
      var layersAfterRestore = await invoke('cad_layers');
      record('layer-states-restore-writes-active-layer',
        layersBeforeRestore.active === '0' && layersAfterRestore.active === 'PROBE_A', {
        before: layersBeforeRestore.active, after: layersAfterRestore.active
      });

      // Delete the saved state through the inline confirmation.
      var deleteButton = menuItemByText('.layer-states__state-actions .ui-button', '删除')
        || menuItemByText('.layer-states__state-actions .ui-button', 'Delete')
        || menuItemByText('.layer-states__footer .ui-button', '删除状态')
        || menuItemByText('.layer-states__footer .ui-button', 'Delete state');
      pointerClick(deleteButton, 'delete layer state');
      var confirmGroup = await waitFor(function () { return document.querySelector('.layer-states__confirm'); }, 1500);
      var confirmButton = confirmGroup
        ? (menuItemByText('.layer-states__confirm-actions .ui-button', '确认删除')
          || menuItemByText('.layer-states__confirm-actions .ui-button', 'Confirm delete'))
        : null;
      pointerClick(confirmButton, 'confirm delete layer state');
      await sleep(1000);
      var hostAfterDelete = await invoke('cad_layer_states');
      var stateGone = !(hostAfterDelete.states || []).some(function (row) { return row.name === 'PLAN A'; });
      record('layer-states-delete-removes-state', !!confirmGroup && stateGone, {
        confirm: !!confirmGroup, states: hostAfterDelete.states
      });
      var statesClose = menuItemByText('.layer-states__footer .ui-button', '关闭')
        || menuItemByText('.layer-states__footer .ui-button', 'Close');
      pointerClick(statesClose, 'close layer states dialog');
      await sleep(300);

      // Close the palette so the remaining checks (and final frame) show the
      // ribbon/workspace without the floating window covering the left side.
      var layerClose = document.querySelector('.layers .palette__head .ui-icon-button');
      if (layerClose) { pointerClick(layerClose, 'layers close'); await sleep(300); }

      stage('qat-menu');
      // 5. QAT customize menu toggles the command line off and back on.
      var qatTrigger = document.querySelector('.qat-customize__trigger');
      pointerClick(qatTrigger, 'QAT customize trigger');
      var qatMenu = await waitFor(function () { return document.querySelector('.qat-customize-menu'); }, 1500);
      record('qat-trigger-opens-menu', !!qatMenu, { menu: !!qatMenu });
      var cmdLineItem = menuItemByText('.qat-customize-menu__item', '命令行');
      if (!cmdLineItem) cmdLineItem = menuItemByText('.qat-customize-menu__item', 'Command line');
      pointerClick(cmdLineItem, 'QAT command line toggle');
      await sleep(350);
      var cmdHidden = !document.querySelector('#cad-command');
      record('qat-menu-toggles-command-line-off', cmdHidden, { cmdHidden: cmdHidden });
      // Reopen and restore the command line.
      qatTrigger = document.querySelector('.qat-customize__trigger');
      pointerClick(qatTrigger, 'QAT customize trigger reopen');
      qatMenu = await waitFor(function () { return document.querySelector('.qat-customize-menu'); }, 1500);
      cmdLineItem = menuItemByText('.qat-customize-menu__item', '命令行');
      if (!cmdLineItem) cmdLineItem = menuItemByText('.qat-customize-menu__item', 'Command line');
      pointerClick(cmdLineItem, 'QAT command line toggle restore');
      await sleep(350);
      var cmdRestored = !!document.querySelector('#cad-command');
      record('qat-menu-toggles-command-line-back-on', cmdRestored, { cmdRestored: cmdRestored });

      stage('infocenter');
      // 6. InfoCenter search runs a real command (FIT) through Enter.
      var beforeInfo = await status();
      var beforeLogLength = (beforeInfo.commandLog || []).length;
      var infoInput = document.querySelector('.infocenter__input');
      pointerClick(infoInput, 'InfoCenter input');
      await sleep(150);
      var infoSetter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
      infoSetter.call(infoInput, 'FIT');
      infoInput.dispatchEvent(new Event('input', { bubbles: true }));
      await sleep(250);
      var infoPanel = document.querySelector('.infocenter__panel');
      var infoRows = document.querySelectorAll('.infocenter__row').length;
      pressKey(infoInput, 'Enter');
      await sleep(700);
      var afterInfo = await status();
      var newLog = (afterInfo.commandLog || []).slice(beforeLogLength);
      var fitSeen = newLog.some(function (entry) { return entry && entry.kind === 'command' && String(entry.command || '').toUpperCase() === 'FIT'; });
      record('infocenter-search-enter-runs-command', !!infoPanel && infoRows > 0 && fitSeen, {
        panel: !!infoPanel, rows: infoRows, newLog: newLog.map(function (entry) { return entry && entry.command; })
      });

      stage('viewcube');
      // 7. ViewCube: switch to 3D, drag-orbit, Home, then click a face.
      await typeLine('SWITCH2D3D', 700);
      var beforeOrbit = await status();
      var viewBefore = beforeOrbit.view || null;
      var cube = await waitFor(function () { return document.querySelector('.viewcube__canvas'); }, 2000);
      if (!cube) throw new Error('no viewcube canvas');
      var cubeRect = cube.getBoundingClientRect();
      var cx = cubeRect.left + cubeRect.width / 2;
      var cy = cubeRect.top + cubeRect.height / 2;
      cube.setPointerCapture = function () {};
      cube.hasPointerCapture = function () { return false; };
      cube.releasePointerCapture = function () {};
      var down = { pointerId: 2, pointerType: 'mouse', isPrimary: true, clientX: cx, clientY: cy, bubbles: true, cancelable: true, button: 0, buttons: 1 };
      cube.dispatchEvent(new PointerEvent('pointerdown', down));
      cube.dispatchEvent(new PointerEvent('pointermove', Object.assign({}, down, { clientX: cx + 32, clientY: cy + 18 })));
      cube.dispatchEvent(new PointerEvent('pointermove', Object.assign({}, down, { clientX: cx + 46, clientY: cy + 26 })));
      cube.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, down, { clientX: cx + 46, clientY: cy + 26, buttons: 0 })));
      await sleep(700);
      var afterOrbit = await status();
      var viewAfterOrbit = afterOrbit.view || null;
      var orbitMoved = !!viewBefore && !!viewAfterOrbit && (
        JSON.stringify(viewBefore.eye) !== JSON.stringify(viewAfterOrbit.eye)
        || JSON.stringify(viewBefore.target) !== JSON.stringify(viewAfterOrbit.target)
      );
      record('viewcube-drag-orbits-camera', !!viewBefore && viewBefore.mode === '3d' && orbitMoved, {
        before: viewBefore, after: viewAfterOrbit
      });

      var home = document.querySelector('.viewcube__home');
      pointerClick(home, 'ViewCube Home');
      await sleep(700);
      var afterHome = await status();
      var viewAfterHome = afterHome.view || null;
      var homeMoved = !!viewAfterOrbit && !!viewAfterHome
        && JSON.stringify(viewAfterOrbit.eye) !== JSON.stringify(viewAfterHome.eye);
      record('viewcube-home-returns-standard-view', homeMoved, { afterHome: viewAfterHome });

      // Click toward the upper cube face (center-x, one fifth up from center).
      var faceX = cx;
      var faceY = cy - 20;
      var fdown = Object.assign({}, down, { clientX: faceX, clientY: faceY });
      cube.dispatchEvent(new PointerEvent('pointerdown', fdown));
      cube.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, fdown, { buttons: 0 })));
      await sleep(700);
      var afterFace = await status();
      var viewAfterFace = afterFace.view || null;
      var faceMoved = !!viewAfterHome && !!viewAfterFace
        && JSON.stringify(viewAfterHome.eye) !== JSON.stringify(viewAfterFace.eye);
      record('viewcube-face-click-snaps-standard-view', faceMoved, { afterFace: viewAfterFace });

      // 8. Contextual Text Editor tab: erase the lines, create one TEXT, select it.
      stage('contextual-text-tab');
      await typeLine('SELECTALL', 350);
      await typeLine('ERASE', 450);
      await typeLine('TEXT', 500);
      // The pending point prompt expands the command-line row, which shrinks the
      // native partition. An unfocused WebView may defer the ResizeObserver
      // callback; nudge the transport's window-resize fallback and let the host
      // apply the new canvas metrics before the pick (otherwise the queued
      // pointer is rejected as a stale canvas metrics revision).
      window.dispatchEvent(new Event('resize'));
      await sleep(350);
      var surface = document.querySelector('.native-input');
      pointerClick(surface, 'native surface point for TEXT');
      await sleep(450);
      await typeLine('HELLO', 650);
      await typeLine('SELECTALL', 500);
      await sleep(500);
      var contextualTab = document.querySelector('.ribbon-tab.is-contextual');
      var contextualPanel = document.querySelector('.ribbon-panel[aria-label="样式"]')
        || document.querySelector('.ribbon-panel[aria-label="Style"]')
        || document.querySelector('.ribbon-panel');
      var contextualText = contextualTab ? contextualTab.textContent : null;
      record('contextual-text-tab-appears-on-text-selection', !!contextualTab && !!contextualPanel, {
        tab: !!contextualTab,
        label: contextualText,
        panel: !!contextualPanel,
        selection: (await status()).selection ? (await status()).selection.count : null
      });

      box.stage = 'done';
      box.done = true;
    } catch (error) {
      box.error = String(error && error.stack || error);
      box.stage = box.stage || 'unknown';
    }
  })();

  function crSafeVisible(el) {
    if (!el) return false;
    var r = el.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && r.top >= 0 && r.left >= 0
      && r.top < window.innerHeight && r.left < window.innerWidth;
  }
})();
