# 命名视图隐藏实体快照（`tables/views.json` 的 `hidden`，minor 61）（2026-12-12）

`VIEW SAVE` 捕获会话隐藏的顶层实体，`VIEW RESTORE` 只替换当前文档的顶层隐藏 refs；空数组是
真实快照，旧档缺字段则不触碰隐藏集。隔离（`ISOLATEOBJECTS`）以隐藏集表达，因此同一键即可往返。
设计见 [ADR-0119](adr/0119-named-view-hidden-snapshot.md)。

## 1. 已接线

- **模型**：`NamedView.hidden: Option<Vec<EntityId>>`，上限 1024；`hidden` 行写入 `tables/views.json`，
  带该键（含 `[]`）的归档写 **minor 61**；非正/重复/超预算按 `view.hidden_invalid` 拒绝。
- **保存**：`VIEW SAVE`、`NEWVIEW WINDOW`、`ELEVATION` 都经 `persist_named_view`，只捕获当前文档、
  空 `instance`、无 `sub_element` 的隐藏 refs，按 id 排序去重；新保存的视图总是带 `hidden`。
- **恢复**：`VIEW RESTORE`/`VIEWGO` 移除当前文档的顶层隐藏 refs 后插入仍存在的快照 id，保留嵌套/
  子元素隐藏；会话应用，无 revision、无撤销步，Viewer 合法；旧视图（`hidden: None`）不改变隐藏集。
- **场景**：场景行继续使用自己的顶层 `hidden`（minor 31）；嵌套 named view 由
  `Scene::named`/`Scene::to_json` 清空 `hidden`，不会与服务层快照重复。
- **导出**：DXF/DWG 的 `VIEW` 行没有可见性通道；带非空快照的视图报告
  `export.view_hidden_not_written`，源文档不改、不伪造通道。
- **UI**：BIM 项目浏览器的 `VIEW RESTORE <name>` 行与 View Control Bar 的
  `HIDEOBJECTS`/`ISOLATEOBJECTS`/`UNISOLATEOBJECTS` 直接生效；BIM 的“可见性/图形”ribbon 面板
  另加同样三条命令，便于选中构件后隐藏/隔离；视图行暂无隐藏计数徽标。

## 2. 验证

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain --lib --locked` | PASS（**309 passed**；含 hidden 往返/空数组/非法行） |
| `cargo test -p cad-app --lib a_named_view_round_trips_the_session_hidden_set --locked` | PASS（**1 passed**：保存隐藏集、`Some([])` 清空、RESTORE 不写文档） |
| `cargo test -p cad-store-zip --lib --locked` | PASS（**49 passed**，含 minor 链） |
| `cargo test -p cad-store-zip --test views_minor --locked` | PASS（**5 passed**：hidden 行 stamp 61、旧行保持 `None`） |
| `cargo test -p cad-store-zip --test archive archive_two_writes --locked` | PASS（**12 passed**；`FORMAT_MINOR` 顶部为 61） |
| `cargo test -p cad-store-zip --test scenes_minor --test scene_tags_minor --test scene_display_minor --locked` | PASS（**16 passed**；场景嵌套 view 不写 `hidden`） |
| `cargo test -p cad-db --lib tests::views --locked` | PASS（**6 passed**） |
| `cargo test -p cad-connector-acadrust export::tests::views --locked` | PASS（**2 passed**） |
| `cargo check --workspace --exclude app-android --exclude app-web --all-targets --locked` | PASS |
| `cargo check -p app-web --locked` 与 `--target wasm32-unknown-unknown` | PASS |
| `cargo clippy -p cad-domain -p cad-store-zip -p cad-app -p cad-connector-acadrust -p cad-connector-rvt --all-targets --locked -- -D warnings` | PASS |
| `cargo clippy -p cad-db --lib --locked -- -D warnings` | PASS |
| `(cd apps/desktop-ui && npm test)` | PASS（**2445 passed**；含 tsc） |
| `cargo fmt --all -- --check` | PASS |
| `python3 scripts/check-architecture.py` | PASS |
| `python3 scripts/check-file-size.py` | PASS |
| `python3 scripts/check-i18n.py` | PASS（i18n 键无新增） |

**已知不是本改动引入的门禁项**：`cargo clippy -p cad-db --all-targets` 在未修改的
`crates/cad-db/src/snapshot/tables/codec/tests.rs` 报 `clippy::module_inception`（`mod tests` 嵌在
`tests` 模块内）；本改动只改了 `cad-db/src/snapshot/bytes_equal.rs`，`--lib` 干净。

## 3. NOT RUN / NOT VERIFIED

- **全量测试**：未运行 `cargo test --workspace --locked -- --test-threads=1`。
- **GUI 运行**：未启动 Linux `native-below` 宿主做保存/切换视图/查看隐藏构件的点击证据；本节只有
  契约/单元测试与编译证据。
- **其它载体**：Windows/macOS/Android/Web 的运行时 **NOT VERIFIED**（仅 `app-web` 的 host/wasm
  编译通过，其它宿主经 workspace 编译）。
- 未做：项目浏览器隐藏计数徽标、Reveal Hidden Elements 幽灵显示、逐视图 V/G、嵌套实例/子元素
  隐藏的持久化。
