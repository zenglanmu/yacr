# 验证记录：机械设计域第 167 轮 — 装配树镜像实例标记（`mirrormarker`）

分支：`solidworks/r167-mirrormarker`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r167-mirrormarker`，基于 main
`78a466aaa`，含第 166 轮全部工作）。

**本 lane 的编译、测试、`cargo check`、clippy、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`npx tsc`、i18n 与门禁脚本全部 NOT RUN**：只编辑了
源码、测试与本文档，所有验证由主控统一运行。运行事实全部 NOT VERIFIED。

## 目标与行为摘要

装配 FeatureManager 树的**组件行**新增派生的 `mirrored` 标记（布尔），仅用于提示
该组件是镜像实例；不新增持久化字段、schema/minor、命令 ID、诊断码、插件或新 IPC。

- **host 推导**（`crates/cad-host/src/mechanical.rs`）：组件行遍历
  `SemanticGeometry::Insert { transform, .. }`，用
  `transform.determinant()` 计算 INSERT 变换 3×3 线性部分的行列式（
  `Transform3::determinant` 即
  `m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
   - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
   + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])`），`mirrored = det < 0.0`。
  正常旋转/平移 det = +1（非镜像）；`MIRRORCOMPONENT` 生成的副本是反射，det < 0
  （镜像）；均匀缩放保持符号，仍能正确报告是否反射；非有限 determinant 不报告为
  镜像。无 Insert 的回退与非 component 行（skip/mate/sketch/feature/weldment/
  cutlist/body）恒为 `mirrored: false`。
- **host 结构**（`crates/cad-host/src/mechanical.rs`）：`MechanicalTreeRow` 新增
  `pub mirrored: bool`，13 处构造点中只有组件行按 determinant 填值，其余 12 处补
  `false`。
- **wire**（`crates/cad-ui-core/src/mechanical.rs`）：`MechanicalTreeRow` 新增
  `#[serde(default, skip_serializing_if = "std::ops::Not::not")] pub mirrored: bool`。
  `false` 不写入 wire，旧 JSON 无该字段时解码为 `false`，保持旧响应形状兼容；
  `MechanicalTreeResponse::from_host` 透传 host 字段。
- **前端模型**（`apps/desktop-ui/src/domains/mechanical/tree.ts`）：`MechanicalRow`
  新增 `readonly mirrored: boolean`；`parseMechanicalTreeAnswer` 以
  `fields.mirrored === true` 归一化（非布尔真值/缺省均为 `false`）。
- **前端渲染**（`apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx`）：
  仅在组件行映射内，名称 span 之后、`#id` 之前，当 `row.mirrored === true` 时渲染
  `<span className="sw-tree__mirror" title={t('assembly.tree.mirrored')}>
  {t('assembly.tree.mirrored')}</span>`。行 label 文本仍由
  `row.token === 'component' ? t('assembly.tree.component') : row.token` 给出；
  行 key、选择 id、onClick/onKeyDown、快捷菜单、其它行分组均未改。
- **样式**（`apps/desktop-ui/src/domains/mechanical/mechanical-manager.css`）：追加
  `:root[data-domain="mechanical"] .sw-tree__mirror` 小号弱化文字规则（仍在机械域
  scoped 下，无新选择器域外泄漏）。
- **i18n**：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 新增 1 键
  `assembly.tree.mirrored`（zh-CN `镜像实例`，en `Mirrored instance`）；总数
  11008 → **11009**，`pending-copy.test.ts` 的 `TOTAL_KEYS` 与测试名同步为 11009。
  无占位符；不新增 `draw.kind.*` 键。
- **不改**：`app_assembly_mirror.rs` / `MIRRORCOMPONENT` 行为、装配配合、属性面板、
  schema/`FORMAT_MINOR`、命令 ID、插件、依赖/patch、`row-context-menu.ts`
  （镜像行仍是 `component`）。

## 文件清单

- `crates/cad-host/src/mechanical.rs`：`MechanicalTreeRow.mirrored` 字段、组件行
  determinant 推导、其余 12 处构造点补 `false`。
- `crates/cad-ui-core/src/mechanical.rs`：wire 字段（默认 false、false 省略、
  `from_host` 透传）。
