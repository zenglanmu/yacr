# 机械设计域能力复刻第 183 轮：Shell 行编辑上界与椭圆 fieldset 样式（lane `shellboundcss`，2026-12-27）

本 lane 只做两处小项：

1. `FEATUREEDIT` 对 `Shell` 行壁厚补上与 `Extrude`/`BooleanSubtract` 一致的
   `MAX_EXTRUDE_DISTANCE`（1e6）上界校验；
2. 给 `DetailPanel` 的椭圆 fieldset `.drawing-detail__ellipse` 补上与
   `.drawing-detail__rect`/`.drawing-detail__poly` 相同的 mechanical 作用域 CSS。

无命令语法/命令 ID、schema/minor、i18n、插件、依赖、内核改动，无其它行为变化。
分支 `solidworks/r183-shellboundcss`，基于 main `88d7ca0b8`（含第 182 轮全部工作）。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_extrude/body_display_bounds.rs` | 新增 `validate_shell_edit_value`：`feature.edit_value`，有限、>0、`<= MAX_EXTRUDE_DISTANCE`；`FeatureOperation::Shell` 分支改用它；`feature_edit` 文档注释同步。 |
| `crates/cad-app/src/feature_edit.rs` | 模块文档同步：编辑后的 shell wall 与 extrude/cut 同规则（有限、正、上界）。 |
| `crates/cad-app/tests/extrude_cut_rebuild.rs` | 新增 `shell_chain` fixture 与 `editing_a_shell_row_validates_the_wall_before_the_kernel`。 |
| `apps/desktop-ui/src/style.css` | 在 `__poly` 两条规则后、`.make2d` 前新增 mechanical 作用域的 `.drawing-detail__ellipse` 与 `> legend` 规则。 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 新增 CSS 源扫描测试，断言上述两条 selector 在 `style.css` 中。 |
| `docs/validation-mechanical-ui-r183-shellboundcss.md` | 本文件（验证 NOT RUN）。 |

未改：`feature_rebuild.rs`/`app_shell` 内核侧、命令词表、i18n 目录（保持 11024 键）、schema/minor、
前端 JSX 结构、既有 `__rect`/`__poly` 规则、插件、依赖。

## 2. Shell 校验

`Application::feature_edit`（`body_display_bounds.rs`）：

- `cad_db::FeatureOperation::Shell => validate_shell_edit_value(input.value)?`
- 规则与 cut 编辑一致：`value.is_finite() && value > 0.0 && value <= MAX_EXTRUDE_DISTANCE`。
- 失败返回 `CadError::InvalidInput`，错误码前缀 `feature.edit_value`，文案：
  `the shell wall must be finite, positive and at most 1000000, got {value}`。
- 校验仍在读取/重放任何内核操作和任何写入之前完成。

## 3. 测试（静态编写，未运行）

`crates/cad-app/tests/extrude_cut_rebuild.rs`：

- `editing_a_shell_row_validates_the_wall_before_the_kernel`：
  - `0.0`、`-1.0`、`NaN`、`+∞`、`1_000_000.1` → `feature.edit_value`，文案含
    `the shell wall must be finite, positive and at most 1000000`；revision、undo depth、
    body geometry、feature history 均不变；fake 模型器零调用。
  - 边界 `1_000_000.0`：通过值校验并进入重建（基础 extrude 调用 1 次），随后因 fake 盒体
    几何容不下 1e6 壁厚以 `shell.wall_too_large` 拒绝（不是 `feature.edit_value`）；
    revision/undo/history 不变。此断言只证明上界本身被校验接受，不代表 1e6 shell 几何可生成。

`apps/desktop-ui/test/detail-ellipse-panel.test.ts`：

- 新增 `the ellipse section has mechanical-scoped fieldset CSS`，读取 `style.css` 并断言
  `:root[data-domain="mechanical"] .drawing-detail__ellipse {` 与
  `:root[data-domain="mechanical"] .drawing-detail__ellipse > legend {` 存在。

既有 shell 测试未发现使用 `FEATUREEDIT` >1e6 的值，无需同步。

## 4. 验证（NOT RUN）

硬性约束：本 lane 只编辑文件，**禁止运行** `cargo test/build/check`、`npm test/build/tsc`、截图。
以下命令全部 **NOT RUN**；Rust/TS 语法、类型、测试与构建均未被本 lane 实际执行验证。

主控验证命令：

```bash
cargo test -p cad-app --test extrude_cut_rebuild --locked
cargo test -p cad-app --lib feature --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

期望：`extrude_cut_rebuild` 新增用例通过；`feature` 过滤单测通过；`cad-app` 全目标检查通过；
10-crate clippy、fmt 通过；前端 `npm test`（含 `tsc --noEmit` 与新增 CSS 源扫描断言）及 `npm run build`
通过；`check-i18n.py` 保持 2 目录、**11024** 键；文件大小/命名/命令文档门禁通过（无新增命令）。

## 5. 风险点

- 未运行任何测试/构建；Rust 新测试与 TS 断言仅静态编写。
- 1e6 边界用例在 fake 模型器下无法实际生成 shell 几何，只能验证“值校验接受 + 进入重建”，
  未断言内核收到 1e6 壁厚请求；`feature_rebuild.rs`/`rebuild_shell_brep` 自身仍只做有限正数校验
  （任务范围外）。
- 新 CSS 规则为纯布局样式，未做浏览器/截图视觉验证；只按 `__poly` 规则逐字复制并限定在
  `data-domain="mechanical"` 作用域。
- `MAX_EXTRUDE_DISTANCE` 通过 `body_display_bounds.rs` 的 `use super::*` 引入，若上游作用域变化需随动。
