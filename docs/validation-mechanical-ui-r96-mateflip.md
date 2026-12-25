# 第 96 轮机械设计域：配合对齐翻转 + 锁定旋转（mateflip lane）

本 lane 实现官方 `Show flip alignment and lock rotation after quick mates` 的底层能力：
持久化 `flipped`、新配合种类 `LOCKROTATION`、新命令 `MATEFLIP`（并登记前端命令目录/语法）。
Context Toolbar 偏好与按钮由另一条 lane 负责，本 lane 不实现。

## 验证状态

**全部 NOT RUN**。按主控约束，本 lane 没有运行 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图或其它验证脚本；只编辑源码、测试与文档。
下面“主控验证命令”供主控执行，所有结果以主控实跑为准。

## 改动

### 领域与持久化

- `crates/cad-domain/src/assembly.rs`
  - `MateKind` 新增 `LockRotation`（serde snake_case / token `"lock_rotation"`）。
  - `MateRow` 新增 `#[serde(default, skip_serializing_if = "is_false")] pub flipped: bool`；
    `deny_unknown_fields` 保留。
  - 表校验：`LockRotation` 只允许整组件（带子元素报
    `assembly.mate.lockrotation_origin_only`），必须带有限有符号角 `(-180, 180]`
    （缺值/越界报 `assembly.mate.value`）；`Lock` 原有整组件规则不变。
  - 单元测试：`lock_rotation` token/kind 往返、旧 payload 缺 `flipped` 解码为 `false` 且
    序列化省略 `false`、`flipped: true` 往返保真、`LockRotation` 子元素/角度校验。
- `crates/cad-app/src/assembly/assembly_mate.rs`
  - `AssemblyMate` 新增 `flipped: bool`；`mates_to_table` / `mates_from_table` 双向映射。
  - `has_mate` 语义保持：同 kind/value/components/sub_elements 视为同一配合，不看 `flipped`。
  - 子元素配合求解 `sub_element_delta(..., flipped)`：
    - `Coincident` 面：默认 target `-first_normal`，flipped 为 `+first_normal`；
    - `Coincident` 边与 `Parallel`（面/边）：默认 `+first_normal`，flipped 为负向；
    - `Angle` / `Perpendicular` 在 flipped 时返回 `None`（命令层拒绝，不猜）；
    - `Distance` / `Lock` / `LockRotation` 子元素不产生 delta。
- `crates/cad-app/src/assembly/transform_is_noop.rs`
  - 原点 `Parallel`：flipped 时目标为 `-local_x(first)`（绕插入点 180°），否则
    `local_x(first)`；`solved_mate_entities` 把 `mate.flipped` 传入子元素与原点分支。
  - `LockRotation`：创建时以 `lock_rotation_angle` 计算 first→second local X 的
    **有符号**相对角（度，绕世界 Z，值域 `(-180, 180]`，`-180` 规范到 `180`），存入 `value`。
    求解器用带符号绝对目标 helper `local_x_target_rotation`（由当前相对角与目标角之差
    决定旋转量）把 second 转回存的相对角；二次求解为 no-op（差值 < 1e-9 即跳过）。
  - 其它配合全部运行完后追加一个有界 `LockRotation` 复算 pass，使锁定旋转在列表顺序上
    压过后续的 `Angle`/`Parallel` 等配合（“被别的配合转走后拉回存值”）。
- `crates/cad-app/src/app_assembly.rs`
  - `MATE LOCKROTATION`：只接受两个整组件；spec 带标量走既有 `assembly.mate.value` 拒绝；
    创建时把当前有符号角写入 `value`；重复添加同一对组件同一角经 `has_mate` 去重。
  - 新命令 `MATEFLIP`（`flip_last_mate`）：
    - 无 payload；带 payload 报 `mateflip.takes_no_argument`；
    - 取 `session.assembly_mates` 最后一条；空表报 `mateflip.no_mate`；
    - 可翻转：`Parallel`（原点或面/边）、带子元素的 `Coincident`（面/边）；
      其它（原点 `Coincident`、`Distance`、`Angle`、`Perpendicular`、`Lock`、
      `LockRotation`）报 `mateflip.unsupported_kind: <kind token>`；
    - 切换该条 `flipped`，对全部配合重新 `solved_mate_entities`；
    - 有几何变化时按 `apply_mate` 相同模式 `publish_candidate`，
      `DrawingUndoRecord::entity_only`：一条事务 / 一步撤销；
    - 无几何变化（例如求解器无更新）也持久化 `flipped` 并返回成功诊断；
    - 诊断 `mateflip.applied`，消息写明 `flipped=true|false`、kind token 与组件 id；
    - 与 `MATE`/`DELMATE` 一致：配合元数据（含 `flipped`）是会话层状态，不进 undo；
      undo 恢复几何，不恢复 `flipped` 标记。
