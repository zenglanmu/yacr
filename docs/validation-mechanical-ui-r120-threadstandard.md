# 第 120 轮机械设计域：`HOLE ... THREAD M3|M4|M5|M6|M8|M10|M12|M16|M20` 标准公制粗牙螺纹

分支：`solidworks/r120-threadstandard`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r120-threadstandard`，基于 main
`7da9d5e4c`，含第 117 轮 `HOLE ... THREAD <nominal>` 与第 119 轮全部工作）。

**本 lane 的编译、测试、check、clippy、fmt、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。本 lane 只对两个 i18n JSON 做过 `json.load` 解析自检，不是行为证据。

## 范围

- `HOLE` 的 `THREAD` 值新增 9 个标准公制粗牙螺纹名（大小写不敏感，规范化为大写）：
  `M3`、`M4`、`M5`、`M6`、`M8`、`M10`、`M12`、`M16`、`M20`。
- 标准名同时写入 `thread_standard = Some("M6")` 与 `thread_nominal = Some(6.0)`；宿主校验
  **底孔钻径**（主孔 `diameter` 必须等于标准表中该规格的底孔钻径，容差 `1e-6`），不匹配以
  新稳定码 `hole.thread_standard` 拒绝、零写入。
- 数值 `THREAD <nominal>` 行为完全不变（`thread_standard = None`，无底孔校验）。
- 切削几何、构造圆（半径 `nominal/2`、圆心/法向/构造属性）、`hole.thread` 成功诊断、
  `hole.thread_diameter`、`hole.applied`、事务/撤销均不变。
- 无 schema / `.ymodel` minor 变化：`thread_standard` 只存在于进程内 `HoleInput`，
  不持久化；未新增命令名。
- 未改 assembly、约束栈、`app_hole/face_region.rs`、其它面板、其它 i18n 命名空间、依赖、
  patch、`crates/cad-host`（grep `THREAD` 无 HOLE 镜像测试需同步）。
- 契约测试是合成夹具 + fake modeler；无真实内核 / GPU / 渲染 / 真机 / GUI 交互 / 视觉证据。

## 标准表（唯一权威：Rust `crates/cad-app/src/app_hole/thread.rs`）

ISO 公制粗牙（公称直径 mm、螺距 mm、底孔钻径 mm）：

| 名称 | 公称直径 | 螺距 | 底孔钻径 |
|---|---|---|---|
| M3 | 3.0 | 0.5 | 2.5 |
| M4 | 4.0 | 0.7 | 3.3 |
| M5 | 5.0 | 0.8 | 4.2 |
| M6 | 6.0 | 1.0 | 5.0 |
| M8 | 8.0 | 1.25 | 6.8 |
| M10 | 10.0 | 1.5 | 8.5 |
| M12 | 12.0 | 1.75 | 10.2 |
| M16 | 16.0 | 2.0 | 14.0 |
| M20 | 20.0 | 2.5 | 17.5 |

- Rust `app_hole/thread.rs` 的 `METRIC_THREADS: [MetricThread; 9]` 是宿主校验的唯一来源
  （`name`/`nominal`/`pitch`/`tap_drill`；`pitch` 仅文档化，不参与校验）。
- 语法层 `crates/cad-ui-core/src/session/commands/hole_grammar.rs` 的
  `METRIC_THREAD_NAMES: [(&str, f64); 9]` 是名称 → 公称直径的镜像（解析时 `cad-ui-core`
  不能访问 `cad-app` 私有模块 `app_hole`）；它只决定 `thread_nominal` 与规范化名，
  底孔/螺距校验只在宿主。
- 前端 `apps/desktop-ui/src/domains/mechanical/hole.ts` 的 `METRIC_THREADS` 是面板与本地
  校验的镜像（`name`/`nominal`/`tapDrill`）；三处数值必须一致，由测试分别钉住。
- 语法层前端 `apps/desktop-ui/src/commands/argument-hole-grammar.ts` 的
  `METRIC_THREAD_NAMES` 只列名称用于本地 token 语法。

## 语法（`hole_grammar.rs` / `argument-hole-grammar.ts`）

```text
HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
HOLE POINT <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
HOLE FACE <diameter> <depth|THROUGH> [CBORE <diameter> <depth> | CSINK <diameter> <angle>] [THREAD <nominal|standard>]
```

- `THREAD` 值 token：
  - 数值：沿用既有 `parse_signed_decimal` + 有限/正/`<= 1_000_000` 语义，
    `thread_nominal = Some(n)`、`thread_standard = None`；行为不变。
  - 标准名：`M3|M4|M5|M6|M8|M10|M12|M16|M20`，**大小写不敏感**（`m6` 接受），
    规范化为大写 `M6`；解析为 `thread_nominal = Some(公称直径)`、
    `thread_standard = Some("M6")`。标准名不经过数值长度上限（表内公称都 `<= 20`）。
  - 未知 `M…` 或其它非数值 token（`M7`、`M0`、`M6x1`、`xyz` 等）→ `hole.thread`，
    消息：
    `hole.thread: HOLE THREAD takes a positive finite nominal diameter or a standard metric
    thread M3, M4, M5, M6, M8, M10, M12, M16 or M20; got <text>`。
  - `THREAD` 仍必须在最后（三种形式、`CBORE`/`CSINK` 之后）；缺值、多 token、错序、
    `CBORE`+`CSINK` 组合规则不变（`hole.invalid_payload`）。
- 前端 `argument-hole-grammar.ts`：`THREAD` 值 token 允许 `isPositiveDecimal` 或
  标准名（`toUpperCase` 后匹配 9 个名字），未知 token 拒绝；token 计数逻辑不变
  （`THREAD` + 1 值，rest 长度 2 或 5）。

## 载荷（`crates/cad-app/src/command_payload/payload_extra/hole.rs`）

`HoleInput` 新增 additive 字段（无 serde derive，无 wire/持久化影响）：

```rust
pub thread_standard: Option<String>
```

- 标准名为规范大写（如 `Some("M6".to_string())`）；数值 `THREAD` 或无 `THREAD` 为 `None`。
- **注意**：`HoleInput` 原派生 `Copy`，加入 `Option<String>` 后改为
  `#[derive(Debug, Clone, PartialEq)]`（不再 `Copy`）。相应最小调整：
  - `app_hole.rs`：`CommandPayload::Hole(input) => input.clone()`；
    `face_cutters::validate_features(input.clone())`（保持借用后的 `input` 可用）；
    `thread::validate_thread(&input)` 改为借引用；
  - 测试中唯一复用同一 `HoleInput` 变量的 `hole.rs` `before_input` 改为前三次
    `before_input.clone()`、最后一次移动。