- `crates/cad-host/src/tests/mechanical/body_entity.rs`：
  - 既有 feature/body/sketch/assembly 组件断言补 `mirrored == false`（未放宽）；
  - 新增 `mirrored_components_are_derived_from_the_insert_transform_determinant`：
    同一 block 下 5 个 INSERT —— 恒等（false）、X 轴反射（true）、Z 轴 90° 旋转
    （false）、Y 轴反射×平移（true）、均匀缩放×平移（false）；断言组件行 token/
    status/id 与 `(id, mirrored)` 序列完全匹配。
- `crates/cad-ui-core/src/host_read/tests.rs`：3 处 `MechanicalTreeRow` 构造补
  `mirrored: false`，现有 wire 形状/round-trip 断言不变。
- `crates/cad-ui-core/src/session/tests/tests_mechanical.rs`：新增
  `from_host_passes_the_mirrored_marker_and_false_stays_off_the_wire`（false 行
  JSON 无 `mirrored` 键、true 行为 `"mirrored":true`、revision 透传、round-trip）
  与 `a_wire_row_without_the_marker_decodes_as_not_mirrored`（旧 JSON 解码为
  false）。
- `apps/desktop-ui/src/domains/mechanical/tree.ts`、`MechanicalTree.tsx`、
  `mechanical-manager.css`：类型、解析、标记渲染与 scoped 样式。
- `apps/desktop-ui/test/mechanical-tree-mirror.test.ts`（新）：parser 对缺省/
  `true`/字符串/数字的处理；`tree.ts` 类型与解析源扫描；`MechanicalTree.tsx`
  仅组件行读取 `row.mirrored`、label 映射保持、无 `mirrored` 行种类；快捷菜单
  源码不含 `mirrored`；两语料该键非空且不同；CSS 规则 scoped。
- `apps/desktop-ui/test/mechanical-domain.test.ts`：parser 深比较断言补
  `mirrored: false`。
- `apps/desktop-ui/test/mechanical-tree-{context-toolbar,filter,selection,structure}.test.ts`、
  `apps/desktop-ui/test/mechanical-row-context-menu.test.ts`：`row()` helper 补
  `mirrored: false` 默认值。
- `apps/desktop-ui/test/pending-copy.test.ts`：`TOTAL_KEYS` 11008 → 11009。
- `crates/cad-ui-core/i18n/zh-CN.json`、`en.json`：`assembly.tree.mirrored`。
- 本文档。

## 测试覆盖与同步点

- Rust host：det<0 只标记反射实例；正常旋转/平移/正缩放不标记；非 component 行
  恒 false（feature/body/sketch 断言；mate/weldment/cutlist 构造点为 false）。
- Rust wire：`mirrored=false` 省略序列化、缺省反序列化为 false、`true` 保留、
  `from_host` 透传。
- 前端：parser 归一化、组件行渲染分支与 i18n 键、菜单/行种类不变、i18n 总数。
- `MIRRORCOMPONENT` 端到端：`cad-app` 现有 `crates/cad-app/src/tests/assembly_mirror.rs`
  已断言副本 `Transform3::determinant() == -1.0`（镜像副本 placement）；`cad-app`
  不依赖 `cad-host`，无法在同 crate 调 `mechanical_tree`，因此树侧用 host fixture
  直接构造反射 INSERT 覆盖（同上新增 host 测试）。未改 `MIRRORCOMPONENT` 行为。

## 未验证 / 风险点

- 所有编译、测试、fmt、clippy、TS 检查、i18n 脚本与门禁脚本由主控运行（本 lane
  NOT RUN）。
- 前端无 DOM/React 渲染级测试；标记的视觉间距、颜色与选中态样式未做截图/像素
  验证。CSS 仅做 scoped 选择器与源码契约（现有结构测试同时检查所有选择器均以
  `:root[data-domain="mechanical"]` 开头）。
- 树行字段仅网络派生，无持久化；若未来 INSERT 变换含非仿射/奇异矩阵，det<0 仍
  会按负值报告镜像，当前 `MIRRORCOMPONENT`/旋转/平移/缩放均非奇异。
- `MechanicalTree.tsx` 983 行，接近 1000 行代码文件上限但未超限。

## 主控验证命令

```bash
cargo test -p cad-host --lib mechanical --locked
cargo test -p cad-ui-core --lib mechanical --locked
cargo test -p cad-app --lib mirror --locked
cargo check -p cad-app -p cad-ui-core -p cad-host --all-targets --locked
# clippy 8 crate（按仓库惯用命令；本 lane 未运行）
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py          # 预计 11009 键
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-fixture-manifest.py
```
