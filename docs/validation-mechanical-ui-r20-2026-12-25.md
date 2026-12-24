# 机械设计域 UI 复刻第 20 轮验收（2026-12-25）

本轮落地：特征删除增加确认模态（不直接下发 FEATUREDELETE）；上下文工具栏增加真实
`Show context toolbar on selection` 会话偏好并接入自定义 CommandManager 对话框；
清理最后两处真实用户文案开发口吻（DWG 说明、SOLID hint）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `82326a82c` | 特征删除确认：新增 `FeatureDeleteConfirmDialog`（body portal、aria-modal、标题/消息/确认/取消、Escape/backdrop、`useConfirmDialogFocus` 焦点与 Tab、busy 禁用、错误 role=alert）与 `feature-delete-confirm.ts`；菜单/工具栏的 `feature.delete` 先打开确认，确认后才 `featureDeleteCommand(order)` + invoke；非法 order 不打开/不执行；取消/Escape/backdrop 不发命令；FeatureOpsPanel 直接路径不变；新增 `mechanical.tree.delete_confirm` |
| `99e5ff771` | 上下文工具栏偏好：新增 `context-toolbar-store.ts`（`showOnSelection` 默认 true，session、不可变）；SelectionContextToolbar/FeatureContextToolbar 尊重偏好（breadcrumbs 保持，feature 工具栏隐藏时清理 listener）；Customize 对话框新增“Context Toolbar”区块 + checkbox；新增 2 个 i18n key |
| `6e73dbe1b` | 最后文案：`open.notice.detail.dwg` 去掉 acadrust/第三方验证口吻，改为内置组件；`draw.kind.solid.hint` 去掉 SOLID record 内部措辞，保留 3/4 点、两面三角网格、DXF polyface 边界；不改 Quadrant 等普通词 |
| `289d65f1e` | 修正 toolbar 偏好测试对 tree hidden prop 的断言（加入 `pendingDelete !== null`） |
| `ad18889c9` | 去掉 batch11 测试对全库 key 总数的硬编码（改为 zh/en 键集相等 + 目标 key 存在） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r20-2026-12-25/` |

## 2. 本轮界面与行为变化

- **删除特征确认**：特征右键/工具栏点击“删除特征”不再立即执行；弹出模态
  “删除特征”，消息为“将删除特征“拉伸”？此操作可以通过撤销恢复。”，按钮“取消/删除”；
  取消/Escape/backdrop 不执行；确认才发 `FEATUREDELETE <order>`；busy 时双按钮禁用防重复；
  host 拒绝显示错误；FeatureOpsPanel 既有直接入口保持。
- **上下文工具栏偏好**：Customize CommandManager 对话框新增“上下文工具栏”区块和
  “在选择时显示上下文工具栏” checkbox；取消勾选后选择/特征工具栏隐藏但 breadcrumbs、
  树选择、右键/More 保持；重新勾选恢复；偏好为 session 内存、不落盘。
- **文案**：DWG 说明不再出现 acadrust/第三方验证；SOLID 提示保留用户可理解的
  3/4 点、两面三角网格、DXF polyface 说明。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5604 passed / 0 failed（含 tsc 多 tsconfig；第 19 轮 5585，本轮 +19）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BwepF1tO.css 756.67 kB
  dist/assets/index-Bu6ckNEm.js 4,486.27 kB
python3 scripts/check-i18n.py       PASS: 10598 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6825 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.72s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16/18 --timeout 75/80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r20-2026-12-25/`。

- **删除确认**（`mechanical-feature-history.ymodel`）：
  - 特征右键点击“删除特征”后：菜单关闭 `menuOpen=false`；对话框存在，标题“删除特征”，
    消息“将删除特征“拉伸”？此操作可以通过撤销恢复。”，按钮“取消/删除”均 enabled。
- **上下文工具栏偏好**：
  - 选中 body 前 `selectionToolbar` 存在；Customize 对话框找到“在选择时显示上下文工具栏”
    checkbox（初始 checked=true）；取消勾选/关闭后 `afterOff=false`；重新打开/勾选/关闭后
    `afterOn=true`；`prefAfterReenable=true`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r20-2026-12-25/feature-delete-confirm-full.png`
    （删除特征确认模态 + 机械工作区）
  - `docs/evidence/mechanical-ui-r20-2026-12-25/context-toolbar-preference-on-full.png`
    （偏好恢复后的选择工具栏/工作区）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；删除确认的“删除”真实执行/拒绝/undo/树刷新未测
（只打开确认并检查按钮）；取消/Escape/backdrop 由单测/源码覆盖；偏好通过真实宿主
Customize dialog 验证了离/开切换，FeatureContextToolbar 在偏好关闭下的真实隐藏由
单测/源码覆盖；最后两处文案改动只做单测/静态。

## 5. 与参考的剩余差距（下一轮候选）

1. Customize 对话框仍只做 CommandManager 单页（页签/大按钮/启用/重置/上下文工具栏
   show on selection）；官方 Toolbars/Commands 标签、快速配置/快速配合/翻转选项未做。
2. `Show in shortcut menu` / `Show quick configurations` / `Show quick mates` 未接入
   （无对应数据/菜单不伪造）；仅实现 Show on selection。
3. 特征删除确认流程有自己的模态样式，非官方逐像素；无 “Don't ask again” 偏好。
4. View Palette 仍是 6 个图标瓦片，不是官方 8 个真实缩略图；上下文工具栏无 E1 下拉/
   多行布局；component/mate/weldment/body 行无独立工具栏。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