- 全部 `HoleInput { ... }` 完整字面量构造点已补 `thread_standard: None`（除新增测试外）：
  语法层 `hole_grammar.rs` 三处；测试 `hole.rs`、`hole_point.rs`、`hole_point_z.rs`、
  `hole_face.rs`、`hole_thread.rs`、`hole_arguments.rs`、`hole_thread_arguments.rs`。
  `hole_face_features.rs` / `hole_face_region.rs` 的构造都使用 `..face_hole(...)`
  结构体更新，无需补字段，未改。测试断言未放宽。

## 宿主校验（`crates/cad-app/src/app_hole/thread.rs`，切削前、零写入）

调用点：既有 `thread::validate_thread(&input)`（在 payload 形态/坐标/直径/深度/特征校验
之后，选择、模型器、事务之前）。

顺序与稳定码：

1. `thread_standard = Some(name)`：在标准表中解析（大小写不敏感）。
   - 未知/损坏字符串（手工 payload 的 `M7`、`bogus` 等）→
     `hole.thread: unknown standard metric thread `<name>`; expected M3, M4, M5, M6, M8,
     M10, M12, M16 or M20`（防御，零写入）。
   - 主孔 `diameter` 与该标准底孔钻径不相等（`(diameter - tap_drill).abs() > 1e-6`）→
     `hole.thread_standard: <NAME> needs the <tap:.2> tap-drill hole diameter, got <diameter:.2>`。
     例：`HOLE 0.5 0.5 4.5 0.5 THREAD M6` →
     `hole.thread_standard: M6 needs the 5.00 tap-drill hole diameter, got 4.50`。
   该检查在 `hole.thread_diameter` **之前**：例如直径 9 + `THREAD M8`（9 ≠ 6.8，且 9 > 公称 8）
   得到 `hole.thread_standard`，而不是 `hole.thread_diameter`（测试钉住顺序）。
