# 机械设计域 UI 面板第 181 轮：局部视图面板椭圆边界（lane `detailellipsepanel`，2026-12-27）

本 lane 只做纯前端 + i18n：为 Drawing 托盘的 `DetailPanel` 增加椭圆边界输入，补齐命令行已支持的
`DETAILVIEW ELLIPSE cx cy rx ry [angle-deg] [SCALE <factor>]`。无 Rust / 命令语法 / 宿主 / 后端改动。
分支 `solidworks/r181-detailellipsepanel`，基于 main `2a883c731`（含第 180 轮全部工作）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/drawing/detail.ts` | 新增导出 `detailEllipseCommand(cx, cy, rx, ry, angle?, scale?)`；复用 `modelNumber` 与 `detailScale`。 |
| `apps/desktop-ui/src/domains/drawing/DetailPanel.tsx` | 新增 5 个椭圆状态与输入、`applyEllipse`、椭圆 fieldset/按钮；`hint` 走 i18n；更新文件头注释与 import。 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 新增 8 个 `drawing.detail_panel.ellipse_*` 键；更新 `drawing.detail_panel.hint` 加入椭圆边界与 `SCALE` 说明；总数 11016 → **11024**。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 新增：helper 精确输出/非法输入、面板源扫描（状态/输入/键/按钮/scale 校验/单 IPC 漏斗）、双目录键集与总数 11024、文件行数门禁。 |
| `apps/desktop-ui/test/detail-rect-panel.test.ts` | 同步：按钮数 3 → 4（含椭圆）、import 精确断言含 `detailEllipseCommand`。 |
| `apps/desktop-ui/test/detail-poly-panel.test.ts` | 同步：按钮数 3 → 4、import 精确断言含 `detailEllipseCommand`。 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 同步：按钮数 3 → 4、`detailScale(scale) === null` 与 `scale_invalid` 计数 3 → 4（四个 apply）、import 精确断言、键总数 11016 → 11024 与测试名。 |
| `apps/desktop-ui/test/pending-copy.test.ts` | 同步：`TOTAL_KEYS` 11016 → 11024 与测试名。 |
| `docs/validation-mechanical-ui-r181-detailellipsepanel.md` | 本文件（验证 NOT RUN）。 |

未改：Rust 源码、命令语法/宿主、`ARGUMENT_COMMANDS`、`style.css`、`DetailPanel` 既有圆/矩形/多边形结构与
`error`/`notice`/`role="alert"` 行为。

## 2. helper 规则

`detailEllipseCommand(cx, cy, rx, ry, angle?, scale?): string | null`

- `cx`/`cy`/`rx`/`ry`：经既有 `modelNumber`（数字须有限；字符串 trim 后非空且 `Number(...)` 有限），任一失败 → `null`；
  `rx > 0` 且 `ry > 0`，否则 → `null`。
- `angle`：`undefined`、空串或纯空白 → 不输出（宿主默认 0）；否则须为有限数（数字或字符串经 `modelNumber`），
  非法 → `null`；合法输出 ` <angle>`（plain JS number 拼接，如 `30`、`-45.5`、`0`）。
- `scale`：复用 `detailScale`（空 → 省略；合法 → ` SCALE <数值>`；非法 → `null`）。
- 输出：`DETAILVIEW ELLIPSE <cx> <cy> <rx> <ry>[ <angle>][ SCALE <scale>]`。
- 任一参数非法（如 angle `'abc'` 但 scale 合法）→ 整条 `null`。

## 3. 面板与 i18n

- 状态（均为空串默认，与矩形/多边形一致）：`ellipseCx`、`ellipseCy`、`ellipseRx`、`ellipseRy`、`ellipseAngle`。
- 输入：`drawing.detail_panel.ellipse_cx/cy/rx/ry`（数字，`step="any"`）与 `ellipse_angle`（数字，留空 = 0）。
- `applyEllipse`：先 `detailScale(scale) === null` → 本地报 `drawing.detail_panel.scale_invalid`；再
  `run(detailEllipseCommand(ellipseCx, ellipseCy, ellipseRx, ellipseRy, ellipseAngle, scale), t('drawing.detail_panel.ellipse_invalid'))`。
- 按钮 label：`drawing.detail_panel.ellipse_button`；fieldset `className="drawing-detail__ellipse"`，位于多边形 section 之后。
- 新键（中 / 英）：
  - `ellipse_title`：椭圆局部视图 / Elliptical detail
  - `ellipse_cx`：中心 X（模型） / Center X (model)
  - `ellipse_cy`：中心 Y（模型） / Center Y (model)
  - `ellipse_rx`：长半轴 RX（模型） / Major semi-axis RX (model)
  - `ellipse_ry`：短半轴 RY（模型） / Minor semi-axis RY (model)
  - `ellipse_angle`：旋转角（°，可选） / Rotation angle (°, optional)
  - `ellipse_button`：创建椭圆局部视图 / Create elliptical detail
  - `ellipse_invalid`：椭圆边界无效：需要有限圆心、正的长/短半轴，以及（可选的）有限旋转角。 /
    The ellipse is invalid: a finite center, positive semi-axes (RX and RY), and an optional finite rotation angle are required.
- `drawing.detail_panel.hint`（两目录）新增椭圆边界说明与 `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]`、
  `SCALE <factor>` 说明；保留原有圆形/矩形/多边形与 `DETAILVIEW RECT`/`DETAILVIEW POLY` 文案子串（旧断言不放宽）。

## 4. 验证（NOT RUN）

硬性约束：本 lane 只编辑文件，**禁止运行** `cargo test/build/check`、`npm test/build/tsc`、截图。
因此以下命令全部 **NOT RUN**；TS/TSX 语法、类型、测试与构建均未被本 lane 实际执行验证。

主控验证命令：

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

期望：`npm test` 通过（含 `tsc --noEmit`、新增 `detail-ellipse-panel.test.ts` 与同步后的
`detail-rect-panel`/`detail-poly-panel`/`detail-scale`/`pending-copy`）；`check-i18n.py` 报 2 个目录、**11024** 键；
文件大小/命名/命令文档门禁通过（无新增命令）。

## 5. 风险点

- 新 fieldset 使用 `drawing-detail__ellipse` class，但 `style.css` 不在本 lane 允许文件范围，未新增对应
  mechanical 作用域样式；视觉布局（默认 fieldset 边框/间距）未验证，仅复用 `drawing-fields__coords`/`drawing-fields__coord`。
- `hint` 文案变长，托盘内换行/高度未做视觉验证。
- 面板 `type="number"` 输入对 `'Infinity'`/`'NaN'` 等文本的浏览器行为与现有矩形/圆输入一致，未做 DOM 实测；
  helper 层已对字符串与数字两种非法值返回 `null`。
- 未运行 `npm test`/`npm run build`/`check-i18n.py`，以上结论均为静态编辑说明，非运行证据。
