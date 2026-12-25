# 机械设计域 UI 复刻第 37 轮验收（2026-12-25）

本轮落地：Task Pane 浮动状态/位置跨重启持久化（hydrate 后 clamp、窗口 resize 再 clamp）；
机械左侧管理器宽度持久化（默认 286/最小 220/最大 520）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9d9318df2` | Task Pane 浮动持久化：`taskpane-float-store` key `yacr.mechanical.taskPaneFloat` v1 `{version:1,floating,x,y}`；默认 `{false,0,0}`；hydrate/坏/无/抛错回退；set/toggle/dock/position 变化写、重复不写、reset 清键；hydrate 后复用 `taskpane-float.ts` 8px edge/title clamp 到 live viewport，窗口 resize 重 clamp 并仅变化写回；初始隐藏挂载不冲掉 prefer；floating=false 不浮；无新命令 IPC/i18n |
| `ef5e7ed0d` | Manager 宽度持久化：`manager-width-store` key `yacr.mechanical.managerWidth` v1 `{version:1,width}`；默认286/范围220–520/小数取整/非有限回退286；hydrate/坏/无/抛错、重复不写、reset 清键；DomainTray 由 local state 改 store，pointer/keyboard 写入，aria-valuenow/inline width 使用持久值；既有 pointer capture/键盘/resize 约束保持 |
| `500947cd9`、`55b6379e4` | 主控测试发现后派发修正：Task Pane pin/resize 旧源码断言只允许唯一 `window.addEventListener('resize', clampFloatingTaskPane)`，仍禁止组件 pointer/mouse/click/contextmenu 级监听与 helper 独占 capture pointerdown；其它数学/pointer/keyboard/aria/默认350约束保留 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r37-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 浮动持久化**：打开属性抽屉后双击标题栏进入浮动，存储
  `{"version":1,"floating":true,"x":1209,"y":261}`；同一 profile 重启后仍为
  `sw-taskpane-dock is-floating`，left=1209px/top=261px；可见/隐藏切换恢复与 clamp 保持。
- **Manager 宽度持久化**：拆分条初始 aria-valuenow=286；ArrowRight 后 302，存储
  `{"version":1,"width":302}`；重启后拆分条 aria-valuenow 仍 302、左管理器保持该宽度。
- 两者均为独立 versioned localStorage key；公开/断开的存储、坏 JSON、错 version 回退默认，
  不新增命令/IPC/i18n。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5925 passed / 0 failed（含 tsc 多 tsconfig；第 36 轮 5904，本轮 +21）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-LKpGw0sD.css 777.89 kB
  dist/assets/index-Bw2gP_hD.js 4,539.76 kB
python3 scripts/check-i18n.py       PASS: 10621 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6911 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.95s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r37-2026-12-25/`。

- **Run 1**：双击属性标题栏 → float class=`sw-taskpane-dock is-floating`，存储 float
  true/x1209/y261；管理器 width 286→302，存储 width=302。
- **Run 2（同一 profile 重启，仅读取）**：float class 仍 `sw-taskpane-dock is-floating`，
  left=1209px/top=261px；splitter aria-valuenow=302；两个存储值仍在；最终截图
  `restored-float-manager-width-full.png`。
- 日志/脚本 `capture-*.log`、`probe-*.js`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；float 恢复是同一有界 profile 的连续进程重启，不是物理
安装级重启；真实 pointer 拖动/pointer capture/窗口 resize clamp 未用真实指针/多窗口
resize 验证；Manager 宽度仅在键盘 ArrowRight 路径验证，真实 pointer 拖动未测。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 浮动的真实 pointer 拖动/指针捕获、窗口 resize 动态 clamp、窄窗口/多显示器
   未真机验收；float 位置只在 restore/resize 时 clamp，拖动中 clamp 单测覆盖。
2. Manager 宽度 pointer 拖动与跨平台物理重启未验收；Manager/ Task Pane 自定义设置
   均需跨平台/真机复核。
3. Heads-up 已有拖出隐藏/自定义显隐、拖动重排，但没有从外部 drag in；Task Pane 默认页签
   为每行“默认”按钮；Manager Pane 无 Default；无 DimXpertManager。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
