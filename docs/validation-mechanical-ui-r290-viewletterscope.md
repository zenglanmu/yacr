# 机械设计域能力复刻第 290 轮验收（2026-12-29）

本轮并行 lane：`viewletterscope`（`DETAILVIEW`/`SECTIONVIEW` 视图标签字母计数只统计真实 viewport 拥有的复制图层；用户自建 `DETAIL_`/`SECTION_` 同前缀图层不再占用 A/B 字母）。主控验证 **NOT RUN**；状态如下。

## 1. 分支与提交

- 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r290-viewletterscope`
- 分支：`solidworks/r290-viewletterscope`（基于 main `f4c28ab44`）
- 提交：`solidworks/r290-viewletterscope` 本轮单一提交（见主控 `git log -1`）。

## 2. 本轮改动

- 新 `crates/cad-app/src/app_drawing_view_letter_scope.rs`（140 行）：仅把“真实 detail/section viewport 拥有的复制图层”计入字母。
- `crates/cad-app/src/app_drawing_detail.rs` 817→**794**：改用新 helper；删除原按“至少一个 viewport 未冻结”的宽泛计数。
- `crates/cad-app/src/app_drawing_section.rs` 836→**816**：改用同一视图拥有判定；`drawing.section_exists` 的每 sheet 检查也改为只认真实 section 复制层（同前缀用户层既不占字母也不触发存在拒绝）。
- `crates/cad-app/src/lib.rs`：注册 helper 模块。
- `crates/cad-app/src/tests/drawing/view_letter_scope.rs`（992 行，新）：7 个契约测试；`crates/cad-app/src/tests/drawing/mod.rs` 注册。
- `AGENTS.md` DETAILVIEW/SECTIONVIEW 字母规则补充“只计被对应 viewport 拥有的复制图层，用户自建同前缀层不计”。
- 测试文件仅注释事实更新：`detail_letters.rs`“visible detail”→“viewport-owned detail”，`section_letters.rs`“每张 sheet 的 SECTION_ 层”→“被 section viewport 拥有的 SECTION_ 复制图层”；旧断言未改动。
- 无新命令 ID/i18n 键/schema/`.ymodel` minor/前端/插件/依赖。

## 3. 计数新规则

对 `DETAIL_`（当前 sheet）或 `SECTION_`（全文档所有 sheet）图层，只有同时满足以下条件的层才计 1 个已有视图：

1. 名称为生成的 `PREFIX_<该层 id>` 形式（`DETAIL_<id>` / `SECTION_<id>`）；
2. 图层表 `visible == true`；
3. 在该 sheet 上未冻结于**恰好一个** viewport，且该 viewport 不是 index 0 基础视口（真实 detail/section viewport 总是追加在基础 viewport 之后）；
4. 该 viewport 的 `layer_overrides` 冻结配对 marker 层 `DETAILMARK_<id+1>` / `CUTMARK_<id+1>`，且该 marker 层真实存在。

用户自建同前缀层（可见、空层或带实体、隐藏/冻结、仅 base 视口可见、被多个视口未冻结、命名成已有 id）都不消耗字母。正常命令流每建一个 detail/section 就生成一对 copy/marker 层并追加一个 viewport，原有序列不变：

- detail 每 sheet 重置：首个 `A`，第二个 `B`；26 个用尽仍是 `drawing.detail_letter` 拒绝且零写入。
- section 全文档递增、跨 sheet 不重置：`SECTION A-A` → `SECTION B-B`；26 个用尽仍是 `drawing.section_letter` 拒绝且零写入。
- 所有已存在 label 实体、`drawing.detail_created`/`drawing.section_created` 诊断文案、层名/层 id 分配、对象顺序、其它几何与视口无改动；`DETAILMARK_`/`CUTMARK_` 层名与标签不变。

## 4. 新测试矩阵（`view_letter_scope.rs`，7 项）

1. `visible_user_detail_layers_do_not_consume_the_next_detail_letter`：建图后创建可见 `DETAIL_99`，首个 detail 仍 `DETAIL A`/marker `A`；首个 detail 后再建可见 `DETAIL_98`，第二个 detail 仍 `DETAIL B`/marker `B`；用户层保持可见且未被任何 viewport 作为目标。
2. `hidden_or_frozen_user_detail_layers_do_not_consume_letters`：`off`/`frozen`（全局隐藏）、`LAYVPI` 仅 base 视口冻结、以及 MAKEDRAWING 前已存在且带实体的 `DETAIL_99`（所有 viewport 冻结）都不占字母；用户实体保持不变。
3. `user_layer_named_after_an_existing_layer_id_and_unused_in_viewports_does_not_count`：用户层改名为自身 id 的 `DETAIL_<id>`、以及已有 marker id 的 `DETAIL_<id>`，在两个已存在 viewport 均未冻结但无 viewport 拥有，第二个 detail 仍 `DETAIL B`。
4. `normal_detail_and_section_sequences_stay_a_b_with_user_layers_present`：用户 `DETAIL_99` 存在下 detail A/B；用户 `SECTION_99` 存在下同一 sheet 的 section 可创建且 `SECTION A-A`，NEWSHEET 后用户层改名为自身 id 的 `SECTION_<id>`（未被任何 viewport 拥有）仍得 `SECTION B-B`，cut marker 标签为 A/B。
5. `letter_limits_ignore_user_layers_and_still_refuse_at_26`：直接构造 25 个真实 detail + 25 个真实 section（每层各有自己的追加 viewport 与配对 mark）外加可见/隐藏/自身 id 形式同前缀用户层 → detail/section 下一个均为 `Z`；26 个真实层 → 精确 `drawing.detail_letter`/`drawing.section_letter` 消息。
6. `detail_letter_scope_survives_snapshot_reinstall`：HostController 快照/install 后 `DETAIL_99` 用户层保留，已存 `DETAIL A`，新 detail 仍 `DETAIL B`。
7. `section_letter_scope_survives_snapshot_reinstall`：HostController 快照/install 后 `SECTION_99` 用户层、已存 `SECTION A-A`；重开后在 Sheet1 新建 `SECTION_98`，NEWSHEET 上 section 仍 `SECTION B-B`。

## 5. 主控验证命令（**NOT RUN**，本 lane 未执行任何 cargo/npm/截图）

```text
cargo test -p cad-app --lib detail
cargo test -p cad-app --lib section
cargo test -p cad-app --lib view_letter_scope
cargo check -p cad-app --all-targets --locked
# 10-crate clippy（CI core-quality 同款，-D warnings）
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 6. 证据边界

