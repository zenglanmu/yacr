# 机械设计域 UI / 能力复刻第 141 轮验收（2026-12-27）

本轮 1 条 lane（`distancecenter`，Rust assembly；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `62315a8ff` | **MATE DISTANCE 两球心距离**（lane `distancecenter`，11 文件）：新 `assembly/mate_distance.rs`（128 行）：抽出 Distance 共享公式（`face_center_distance_delta` 自 r140 逐字搬移 + `center_pair_distance_delta`）：两球心 `flipped` → None（无另一侧；`MATEFLIP` 预校验 → `mateflip.unsupported_reference: the last distance mate has no flipped solution` 零写入）；`value` 有限 ≥0；`separation`、`distance=|separation|`、重合中心（≤1e-12）确定性 `+X`；`translation(direction·(value − distance))` 仅平移第二中心组件无旋转；解后中心距 = value；稳态幂等；`assembly_mate.rs`（971 行）Face/Center 块改用 helper + Center/Center 分支；`assembly.rs` 注册 `mod mate_distance;`；`app_assembly.rs`（998 行）`face_center` 条件追加 `|| (first_center && second_center)`，`distance_reference` 消息追加 “or two spherical centre references”；球心+轴/球心+边/平面+轴等仍拒；面–面/轴–轴/边–边/平面–球心 Distance 不变；`mate_flip.rs`/`transform_is_noop.rs`/`cad-domain/src/assembly.rs` 仅注释；无 schema/minor/命令/前端语法变化；i18n 未改；旧拒绝组同步（`assembly_distance_point.rs` 删球+球双向 2 项 8→6、`assembly_distance_axis.rs` 删 1 项 8→7，函数更名）；新 `assembly_distance_center.rs` 786 行 5 项（中心距 8→5 仅平移无旋转+一事务一步 undo+幂等+MATEFLIP 拒绝码零写入+undo；任意方向 10→4；重合 +X 与 value 0 无写入/翻转拒绝；保存重开；球心+轴/轴+球心/球心+边/边+球心拒绝与值 None/−5/NaN/∞ 既有 invalid_value）。 |
| `837804c3a` | 主控修复：重开测试 `rows[0]["flipped"]` 对 false 行为 `Null`（表只在 true 时写 flipped）→ 改用 `get("flipped").and_then(as_bool).unwrap_or(false)`；clippy `type_complexity`（测试 cases 数组 allow）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r141-distancecenter.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 装配“距离”配合支持两个球面（球心/点）之间距离：只平移第二组件沿中心连线到指定间距；重合
  球心按固定方向（+X）分开；两球心之间没有“另一侧”，`MATEFLIP` 会被拒绝并说明原因；球心+轴/边
  组合仍拒绝。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-domain --all-targets --locked       PASS
cargo test -p cad-app --test assembly_distance_center --locked    PASS 5 passed
cargo test -p cad-app --test assembly_distance_point --locked     PASS 7 passed
cargo test -p cad-app --test assembly_distance_axis --locked      PASS 8 passed
cargo test -p cad-app --test assembly_distance_edge --locked      PASS 6 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked PASS 6 passed
cargo test -p cad-app --lib assembly --locked                     PASS 73 passed
cargo test -p cad-app --lib --locked                              PASS 5008 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7346 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n/命令语法变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 153 → **154**）；`.ymodel` minor 保持
**97**。

边界：两球心距离 = 中心间距，仅平移第二组件；重合中心用确定性 +X；无翻转侧（MATEFLIP 拒绝）；
球心+轴/球心+边/平面+轴等仍拒；`draw.kind.mateflip.hint` 未列点对（文档写明）；`assembly_mate.rs`
971、`app_assembly.rs` 998 行。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
