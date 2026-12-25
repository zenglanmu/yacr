# 机械设计域 UI 复刻第 57 轮验收（2026-12-25）

本轮落地：`Lock CommandManager and toolbars` 部分真实语义：锁定后 CommandManager 浮动/停靠
切换被阻止（docked 不能 float，floating 不能 dock）；Toolbars 页真实 checkbox 可锁定/解锁；
仅涉及 CommandManager float/dock，不声明其它工具栏锁定。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `8c3d81ee7` | `ribbon-float-store` 快照加 `locked:boolean`（默认 false）；locked=true 时 toggle/set float no-op；新增 `setRibbonFloatLock`；reset 恢复 docked+unlocked；`ribbon-tab-float` 行接收 locked，`enabled=!locked`，保留 label/icon/command:null；`DomainRibbonBand` 传 locked，onRun 仅 enabled 且未锁时 toggle；Customize Toolbars 页新增真实 checkbox（新 key `ribbon.lock_commandmanager` zh 锁定 CommandManager 和工具栏/en Lock CommandManager and toolbars），onChange 调 setRibbonFloatLock；无新命令/IPC/storage；Reset/QAT/Context Toolbar 语义保持 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r57-2026-12-25/` |

## 2. 本轮界面与行为变化

- 先浮动 CommandManager，再在 Toolbars 页勾选锁定；右键菜单仍显示 `停靠 CommandManager` 但
  真实 disabled=true；点击不生效，仍保持 `domain-ribbon--floating`；无浮动态丢失/布局变化。
- 锁定 checkbox 可取消；解锁后菜单行恢复 enabled，可停靠（解锁/停靠路径本轮探针未完成，
  由测试契约覆盖；真实点验未完成）。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6048 passed / 0 failed（含 tsc 多 tsconfig；第 56 轮 6045，本轮 +3）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DsXHitD_.css 792.54 kB
  dist/assets/index-D9nIyDw8.js 4,568.00 kB
python3 scripts/check-i18n.py       PASS: 10642 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6962 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.66s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r57-2026-12-25/`。

- 浮动后 floatingBeforeLock=true；Toolbars 页 lock checkbox 找到；锁定后右键菜单
  dockFound=true、dockDisabled=true；点击 dock 后 stillFloating=true。
- 截图 `commandmanager-lock-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；解锁后停靠、锁定后浮动（docked→float）真实点验未完成
（由 store/menu 契约覆盖）；Toolbars lock 只控制 CommandManager float/dock，不锁定 QAT/
其它工具栏（不声明官方完整 Lock）；真实右键菜单禁用视觉/读屏未逐项测。

## 5. 与参考的剩余差距（下一轮候选）

1. CommandManager 浮动仍固定默认位置，不支持拖动/多位置/持久化；Lock 只覆盖 float/dock。
2. Toolbars 页 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 不覆盖其它
   工具栏/QAT。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；Context toolbar Quick Mates/Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
