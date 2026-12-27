# 验证记录：机械设计域第 180 轮 — `DETAILVIEW ... [SCALE <factor>]` 可选局部视图比例（lane `detailviewscale`）

分支：`solidworks/r180-detailviewscale`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r180-detailviewscale`，基于 main `453a38f41`，
含第 179 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无插件/依赖、无新诊断码（沿用
`drawing.detail_created` / `drawing.detail_approx` / `drawing.detail_empty` 等既有码）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（721 → 770 行） | `parse_detailview_argument` 支持四种边界后的可选 `SCALE`；新增 `split_detail_scale`（大小写不敏感定位 `SCALE`、要求恰有一个有限 `(0, 1000]` 因子）；RECT/圆分支先剥离 SCALE 再按词数+数值校验；更新文档；调用 `cad_app::DetailViewInput::SCALE_MAX` |
| `crates/cad-ui-core/src/session/drawing_arguments/detail_poly_argument.rs`（22 → 32 行） | `parse_detail_poly_argument(words, text, scale)` 加 `scale` 参数并写入 `DetailViewInput::Poly { vertices, scale }`；错误文案追加 `, optionally followed by SCALE <factor>`（旧子串保持） |
| `crates/cad-ui-core/src/session/drawing_arguments/detail_ellipse_argument.rs`（33 → 43 行） | `parse_detail_ellipse_argument(words, text, scale)` 同上；`ELLIPSE` 4/5 值后接可选 SCALE |
| `crates/cad-app/src/app_drawing_detail.rs`（991 → **985 行**，≤1000） | `DetailViewInput` 四变体加 `scale: Option<f64>`（Circle/Rect/Poly 同行追加，Ellipse 加一行）；match 规则加 `..`；`detail_scale(&input)?` 校验；详情视口变换改调 `detail_fit_transform((fit_min,fit_max),(detail_min,detail_max),scale)`；其余边界/标记/标签/图层/诊断不变 |
| `crates/cad-app/src/app_drawing_detail_curves.rs`（514 → 609 行） | 新增 `pub const DETAIL_SCALE_MAX = 1000.0`、`impl DetailViewInput { pub const SCALE_MAX; pub(crate) fn scale(&self) -> Option<f64> }`、`detail_scale(input) -> CadResult<f64>`（宿主再校验，拒绝码 `drawing.detail_argument`）、`scale_detail_transform(transform, factor, center)`、`detail_fit_transform(model, clip_bounds, scale)` |
| `crates/cad-app/src/tests/drawing/detail_scale.rs`（新增，473 行，8 个 `#[test]`）+ `crates/cad-app/src/tests/drawing/mod.rs`（注册 `mod detail_scale;`） | 见 §4 |
| `crates/cad-app/tests/drawing_detail_view.rs`（711 → 768 行） | 旧 5 处 `DetailViewInput` 构造加 `scale: None`；新增 `a_scaled_detail_view_transform_survives_save_and_reinstall` |
| `crates/cad-app/src/tests/drawing/detail*.rs`、`multisheet.rs`、`sheet_view_region.rs` | 既有 `DetailViewInput` 构造点加 `scale: None`（共 34 处）；无断言放宽 |
| `crates/cad-ui-core/src/session/tests/tests_commands/detail_arguments.rs`（+3 个新测试）、`detail_poly_arguments.rs`、`detail_ellipse_arguments.rs` | 既有期望结构加 `scale: None`；新测试覆盖四形式带 SCALE、非法因子/重复/缺值/多值/未知 token/数值个数 |
| `apps/desktop-ui/src/domains/drawing/detail.ts`（55 → 84 行） | 新增 `DETAIL_SCALE_MAX = 1000`、`detailScale(value?)`；`detailViewCommand`/`detailRectCommand`/`detailPolyCommand` 加可选末参 `scale`（未传/空串/纯空白 → 无 `SCALE`；合法 → ` SCALE <数值>`；非法 → `null`） |
| `apps/desktop-ui/src/domains/drawing/DetailPanel.tsx`（138 → 160 行） | 新增 `const [scale, setScale] = useState('');` 与“比例（SCALE）”数字输入（空=自动适配）；三组 apply 前用 `detailScale(scale) === null` 本地报 `drawing.detail_panel.scale_invalid`，并把 scale 传入三个 helper |
| `apps/desktop-ui/test/detail-scale.test.ts`（新增，177 行） | helper/面板源扫描/i18n 键测试；`detail-poly-panel.test.ts`、`detail-rect-panel.test.ts` 同步新调用与新 import；`pending-copy.test.ts` TOTAL_KEYS 11014 → 11016 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 新增 `drawing.detail_panel.scale`、`drawing.detail_panel.scale_invalid`（两目录成对，11014 → **11016** 键） |
| `AGENTS.md` | DETAILVIEW 句补可选 `SCALE <factor>`、范围与“只改 `viewports[1].model_to_paper`，不改变裁剪边界/标记/副本几何” |
| `docs/validation-mechanical-ui-r180-detailviewscale.md`（新增） | 本记录 |