2. 既有 `thread_nominal` 校验照旧：非有限/≤0 → `hole.thread`；`> 1_000_000` →
   `hole.thread`；`nominal <= 主孔 diameter` → `hole.thread_diameter`。
   标准表的公称恒大于底孔（例如 M6：6 > 5），所以合法标准不会触发 `hole.thread_diameter`；
   数值 `THREAD` 仍走该检查。
3. 其他不变：构造圆半径 `nominal/2`（标准名用表内公称）、`hole.thread` 成功诊断文本
   `cosmetic thread Ø<nominal> (construction circle) at the hole top`（如 `Ø6`）、
   圆心/法向/构造属性/事务/一步撤销/`outcome.objects = [body, circle]` 均不变。
4. `CBORE`/`CSINK` 大口径不参与底孔校验：`HOLE 0.5 0.5 5 2 CBORE 8 0.2 THREAD M6` 成功
   （沉孔 8 不是主孔直径），主孔直径仍须等于 5.0。
5. 数值 `THREAD 6`：`thread_standard = None`，**无底孔校验**（例如主孔 4 也可成功），
   仅 `nominal > 主孔直径` 与既有数值范围检查不变。

## 前端（`apps/desktop-ui`）

- `src/domains/mechanical/hole.ts`：
  - 新增 `export interface MetricThread`、`export const METRIC_THREADS: readonly MetricThread[]`
    （M3..M20，`name`/`nominal`/`tapDrill`，与 Rust 表一致）与
    `export function metricThread(value: string)`（trim + 大写查找，未命中返回 `null`）。
  - `holeCommand` 的第 10 参 `thread?: string | number | null`：
    - 空/空白/`null`/`undefined` → 不写 `THREAD`；
    - trim 后命中标准名 → 先本地校验 `Math.abs(d - standard.tapDrill) <= 1e-6`，不匹配返回
      `null`；匹配则追加 ` THREAD <标准名大写>`（如 `THREAD M6`）；不要求本地校验 CBORE/CSINK；
    - 非标准名 → 沿用数值语义（`finite`、有限正数、`> 主孔直径`），否则 `null`。
- `src/domains/mechanical/HolePanel.tsx`：
  - 新状态 `standardThread` 默认 `''`；新增 `<select>`（标签 `t('hole.standard_thread_label')`）：
    空值选项 `t('hole.standard_thread_custom')`（自定义），随后 M3..M20 来自 `METRIC_THREADS`。
  - onChange：写 `standardThread`；选标准时 `setThread(standard.name)` 并把主孔直径输入设为
    `setDiameter(String(standard.tapDrill))`（如 M6 → `5`）；选空值（自定义）时清
    `setThread('')`、`standardThread=''`；直径保持用户当前值不变由用户自由编辑。
  - 螺纹输入改为 `type="text"`（可手输数值或标准名）；用户仍可手改直径与螺纹字段。
  - 本地错误键优先级延伸：基础无效 → `hole.invalid`；CBORE → `hole.invalid.cbore`；
    CSINK → `hole.invalid.csink`；`thread.trim() !== ''` 时若 `metricThread(thread) !== null`
    则 `hole.thread_standard_invalid`（标准名但直径/公称不匹配），否则 `hole.thread_invalid`；
    其余 `hole.invalid`。`blank = command === null` 仍控制按钮 `disabled={blank || busy}`。
  - 仍只有 1 处 `invoke('cad_command', { command })`，宿主拒绝原样显示；未新增 IPC/命令名。
