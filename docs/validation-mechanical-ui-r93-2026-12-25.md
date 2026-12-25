# 机械设计域 UI 复刻第 93 轮验收（2026-12-25）

本轮落地：Context Toolbar Quick Mates 子集 + `Show quick mates` 真实偏好：复用既有真实
`MATE COINCIDENT` / `MATE PARALLEL` 命令与 `SHELL_ACTIONS.assemblyMates` 更多配合面板；
不新命令/IPC/存储 key；未伪造未实现的 DISTANCE/ANGLE 等配合类型。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `ebeac4618` | `context-toolbar-store` 加 `showQuickMates` 默认 true、`setShowQuickMates`、reset 五项、v1 payload 扩展（旧 v1 缺 showInShortcutMenu/showQuickMates 各自默认 true；字段存在但非 boolean 整包回默认；同一 key）；新 `selection-quick-mates.ts` + `SelectionQuickMates`：三行真实条目 `MATE COINCIDENT`、`MATE PARALLEL`、`SHELL_ACTIONS.assemblyMates`，icon align，label 复用装配 ribbon，command 经 `shell.canCommand`/`runCommand`，action 经 `runAction`；`showQuickMates=false` 早退关闭菜单；portal 共享 context-menu/placeContextMenu，`data-context-menu-child`；`SelectionContextToolbar` 在 Quick Configurations 后挂载且原 7 行顺序/ARIA/gate 不变；Customize Toolbars→Context 新 checkbox `mechanical.context_toolbar.show_quick_mates`（zh 显示快速配合/en Show quick mates），checked/onChange、Reset 恢复 true、toolbarsAtDefaults 纳入；新 2 i18n key；CSS 机械域；无新命令/IPC/存储 key |
| `772e603e1` | 主控测试报错后派发修正：`shell.canCommand(entry.command)` 断言移到真实模型 helper，component 断言 `quickMateEntryEnabled(entry, shell)` |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r93-2026-12-25/` |

## 2. 本轮界面与行为变化

- 选中 body 后 breadcrumbs Selection Context Toolbar 出现真实“快速配合”按钮；点击菜单列出
  3 行：`重合配合`（MATE COINCIDENT）、`平行配合`（MATE PARALLEL）、
  `更多配合（距离/角度）`（SHELL_ACTIONS.assemblyMates）；当前 selection 下三行
  disabled=false；真实命令/action 准入保持，不列举未实现的配合种类。
- `Show quick mates` 偏好 false 时不渲染按钮/不打开菜单；Reset 恢复 true；旧 v1 存储缺
  新字段兼容 true；原 7 行 Selection Context Toolbar、Quick Configurations、快捷菜单
  header、breadcrumbs 行为保持；无新命令/IPC/存储 key。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6165 passed / 0 failed（含 tsc 多 tsconfig；第 89 轮 6154，本轮 +11）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BorE74Sn.css 798.45 kB
  dist/assets/index-DG32Hvkl.js 4,586.24 kB
python3 scripts/check-i18n.py       PASS: 10654 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 7005 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.80s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r93-2026-12-25/`。

- found=true；menu 选择器未命中（组件使用自己的包装 class），但 `[data-quick-mate]`
  三行存在：`mechanical.selection_toolbar.mate_coincident`（重合配合）、
  `.mate_parallel`（平行配合）、`.more_mates`（更多配合（距离/角度）），均
  disabled=false；命令/动作真实 model 与 ribbon 逐项对应。
- 截图 `context-quick-mates-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实点击三行执行 MATE 命令/打开更多配合面板未逐项点验（本轮只验证菜单/行/准入
模型与真实宿主渲染）；真实 selection 2 个实体/无效选择下 disabled 状态未逐项点验；
`Show quick mates` 关闭/Reset 宿主未点验；未列 DISTANCE/ANGLE 等是真实未实现，不是
漏项；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar 已支持 show-on-selection / show quick configurations / show in shortcut
   menu / show quick mates（子集：重合、平行、更多配合面板）；Show flip alignment and
   lock rotation after quick mates 未实现。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
3. DisplayManager Decals/Cameras/Lights、Task Pane File Explorer/Forum 等真实内容仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
