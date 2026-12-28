# 机械设计域能力复刻第 271 轮 lane 记录（`detailmod`，2026-12-28）

分支 `solidworks/r271-detailmod`（基于 main `b5dccb0c6`，含前 270 轮全部工作）。
本文件是子智能体 lane 的纯重构记录；**本轮 lane 未运行任何 cargo test / cargo build /
cargo check / clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt` 格式化被改动的 Rust 文件。）

## 1. 目标与实现

`crates/cad-app/src/app_drawing_detail.rs` 当前 998 行（接近 `check-file-size.py` 的 1000 行上限）。
本轮**只做结构拆分**：把内部 helper 移到两个新同级模块，主文件保留 `detail_view` 主逻辑、
`DetailViewInput`/`DetailShape`/`Boundary` 与全部旧调用路径；不改变任何几何公式、
诊断码、诊断文案、对象顺序、事务、布局或旧路径行为。

无新命令 ID / schema / `.ymodel` minor / i18n / 前端 / 插件 / 依赖 / 诊断码改动；
不触碰 `max_entry_bytes.rs`、`app_drawing_section.rs`、`app_drawing_view.rs` 等边缘文件；
`AGENTS.md` 未改（无行为变化）；`docs/compatibility.md` 与 `docs/mechanical-command-target.md`
由主控写。

### 1.1 文件与行数

| 文件 | 行数 | 说明 |
|---|---|---|
| `crates/cad-app/src/app_drawing_detail.rs` | 998 → **785** | 保留模块文档、`DetailViewInput`、`DetailShape`、`invalid`、`Boundary`（含 `clip_segment`/`contains_point`/`fit_bounds`）、`impl Application { detail_view }`；新增显式 `use`/`pub(crate) use` 导入新模块 helper；删除已移至新模块的 helper，并移除仅这些 helper 使用的显式 import（`DrawingDatabase`/`Revision`/`SemanticGeometry`，仍由 `use crate::*` 覆盖其它项） |
| `crates/cad-app/src/app_drawing_detail_geom.rs`（新） | **177** | 实体构造与线段裁剪 helper：`line`、`circle`、`label`、`clip_to_disc`、`point_at`、`clip_to_rect`（均为 `pub(crate)`，函数体/文档注释逐字复制） |
| `crates/cad-app/src/app_drawing_detail_layout.rs`（新） | **58** | 布局/包围盒 helper：`bounds_of`、`own_layers`（均为 `pub(crate)`，函数体/文档注释逐字复制） |
| `crates/cad-app/src/lib.rs` | +2 | 模块注册 `mod app_drawing_detail_geom;`、`mod app_drawing_detail_layout;`（按字母顺序，位于 `app_drawing_detail_ellipse` 与 `app_drawing_detail_poly` 之间） |

所有文件 ≤1000 行；目标主文件 ≤850 行已满足（785）；新模块 ≤800 行已满足。
新模块名不含 `part<数字>`。

### 1.2 拆分映射与旧路径保持

| 项 | 旧位置 | 新位置 | 可见性/旧路径 |
|---|---|---|---|
| `line` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原私有 → 新模块 `pub(crate)`，主文件 `use` |
| `circle` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原私有 → 新模块 `pub(crate)`，主文件 `use` |
| `label` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原 `pub(crate)` → 新模块 `pub(crate)`，主文件 `pub(crate) use` re-export（旧路径 `crate::app_drawing_detail::label` 保持） |
| `clip_to_disc` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原 `pub(crate)` → 新模块 `pub(crate)`，主文件 `pub(crate) use` re-export（`app_drawing_detail_ellipse.rs` 的 `super::app_drawing_detail::clip_to_disc` 不变） |
| `point_at` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原 `pub(crate)` → 新模块 `pub(crate)`，主文件 `pub(crate) use` re-export（`app_drawing_detail_curves.rs` 的 `super::app_drawing_detail::point_at` 不变） |
| `clip_to_rect` | `app_drawing_detail.rs` | `app_drawing_detail_geom.rs` | 原私有 → 新模块 `pub(crate)`，主文件 `use`（仅 `Boundary::clip_segment` 用） |
| `bounds_of` | `app_drawing_detail.rs` | `app_drawing_detail_layout.rs` | 原私有 → 新模块 `pub(crate)`，主文件 `use`（旧路径本就不可见） |
| `own_layers` | `app_drawing_detail.rs` | `app_drawing_detail_layout.rs` | 原私有 → 新模块 `pub(crate)`，主文件 `use`（旧路径本就不可见） |

未移动：模块文档、`DETAILMARK_ORDER`/`DETAILMARK_LABEL_ORDER`/`DETAILMARK_LABEL_OFFSET`、
`DetailViewInput`、`DetailShape`、`invalid`、`Boundary` 及其全部方法、`Application::detail_view`
主体（输入校验、边界构造、copies、图层/实体/标记/viewport、事务、布局补丁、诊断文案）。
`lib.rs` 的 `pub use app_drawing_detail::DetailViewInput;` 不变；
`crate::app_drawing_detail::Boundary`（`app_drawing_detail_body.rs`）与
`super::app_drawing_detail::{point_at, Boundary, DetailViewInput}`（`app_drawing_detail_curves.rs`）
路径不变；`app_drawing_detail_ellipse.rs` 的 `super::app_drawing_detail::clip_to_disc` 路径不变。
几何公式、数值常量、字符串/诊断码、实体顺序、draw_order、事务与 undo 记录、布局计算逐字未变。

### 1.3 旧测试同步

grep 全仓未发现测试读取 `app_drawing_detail.rs` 文件路径/源码，也未发现测试调用被移动 helper 的
私有旧路径；`crates/` 中仅 `lib.rs` 的 `pub use app_drawing_detail::DetailViewInput` 及
`app_drawing_detail_body.rs`/`app_drawing_detail_curves.rs`/`app_drawing_detail_ellipse.rs` 的
`app_drawing_detail::` 引用（均保持可用）。**无需同步旧测试（旧→新映射为“无”）**；
未删/未放宽任何测试。

### 1.4 可见性与 warning 检查（静态）

- 新模块 `pub(crate)` 函数均实际被使用：`line`/`circle`/`label`/`clip_to_disc`/`clip_to_rect`
  在 `app_drawing_detail.rs` 使用，`point_at` 经主文件 re-export 由 `app_drawing_detail_curves.rs`
  使用，`bounds_of`/`own_layers` 在 `app_drawing_detail.rs` 使用 → 无 dead_code 预期。
- `pub(crate) use` 为 re-export，不会触发 unused_imports（crate 根另有 `#![allow(unused_imports)]`）。
- 新模块用 `use cad_domain::{...}`/`use cad_db::{...}` 显式导入，不依赖 `crate::*`。