- `src/commands/argument-hole-grammar.ts`：`THREAD` 值允许标准名（大小写不敏感）或正数；
  未知 token 拒绝；`THREAD` 必须最后。

## i18n（`crates/cad-ui-core/i18n/zh-CN.json` / `en.json` 成对）

- 新增：
  - `hole.standard_thread_label`：zh “标准螺纹” / en "Standard thread"
  - `hole.standard_thread_custom`：zh “自定义” / en "Custom"
  - `hole.thread_standard_invalid`：zh “标准螺纹需要对应的底孔直径（M6 → 5.0）。” /
    en "A standard thread needs its tap-drill hole diameter (M6 → 5.0)."
- 更新 `hole.hint`、`hole.point_hint`、`hole.face_hint`（两目录）：列出
  `THREAD <nominal|standard>` 与 M3..M20 标准名、底孔钻径要求，并说明标准螺纹只确定
  底孔钻径与公称装饰，不是标准孔体。
- TS/TSX 无硬编码中文；未使用 `enum`/`namespace`/参数属性；相对导入带 `.ts`/`.tsx`。

## 测试（全部 NOT RUN）

### Rust 语法（`crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`）

- 既有测试的 `HoleInput` 字面量与 `base()` 补 `thread_standard: None`；断言未放宽。
- 新增 `hole_thread_parses_standard_metric_threads_on_all_three_forms`：显式/`POINT`/`FACE`
  三形式 × `THREAD M6`（含 `m6`/`through thread m6`/`CBORE`/`CSINK`/`M8`/`M20`），断言完整
  `HoleInput`（`thread_nominal = Some(公称)`、`thread_standard = Some("M6"|"M8"|"M20")`）。
- 新增 `hole_thread_numeric_value_still_has_no_thread_standard`：`THREAD 6` 数值仍
  `thread_standard = None`。
- 新增 `hole_thread_refuses_unknown_standard_names_as_hole_thread`：`M7`、`M0`、`M6x1`、
  `xyz` 等三形式 + CBORE 后 → `hole.thread`，消息列出 9 个标准名并含 `got M7`。
- 新增 `hole_thread_standard_keeps_the_position_and_token_count_rules`：缺值/多余/错序/
  双向特征组合 → `hole.invalid_payload`。
- 既有 `hole_arguments.rs` 19 处字面量补 `thread_standard: None`。

### Rust 应用（`crates/cad-app/src/tests/drawing/hole_thread_standard.rs`，新增；注册 `tests/drawing/mod.rs`）

1. `hole_standard_thread_cuts_like_numeric_thread_and_adds_the_nominal_circle`：
   `HOLE 0.5 0.5 5 0.5 THREAD M6` 与数值 `THREAD 6` 的 fake modeler 调用序列完全相等；
   shell id 7、revision +1、实体数 +1；构造圆圆心 `(0.5,0.5,1.0)`、半径 `3.0`、构造属性；
   `outcome.objects == [BODY, circle]`；`hole.thread` 消息
   `cosmetic thread Ø6 (construction circle) at the hole top`；一次 UNDO 恢复原始体并移除圆。
2. `hole_standard_thread_works_for_the_point_and_face_forms`：`POINT`（选中点
   `(0.75,0.25,99.0)`，圆心取 XY + 体顶 z）与 `FACE`（20×20 顶面，face centroid
   `(10,10,1)`）各 `THREAD M6` 成功、半径 3.0、诊断含 `Ø6`。
3. `hole_standard_thread_accepts_all_nine_standards_at_their_tap_drill`：M3..M20 共 9 行
   用表内底孔钻径逐一成功；圆半径 = 公称/2；诊断含 `Ø<公称>`。
4. `hole_standard_thread_refuses_the_wrong_tap_drill_with_zero_writes`：M6+4.5、M6+6、
   M8+8、M8+9、M6+4 → `hole.thread_standard`，revision/实体数/undo/内核调用/圆均不变；
   并精确断言 M6+4.5 的消息；钉住底孔检查先于 `hole.thread_diameter`。
