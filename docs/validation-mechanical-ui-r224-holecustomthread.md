# 机械设计域能力复刻第 224 轮：`HOLE THREAD` 自定义公制螺纹（lane `holecustomthread`，2026-12-28）

`HOLE ... THREAD M<major>x<pitch>` 新增对 49 个标准表之外的自定义公制螺纹的支持：
底孔直径按 ISO 公制公式 `major - pitch`，主孔直径必须等于该底孔（容差 `1e-6`），
装饰构造圆半径仍为 `nominal / 2`。无 schema/minor/新命令 ID/新诊断码。

分支 `solidworks/r224-holecustomthread`，基于 main `51716ee35`（含前 223 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，
并在改动 Rust 文件上运行了 `rustfmt --edition 2021`（纯格式化）与
`rustfmt --edition 2021 --check`（通过）。主控验证命令见 §6。

## 1. 语法与规范化

- Rust 语法（`crates/cad-ui-core/src/session/commands/hole_grammar.rs`，新增
  `custom_metric_thread(token) -> Option<(String, f64, f64)>`）：
  - 先查 49 个标准表（26 公制 + 23 英寸，保持表内优先；`thread_standard_name` 不变）。
  - 未命中时接受 `M`/`m` 前缀 + `<major>` + `x`/`X` 分隔 + `<pitch>`；
    major/pitch 用现有严格 `parse_signed_decimal`（无指数、无裸 `.`/`5.`）；
    两者有限且 `> 0`、`pitch < major`、两者 `<= HOLE_MAX_DEPTH`（`1_000_000`）。
  - 规范名 `format!("M{major}x{pitch}")`（Rust f64 Display 去尾零：`M7x1.0` → `M7x1`，
    `M7.50x1.25` → `M7.5x1.25`）；major 写入 `thread_nominal`，规范名写入
    `thread_standard`。
  - `parse_thread` 顺序：标准表 → 自定义公制 → 纯数字数值路径（`thread_standard = None`）。
  - 其余仍为 `hole.thread`；错误消息在 49 标准名列表之后追加
    `or a custom metric thread M<major>x<pitch> (positive finite major and pitch, pitch < major, both at most 1000000)`。
- Rust host（`crates/cad-app/src/app_hole/thread.rs`，新增
  `custom_metric(name) -> Option<(String, f64, f64, f64)>` = 规范名、major、pitch、底孔）：
  `parse_decimal` 与语法同形；规则同上（界用 `HOLE_MAX_THREAD_NOMINAL = 1_000_000`，并要求
  `major - pitch > 0`）。表内标准仍先命中。
- 前端（`apps/desktop-ui/src/domains/mechanical/hole.ts`）：新增 `parseDecimal`、
  `canonicalNumber`（无指数）、`customMetricThread`；`threadStandard` 先查 49 标准表，
  未命中再回落自定义公制；`holeCommand` 经它解析。
- 前端语法门（`apps/desktop-ui/src/commands/argument-hole-grammar.ts`）：新增
  `isCustomMetricThread`，模式 `^[Mm]([0-9]+(\.[0-9]+)?)[xX]([0-9]+(\.[0-9]+)?)$`，
  `Number` 校验有限、`> 0`、`pitch < major`、两者 `<= 1_000_000`；未知/非法 `THREAD` token
  仍按原规则拒绝（`M7`、`M7x`、`M7x0`、`M7x8`、`M7xNaN`、`#12-24` 等）。

## 2. 底孔公式与错误码

- 底孔 `tap_drill = major - pitch`（浮点差值；`M7x1` → `6.00`，`M7.5x1.25` → `6.25`）。
- 表内标准优先：`M10x1.25` 仍是标准表（底孔 `8.80`），不会按自定义算 `8.75`。
- 主孔直径与底孔比较容差 `1e-6`；不符复用 `hole.thread_standard`：
  `"{canonical} needs the {:.2} tap-drill hole diameter, got {:.2}"`
  （例如 `M7x1 needs the 6.00 tap-drill hole diameter, got 5.00` / `got 6.50`）。
- 自定义线程的 payload `thread_nominal` 必须等于规范大径（容差 `1e-6`）：
  - 缺失：`hole.thread: the custom metric designation {canonical} needs its major diameter as the thread nominal`；
  - 不符：`hole.thread: thread nominal {nominal} does not match the custom metric designation {canonical} (nominal {major})`。
  - 顺序：先原 `thread_nominal` 有限/正/上界检查，再做自定义大径一致性，再做
    `nominal <= diameter` 的 `hole.thread_diameter` 检查；底孔检查仍在这些之前。