`detail_ellipse_argument.rs` 等均在 ≤1000 行内；无 `part<数字>` 命名；TS 只用可剥离语法；无硬编码中文；
新 Rust 文案为英文。

## 2. 语法与拒绝文案

`DETAILVIEW <boundary> [SCALE <factor>]`：

- `<boundary>`：历史 `cx cy r`（圆，恰 3 个数值 token）、`RECT x1 y1 x2 y2`、`POLY x1 y1 x2 y2 ...`
  （`POLY` 之后到 `SCALE` 之前/末尾的数值 token，偶数且 ≥6）、`ELLIPSE cx cy rx ry [angle-deg]`
  （4 或 5 个数值）之一。`POLY`/`ELLIPSE`/`RECT` 关键字与 `SCALE` 大小写不敏感。
- `SCALE` 可在边界之后出现一次，必须紧跟且仅跟一个因子 token；因子须为有限数且
  `0 < factor <= 1000`（`DetailViewInput::SCALE_MAX`；宿主与前端同界）。
- 省略 SCALE = `scale: None`（自动适配，历史变换）；`SCALE 1` = `Some(1.0)`。
- 解析层错误统一前缀 `drawing.detail_argument`，原文案（含可选说明）：
  - 圆：`drawing.detail_argument: DETAILVIEW takes three finite model values (cx cy r), optionally followed by SCALE <factor>; got {text}`
  - RECT：`drawing.detail_argument: DETAILVIEW RECT takes four finite model values (x1 y1 x2 y2), optionally followed by SCALE <factor>; got {text}`
  - POLY：`drawing.detail_argument: DETAILVIEW POLY takes an even list of at least six finite model values (x1 y1 x2 y2 ...), optionally followed by SCALE <factor>; got {text}`
  - ELLIPSE：`drawing.detail_argument: DETAILVIEW ELLIPSE takes four or five finite model values (cx cy rx ry [angle-deg]) with rx > 0 and ry > 0, optionally followed by SCALE <factor>; got {text}`
  - SCALE 因子/形式（缺值、多值、非数字、0、负、NaN、inf、>1000、重复）：
    `drawing.detail_argument: DETAILVIEW takes an optional SCALE <factor> with one finite factor greater than 0 and at most 1000; got {text}`
- 拒绝示例均落在 `drawing.detail_argument`：重复 SCALE（`... SCALE 2 SCALE 3`）、`SCALE` 缺值/多值/
  非数字/0/负/NaN/inf/超界、未知关键字（如 `RECT ... FOO 2`，由边界分支拒绝）、`POLY 1 2 3 4 SCALE 2`
  仍不足 3 点、`POLY` 奇数个值、`ELLIPSE` 数值个数非 4/5（含 `SCALE` 后 4/5 个值之外的第六个）。
- 宿主再校验（直接 `CommandPayload::DetailView` 调用）：`drawing.detail_argument: the detail view scale must be finite, greater than 0 and at most 1000; got {scale}`；在任何写入前返回错误。

## 3. 变换缩放公式与默认等价（重要：存储方向）

`fit_transform` 返回并存入 `PaperViewport::model_to_paper` 的矩阵实际是 **paper → model** 映射
（`crates/cad-representation/src/layout/view.rs` 的 `parse_stored_view` 注释与 `viewport_transform`
取逆得到 model→paper；`DRAWVIEW ... SCALE` 的 `fit_transform_scaled` 也按此约定把存储对角除以
factor）。因此“因子乘到 model→paper 变换、围绕视口纸张中心缩放”在存储矩阵上等价于：

