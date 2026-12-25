# 机械设计域 UI 复刻第 94 轮验收（2026-12-25）

本轮落地：Task Pane 真正接入本地“文件资源管理器”面板：复用现有 host read
`cad_designcenter_folder`（`readDesignCenterFolder`）列出本地真实文件夹/文件；支持路径输入、
目录导航、host 提供的上一层/刷新、loading/error/empty/ready；不新 IPC/命令/存储/假数据。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a77fdf1e5` | Task Pane File Explorer：`taskpane.ts` 增 `file_explorer` content（fileinfo 后、recent 前，label `mechanical.taskpane.file_explorer`，icon open；总 11 项=10 content+1 action；简化仍只 view_palette/appearance+pending 2）；新 `FileExplorerBody`：路径 input+转到/Enter、上一层（host current.parent）、刷新（host current.path）、loading/error（含 unsupported-runtime 分支）/empty/ready；复用 `readDesignCenterFolder(invoke, path)`/`DesignCenterFolderAnswer`/`sortDesignCenterEntries`/`joinDesignCenterPath`/`recordDesignCenterLocation`；目录行真实导航、文件行只读显示不伪造打开；初始路径取 `designCenterHistorySnapshot()[0]` 否则空提示；机械域 CSS；新 2 key（file_explorer、file_explorer_prompt），复用 design_center.*/options.pending.unavailable；无新 IPC/命令/存储 |
| `1981d15c9` | 修正 folder 导航测试 helper 断言（`joinDesignCenterPath(current.path, name)`），保留导航/父目录约束 |
| `0d53be31a` | 修正 taskpane default 精确 key 集合缺少新 2 key（其余 6 处精确集合复查已含） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r94-2026-12-25/` |

## 2. 本轮界面与行为变化

- Task Pane 入口 11 项含真实“文件资源管理器”；打开后路径输入 `/tmp` 并转到，真实 host 返回
  `1307 项`，列出 `.font-unix` 等 folders 以及 `.X0-lock`/`affected_keys.txt` 等 files；
  目录行可导航、上一层/刷新用 host 字段；文件行只读显示，不假装打开。
- 无新后端/命令/IPC/存储；现有 Design Center host read 复用；其它 TaskPane 入口/简化/
  pending/抽屉行为保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6181 passed / 0 failed（含 tsc 多 tsconfig；第 93 轮 6165，本轮 +16）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-tlHHFX-W.css 804.09 kB
  dist/assets/index-q-2mii6p.js 4,592.17 kB
python3 scripts/check-i18n.py       PASS: 10657 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 7008 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.79s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r94-2026-12-25/`。

- entry=true、root=true、input=true；路径 `/tmp` 真实读取 1307 项，返回真实 folders
  （.font-unix/.ICE-unix/.X11-unix/.XIM-unix/...）与真实 files（.X0-lock/affected_keys.txt/...）。
- 截图 `taskpane-file-explorer-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；Windows 根目录/UNC/大目录/权限/符号链接/刷新竞态/错误分支未逐项点验；文件行只读
显示、不支持打开（本实现未实现打开文件）；路径历史/初始空提示未逐项点验；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane File Explorer 已为真实本地目录浏览（只读）；打开/插入文件未实现（没有假打开）。
2. Context Toolbar：Show flip alignment and lock rotation after quick mates 未实现。
3. Simplified Interface 真实 Basic Assembly/Drawing Tools 未实现；3DEXPERIENCE/Design Library
   等联网内容按用户要求不实现（现有简化 pending 占位保留）。
4. DisplayManager Cameras/Lights/Decals 等真实数据仍缺；仍无真实 GPU、OS 输入、像素 diff
   或其它平台运行时验收。
