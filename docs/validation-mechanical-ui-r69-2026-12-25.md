# 机械设计域 UI 复刻第 69 轮验收（2026-12-25）

本轮落地：Quick Access Tools 位置（菜单栏/CommandManager）跨重启持久化：单一
versioned key `yacr.mechanical.qatLocation` v1；无新命令/IPC/i18n。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `707dba8d7` | `qat-location-store` 持久化：`yacr.mechanical.qatLocation` v1 `{version:1,location:'menuBar'|'commandManager'}`，默认 menuBar；安全 hydrate（无/坏 JSON/错 version/非对象/未知 location/超长→默认；未知字段忽略；hydrate 不写不删，仅真实变化通知）；set 仅真实变化写完整 v1；reset 总 removeItem 清 key（保留无关 key，仅真实变化通知）；storage getter/getItem/setItem/removeItem try/catch；新增 storage 注入/重载 hook；保留 snapshot/subscribe/set/reset/纯判定 API；无 IPC/命令/React/DOM/window、无 storage 事件同步；仅此 key |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r69-2026-12-25/` |

## 2. 本轮界面与行为变化

- 第一次运行在 Toolbars 页选择“在 CommandManager 中显示”：存储变为
  `{"version":1,"location":"commandManager"}`；title `.qat` 0、band `.qat` 1。
- 同一 profile 重启：存储保持 commandManager；title 0、band 1；Toolbars 页 radios
  仍为 menuBar checked=false、commandManager checked=true；QAT 位置跨进程保留。
- 现有 QAT 项/顺序/分组/准入/自定义菜单、回退逻辑、Reset 与其它偏好不受影响；
  无新命令/IPC/i18n/CSS；无 storage 事件跨窗口同步。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6130 passed / 0 failed（含 tsc 多 tsconfig；第 68 轮 6121，本轮 +9）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-C4Wb-P1t.css 794.08 kB
  dist/assets/index-CykCDxJO.js 4,577.77 kB
python3 scripts/check-i18n.py       PASS: 10646 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6989 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.77s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；同一 profile 两次启动；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在
`docs/evidence/mechanical-ui-r69-2026-12-25/`。

- Run 1：stored `{version:1,location:commandManager}`；titleQat=0、bandQat=1。
- Run 2（重启只读）：stored 保持；titleQat=0、bandQat=1；radios
  `在菜单栏中显示` false、`在 CommandManager 中显示` true。
- 截图 `qat-location-restored-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；真实 WebView localStorage 配额满/禁用/跨进程并发单纯测；无 storage 事件跨窗口
同步；其它 profile/CommandManager 禁用/ribbon 隐藏/viewer 回退的真实宿主点验未逐项做；
跨平台未验证；重启为同一有界 profile 两次进程启动。

## 5. 与参考的剩余差距（下一轮候选）

1. QAT 位置已持久化；无跨窗口 storage 事件同步；其它 profile fallback 仅 source/contract。
2. Context Toolbar Quick Mates / Show flip alignment / Lock rotation after quick mates /
   Show in shortcut menu 未实现。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
