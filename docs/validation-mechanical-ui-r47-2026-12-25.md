# 机械设计域 UI 复刻第 47 轮验收（2026-12-25）

本轮落地：CommandManager Customize 对话框增加真实“命令”页签：从当前 tabs 派生真实
command/action 条目，搜索并 Run（走真实 shell/canCommand），不新造命令/IPC/存储。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a026bc995` | Commands 页签：新 `ribbon-command-browser.ts` 从传入 tabs 遍历 panels/items/variants，收集真实 command/action（排除 pendingKey），kind+value 去重、首个优先，搜索 id/labelKey/label/token/本地化 label；`CommandManagerCustomizeDialog` 增 tablist `CommandManager`（默认）/`Commands`，Commands 页搜索/真实列表/icon/label/token/category/Run；command 经 `shell.canCommand` + `runCommand`，action 经 `runAction`，运行后关闭；空状态 role=status；保留原 Customize 页/Escape/backdrop/focus；新 6 个 i18n key（双目录）；无新命令/IPC/storage |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r47-2026-12-25/` |

## 2. 本轮界面与行为变化

- CommandManager tab 右键菜单仍提供 `自定义 CommandManager...`；打开对话框有
  `CommandManager / 命令` 两个页签，默认 CommandManager。
- 切到“命令”页并搜索 `LINE`，显示真实命令行：`直线 / 样条曲线 / 多段线 / 构造线（XLINE）/
  线性标注`；Run 通过真实 shell 准入执行（command/action 分路），运行后关闭对话框。
- 命令列表从当前 tabs 派生（含 variants、排除 pending/无 dispatch 行），无第二个命令定义
  表、无新 IPC/存储；Help Center 未变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6005 passed / 0 failed（含 tsc 多 tsconfig；第 46 轮 5993，本轮 +12）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-SmsI8IEe.css 789.59 kB
  dist/assets/index-DNA5GST7.js 4,557.91 kB
python3 scripts/check-i18n.py       PASS: 10631 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6943 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.76s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r47-2026-12-25/`。

- 右键 CommandManager tab 菜单含 `自定义 CommandManager...`；点击后 dialog=true；
  tabs=`CommandManager(selected=true), 命令(false)`；切命令页搜索 LINE 后 rows 5 项真实命令。
- 截图 `commandmanager-commands-tab-full.png`、日志/探针 `capture-*`/`probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 Run 执行/关闭、action 路径、空结果/disabled
状态未在宿主逐项点验；Commands 页是真实命令浏览器+Run 的额外实现，不是官方拖放
Commands 网格/拖入工具栏；仅对当前传入 tabs 有效，未包含 Help Center/其它域命令。

## 5. 与参考的剩余差距（下一轮候选）

1. Commands 页没有官方 `Commands` 网格拖放/添加到工具栏/Controls 动画；当前是真实列表+Run；
   Toolbars 页、Quick Access 位置、Lock CommandManager 未实现。
2. Simplified Interface 仍缺官方 3DEXPERIENCE/Design Library 真实内容页、Basic Assembly/
   Drawing Tools、View > Workspace 入口；Task Pane simplified 仍 2 个真实入口。
3. DisplayManager 阴影/雾、Task Pane 最近文件为额外真实复用/扩展；官方 Decals/Cameras/
   Lights/资源/库等无真实内容。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
