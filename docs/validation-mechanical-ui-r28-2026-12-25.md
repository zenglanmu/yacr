# 机械设计域 UI 复刻第 28 轮验收（2026-12-25）

本轮落地：Task Pane 与 Manager Pane 的页签显示/隐藏设置写入本机 localStorage，
跨重启保留；只持久化 hidden ids，不持久化当前打开内容/折叠/active manager。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4199776da` | Manager Pane 页签持久化：`manager-tabs-store` 使用 `yacr.mechanical.managerPaneTabs`（`{version:1,hidden:[...]}`）；只保存 4 个真实 primary id，忽略未知/非 primary/重复；坏 JSON/无存储/版本不符/全隐藏回退全可见；set/toggle 写存储，reset 清键；try/catch；保持 active secondary 不抢占、隐藏 active 切首可见 primary、最后可见不可隐藏；测试注入 localStorage hook |
| `9643d66b5` | Task Pane 页签持久化：`taskpane-tabs-store` 使用 `yacr.mechanical.taskPaneTabs`（同 JSON 结构）；只保存 8 个真实 entry id；hydrate 校验/未知忽略/全隐藏回退全可见；set/toggle 写存储并保留隐藏当前内容关闭抽屉；reset 清键；只持久化 hidden ids，openContent/collapsed 仍 session；try/catch |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r28-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane**：自定义隐藏“诊断”后，localStorage
  `yacr.mechanical.taskPaneTabs` 为 `{"version":1,"hidden":["diagnostics"]}`；重新启动
  （同一 XDG data/config profile）后右侧 rail 自动只剩 7 个入口，诊断仍隐藏。
- **Manager Pane**：自定义隐藏 ConfigurationManager 后 localStorage
  `yacr.mechanical.managerPaneTabs` 为
  `{"version":1,"hidden":["mechanical.configurations"]}`；重新启动后左侧管理器页签仍为
  `FeatureManager / PropertyManager / 显示管理器`（ConfigurationManager 消失）。
- 两 store 的持久化只保存 hidden ids；当前打开的 Task Pane 内容、折叠状态、Manager 的
  active 页签仍为 session；最后可见项不可隐藏；坏存储/全隐藏数据自动回退全可见。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5725 passed / 0 failed（含 tsc 多 tsconfig；第 27 轮 5711，本轮 +14）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DzI0RM41.css 768.32 kB
  dist/assets/index-DfChDfCv.js 4,509.36 kB
python3 scripts/check-i18n.py       PASS: 10614 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6864 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.95s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 work 目录/同一 `XDG_CONFIG_HOME`/
`XDG_DATA_HOME`/`XDG_CACHE_HOME` 连续启动两次（中间结束 Weston/进程，再新 Weston socket），
用 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动。日志/脚本在 `docs/evidence/mechanical-ui-r28-2026-12-25/`。

- **Run 1（写入）**：右键 Manager 页签→自定义→取消 ConfigurationManager；右键 Task Pane
  页签→自定义→取消“诊断”；localStorage 两键分别为
  `managerPaneTabs={"version":1,"hidden":["mechanical.configurations"]}`、
  `taskPaneTabs={"version":1,"hidden":["diagnostics"]}`；当时页签 3 / 入口 7。
- **Run 2（重启后，仅读取）**：同一 profile 下 localStorage 两值仍在；manager tabs 仍为
  `FeatureManager/PropertyManager/显示管理器`；task entries 仍为 7 个（无诊断）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r28-2026-12-25/persisted-after-restart-full.png`
    （重启后的页签状态）
  - 日志/脚本 `capture-persist-*.log`、`probe-persist-*.js`

未能验证：真实物理重启/安装级重启（本轮是同一有界 profile 的连续进程重启）；
其它 WebView/平台/不同 localStorage 配额/private mode/磁盘满；Manage Pane / Task Pane
拖动重排、Default 页签、Task Pane 浮动/固定/调整大小仍未实现（既有差距）；
真实 GPU/OS 输入/DPI/像素 diff 仍 **NOT VERIFIED**。

## 5. 与参考的剩余差距（下一轮候选）

1. 持久化仅 hidden ids；active manager、Task Pane 打开内容/折叠不持久化（官方 Task Pane
   的 Default 页签设置也未实现）。
2. 仍未实现 Task Pane/Manager Pane 页签拖动重排、Task Pane 浮动/固定/调整大小；
   Manager Pane 仍无 DimXpertManager。
3. localStorage 跨设备/跨 WebView/配额/private mode 仅代码 try/catch + 单测，真实物理
   重启与其它平台未验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