本 lane 只编辑文件并 `git commit`；未运行 `cargo test`/`cargo check`/clippy/fmt、未运行 `npm test`/`npm run build`/`tsc`、无截图。上述主控验证全部 **NOT RUN**。编译与测试结果以主控执行为准；新增文件已用 `rustfmt --check` 校验格式（非 cargo 测试）；若 `cargo fmt --all` 需要调整行数/格式，由主控在验证时运行并确认 `check-file-size.py`（测试文件当前 992 行，`≤1000`）。

已知风险：

- 真实视图判定依赖生成命名 `PREFIX_<layer id>`、唯一未冻结 viewport 以及配对 marker 层；通过手工删除配对 marker 层或手工复制 viewport 改变 overrides 的非常规编辑会改变字母计数范围（正常命令流不受影响）。
- `SECTIONVIEW` 的 `drawing.section_exists` 现在同样忽略同前缀用户层；这修复了用户 `SECTION_99` 导致假存在拒绝的问题，但极端手工 override 构造（用户层只保留在 section viewport）可能被视为 viewport 拥有层。
- helper 的 `index == 0` 基础视口排除依赖当前布局视口顺序约定（detail/section viewport 永远追加）；若未来引入把基础视口移动/删除的布局编辑命令，需同步复核该判定。

## 主控验证（2026-12-29）

- 主控修复：`view_letter_scope.rs` 一处 clippy `get().is_none()` → `!contains_key()`；`cargo fmt --all`。
- 主控验证：`cad-app --lib view_letter_scope` 7 passed、`--lib detail` 121、`--lib section` 123、`cad-app --lib` 5663 / 3 ignored、`cad-ui-core --lib` 1662 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7589、architecture 42、file-naming、command-docs 0 mismatches）全部通过。
- 主控真实宿主证据：重建 debug host 嵌入 r289 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Drawing 页签 → 剖面视图按钮；读回 `sectionButton=true`、`patternSelect=true`、pattern options 默认/ANSI31/ANSI32/ANSI37、`patternValue="ANSI32"`、error=no error；产出 `docs/evidence/mechanical-ui-r290-2026-12-29/r290-section-panel.png`（1600×931，149575 bytes）与日志。截图显示 Drawing 页签的剖面视图/局部视图按钮与 Section 面板的剖面线图案=ANSI32；仅布局/DOM 证据。