5. `hole_standard_thread_combines_with_cbore_and_csink_and_ignores_their_mouth`：
   主孔 5 + CBORE 8 + `THREAD M6` 成功（4 次调用、半径 3.0、诊断 `Ø6`）；CSINK 8/90°
   + `THREAD M6`（深度 2）成功。
6. `hole_standard_thread_tolerance_unknown_names_and_numeric_threads`：直径 5.0000005 在 1e-6
   容差内成功、5.00001 拒绝；手工 payload 的未知 `M7`/`bogus` → `hole.thread` 零写入；
   数值 `THREAD 6` + 主孔 4 成功（无底孔校验）；数值 `THREAD 6` + 主孔 6 →
   `hole.thread_diameter`。

### 前端（`apps/desktop-ui/test/mechanical-hole.test.ts`）

- 新增标准螺纹测试：`METRIC_THREADS` 9 行表值（名称/公称/底孔）与 Rust 表一致；
  `metricThread` 大小写/未知；`holeCommand` 标准名 → `THREAD M6`/小写规范化、M8/M20、
  底孔不匹配返回 `null`、CBORE/CSINK/POINT/FACE 组合、未知 `M7`/`M6x1` 拒绝、
  数值 `THREAD 6` 旧行为（无底孔校验）、空 thread 不写。
- `ARGUMENT_COMMANDS.HOLE.parse`：新增合法（`THREAD M6`、`thread m6`、`CBORE ... THREAD M6`、
  `POINT ... THREAD M8`、`FACE ... THREAD M20` 等）与拒绝（`M7`、`M6x1`、`M0`、多 token、
  `xyz` 等）。
- HolePanel 源码断言同步：新增 `standardThread` state、`<select>`、
  `t('hole.standard_thread_label')`/`t('hole.standard_thread_custom')`、
  `METRIC_THREADS.map`、`setStandardThread`、`setThread(standard.name)`、
  `setDiameter(String(standard.tapDrill))`、选空清 `setThread('')`、`type="text"`、
  `metricThread(thread) !== null` → `hole.thread_standard_invalid`；既有 `holeCommand`
  第 10 参/单次 `invoke('cad_command', { command })`/CBORE/CSINK/选择断言不变；
  `invalidKey` 正则更新为新三元分支。
- i18n 键清单加入 3 个新键；中英 `hole.hint` 断言含 `M20`；既有 `THREAD` 断言保留。
- 行数上限测试仍覆盖 `hole.ts`/`HolePanel.tsx`/`app_hole.rs`/`hole.rs`。