设存储变换 `T(p) = M p + t`（`M` 为 2×2 线性块，`t` 为平移列），纸张中心
`c = ((detail_min.x + detail_max.x)/2, (detail_min.y + detail_max.y)/2)`，factor 为 `f`：

- `M' = M / f`（即存储矩阵 `[0][0]`、`[0][1]`、`[1][0]`、`[1][1]` 乘 `1/f`）
- `t' = T(c) - M' c`（保持纸张中心映射到同一模型锚点）
- 等价于 `T'(p) = T(c + (p - c)/f)`；model→paper 映射 `T'^{-1}` 的线性部分乘 `f`，
  纸张中心不动，模型点在纸面上的偏移（相对 `c`）乘 `f`，即详情内容在纸张上按 factor 放大/缩小。

`scale_detail_transform(transform, factor, center)` 实现上述公式；`f == 1.0` 直接返回原变换。
`detail_fit_transform` 先对 `(fit_min,fit_max)` 与 `(detail_min,detail_max)` 调用历史
`fit_transform`，仅当 `scale != 1.0` 时应用 `scale_detail_transform`；`scale == 1.0` 与 `None`
都走同一历史 `fit_transform` 结果，矩阵逐位相同（测试 ① 以 `fit_transform` 手工期望 + `to_bits`
验证）。

- 中心点：新详情视口自身的纸张 clip 中心，即 `fit_transform` 的 clip 参数 `(detail_min, detail_max)`
  的中点。`viewports.len() == 1` 时 `detail_min..detail_max = ((right_min, min_y), (max_x, max_y))`；
  已有第二视图时取 `((right_min, min_y), (max_x, second_bottom))`（右带下半）。
- 只改 `viewports[1].model_to_paper`（新建详情视口）；父视图 `viewports[0]` 的变换/clip/override、
  `DETAIL_` 层实体（边界、裁剪副本、`DETAIL A` 标签）、`DETAILMARK_` 层父标记、图层 override、
  `clip`、`completeness`、诊断 `drawing.detail_created` 文案全部不变。
- `None` 与 `Some(1.0)` 与旧变换逐位相同（条件跳过缩放，且 `f == 1.0` 的 helper 原样返回）；
  `viewports[1].clip` 不变（缩放只经视口变换渲染，不改裁剪边界）。

## 4. 新测试（`crates/cad-app/src/tests/drawing/detail_scale.rs`，8 个）

Fixture 复制 `detail.rs`：layer 0、外框 100×60 四条 LINE、内部 10×10 方形（70..80 × 35..45）、
横线 y=45；`MakeDrawing` 后以 `CommandPayload::DetailView(DetailViewInput { ..., scale })` 直接调用命令。
辅助：`scaled(input, scale)`、`with_detail`、`assert_same_matrix`（`to_bits`）、`clip_center`、
`layer_keys`、`assert_scaled_preserves_geometry`。