- 命令登记/授权：
  - `crates/cad-app/src/command_id/ids.rs`：`CommandId::MateFlip`（doc 注释含行为与拒绝码）。
  - `crates/cad-app/src/command_id/capabilities.rs`：Work-only。
  - `crates/cad-app/src/application_edit_dispatch.rs`：编辑阶段调度。
  - `crates/cad-app/src/app_drawing/drawing_create/drawing_command.rs`：
    `CommandId::MateFlip => self.flip_last_mate(...)`。
  - `crates/cad-ui-core/src/session/commands/command_table/base.rs`：`("MATEFLIP", CommandId::MateFlip)`。
- `crates/cad-ui-core/src/session/assembly_arguments.rs`：`MATE LOCKROTATION` 解析为
  `AssemblyMateSpec { kind: LockRotation, value: None }`；不支持的 MATE 语法提示同步。

### `.ymodel` format minor 77

- `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR` 76 → **77**，追加 minor 77 说明。
  只有 mates 行带 `flipped: true` 或 `kind: "lock_rotation"`（含其 `value` 有符号角）时抬高
  到 77；普通 mates 行保持 minor 37 的既有档位；pre-77 reader 拒绝未知 key/kind 而不是忽略。
- `crates/cad-db/src/snapshot/mate_alignment_tier.rs`（新文件，模块树注册）：
  `DocumentSnapshot::has_mate_alignment()` 扫描 `TableKind::Mates` 行，存在
  `flipped == true` 或 `kind == "lock_rotation"` 即为 true。
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`：
  `FORMAT_MINOR_MATE_ALIGNMENT = 77`、与 76 相邻的常量断言、`document_minor` 顶部判定。
- `crates/cad-store-zip/src/read/max_entry_bytes.rs`：minor < 77 的档案若携带
  `has_mate_alignment()`，以 `ymodel.unsupported_minor` 拒绝。
- `crates/cad-store-zip/src/minor.rs`：tier 表中登记 77；顶层断言改为
  `FORMAT_MINOR_MATE_ALIGNMENT == cad_domain::ymodel::FORMAT_MINOR`，其余链条顺延。
- `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
  顶层 minor 固定值由 76 更新为 77，说明文字追加。
- 新测试 `crates/cad-store-zip/tests/mate_alignment_minor.rs`：
  - `flipped: true` 行 / `lock_rotation` 行写入 → minor 77 且重开保留；
  - 普通 `parallel` 行仍为 minor 37，不带 tier；
  - minor 76 + 新字段归档按 `ymodel.unsupported_minor` 拒绝；
  - minor 76 无新字段档案仍可打开，minor `FORMAT_MINOR + 1` 被拒绝。

### 前端命令登记

- `apps/desktop-ui/src/commands/catalog-draw-annotate.ts`：新增
  `{ id: 'MATEFLIP', labelKey: 'draw.kind.mateflip', icon: 'align', group: 'modify' }`
  （实际切片文件，`catalog.ts` 汇总）。
- `apps/desktop-ui/src/commands/command-domains.ts`：mechanical 专属表加入 `'MATEFLIP'`。
- `apps/desktop-ui/src/commands/argument-assembly-grammar.ts`：MATE 无值种类接受
  `LOCKROTATION`。
- `apps/desktop-ui/test/helpers-host-names-a.ts`：host 词表镜像加入 `'MATEFLIP'`。
- `apps/desktop-ui/test/assembly-domain.test.ts`：语法接受 `LOCKROTATION`/拒绝带值形式，
  catalog 断言加 `MATEFLIP` 与 `draw.kind.mateflip`。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）：新增 `draw.kind.mateflip` 与
  `draw.kind.mateflip.hint`（两目录键集一致）。
  `MATEFLIP` 不在 ribbon/menu 行内，Help Center 条目集合不变。

### 测试补充（cad-app / cad-ui-core）