- 未知/畸形名称仍 `hole.thread`，消息末尾追加自定义 `M<major>x<pitch>` 提示；纯数字
  `THREAD <nominal>` 路径完全不变。
- 装饰构造圆（construction `CIRCLE`、层 0、模型空间、法向 `+Z`、半径 `nominal / 2`）与
  原有 `hole.thread`/`hole.applied` 诊断不变；圆不参与任何轮廓/特征。

## 3. 改动文件（行数）

| 文件 | 行数 |
|---|---|
| `crates/cad-ui-core/src/session/commands/hole_grammar.rs` | 529 |
| `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` | 40 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 124 |
| `crates/cad-ui-core/src/session/tests/tests_commands/hole_custom_thread_arguments.rs`（新） | 169 |
| `crates/cad-app/src/app_hole/thread.rs` | 640 |
| `crates/cad-app/src/app_hole.rs`（仅模块文档） | 891 |
| `crates/cad-app/src/command_payload/payload_extra/hole.rs`（仅文档） | 105 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 660 |
| `crates/cad-app/src/tests/drawing/hole_thread_custom.rs`（新） | 404 |
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 289 |
| `apps/desktop-ui/src/commands/argument-hole-grammar.ts` | 101 |
| `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts`（新） | 190 |
| `apps/desktop-ui/test/mechanical-hole.test.ts` | 990（≤1000） |
| `AGENTS.md` | 机械段补 `HOLE THREAD` 自定义公制句 |

无 schema/minor/命令 ID/i18n 键变更；`docs/compatibility.md`、`docs/mechanical-command-target.md` 未改（主控维护）。

## 4. 旧测试同步（旧 → 新）

- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_arguments.rs`
  `hole_thread_refuses_unknown_standard_names_as_hole_thread`：移除
  `"1 2 5 12 THREAD M6x1"`、`"1 2 5 12 CBORE 8 2 THREAD M6x1"`（现为合法自定义）；
  新增拒绝 `M7x`、`CBORE ... M7x8`；精确消息断言增加 `M<major>x<pitch>`。
- `crates/cad-ui-core/src/session/tests/tests_commands/hole_thread_fine_arguments.rs`
  `hole_thread_fine_refuses_unknown_designations_as_hole_thread`：
  `M8x1.5`/`M7x1`/`m8x1.5`/`M6x0.5`/`POINT ... M8x1.5`/`FACE ... M7x1` 现为自定义合法，已移除；
  改用 `M8x`/`M7x8`/`M7x0`/`M-7x1` 等拒绝用例；精确消息样例从 `M8x1.5` 改为 `M8x`（断言
  `got M8x` 与 `M<major>x<pitch>`）。
- `crates/cad-app/src/tests/drawing/hole_thread_fine.rs`
  `hole_fine_thread_leaves_the_numeric_and_coarse_paths_unchanged`：直构 payload 的未知名数组
  从 `["M8x1.5","M7x1","M8x","m6x0.5"]` 改为 `["M8x","M7","M7x8","M7x0"]`（原 4 个畸形/合法
  自定义现在按自定义校验）。
- `apps/desktop-ui/test/mechanical-hole.test.ts`：
  - `holeCommand(..., 'M6x1')` 期望从 `null` 改为 `'HOLE 0 0 5 5 THREAD M6x1'`（注释同步）；
  - `holeCommand(..., 'M8x1.5')` 仍为 `null`（自定义底孔 `6.5` 与直径 8 不符），注释更新；
  - `isHoleArgument` 拒绝列表移除合法自定义：`M6x1`、`M8x1.5`、`M7x1`、`POINT ... M8x1.5`、
    `M24x1.5`、`FACE ... M36x2`；保留 `M7`、`M8x`、`M22`、`M0`、`#12-24` 等。
- 其余旧断言（49 标准表、`M22`/`1-1/2-6` 等非自定义未知名、数值路径、面板 49 下拉）不变。

## 5. 新测试矩阵

- `crates/cad-ui-core/.../hole_custom_thread_arguments.rs`：
  - 三种形式（显式/POINT/FACE）解析 `M7x1`、`m7.5X1.25`、`M7x1.0`、`m7.50x1.250`、
    `M7X1`，canonical 名与 `thread_nominal`；
  - 表内优先（`M6`、`M6x0.75`、`M8x1`、`M10x1.25`、`#4-40`、`1/4-20`）；`M6x1` 自定义；
    数值 `THREAD 7` 仍 `thread_standard = None`；
  - 边界 `M1000000x999999` 接受；
  - 拒绝矩阵：`M7`、`M7x`、`M7x0`、`M7x8`、`M7x7`、`M-7x1`、`M7x-1`、`M7x1x2`、
    `M7xNaN`、`M7x1.5foo`、`M7x1e0`、`M1000001x1`、`M7.5`、`#12-24`、`Mx1`、`M7x1.`、
    `.5x1`（三种形式），错误均 `hole.thread` 且含 `M<major>x<pitch>` 与 49 标准名列表。
