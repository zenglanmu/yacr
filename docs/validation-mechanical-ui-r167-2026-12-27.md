# 机械设计域 UI / 能力复刻第 167 轮验收（2026-12-27）

本轮 1 条 lane（`mirrormarker`，Rust host/ui-core + 前端 + i18n：装配树标记镜像实例；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `8fa6a8fa5` | **装配树标记镜像实例**（lane `mirrormarker`，19 文件）：`cad-host/src/mechanical.rs` `MechanicalTreeRow` 新增 `pub mirrored: bool`；组件行 `SemanticGeometry::Insert { transform, .. }` 的 `transform.determinant() < 0.0`（3×3 线性部分：旋转/平移 det=+1、反射负值、正缩放保持符号、NaN 不标记；`MIRRORCOMPONENT` 复制件 det=−1）；其余 12 处非组件构造点补 `mirrored: false`；`cad-ui-core/src/mechanical.rs`：`#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub mirrored: bool`（false 不进 wire、旧 JSON 解码 false；`from_host` 透传）；前端 `tree.ts` `MechanicalRow` 增 `readonly mirrored: boolean`、`parseMechanicalTreeAnswer` 归一化 `fields.mirrored === true`；`MechanicalTree.tsx`（983 行）仅组件行且 `row.mirrored === true` 时名称后渲染 `<span className="sw-tree__mirror" title={t('assembly.tree.mirrored')}>{t('assembly.tree.mirrored')}</span>`（label/key/选择/右键菜单/其它行不变）；`mechanical-manager.css` scoped 规则；i18n +1 键 `assembly.tree.mirrored`（zh 镜像实例 / en Mirrored instance；总数 11008→**11009**）；无持久化/schema/minor/命令 ID/诊断/插件；测试：host 新 `mirrored_components_are_derived_from_the_insert_transform_determinant`（恒等/旋转/缩放 false，X/Y 反射 true）+ 既有 feature/body/sketch/assembly 断言补 mirrored=false；ui-core 新 from_host + serde 省略/旧 JSON 解码测试 + `host_read/tests.rs` 3 处构造补 false；前端新 `mechanical-tree-mirror.test.ts`（parser 字面 true 语义、源扫描组件行标记与 label 保持、菜单无分支、CSS scoped、语料键）；`mechanical-domain.test.ts` 深比较补 mirrored:false；5 个 tree/menu 测试 helper 补默认值；`pending-copy.test.ts` TOTAL_KEYS 11009；`cad-app` 不可依赖 `cad-host`，未加 app→host 树断言（既有 `assembly_mirror.rs` 已断言镜像副本 `determinant() == -1.0`）。 |
| `2f8f0d268` | 主控修复：`cargo fmt --all`（host `body_entity.rs`/ui-core `tests_mechanical.rs` 测试换行）；`cad-app --lib` 并行偶发 `mesh_solids::split_solid...` 失败单跑通过（无关既有 flake），重跑全套通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r167-mirrormarker.md`；本轮无布局/命令变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 装配树里由镜像（反射变换）得到的组件实例在名称后显示“镜像实例 / Mirrored instance”标记
  （`MIRRORCOMPONENT` 生成的副本）；普通组件不显示；旧保存文件打开后该标记自动按变换推导（无需
  新数据）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-host -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-host --lib mechanical --locked                  PASS 17 passed
cargo test -p cad-ui-core --lib mechanical --locked               PASS 6 passed
cargo test -p cad-app --lib split_solid_starts_one_job --locked   PASS 3 passed（并行首跑偶发失败，单跑通过；重跑全套通过）
cargo test -p cad-app --lib --locked                              PASS 5086 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1563 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6578 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11009 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7383 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/标记间距/选中态 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 8-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 178 → **179**）；`.ymodel` minor 保持 **97**。

边界：`mirrored` 由 INSERT 变换 3×3 行列式 < 0 推导（旋转/平移 det=+1、反射负值、正缩放保持符号、NaN 不标记；奇异/非仿射矩阵仍按负 determinant 报告；仅组件行；旧 JSON 无字段解码为 false；false 不序列化）；仅由反射变换得到的实例（`MIRRORCOMPONENT` 复制件）显示标记，非镜像实例无标记；无 DOM/React 渲染级测试（parser 字面语义 + 源扫描，同仓库风格），视觉间距/选中态未截图验证；`MechanicalTree.tsx` 983 行（接近上限）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