- `crates/cad-app/tests/assembly_roundtrip.rs` 注册新模块
  `crates/cad-app/tests/assembly_roundtrip/assembly_roundtrip_mate_flip_and_lock_rotation.rs`：
  - 原点 Parallel `MATEFLIP`：绕插入点 180°（精确比较 local X 与插入点），二次翻转还原；
  - flip 后快照/重开保持 `flipped` 解；
  - `MATEFLIP` 一步 undo 恢复几何、会话 `flipped` 保留；
  - 无配合 / DELMATE 后无配合 / 带 payload / Viewer 模式 / 全不支持种类按 token 拒绝；
  - `MATE LOCKROTATION`：± 有符号角（-45°/30°/180°）存储、二次添加去重、快照/重开二次
    求解 no-op；
  - 先 LockRotation 再 `MATE ANGLE`：Angle 移动后由锁定旋转拉回存值；
  - LockRotation 标量 payload 拒绝。
- `crates/cad-app/tests/assembly_face_mate.rs`：
  - 面 Coincident flip 反向法向关系（几何/重开验证）；
  - 边 Coincident flip 反向边方向（min y 验证）；
  - 面 LockRotation 以 `assembly.mate.lockrotation_origin_only` 拒绝。
- `crates/cad-app/src/assembly/assembly_mate.rs` 单元测试：子元素 flipped 目标语义、
  Angle/Perpendicular 不猜。
- `crates/cad-ui-core/src/session/tests/tests_mate.rs`：`MATE LOCKROTATION` 与带标量拒绝语法；
  `MATEFLIP` 为 Work-only 裸命令（无本地参数语法）。
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary.rs`：
  `MateFlip => "MATEFLIP"`；`command_normalization_covers_every_variant.rs` 的
  `EXPECTED_COMMAND_COUNT` 361 → 362。

## 主控验证命令

```bash
# Rust（先做基础编译/契约）
cargo test -p cad-domain assembly --locked
cargo test -p cad-app --test assembly_roundtrip --locked
cargo test -p cad-app --test assembly_face_mate --locked
cargo test -p cad-app --lib assembly --locked
cargo test -p cad-db --lib snapshot --locked
cargo test -p cad-store-zip --test mate_alignment_minor --locked
cargo test -p cad-store-zip --test layer_settings_minor --locked
cargo test -p cad-store-zip --lib minor --locked
cargo test -p cad-store-zip --test archive --locked
cargo test -p cad-ui-core --lib tests_mate --locked
cargo test -p cad-ui-core --lib command_normalization_covers_every_variant --locked
cargo test -p cad-host --lib mechanical --locked

# 前端
(cd apps/desktop-ui && npm test)

# 格式/静态门禁（主控按常规全量跑）
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

以上全部 **NOT RUN**。

## 风险点 / 未验证假设

1. **未编译**：新增的穷举 `match`（`MateKind` 的所有 match、`CommandId` 的 selector 表、
   `Transform3` 求解器分支）只做了人工核对，需主控编译确认。
2. **测试数值假设**：面/边 flip 测试的几何断言（面 Coincident flip 后 B 的 min z 为 0、
   边 flip 后 min y 为 -10）基于当前求解器 `rotation_between` 的轴向选择与夹具坐标推导，
   未实跑；如果实际旋转轴/角数值与推导不同，断言需要按真实求解结果调整（语义不变）。
3. **LockRotation 优先级**：主循环后追加一个独立的 LockRotation pass，保证列表顺序上
   锁旋转最后生效；如果主控期望“列表后项覆盖前项”的原有顺序语义，这一处需要复核
   （当前需求是“被别的配合转走后拉回存值”，本实现按锁定优先处理）。
4. **`tests_mate.rs` 的 MATEFLIP 空会话错误文本**：断言容忍 `document not open` /
   `mateflip.no_mate` / `mateflip.`；实际错误分类需实跑确认。
5. **前端 plugin 镜像**：`apps/desktop-ui/test/agent-plugin.test.ts` 断言
   `plugins/ai-agent/src/domains/command-ownership.ts` 的 mechanical 表与
   `DOMAIN_COMMANDS.mechanical` 相等。本 worktree 的 `plugins/ai-agent` 子模块未初始化，
   lane 未编辑子模块；主控需把 `MATEFLIP` 镜像进 plugin 的 mechanical 表（或按既有
   `chore(plugins)` 流程处理），否则该测试会在初始化子模块后报 ownership drifted。
6. **i18n / Help Center 计数**：新增 `draw.kind.mateflip.hint` 不在 ribbon/menu 行内，
   预期不改变 Help Center 可见 hint 行/候选计数；未实跑确认。
7. **`MATEFLIP` 前端 `canCommand`**：仅登记 catalog/domain/vocabulary；未跑 UI 测试，
   另一 lane 的 Context Toolbar 按钮假定 `MATEFLIP` 与 `MATE LOCKROTATION` 存在。
