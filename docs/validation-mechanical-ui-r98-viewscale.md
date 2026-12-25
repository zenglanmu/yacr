# 工程图视图比例 `DRAWVIEW ... SCALE <factor>` 与 View Palette 比例输入（第 98 轮）

分支：`solidworks/r98-viewscale`；基线：`main` `9d657caa6`（含第 97 轮全部工作）。
本文档只记录本轮改动与待主控执行的验证命令；**本轮本地所有验证均 NOT RUN**（lane 只编辑源码/测试/文档，不运行 cargo/npm/截图命令）。

## 1. 命令语法

```
DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD [SCALE <factor>]
```

- 方向大小写不敏感（解析层 `to_ascii_uppercase`，命令层仍做一次规范化）。
- `SCALE` 关键字大小写不敏感；省略时比例 = `1.0`，与旧行为字节/矩阵一致（`fit_transform` 在 `scale == 1.0` 时不做额外乘法，输出与旧实现逐位相同）。
- `factor` 必须是有限数且属于 `(0, 1000]`（`f64` 解析）。非数字、`NaN`、`±inf`、`≤0`、`>1000` 均按稳定码 `drawing.view_scale` 拒绝。
- 多余 token、缺少 `<factor>`、`SCALE` 之外的第二关键字按 `drawing.view_argument` 拒绝。
- 未知方向保留原有 `drawing.view_unsupported` 措辞（带或不带 `SCALE` 都一样）。

示例：

```
DRAWVIEW FRONT SCALE 2
DRAWVIEW STANDARD SCALE 0.5
DRAWVIEW RIGHT SCALE 1        # 显式 1 与省略等价（同一 fit）
```

## 2. 比例语义

- `fit_transform_scaled(min, max, clip_min, clip_max, scale)` 在既有 fit 上把
  `paper_per_model`（纸张每模型单位）再乘 `scale`：`SCALE 2` 让视图在纸上放大 2 倍，
  `SCALE 0.5` 缩小到一半。
- 视图仍然居中在其 clip 中心：模型包围盒中心映射到 clip 中心，缩放只改变比例项。
- 投影副本本身（`VIEW_TOP`/`VIEW_FRONT`/… 图层上的模型空间实体）几何与坐标**不变**；
  只有 paper 视口的 `PaperViewport.model_to_paper` 变化。没有新增持久化字段，`.ymodel`
  格式/版本不变。
- **存储方向说明**：`PaperViewport.model_to_paper` 在仓库中的实际语义是
  **paper→model** 映射（表示层 `StoredView::model_per_paper` 为对角项），因此
  `paper_per_model *= scale` 等价于存储矩阵对角项 = 基准值 `/ scale`。测试以
  「对角项 × 基准 = 新值」以及「clip 中心经存储矩阵映射回模型中心」钉住这一点；
  若只按 `model_to_paper` 字段名把对角项断言成 `× scale` 会与“视图在纸上放大”语义相反。

## 3. 作用范围

- **方向形式**（`FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM`）：`scale` 只应用到**新加入的侧视图
  视口**（`viewports[1]`）。既有 `viewports[0]` 的俯视重排仍使用 `fit_transform`（比例 1.0），
  与原行为一致。
- **`STANDARD` 形式**：`scale` 应用到本命令重排的三个视口（`viewports[0]` 顶视、
  `viewports[1]` 前视、`viewports[2]` 右视）；三视口同一比例、各自仍居中于 clip。
- 应用层再次校验 payload 的 `scale`（直接构造 `CommandPayload::DrawingView` 绕过解析器时
  同样得到 `drawing.view_scale` 拒绝）。

## 4. 负载与实现位置

- `crates/cad-app/src/command_payload.rs`：`CommandPayload::DrawingView(String)` 改为
  `CommandPayload::DrawingView(crate::DrawingViewInput)`；`DrawingViewInput { direction, scale }`
  定义在 `crates/cad-app/src/app_drawing_view.rs` 并从 `crates/cad-app/src/lib.rs` 导出。
- `crates/cad-app/src/app_drawing_view.rs`：新增 `fit_transform_scaled` 与 `DrawingViewInput`；
  `draw_view`/`draw_standard_views` 读取并校验 payload 的 `direction`/`scale`；默认路径仍走
  `fit_transform`。
- `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`：`drawview_argument`
  解析 `<DIR>` 或 `<DIR> SCALE <factor>`；新增构造点全部改为携带 `scale: 1.0` 的输入结构。
