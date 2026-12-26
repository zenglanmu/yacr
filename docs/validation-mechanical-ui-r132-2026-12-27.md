# 机械设计域 UI / 能力复刻第 132 轮验收（2026-12-27）

本轮 1 条 lane（`loftclosedgating`，仅前端；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1665aa3c9` | **LOFT CLOSED 三截面选择门槛**（lane `loftclosedgating`，5 文件，仅前端）：`gating-selection.ts`（341 行）新增冻结表 `SELECTION_REQUIREMENTS_BY_TEXT = { 'LOFT CLOSED': { count: 3, reasonKey: 'draw.kind.loft.hint' } }`（`SELECTION_REQUIREMENTS.LOFT` 仍 count 2）；`command-support.ts`（196 行）：`selectionRequirement` 键 = `normalizeCommandText` + 内部空白折叠单空格，先查文本表再查 `SELECTION_REQUIREMENTS[key]`；`unavailableReasonKey` 改用 `selectionRequirement(name)`；`commands.ts`（282 行）：`admitCommandText` 改完整行优先（`selectionRequirement(command)`），未命中回退 `selectionRequirement(id)`（base/整体选择器），`selectionRequirementMet` 用同一 requirementKey；**未加通用首 token 回退**（`area-object-layerp.test.ts` 要求临时 catalog 多词选择器 `MEASURE AREA` 无选择仍 admitted；`LOFT OPEN` 无门槛行，由参数语法在 admit 更早处 `command.unsupported` 拒绝）；`Ribbon.tsx`/`CommandLine.tsx` 原本传完整 `item.command`/typed 行 → 自动覆盖（未改）；既有测试无需改（无测试枚举全表；`extended-wave14` LOFT 2 不变；`loft-closed-argument`/`mechanical-loft-closed` 3 选择 fixture 仍 admitted）；新 `apps/desktop-ui/test/loft-closed-gating.test.ts`（166 行 5 项：3 门槛表/纯函数/`unavailableReasonKey`/typed admission/Ribbon+菜单行与源码断言）；无 Rust/宿主校验/i18n/命令语法变化。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r132-loftclosedgating.md` + `docs/evidence/mechanical-ui-r132-2026-12-27/`。 |

## 2. 本轮用户可见变化

- 功能区“闭合放样”按钮在少于 3 个选择时不可用（提示文字沿用放样提示）；选满 3 个后可用；
  普通“放样”（`LOFT`）仍只需 2 个。命令行的 `LOFT CLOSED` 同样在少于 3 个选择时被前端拦下。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && node --test test/loft-closed-gating.test.ts test/loft-closed-argument.test.ts test/mechanical-loft-closed.test.ts test/extended-wave14.test.ts test/area-object-layerp.test.ts) PASS 26 passed
(cd apps/desktop-ui && npm test)                                  PASS 6552 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7336 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：Rust 测试（本轮无 Rust/宿主改动；`cargo test --workspace --locked`、clippy 等未跑——上一轮通过）；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r132-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r132-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r132-loft-closed-gating.png/.log`（probe `probe-r132-loft-closed-gating.js`，`/tmp/sw26-r94-a.ymodel`，无选择） | 读 `.ribbon-tab` → 点“特征”→ 找文案“闭合放样”的 `button.ribbon-button` → 读 `disabled`/`title` → 点击 → 读 `cad_status.error` | `found=true`、`disabled=true`、`title="把两条或更多顶点数相同的闭合平面轮廓放样成实体；…（draw.kind.loft.hint）"`、`text="闭合放样"`、`errorAfterClick="no error"`（0 选择 < 3 门槛 → 按钮禁用且点击不派发）。 |

未能验证：
- 选满 3 个闭合轮廓后按钮变为可用并点击生成闭合放样实体（前端纯函数测试覆盖
  `selectionRequirementMet('LOFT CLOSED', 3 选择) === true`；未做真实选择探针）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；镜像零部件无派生零件/镜像实例
   标记；`MATE TANGENT` 圆锥–圆锥未做。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧
   （非圆）；SYMMETRIC 仅 3 种形式；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 拓扑与面积/距离已精确（Unsupported/倾斜映射回退采样）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点；设计表导入/导出：配置按名称序（非表头
   顺序）、单元仅数字（无表达式）、不改基值/不删配置、parent 继承子配置会存显式覆盖；`DRAWTITLE`
   依赖底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动
   到选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；BOMROLLUP 只汇总一致额外列、
   旧读取器往返丢 rollup 行 values。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、`npm run build`、`cargo build` 与 headless
Weston + lavapipe 软件渲染探针；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未
运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**33/100**；能力计数 146 → **147**）；`.ymodel` minor 保持 **97**。`plugins/ai-agent` 本地提交
（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前
必须先在 `yacr-ai-agent` 远端发布。
