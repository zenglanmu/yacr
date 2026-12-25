# 第 100 轮机械设计域：草图构造几何线（`.ymodel` minor 81）

全部验证 **NOT RUN**（本次 lane 只编辑源码、测试与文档，由主控统一运行）。

## 语义

- 数据键：元素 `render_attributes.construction`（`EntityRenderAttributes::construction: bool`，
  `Default = false`）。它只是显示/草图语义标记：**不**改变几何、类型或图层，**不**计入特征
  轮廓/路径，也不写 feature history 行。写侧仅在 `true` 时写该键（与 `soften` 相同），
  所以普通文档不抬高 minor。
- 命令：`CommandId::Construction`（`CONSTRUCTION`，裸命令，无 payload，Work-only；Viewer 由
  `requires_work_mode` 权限门禁拒绝）。`CommandPayload` 不是 `None` 时按
  `construction.requires_payload` 拒绝。
- 选中集合：`session.selection.refs()`，必须非空；全部必须是当前文档的顶层模型空间 2D 草图
  曲线/点：`SemanticGeometry::Line` / `Circle` / `Arc` / `Ellipse` / `Spline` / `Polyline`
  （同时覆盖 LWPOLYLINE 与 POLYLINE）/ `Point`。重复引用按 entity id 去重。
- 切换语义：若选中实体**全部**为 `construction == true`，则全部置 `false`；否则全部置
  `true`（混合选集统一置 `true`，只给原为 `false` 的实体写 patch）。重复执行两次回到原状态。
- 写入：每条被改实体 `entity_render_attributes(id)` 克隆后只改 `construction`，经
  `DrawingTransaction::update_entity_display` 一次性提交（一次事务/一步撤销）；undo patch
  同时保存 before/after 的 `DbEntity` 与显示状态；返回 `objects = 被改实体 id`，诊断
  `construction.toggled`（无改动时 `construction.unchanged`，不写事务）。选择与几何保持不变。
- 拒绝码：`construction.selection_required`（空选择）、`construction.selection_changed`（引用
  属于其它文档或实体已不存在）、`construction.not_addressable`（`instance` 非空或
  `sub_element.is_some()`）、`construction.unsupported_entity`（非模型空间或 TEXT/INSERT/
  Body3d 等非允许几何）。

## 特征轮廓排除范围与边界

- 中央轮廓构建 `Application::profile_from_refs`（`crates/cad-app/src/app_extrude/edge.rs`）在
  读取实体后跳过 `construction == true` 的行。因此 EXTRUDE、EXTRUDECUT、REVOLVE、SWEEP 的
  剖面（`profile_from_refs` 调用方）、架构 `ARCH`（region/slab/framing）与 `feature_rebuild`
  重放统一生效；`closed_profile_selection` 也随之返回 `false`。
- 闭合轮廓中一条边为 construction → 剩余边不闭合，沿用既有
  `extrude.profile_not_closed`；全为 construction → `extrude.profile_not_closed`（无轮廓
  边）；不新造拒绝码。拒绝发生在开启事务前，不写 revision/undo。
- LOFT 有自己的 `loops_from_refs`（`crates/cad-app/src/app_loft.rs`）：跳过 construction
  行，不加入 section/边链；因此原本两条 section 中一条被标记后只剩 1 条，沿用
  `loft.profile_count`。
- SWEEP 有自己的 `plan`（`crates/cad-app/src/app_sweep_guide.rs`）：跳过 construction
  行，不进入 profile/path/guide 任何角色。**边界**：本轮 slice 中构造线不能作为 SWEEP 的
  中心线路径/引导线；如后续需要该用法，可只把 construction 行排除出 profile 收集而保留
  路径角色。
- FOLLOWME 等其它读取实体的命令若经 `profile_from_refs` 同样生效；未在此轮逐条修改的命令
  保持原行为并在本文件登记为边界。

## 显示（虚线）

- `crates/cad-representation/src/provider/expand.rs`：`resolve_linetype` 之后，若
  `attributes.construction == true`，把解析后的线型替换为
  `LinetypePattern::from_elements([4.0, -2.0])`，保留解析出的 `linetype_scale`，并令
  `linetype_unresolved = false`。这是显示层处理，不改变存储线型。
- 全部 `resolve_linetype(` 调用点：`expand.rs`（实体，含块实例成员经 `expand_instance` 递归
  的路径）与 `expand_helpers.rs`（`emit_attribute_value`）。后者解析的是 INSERT 属性值文本
  的外观（`AttributeValue.appearance`，不是 `EntityRenderAttributes`），没有 construction
  字段，故不适用；INSERT 内构造实体走前一条路径同样虚线。conic 构造实体因线型非连续被
  排除出 SDF 路径，改走 chord + `emit_polyline` 虚线细分；宽多段线仍按既有
  `representation.polyline_width_dashes` 画实线边界不变。

## `.ymodel` minor 81

- `cad-store-zip/src/minor/format_minor_plain.rs`：`FORMAT_MINOR_CONSTRUCTION = 81`；
  编译期断言 `FORMAT_MINOR_DRAWING_REVISIONS + 1 == FORMAT_MINOR_CONSTRUCTION`；
  `document_minor` **最前面**判定 `snapshot.has_construction_geometry()` → 81，其次 drawing
  revisions 80、tangent 79…。
