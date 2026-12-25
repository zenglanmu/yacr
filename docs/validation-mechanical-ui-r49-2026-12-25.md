# 机械设计域 UI 复刻第 49 轮验收（2026-12-25）

本轮落地：机械 Selection Context Toolbar 增加真实 Isolate/Unisolate 命令（尾部追加，
保留原 5 行顺序与语义），形成 7 行上下文工具条。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `6d39e588f` | `selection-context-toolbar.ts` 在现有 5 行后追加 `mechanical.selection_toolbar.isolate`（`ISOLATEOBJECTS`，`draw.kind.isolateobjects`，layers）与 `.unisolate`（`UNISOLATEOBJECTS`，`draw.kind.unisolateobjects`，layers）；原有 5 行顺序/command/action/label/icon 不改；SelectionContextToolbar 仍走现有 model/runCommand/runAction、showOnSelection/ARIA/CSS；enabled 由 `shell.canCommand` 与真实选择 gating 决定；无新命令/IPC/storage/i18n |
| `ca8379eb9` | 修正旧 `context-toolbar-preference.test.ts` selection 命令集合精确断言（4→6 条），保留排序/无 IPC 等约束 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r49-2026-12-25/` |

## 2. 本轮界面与行为变化

- 选中 body 后 breadcrumbs 上 Selection Context Toolbar 7 行真实按钮：
  `外观, 隐藏对象, 对象缩放, 属性, 删除, 隔离对象, 取消对象隔离`；body 已选中时
  ISOLATE/UNISOLATE 均 enabled（真实 `canCommand`/选择 gating）；未选择时 ISOLATE
  disabled、UNISOLATE 仍按真实规则，disabled 行保留。
- 前 5 行原顺序/命令/action 不变；新增行复用已有命令 catalog/icon/label，无新命令定义；
  仍只经共享 runCommand，无第二路由/存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6011 passed / 0 failed（含 tsc 多 tsconfig；第 48 轮 6010，本轮 +1）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-Co2YdvuM.css 789.73 kB
  dist/assets/index-DFtLtpNQ.js 4,559.18 kB
python3 scripts/check-i18n.py       PASS: 10634 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6945 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.01s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r49-2026-12-25/`。

- 点击 body 行（`data-row-key=body:100`）后 `.sw-breadcrumbs__tool` 共 7 项：
  `外观/隐藏对象/对象缩放/属性/删除/隔离对象/取消对象隔离`，全部 disabled=false；
  证明真实选中态显示 7 行且新增两行可运行。
- 截图 `selection-toolbar-isolate-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 ISOLATE/UNISOLATE 执行/撤销/宿主行为未点验；
未选择/无图纸 disabled 状态仅单测/真实 gating 契约；7 行窄视口布局未测。

## 5. 与参考的剩余差距（下一轮候选）

1. Selection toolbar 7 行为本构建额外上下文入口（官方精确按钮集未提供当前图）；未做
   Quick Configurations/Quick Mates 等无数据命令。
2. Simplified Interface 的 3DEXPERIENCE/Design Library 仅禁用 pending；Basic Assembly/
   Drawing Tools、View > Workspace 入口未实现。
3. CommandManager Commands 页为真实浏览器+Run；Toolbars 页/Quick Access/Lock 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
