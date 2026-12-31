# acadrust 0.7.0 升级与 connector 新特性接入（2026-12-31）

- 依赖：`acadrust 0.6.9` → **`0.7.0`**，features `serde` + `import` + `arch`（`arch` 启用后连带 `aec`）；
  无 `[patch]`、未改上游。`Cargo.lock` checksum
  `1026488fb50e8c08052784dcfd193729d1321b894bd36ce5e90d7492d0ae2a9e`。
- 编译适配：工具集模块迁移 `classes::aec::arch` / `ToolsetEntity`；`ExtendedEntityData::Aec` 归 Opaque；
  `ObjectType`/`AssociativeData` 装箱构造、克隆、查找；TABLECONTENT 字段副本跳过的字段索引修正；
  MTEXT 换行断言更新；合成 ACIS 立方体夹具用忽略测试 `regenerate_synthetic_acis_cube_dxf` 重新生成。
- 新特性接入（契约测试见 `crates/cad-connector-acadrust/src/tests_acadrust_070.rs` 与既有 xclip/tolerance 测试）：
  - XCLIP 反转裁剪导入：`CadDocument::inverted_clip` → 绘制边界 + `inside=false`；导出反转仍具名拒绝。
  - DSTYLE 实体级覆盖：`CadDocument::dim_style_in_effect` 用于 DIMENSION 与 LEADER。
  - LEADER 钩线：`Leader::hookline_start` 画路径 + 钩线两段。
  - TOLERANCE 零高度回落：`2.5` → `0.18`（与上游 `bounding_box` 一致）。
- 审计文档：`docs/acadrust-upgrade-round53.md`（0.7.0 变更矩阵与后续可落地项）。
- 文档同步：`docs/compatibility.md`、`docs/acadrust-patches.md`、`AGENTS.md`、`README*.md`、
  `THIRD_PARTY_NOTICES.md`、`docs/adr/0031-*`、`docs/build.md`、`docs/xref.md`。

## 验证

- RUN 通过：`cargo check -p cad-connector-acadrust --all-targets --locked --offline`；
  `cargo check --workspace --all-targets --locked --offline`；
  `cargo test -p cad-connector-acadrust --locked --offline`（lib **716 passed, 1 ignored**；集成测试另有
  1+1+1+3 passed）；
  `python3 scripts/check-architecture.py`（42 packages）；`cargo fmt -p cad-connector-acadrust -- --check`；
  `cargo clippy -p cad-connector-acadrust --all-targets --locked --offline -- -D warnings -A clippy::module-inception`；
  `python3 scripts/check-file-size.py`。
- **NOT RUN**：全量 workspace 测试、`cargo fmt --all -- --check`、全量 clippy、
  wasm32 构建、`check-i18n.py` 等全量门禁；真实 vendor DWG/DXF 回归样本。