| 测试 | 断言 |
|---|---|
| ① `omitted_scale_and_unit_scale_keep_the_historical_transform_bit_for_bit` | 用 `layout_view_region`+`two_band_split`+`fit_transform` 手工算历史圆详情期望矩阵；`None` 与 `Some(1.0)` 的 `viewports[1].model_to_paper.matrix` 与该期望 `to_bits` 逐位相等；两者彼此逐位相等；`viewports[0]`、`viewports[1]` 除变换外全部字段、全部实体、全部图层名/可见性一致；诊断 `drawing.detail_created` 文案不含 `scale`（大小写不敏感） |
| ② `detail_scale_two_enlarges_the_viewport_about_its_paper_centre` | 圆边界 factor 2：存储矩阵 2×2 线性块 == 默认 /2（误差 < 1e-12）、第 2/3 行不变；纸张中心 `apply_point` 与默认一致；`inverse()` 把测试模型点映射为相对中心 2 倍的纸张偏移；父视口、clip、layer_overrides、completeness、全部实体（`DETAIL_`/`DETAILMARK_`/`DETAIL A` 标签）、图层表、revision、outcome objects 数、诊断文案与默认完全相等；`DETAIL A` 标签与 `DETAILMARK_` 层仍存在 |
| ③ `detail_scale_half_shrinks_the_viewport_about_its_paper_centre` | factor 0.5 对圆边界与旋转椭圆边界（rx 18、ry 14、30°）走同一断言：存储线性块 == 默认 ×2，纸张偏移 == 默认 ×0.5，中心不动，几何/裁剪/标签/标记不变 |
| ④ `all_four_boundaries_accept_a_scale_factor` | Circle、Rect、Poly（凹六边形）、旋转 Ellipse 四种边界各以 `Some(2.0)` 调命令：全部成功、viewports=2、父视口/clip/override/实体/标签/标记与各自默认一致、变换按 §3 缩放 |
| ⑤ `invalid_detail_scale_factors_are_refused_without_writing` | `0.0`、`-0.0`、`-1.0`、`NaN`、`inf`、`-inf`、`1000.1` 直接 `CommandPayload::DetailView`：错误含 `drawing.detail_argument`；revision、实体数、图层数、图层表、viewports（仍 1）与调用前一致，无 `DETAIL_`/`DETAILMARK_` 图层 |
| ⑥ `scaled_detail_undoes_in_one_step` | `scale Some(2.0)` 后 revision +1、viewports=2；`UNDO` 一步后实体数/图层数恢复、viewports=1、父视口矩阵恢复、无 `DETAIL_`/`DETAILMARK_` 图层 |
| ⑦（§4 表外）集成测试 `a_scaled_detail_view_transform_survives_save_and_reinstall`（`crates/cad-app/tests/drawing_detail_view.rs`） | `Circle { scale: Some(2.0) }` 后快照/重装：viewports=2，重开后的 `viewports[1].model_to_paper.matrix` 与保存前逐位相等（`==`） |
| ⑧（语法）`detail_arguments.rs` 新 3 测试 | 四种边界带 `SCALE 2`/`scale 0.5`/`Scale 1000` 等解析为 `scale: Some(...)` 精确值；`ELLIPSE` 带角度+SCALE、省略 SCALE 为 `None`；20 个非法形式（因子 0/负/NaN/inf/1000.1、缺值/多值/非数字/重复、未知关键字、POLY 不足/奇数、ELLIPSE 第六值）全部 `drawing.detail_argument:` + `got {text}`；带 SCALE 的四种参数在空白会话到达 sheet gate（`drawing.no_sheet`/`drawing.no_view`），`SCALE 0` 仍被解析层拒绝 |

## 5. 旧测试同步（未放宽）

- `DetailViewInput` 构造点全仓加 `scale: None`（测试夹具 34 处、集成测试 5 处、语法测试期望 16 处），
  不改变既有断言语义。
- 语法既有错误文案断言保持：旧子串
  `DETAILVIEW takes three finite model values` / `DETAILVIEW RECT takes four finite model values` /
  `DETAILVIEW POLY takes an even list of at least six finite model values` /
  `DETAILVIEW ELLIPSE takes four or five finite model values (cx cy rx ry [angle-deg]) with rx > 0 and ry > 0`
  仍逐字包含在更新后的文案中（仅在后面追加 `, optionally followed by SCALE <factor>`）。
- 圆边界词数收紧：旧实现只数数值 token，`DETAILVIEW 1 2 3 extra` 会被接受；现要求边界部分恰 3 个 token
  （未带 SCALE 时即 3 个），未知尾随 token 按 `drawing.detail_argument` 拒绝——这是规格要求的
  “未知关键字拒绝”，未发现既有测试依赖旧宽松行为。
- `drawing.detail_created` / `drawing.detail_approx` 消息逐字未改（新测试断言消息不含 scale）。
- 前端既有测试：`detail-poly-panel.test.ts` 的 `detailPolyCommand(polyText)` 源扫描断言更新为
  `detailPolyCommand(polyText, scale)`、import 行加 `detailScale`；`detail-rect-panel.test.ts` 的
  `detailRectCommand(rectX1, rectY1, rectX2, rectY2)` 更新为多传 `scale`、import 行加 `detailScale`；
  `pending-copy.test.ts` 的 `TOTAL_KEYS` 与测试标题 11014 → 11016。其它断言（按钮数、单 ipc、无硬编码 CJK、
  错误/提示模式）保持原样。
- 前端 `ARGUMENT_COMMANDS`/语法表：`DETAILVIEW` 只出现在 `src/commands/command-domains.ts` 的域过滤表，
  不在前端命令参数语法表，因此无其它语法快照需要同步；`command-domains.ts` 不改。

## 6. 前端

