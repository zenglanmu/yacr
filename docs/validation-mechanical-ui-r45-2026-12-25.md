# 机械设计域 UI 复刻第 45 轮验收（2026-12-25）

本轮落地：机械 DisplayManager 当前页签跨重启持久化（`yacr.mechanical.displayPage`），
与 Manager active / Task Pane 页签偏好一致，不覆盖其它偏好。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f059ba1ce` | DisplayManager 当前页签持久化：`display-manager-store` 使用 `yacr.mechanical.displayPage` v1 `{version:1,tab}`；允许 appearance/scenes/shadows/fog；默认 appearance；安全 hydrate（无/抛错/坏 JSON/错 version/非字符串/未知/超长回退）；set 变化写、重复不写、reset 清键；try/catch；保留 snapshot/subscribe/set/reset API 名/不可变；组件继续用同一 store；无新命令/IPC/React/其它 key/i18n |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r45-2026-12-25/` |

## 2. 本轮界面与行为变化

- 打开显示管理器进入“阴影”页后，localStorage
  `yacr.mechanical.displayPage={"version":1,"tab":"shadows"}`；同一 profile 重启后
  管理器和页签自动恢复为“显示管理器 / 阴影” active；外观/场景/阴影/雾四页仍可点击/键盘切换。
- 该 key 与 `managerActive`、`managerPaneTabs`、`taskPane*`、`displayPage` 等各自独立，
  无相互覆盖；坏/缺/未知页签回退 appearance。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5986 passed / 0 failed（含 tsc 多 tsconfig；第 44 轮 5978，本轮 +8）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-T-Qdv43f.css 781.67 kB
  dist/assets/index-BGXqfMiN.js 4,550.11 kB
python3 scripts/check-i18n.py       PASS: 10624 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6936 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.01s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 profile 连续两次启动；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在
`docs/evidence/mechanical-ui-r45-2026-12-25/`。

- **Run 1**：点“显示管理器”→“阴影”；存储 `{"version":1,"tab":"shadows"}`；active=`阴影`。
- **Run 2（重启只读）**：存储仍 shadows；manager active=`显示管理器`；display tabs
  `外观/场景/阴影/雾` 中 `阴影` active=true。
- **截图**：`display-page-restored-full.png`、`capture-*.log`、`probe-*.js`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；重启为同一有界 profile 连续进程重启；真实 pointer/
键盘切换/焦点/深色主题未逐项测；private mode/配额满未跑。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 当前页签已持久化；官方 Decals/Cameras/Lights 等真实数据仍缺。
2. Simplified Interface 仍缺官方 3DEXPERIENCE/Design Library 真实内容页、Basic Assembly/
   Drawing Tools、View > Workspace 入口。
3. CommandManager/Context toolbar 自定义（Commands/Toolbars/Quick Access 位置等）未完整；
   Heads-up/Task Pane/Manager Pane 子集仍需真实指针/多平台/物理重启验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
