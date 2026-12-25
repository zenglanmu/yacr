# 机械设计域 UI 复刻第 83 轮验收（2026-12-25）

本轮落地：实现官方 Context Toolbar 自定义项 `Show in shortcut menu`：CAD 快捷菜单顶部
显示同一 Selection Context Toolbar（复用同一 7 行/Quick Configurations/共享 gate）；
Toolbars 页真实 checkbox 控制并持久化；无新命令/IPC/新存储 key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `17c157df6` | `context-toolbar-store` 加 `showInShortcutMenu:boolean` 默认 true、`setShowInShortcutMenu`、reset 三项、v1 payload 扩展（旧 v1 缺字段默认 true；字段存在但非 boolean 整包回默认；同一 key）；`SelectionContextToolbar` 加 `surface?: 'breadcrumbs'|'shortcut-menu'`（面包屑仍 showOnSelection，快捷菜单由 showInShortcutMenu 独立门控，复用同一 7 行/Quick Configs）；新 `selection-toolbar-gate.ts` 共享真实显示 gate；`ContextMenu` 加可选 `leading`（sections 前渲染 header+separator；无 prop 时 DOM/键盘/ARIA 不变；header 按钮不被 aria-activedescendant；Quick Configs portal 标记 child 防误关闭）；`ShellChrome` 仅在 showInShortcutMenu 且共享 gate 通过时向既有 ContextMenu 传 `leading={<SelectionContextToolbar active surface="shortcut-menu" />}`；Toolbars→Context 新 checkbox `mechanical.context_toolbar.show_in_shortcut_menu`（zh 在快捷菜单中显示/en Show in shortcut menu）、Reset 恢复、toolbarsAtDefaults 纳入；`style.css` `.context-menu__leading`；i18n 各 1 key；无新命令/IPC/storage key |
| `b7998fff4` / `2f2ddd17e` | 主控测试报错后派发修正：shared gate import 断言与 breadcrumbs 旧 inline gate 断言改为真实共享 helper/真实行为 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r83-2026-12-25/` |

## 2. 本轮界面与行为变化

- 选中 body 后在 `.native-input` 上右键：ContextMenu 出现，`.context-menu__leading` 存在；
  leading 内 8 个真实工具：`外观/隐藏对象/对象缩放/属性/删除/隔离对象/取消对象隔离/快速配置`，
  与 breadcrumbs 的 Selection Context Toolbar 复用同一模型/命令；菜单仍显示真实
  `重复上一个命令/剪切/带基点剪切/复制...` 等行。
- 未选择/viewer/mobile/properties manager 等共享 gate 不满足时不显示 header；Toolbars
  checkbox 可关闭并在 Reset 恢复；`leading` 不影响未传 prop 的其它菜单的 DOM/键盘模型。
- 偏好持久化扩展兼容旧 v1 payload；不新增存储 key/命令/IPC；`SelectionContextToolbar`
  原有 breadcrumbs 行为保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6147 passed / 0 failed（含 tsc 多 tsconfig；第 82 轮 6140，本轮 +7）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BPR-lm65.css 795.02 kB
  dist/assets/index-TkPFNGGq.js 4,580.29 kB
python3 scripts/check-i18n.py       PASS: 10648 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6997 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.68s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r83-2026-12-25/`。

- 选中 body + `.native-input` 右键：surface=true、menu=true、leading=true；
  leadingTools 8 项如上；menuItems 前 4 项为真实快捷菜单命令。
- 截图 `shortcut-menu-context-toolbar-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实右键 pointer 坐标/菜单盖住/窄视口截断/header 按钮键盘/Quick Configs 子菜单
交互未逐项点验（本轮用合成 contextmenu 事件）；关闭 checkbox 后的真实 host 隐藏、
Reset 恢复、旧 v1 存储迁移仅单测/契约；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar 已支持 show-on-selection/show quick configurations/show in shortcut menu；
   Quick Mates / Show flip alignment / Lock rotation after quick mates 未实现。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
3. Task Pane 官方 Design Library/File Explorer/Forum 真实内容仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
