# 机械设计域 UI 复刻第 39 轮验收（2026-12-25）

本轮落地：可切换的 Simplified Interface 子集——View > 显示 → 简化界面；Heads-up 过滤
appearance/scene/viewSettings 3 个真实项（13→10），状态栏显示“简化界面”只读 chip；
偏好持久化。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c84a58562` | Simplified Interface 子集：`simplified-interface-store`（key `yacr.mechanical.simplifiedInterface` v1 `{version:1,simplified}`；默认 false/hydrate/坏数据/重复不写/reset/单 key/无 IPC）；`SHELL_ACTIONS.simplifiedInterface` + shell-value toggle；View `显示` 子菜单新增 `mechanical.menu.simplified_interface`（icon view、action、checked）；DomainMenuBar 机械订阅；Heads-up 在 simplified=true 时过滤 `appearance`/`scene`/`viewSettings` 3 项（13→10，叠加 order/hidden，off 恢复 13）；`StatusBar` 机械域简化时显示只读 `statusbar__mech-simplified` chip（复用新 key）；不改变 hidden/order/overall/Corner/自定义 dialog/菜单；新增 1 个双语 key |
| `f908b44fd` | 修正 `mechanical-status.test.ts` 旧 chips key 列表，允许新 `mechanical.menu.simplified_interface`（状态栏 chip 复用），保留双目录/其它 key 断言 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r39-2026-12-25/` |

## 2. 本轮界面与行为变化

- **View > 显示 → 简化界面**：初始 checked=false；点击后 Heads-up 从 13 项过滤为 10 项
  （实际隐藏 appearance/scene/viewSettings 三组真实按钮），状态栏出现“简化界面” chip；
  存储 `{"version":1,"simplified":true}`；菜单行 checked=true；再次点击恢复 13 项。
- **简化模式范围（本子集）**：只影响 Heads-up 按钮与状态栏 chip；已有 order/hidden store、
  overall visible、Confirmation Corner、自定义显隐 dialog、菜单/命令准入保持；Task Pane
  Simplified 页签、CommandManager 简化页签未做（官方 3DEXPERIENCE/Design Library 没有真实
  内容，不伪造）。
- **持久化**：同一 versioned key，坏/无/抛错存储回退 false；set 重复不写、reset 清键；
  View 菜单 checkmark 与工具栏共用同一 store。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5948 passed / 0 failed（含 tsc 多 tsconfig；第 38 轮 5936，本轮 +12）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CsMvXshg.css 779.13 kB
  dist/assets/index-75ACdJDu.js 4,543.98 kB
python3 scripts/check-i18n.py       PASS: 10622 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6919 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.82s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r39-2026-12-25/`。

- **简化开关**：
  - row before=false、Heads-up before=13；点击后 Heads-up=10、chip=`简化界面`、存储
    `{"version":1,"simplified":true}`、menu checked=true；再次点击 Heads-up=13。
- **简化态截图**：
  - `simplified-interface-full.png`（10 项 Heads-up + 状态栏“简化界面”）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；简化态仅真实宿主检查 10 项/菜单/状态栏，没有逐个
隐藏组菜单/portal 的截图；官方文档打开时入口为 `View > Workspace > Simplified
Interface`、无文档为 `View > Simplified Interface`，本构建统一放在 View > 显示 子菜单，
未按文档状态拆分；Task Pane/CommandManager Simplified 页签未实现；真实 3DEXPERIENCE/
Design Library 无内容，不伪造。

## 5. 与参考的剩余差距（下一轮候选）

1. Simplified Interface 只实现 Heads-up 过滤 + 状态栏 chip；Task Pane 官方 4 个简化页签、
   CommandManager 简化页签、View > Workspace 层级入口未实现（无真实内容/入口差异）。
2. 官方 Simplified 允许 drag in/out；本模式过滤后 3 项仍留在 hidden/order 存储，简化态下
   可在自定义显隐弹窗勾选但不显示，状态切换语义需后续确认。
3. Heads-up 已有 drag in/out/reorder/自定义显隐/整体开关/简化过滤；Task Pane 浮动/持久化/
   固定/默认页签；Manager Pane 重排/显隐/active 持久化仍为额外/子集实现，需真机跨平台验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