- `detailScale(value?)`：`undefined`/空串/纯空白 → `''`（无 SCALE）；数字或可解析字符串 → 校验
  `Number.isFinite && > 0 && <= 1000` 后返回 `String(number)`（例如 `' 0.5 '` → `'0.5'`、`'1e2'` →
  `'100'`）；非有限/≤0/>1000/非数字 → `null`。
- 三个 helper 的 `scale` 为可选末参：缺失/空 → 历史完整命令行逐字不变；合法 → 末尾追加
  ` SCALE <数值>`（只 append，原有坐标/边界数字格式化不变）；非法 → `null`（面板在派发前本地报错）。
- 面板新输入用既有 `drawing-fields__coord` 样式与 `type="number" step="any"`；state 默认 `''`；
  三组 apply 共用 `detailScale(scale) === null` 前置检查，失败走 `run(null, t('drawing.detail_panel.scale_invalid'))`
  （复用既有 `error`/`notice` 行与单 `cad_command` 通道）；成功时把 scale 传入 helper。
- i18n 新键（两目录）：`drawing.detail_panel.scale`（zh `比例（SCALE，留空自动适配）` / en
  `Scale (SCALE, blank = automatic fit)`）、`drawing.detail_panel.scale_invalid`
  （zh `比例无效：需要大于 0 且不超过 1000 的有限数值，或留空使用自动适配。` / en
  `The scale is invalid: enter a finite number greater than 0 and at most 1000, or leave it blank for the automatic fit.`）；
  键总数 11014 → **11016**；`pending-copy.test.ts` 同步。

## 7. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --lib detail_scale --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-ui-core --lib detail --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

## 8. 风险点

- **矩阵方向**：lane 提示中的公式（线性部分 ×f、平移 `f*(t-c)+c`）假定存储矩阵为 model→paper；
  实际 `PaperViewport::model_to_paper` 存的是 paper→model（`fit_transform` 的
  `model_per_paper = 1/paper_per_model`，`viewport_transform` 取逆得到 model→paper，`DRAWVIEW SCALE`
  也是存储对角 ÷ factor）。本 lane 按实际方向实现（存储线性 ÷f、中心不动），用户可见语义
  “SCALE 2 在纸张上放大 2 倍”与 `fit_transform_scaled` 一致。若主控预期按字面 ×f（即 SCALE 2
  反而缩小），只需把 `scale_detail_transform` 的 `inverse = 1.0/factor` 改为 `factor` 并同步测试，
  但会与 `DRAWVIEW SCALE` 及表示层方向相反。
- **存储矩阵的 2×2 线性块**：公式按一般仿射（含交叉项）缩放全部 4 个元素；`fit_transform` 只产生
  对角块，因此交叉项保持 0。z 行/列未动（2D 平面，`fit_transform` z 行恒为 identity 行）。
- **浮点中心**：`detail_min..detail_max` 可能不是关于纸张对称的整数值；中心用 `(min+max)*0.5`
  与 `fit_transform` 内部 `paper_center` 的 `(clip_min + clip_max) * 0.5` 逐字一致；缩放断言用 1e-9/1e-12
  容差（除 None/1.0 的逐位相等断言）。
- **未运行编译/测试/rustfmt**：新测试文件 `detail_scale.rs`（473 行）、`detail_arguments.rs` 追加测试、
  前端 `detail-scale.test.ts` 与 `DetailPanel.tsx` 的格式可能需主控 `cargo fmt --all` / 修整；
  重点核对 `DetailViewInput::SCALE_MAX` 跨 crate 可见性（`impl` 在 `app_drawing_detail_curves.rs`），
  以及 `drawing.layer(...)`、`source.drawing()` 等测试 API 在本仓库版本的实际可用性。
- **旧圆语法收紧**：见 §5（未知尾随 token 由接受变拒绝）；若隐藏夹具存在 `DETAILVIEW 1 2 3 extra`
  期待成功，会失败，需按本规格确认其应被拒绝。
- **面板**：比例输入在圆形字段之前，作用于三组 apply（圆/矩形/多边形）；椭圆只能通过命令行带 SCALE
  （面板原本无椭圆输入，未新增）。`detailScale` 用 JS `Number()` 解析，十六进制等可解析字符串也会被接受
  （与既有 `modelNumber` 行为一致），主控可按需收紧。
- **诊断文案**：`drawing.detail_created` 未包含 scale（建议与旧断言一致）；新测试断言不含 `scale` 字样。