## 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-ui-core hole_thread_arguments --locked
cargo test -p cad-ui-core hole_arguments --locked
cargo test -p cad-app --lib hole_thread_standard --locked
cargo test -p cad-app --lib hole_thread --locked
cargo test -p cad-app --lib hole --locked
cargo check -p cad-ui-core --all-targets --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-ui-core -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)
(cd apps/desktop-ui && npm test)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
cargo test -p cad-host --locked   # 仅确认 HOLE 语法/payload 镜像无回归（grep 无 THREAD 镜像）
```

以上命令在本 lane 全部 NOT RUN；结果以主控实际输出为准（本 lane 未运行 cargo test/build/check、
npm、tsc、截图或其它门禁）。

## 边界与风险点

1. **仅 9 个公制粗牙规格**：`M3、M4、M5、M6、M8、M10、M12、M16、M20`；细牙、英制 UNC/UNF、
   管螺纹、螺距后缀（`M6x1`）均不支持并按 `hole.thread` 或 `hole.invalid_payload` 拒绝。
2. **标准名只校验底孔直径**：不校验螺距（表值仅文档化）、不校验螺纹深度、不校验公差/等级；
   不校验 CBORE/CSINK 口径；数值 `THREAD` 不做底孔校验。
3. **装饰圆仍非真实螺纹几何**：没有螺旋/牙型/小径；只是孔口顶面半径 `公称/2` 的构造圆。
4. **校验顺序**：标准表解析（`hole.thread`）→ 底孔钻径（`hole.thread_standard`）→
   `thread_nominal` 有限/正/上界（`hole.thread`）→ `nominal > 主孔直径`
   （`hole.thread_diameter`）。手工 payload 的 `thread_standard = Some` 且 `thread_nominal = None`
   仍返回 `Ok(None)`（不产生圆）；未知标准名先被 `hole.thread` 拒绝。
5. **`HoleInput` 不再 `Copy`**：若其它并行 lane 在合并后新增了完整 `HoleInput { ... }` 字面量，
   需要补 `thread_standard: None`；若复用 `HoleInput` 变量，需要 `.clone()`。
   `hole_face_features.rs`/`hole_face_region.rs` 未改（均为 `..face_hole(...)` 更新）；
   `hole_face.rs`、`hole_point.rs`、`hole_point_z.rs` 仅新增 `thread_standard: None` 一行
   （并行 lane `holeloops2` 的合并需注意该机械性冲突）。
6. **容差 `1e-6`**：`5` vs `5.0`/`6.8` 等解析值可比较；比底孔大 1e-5 即拒绝。
7. **前端本地校验与宿主双保险**：面板 `holeCommand` 在标准名 + 直径不等于底孔时返回 `null`
   并显示 `hole.thread_standard_invalid`；用户手改后若仍不匹配不会发 IPC。宿主仍独立校验
   并返回 `hole.thread_standard` 原文供命令行路径显示。
8. **`thread_standard` 不持久化**：`.ymodel` 无 schema/minor 变化；重开文档后构造圆仍在，
   但标准名不保存（与第 117 轮一致，只有构造圆实体）。
9. **未验证运行事实**：所有编译/测试/前端/i18n 门禁均由主控执行；本 lane 不声称任何测试
   通过或 UI 运行正常。若运行失败，优先检查：`HoleInput` 是否仍有未补字段的完整构造点、
   非 `Copy` 后的移动/借用、`hole_grammar.rs` 六元组解构、`hole_thread_standard.rs`
   的 20×20 面夹具与 fake modeler 期望、以及 `mechanical-hole.test.ts` 的 `invalidKey` 正则。

## 变更文件

- `crates/cad-app/src/app_hole/thread.rs`（标准表 + `metric_thread` + 底孔校验；238 行）
- `crates/cad-app/src/app_hole.rs`（最小：docs、`input.clone()`、`validate_thread(&input)`；891 行）
- `crates/cad-app/src/command_payload/payload_extra/hole.rs`（`thread_standard`；去除 `Copy`）
- `crates/cad-app/src/tests/drawing/mod.rs`（注册 `hole_thread_standard`）
- `crates/cad-app/src/tests/drawing/hole_thread_standard.rs`（新增；420 行）
- `crates/cad-app/src/tests/drawing/hole.rs`、`hole_point.rs`、`hole_point_z.rs`、`hole_face.rs`、
  `hole_thread.rs`（仅补 `thread_standard: None`；`hole.rs` 的 `before_input` 复用改
  `clone()`）
- `crates/cad-ui-core/src/session/commands/hole_grammar.rs`（标准名解析；六元组 + 镜像表）
- `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs`（文档更新）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_arguments.rs`（字面量补字段）
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`（新增标准测试）
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`（3 个新键 + hint 更新）
- `apps/desktop-ui/src/domains/mechanical/hole.ts`（`METRIC_THREADS`/`metricThread`/本地校验；163 行）
- `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx`（标准螺纹 select 与 invalid 键；277 行）
- `apps/desktop-ui/src/commands/argument-hole-grammar.ts`（标准 token；67 行）
- `apps/desktop-ui/test/mechanical-hole.test.ts`（表/构建/解析/面板/i18n/键清单断言；684 行）
- `docs/validation-mechanical-ui-r120-threadstandard.md`（本文件）