- `crates/cad-app/src/tests/drawing/hole_thread_custom.rs`：
  - `M7x1`（d=6, nominal=7）切削请求与数值 `THREAD 7` 相同；单 revision；构造圆
    `[0.5,0.5,1.0]` 半径 `3.5`、`hole.thread` 消息 `cosmetic thread Ø7 (construction circle)
    at the hole top`、`hole.applied`、undo 后圆消失；
  - `M7x1.0`/`m7.0X1.00`/`M7.50x1.25` 规范化在错误消息中体现 `M7x1`/`M7.5x1.25`；
    `m7.50x1.250`（d=6.25, nominal=7.5）成功，圆半径 `3.75`；
  - 底孔错 `M7x1` d=5.0/6.5、`M7.5x1.25` d=6.0 均 `hole.thread_standard` 且零写入；
    精确消息 `hole.thread_standard: M7x1 needs the 6.00 tap-drill hole diameter, got 5.00`；
  - 容差 `6.0000005` 通过；直接 payload `M7`/`M7x8`/`M7x0`/`M1000001x1`/`bogus` 为
    `hole.thread`；`thread_nominal=7.5` 与 `M7x1` 不符精确消息；nominal 缺失精确消息；
  - 表内优先：`M10x1.25` 在 d=8.8 成功、d=8.75 拒绝；数值 `THREAD 7` 路径不变（d=5 通过、
    d=7 为 `hole.thread_diameter`）；
  - POINT 形式圆在 `[0.75,0.25,1.0]` 半径 `3.5`；FACE 形式圆在 `[10,10,1]` 半径 `3.5`。
- `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts`：
  - 标准表仍 26+23=49（自定义不进入表），`threadStandard('M7x1')` 回落自定义，标准 tap drill 不变；
  - `customMetricThread`/`threadStandard` 解析、规范化、表内优先、`M+7x+1` 接受；
  - 拒绝矩阵（19 项）与 `holeCommand` 接受/拒绝矩阵（含 wrong tap drill、数值路径、未知名）；
  - `isHoleArgument` 接受 8 项、拒绝 13 项；
  - `HolePanel.tsx` 的 49 名 `THREAD_STANDARDS.map` 选项不变、无 `customMetricThread`。

## 6. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-ui-core --lib hole
cargo test -p cad-app --lib hole
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 7. 边界与风险

- 未运行 Rust/前端测试与构建；本轮“通过”仅为文件编辑与 rustfmt 检查，运行结论 NOT RUN，
  不能推广为真实 GPU/真机/其它平台验收。
- 相邻两项测试（`hole_thread_fine.rs` 未知名数组、`hole_thread_arguments.rs` 未知名列表）已在
  §4 同步；若主控全量测试发现其它对自定义形态名称的旧拒绝断言，按同一“表内标准优先、合法
  `M<major>x<pitch>` 改走自定义”的事实同步。
- 前端本地语法门 `isHoleArgument` 拒绝带 `+` 号的 `M+7x1`（按建议模式 `\d+`），而 builder /
  Rust 接受 `+`（`parse_signed_decimal` 语义）；command line 侧会本地拒绝该极边缘写法，
  host 侧仍合法。需要完全一致时可后续放开为 `[+-]?`。
- 前端 `threadStandard` 现为表内优先 + 自定义回落（自定义不进入 `THREAD_STANDARDS`）。
  `HolePanel.tsx` 未加独立自定义选择器（自定义文本仍可在 `thread` 输入框输入）；面板
  `invalidKey` 对合法自定义底孔错误会走 `hole.thread_standard_invalid` 提示（仅本地提示键，
  未新增 i18n；host 仍返回精确 `hole.thread_standard`）。
- 底孔常量与容差沿用 `TAP_DRILL_TOLERANCE = 1e-6`；用户可输入极大/极小小数，规范名使用
  f64 Display（前端 `canonicalNumber` 展开指数形式以避免 `1e-7` 不被 host 解析）。
- 表内标准名与自定义名重叠时永远表内优先（如 `M10x1.25` 底孔 8.80 而非 8.75）。
