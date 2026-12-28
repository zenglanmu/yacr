# 机械设计域能力复刻第 276 轮：`command_payload.rs` 纯结构拆分（lane `payloadsplit`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`cargo clippy` / `cargo fmt`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r276-payloadsplit`；基线：`main` `ae6f14c7a`（含第 275 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/command_payload.rs` | 1000→**33 行**：保留模块文档、全部既有 sibling 模块声明与 `pub use` 重导出；新增私有 `mod command_payload_types; pub use command_payload_types::CommandPayload;`。原文件顶部的 `use crate::{...}`/`use cad_domain::{...}`（只被枚举体使用）随枚举迁入新模块 |
| `crates/cad-app/src/command_payload/command_payload_types.rs` | 新文件 **642 行**：承载完整 `pub enum CommandPayload`（原 37–1000 行）；`#[rustfmt::skip]` 保留；只把既有 variant 文档注释的软换行重排为单行段（合并空白，词句与 Markdown 列表项/空 `///` 分隔不变），使新模块 ≤800 行；428 条非文档行（变体、字段、属性、顺序、逗号/花括号）逐字不变 |
| `docs/validation-mechanical-ui-r276-payloadsplit.md` | 本文件（NOT RUN） |

未触碰其它边缘文件；未改 `AGENTS.md`、`docs/compatibility.md`、`docs/mechanical-command-target.md`；无新命令 ID、schema/minor、插件、依赖、i18n。

## 2. 拆分映射 / 路径保持

- 旧 `crates/cad-app/src/command_payload.rs`：
  - 第 1–35 行（模块文档 + sibling 模块声明/`pub use`）留在原文件（第 2–9 行的两个 `use` 迁入新模块）；
  - 第 36 行 `#[rustfmt::skip]` 至第 1000 行 `pub enum CommandPayload { ... }` 整体移入 `command_payload/command_payload_types.rs`（新文件第 30 行起）。
- 新模块按既有 `command_payload/` 目录约定声明在 `command_payload.rs` 内（`mod command_payload_types;`，模块路径私有），并由 `pub use command_payload_types::CommandPayload;` 重导出：
  - `crate::CommandPayload` 仍由 `lib.rs` 既有 `pub use command_payload::{... CommandPayload ...}` 解析；
  - `crate::command_payload::CommandPayload` 路径不变；
  - `crate::command_payload::<原 pub 项>`（`text_batch`/`clip::ClipCommand`/`document_admin`/`payload_extra`/`attribute`/`basic`/`style_tables`/`refedit_options`/`xplode`/`layer_settings_write`/`symbols` 的既有重导出）逐字不变。
- 新模块只引用原有 sibling 模块（`super::<sibling>::*`）与 `crate`/`cad_domain` 既有类型；未新增公开项/可见性/字段/变体顺序。
- 不新增 `part<数字>` 路径段。

## 3. 测试与旧引用同步

- 全仓 grep 未发现任何测试读取 `command_payload.rs` 源码或行数（仅 `crates/cad-app/src/tests/drawing/offset/layered_block_source_app.rs:257` 与若干历史 `docs/validation*.md` 注释提及该文件名；无断言，均未改）。因此**无测试旧→新同步项**，未删除/放宽/改任何断言，未新增测试文件。
- 历史验证文档中的旧行数记录按“历史记录”保留，不回写（本轮新文档记录新行数）。

## 4. 验证命令（主控执行，本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib
cargo test -p cad-ui-core --lib
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

全部结果：**NOT RUN**。

## 5. 风险点

- 新模块使用 `use super::<sibling>::*` 访问 `command_payload` 下的私有 sibling 模块；展开解析依赖 `command_payload.rs` 既有模块声明先于/同一模块内可见（Rust 子模块可访问父模块私有项）。这是本轮唯一需要主控 `cargo check`/`clippy` 确认的编译点。
- 枚举保持一个完整 `pub enum`（Rust 无法把枚举变体跨文件定义）；为满足新模块 ≤800 行，仅重排既有 variant 文档注释的换行，未改任何标识符、类型、字段、属性、顺序或行为。
- `command_payload.rs` 顶部删除的两个 `use` 仅曾服务于枚举定义；现已由新模块显式引入。sibling 模块不继承父模块 `use`，不受影响。
- 无行为/语义/错误码/测试断言变化；无持久化/渲染/前端影响。

## 主控验证修正（2026-12-29）

- 主控修复：`balloon_size.rs` 测试 fixture 补 4 条模型 LINE（否则 `MAKEDRAWING` 报 `drawing.empty_model`）；删除未使用的 `LEADER_ORDER` 常量（clippy dead_code）；`cargo fmt --all` 格式化 `app_drawing_symbols_balloon.rs`/`lib.rs`/`balloon_size.rs`/`tests_commands.rs`。
- 主控验证：`cad-app --lib balloon` 51 passed、`cad-ui-core --lib balloon` 6、`cad-app --lib` 5590 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、10-crate clippy、fmt、`npm test` 6832 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11123、file-size 7558、architecture 42）通过。