- `cad-store-zip/src/read/max_entry_bytes.rs`：读 gate 在 minor < 81 且
  `has_construction_geometry()` 时以 `ymodel.unsupported_minor` 拒绝。
- `cad-db/src/snapshot/has_bom_rollup.rs`：新增
  `DocumentSnapshot::has_construction_geometry()`（任一元素 `render_attributes.construction
  == true`；只认真 `true`，缺失/false 不抬档）。
- `cad-store-zip/src/minor.rs` 顶层档位断言更新为
  `FORMAT_MINOR_CONSTRUCTION == ymodel::FORMAT_MINOR`、drawing revisions = 81 - 1；导出
  `FORMAT_MINOR_CONSTRUCTION`。
- `cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 80 → 81 并补文档注释。
- `cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
  `FORMAT_MINOR` 固定值 81，说明文字补 `construction geometry to 81`。
- 新增 `cad-store-zip/tests/construction_minor.rs`：construction 写 81 并重开保留；普通
  文档保持 minor 4；minor 80 带 construction 被 `ymodel.unsupported_minor` 拒绝；minor 80
  无 construction 仍可打开。

## 前端

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts`：Sketch 页签 `SKETCH_MODIFY` 末尾新增
  `{ id: 'mechanical.construction', labelKey: 'draw.kind.construction', icon: 'line',
  command: 'CONSTRUCTION' }`。
- `apps/desktop-ui/src/commands/catalog.ts` 末尾新增
  `{ id: 'CONSTRUCTION', labelKey: 'draw.kind.construction', icon: 'line', group: 'modify' }`；
  `apps/desktop-ui/src/commands/command-domains.ts` 的 mechanical 域表加入 `'CONSTRUCTION'`。
- 裸命令无需 `ARGUMENT_COMMANDS` 条目（`CONSTRUCTION` 无参数；带参数在前端按
  `command.unsupported` 拒绝，`ARGUMENT_COMMANDS` 精确键序测试不变）。
- `apps/desktop-ui/test/helpers-host-names-a.ts` 的宿主词表镜像加入 `'CONSTRUCTION'`。
- i18n：`crates/cad-ui-core/i18n/zh-CN.json` 加 `"draw.kind.construction": "构造几何线"`，
  `en.json` 加 `"draw.kind.construction": "Construction Geometry"`；**不**加
  `draw.kind.construction.hint`（帮助中心候选保持隐藏）。
- 计数/摘要变化：
  - `draw.kind.*` 标签（不含 `.hint`）：880 → **881**；
    `ui-copy-clean-batch10` 摘要 zh-CN = `27d1766fbc686a13d87d5f41a6443f13d5b4b9e72513b2b1dd1cc7d6ce782ab0`，
    en = `1753013f632fcadbfbff8f963200440bcf81731ec14508bb576c4ad098cc2f69`。
  - `draw.kind.*.hint` 仍为 752（未加 hint）。
  - 帮助中心总条目 158 → **159**；显式 hintKey 仍为 34；候选 124 → **125**；可见 hint
    仍 43；缺失候选 115 → **116**（同 `mechanical-help-simplified` 同步更新）。
  - `mechanical-help-center.test.ts` 行数保持 986（未增行）。
- 新测试 `apps/desktop-ui/test/mechanical-construction.test.ts`：Sketch 行、catalog 行、
  domain 归属、i18n 两侧键/值、裸命令准入与带参拒绝、源级行存在与 ribbon 文件 ≤1000 行。

## 测试新增/更新（源码，未运行）

- `crates/cad-app/src/tests/construction.rs`：toggle 与 undo、两步回到原状、混合集统一 true、
  空选择/文本/块成员/子元素/其它文档/实体不存在/Viewer 拒绝、EXTRUDE 闭合轮廓排除
  construction 且不写事务、普通轮廓仍闭合、LOFT 跳过 construction section、snapshot 重装保留
  construction 且 profile 仍排除。
- `crates/cad-representation/src/tests/construction.rs`：construction LINE 虚线 vs 普通 LINE
  连续、行型 scale 保留、conic 退出 SDF 走 chord 虚线、INSERT 内 construction 也虚线（纯
  CPU representation 测试，不依赖 GPU）。
- `crates/cad-db/src/snapshot/elements/tests.rs`：round-trip 写 `construction: true`，确认
  false 省略该键。
- `crates/cad-store-zip/tests/construction_minor.rs`：见上。

## 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-db --locked render_attributes_round_trip_with_nan_scale_and_clip
cargo test -p cad-store-zip --test construction_minor --locked
cargo test -p cad-app construction --locked
cargo test -p cad-representation construction --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-store-zip --test archive --locked
(cd apps/desktop-ui && node --test test/mechanical-construction.test.ts test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts test/mechanical-simplified-commandmanager.test.ts test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts test/domain-ribbon-placement.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
cargo fmt --all -- --check
```

## 证据边界

- 本 lane **未运行**任何 cargo test/build/check、npm test/build、tsc 或截图命令；全部为
  **NOT RUN**，以上测试与门禁由主控执行。
- 运行期/渲染虚线像素/GPU 结论 NOT VERIFIED（本文件只登记纯 CPU representation 测试与源码
  契约）。