## 2. 验证状态（NOT RUN）

本轮 lane **未运行**以下任何命令（主控验证）：

```text
cargo test -p cad-app --lib detail
cargo test -p cad-app --lib section
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

以上全部 **NOT RUN**。仅用 `rustfmt --edition 2021` 格式化了被改动的三个 Rust 文件
（`app_drawing_detail.rs`、`app_drawing_detail_geom.rs`、`app_drawing_detail_layout.rs`）。

## 3. 风险点

- 未运行 rustc/clippy：已手工核对导入（`cad_domain::LayoutId`/`StyleId` 在 `drawing_title.rs`
  等处同样从 `cad_domain` 导入；`TextAlignH`/`TextAlignV`/`TextLineSpacing`/
  `DEFAULT_TEXT_WIDTH_FACTOR` 在 `app_drawing_section.rs` 同路径导入），仍由主控 `cargo check`/clippy 确认。
- `lib.rs` 只加两行 `mod`，未运行 `cargo fmt --all -- --check`；两行与相邻 `mod` 声明格式一致。
- 行为不变依赖“函数体逐字复制 + 未改 `detail_view` 主体”；主控 `cargo test -p cad-app --lib detail`
  与全量 `cad-app --lib` 验证。
- 文档中历史轮次仍记载 `app_drawing_detail.rs` 998 行（历史记录不追改）。

## 主控验证（2026-12-29）

- 三条 lane 均在 main 合并后通过：`npm test` 6801 passed / 0 failed（含 tsc）、`npm run build` OK、`cargo check -p cad-app --all-targets --locked`、`cargo test -p cad-app --lib detail` 113 passed、`cad-app --lib` 5541 / 3 ignored、10-crate clippy、`cargo fmt --all -- --check`、门禁（i18n 11115、file-size 7534、architecture 42、file-naming、command-docs 0 mismatches）通过。