- 前端 `apps/desktop-ui/src/domains/drawing/view-palette.ts`：`ViewPaletteItem` 增加 `direction`
  字段（保留既有 `command` 作为默认命令）；新增 `viewPaletteCommand(direction, scaleText)`：
  - 空/省略比例 → `DRAWVIEW <DIR>`；
  - 正有限数且 `≤ 1000` → `DRAWVIEW <DIR> SCALE <k>`（`Number` 规范化，`2` 保持 `2`、
    `0.5` 保持 `0.5`、`2.50` → `2.5`）；
  - 非数字 / 非有限 / `≤0` / `>1000` / 空方向 → `null`。
- 前端 `apps/desktop-ui/src/domains/drawing/ViewPalette.tsx`：新增「视图比例 / View scale」数字
  输入（默认 `1`、`type="number"`、`step="any"`）；标准视图按钮通过
  `viewPaletteCommand(item.direction, scaleText)` 组装命令；本地校验失败时显示
  `drawing.view_palette.scale_invalid` 错误并且**不派发**命令。
- i18n：新增 `drawing.view_palette.scale_label`、`drawing.view_palette.scale_invalid`，`zh-CN`
  与 `en` 两目录成对。
- CSS：`apps/desktop-ui/src/domains/drawing/drawing-view-palette.css` 增加比例输入与本地错误
  的 scoped 规则（所有选择器仍以 `.drawing-view-palette` 开头）。

## 5. 测试

- `crates/cad-app/tests/drawing_projected_view.rs`：
  - 既有构造点改为 `DrawingViewInput { direction, scale: 1.0 }`，既有断言不改。
  - 新增 `drawview_front_scale_scales_only_the_side_viewport_and_keeps_centering`：`SCALE 2` 与
    `SCALE 0.5` 只用新侧视口比例变化（存储矩阵对角项分别 ×0.5 / ×2），俯视视口矩阵逐位不变，
    侧视口仍居中原 clip 中心，投影副本坐标与默认命令逐项相同。
  - 新增 `drawview_standard_scale_scales_all_three_viewports_and_keeps_centering`：`STANDARD SCALE 2`
    三个视口全部按比例缩放并各自居中，副本坐标不变。
  - 新增 `drawview_refuses_an_out_of_range_scale_by_name`：`0`、`-1`、`NaN`、`inf`、`1000.5`
    返回 `drawing.view_scale` 且不改变图纸视口；`1000` 被接受。
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs`：
  新增 `drawview_scale_argument_accepts_the_optional_scale_and_refuses_bad_forms`，覆盖
  `FRONT SCALE 2`、`STANDARD SCALE 0.5`、大小写不敏感、`1000` 边界、非法比例、多余/缺失 token、
  未知方向词保留。
- `apps/desktop-ui/test/view-palette.test.ts`：新增 `viewPaletteCommand` 各种比例文本（空、
  `2`、`0.5`、`2.50`、`1e3`）与非法返回 `null`；新增“每一行默认命令与其方向一致”断言。
- `apps/desktop-ui/test/drawing-view-palette.test.ts`：i18n key 清单加入两个新键；组件源断言
  更新为 `viewPaletteCommand(item.direction, scaleText)`、比例输入（number/step any）、
  本地错误文案与「`command === null` 时 `return` 在 `run` 之前」；标题从“不新增 i18n key”改为
  “只引用其目录键与既有命令通道”。
- 其它引用 `DRAWVIEW` 命令字符串的测试（ribbon、help、command-domain 等）不受影响：默认命令
  字符串保持原样。

## 6. 待主控验证命令（全部 NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r98-viewscale

# Rust 契约测试（NOT RUN）
cargo test -p cad-app --test drawing_projected_view --locked
cargo test -p cad-ui-core drawview_ --locked
cargo test -p cad-app --locked -- drawing_projected_view
cargo test -p cad-ui-core --locked -- drawview_scale_argument_accepts_the_optional_scale_and_refuses_bad_forms

# 前端测试（NOT RUN）
(cd apps/desktop-ui && node --test test/view-palette.test.ts test/drawing-view-palette.test.ts)
(cd apps/desktop-ui && npm test)

# 样式/门禁（NOT RUN）
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

## 7. 证据与风险

- 本轮本地**未运行**任何编译、测试、格式化、clippy、i18n 或截图命令；上列命令全部 **NOT RUN**，
  需主控执行后才能声称通过。
- 没有真实 GPU / 浏览器 / UI 运行证据；View Palette 比例输入的 DOM 行为仅由源码契约测试
  描述（尚未运行）。
- 比例下界按规格取 `(0, 1000]`：极小正数（如 `1e-300`）会让 `1/paper_per_model` 溢出，后续
  数据库布局校验会以 `layout.non_finite_viewport` 拒绝；这不是本轮要求的范围，作为已知数值
  边界记录。
- 既有存储字段名 `model_to_paper` 与实际 **paper→model** 语义的命名差异见 §2；本轮未改字段名
  或格式，以免破坏第 97 轮行为与持久化。
