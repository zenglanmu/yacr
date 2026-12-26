# 机械设计域 UI 第 133 轮 lane `pendingcopy` 验证记录（2026-12-27）

分支：`solidworks/r133-pendingcopy`；基线：`4f0ac4345`。本 lane **只改文案与测试**，未改
`apps/desktop-ui/src`、Rust 或其它组件逻辑。

本轮主题：停用陈旧的“尚未支持/不可用”用户文案；更新仍被引用（字符串引用）的两条为当前真实
能力；删除 8 条在源码/测试中已无引用的陈旧 pending 键。两个目录（`zh-CN`、`en`）成对修改。

## 1. 陈旧文案清单

| 处置 | 键 | 旧 zh 文案 | 旧 en 文案 |
|---|---|---|---|
| 保留并更新 | `mechanical.pending.drawing` | 当前版本没有工程图/图纸模型；不会创建视图或图纸。 | This version has no drawing/sheet model; no view or sheet is created. |
| 保留并更新 | `assembly.mates.pending` | 相切配合适用于圆柱面与平面。 | Tangent mates apply to a cylindrical face and a planar face. |
| 删除（8 条） | `mechanical.pending.configurations` | ConfigurationManager 暂不提供创建/切换界面；配置随文件保存，不在此处编辑。 | ConfigurationManager does not offer a create/switch interface yet; configurations stay in the file and are not edited here. |
| 删除 | `drawing.pending.projected_view` | 投影视图当前不可用：没有视图拾取/投影方向选择。 | Projected views are not available: there is no view pick or projection-direction selection. |
| 删除 | `drawing.pending.smart_dimension` | 工程图智能尺寸当前不可用：没有视图几何拾取与标注模型。 | Drawing smart dimensions are not available: there is no view-geometry pick or annotation model. |
| 删除 | `drawing.pending.model_items` | 模型项目当前不可用：没有从模型派生尺寸/注释的通道。 | Model items are not available: there is no model-derived dimension/note channel. |
| 删除 | `drawing.pending.bom` | 材料明细表当前不可用：没有 BOM 表模型与视图关联。 | Bill of materials is not available: there is no BOM table model or view association. |
| 删除 | `drawing.pending.weld_symbol` | 焊接符号当前不可用：没有焊件域与符号库。 | Weld symbols are not available: there is no weldment domain or symbol library. |
| 删除 | `drawing.pending.properties` | 工程图属性当前不可用：图幅/比例/标题栏字段不可编辑。 | Drawing properties are not available: sheet size, scale and title-block fields are not editable. |
| 删除 | `assembly.pending.more_mates` | 更多配合类型：当前支持重合、平行、垂直、距离、角度、锁定、同轴心、对称与相切。 | More mate types: coincident, parallel, perpendicular, distance, angle, lock, concentric, symmetric and tangent are supported. |

总键数：`11006 → 10998`（两目录各 −8，键集保持完全一致）。

## 2. 两条保留键的新文案与依据

### `mechanical.pending.drawing`

- zh-CN：`工程图操作需要一张活动图纸：先用 MAKEDRAWING 创建图纸。`
- en：`Drawing commands need an active sheet: create one with MAKEDRAWING first.`

依据（源码用途）：

- `apps/desktop-ui/src/domains/mechanical/ribbon.ts:59` 仅声明了
  `const NO_DRAWING = 'mechanical.pending.drawing';`；在该文件及其它 `apps/desktop-ui/src`
  文件中 **没有其它引用**（没有 `pending()` 行或 `hintKey` 使用 `NO_DRAWING`；唯一 pending 行是
  `mechanical.new_part`，使用 `NO_ASSEMBLY`）。因此当前没有 ribbon 条目实际显示这条兜底
  hint；它是历史遗留的命名常量，本轮按指示保留键名，避免改源码。注：同文件第 58 行注释
  “shared "no drawing/sheet model" sentence”仍为旧描述；由于本 lane 不改源码（含注释），未触碰，
  留给主控决定。
- 项目**已有**工程图/图纸模型：`MAKEDRAWING` 创建 A4 图纸/标题栏/投影视图，`NEWSHEET` 追加图纸，
  `DRAWVIEW`/`DRAWDIM`/`DRAWMODELITEMS`/`DRAWSMARTDIM`/`DRAWBOM`/`WELDSYMBOL` 等可执行。
  旧文案“没有工程图/图纸模型；不会创建视图或图纸”与事实不符，因此改为说明工程图操作需要活动
  图纸、先运行 `MAKEDRAWING`。
- 用户可见事实：`drawing.view_palette.no_sheet` 等既有文案同样引导用户先切换到图纸；本键新文案
  与之保持一致，且不含“宿主/未实现/本版本/待定/ADR”等开发措辞。

### `assembly.mates.pending`

- zh-CN：`相切配合支持平面与圆柱面、圆锥面或球面，以及两个圆柱面、圆柱面与球面、圆锥面与球面、两个球面；同轴心配合支持两条轴线、轴线与球心或两个球心对齐。`
- en：`Tangent mates work between a plane and a cylindrical, conical or spherical face, and between two cylinders, a cylinder and a sphere, a cone and a sphere, or two spheres. Concentric mates align two axes, an axis and a sphere centre, or two sphere centres.`

依据（源码用途 + 实际能力）：

- `apps/desktop-ui/src/domains/assembly/MateList.tsx:159-162`：
  `{PENDING_MATE_KINDS.length > 0 ? <p …>{t('assembly.mates.pending')}</p> : null}`。
  `mate-types.ts:93` 的 `PENDING_MATE_KINDS` 当前为空数组（`Object.freeze([] as string[])`），
  9 种配合类型（重合/平行/垂直/距离/角度/锁定/同轴心/相切/对称）都已实现。因此该底部 hint
  当前不会渲染；键名保留是因为 `MateList.tsx` 仍有静态 `t('assembly.mates.pending')` 引用
  （删除会被 `check-i18n.py` 判为缺失键）。
- `MATE_TYPE_COMMANDS`（`mate-types.ts`）9 种类型均为真实命令；`PENDING_MATE_KINDS` 为空。
- 相切支持清单（`crates/cad-app/src/assembly/mate_tangent.rs` 的 `tangent_pair_supported`；
  及 `mate_tangent_cone.rs` 的 `tangent_pair_supported_cone`）：
  - 平面–圆柱（Face + Axis radius Some）
  - 平面–圆锥（Face + Axis radius None + half_angle/apex）
  - 平面–球面（Face + Center）
  - 圆柱–圆柱（Axis + Axis radius Some）
  - 圆柱–球面（Center + Axis radius Some）
  - 圆锥–球面（Center + Axis radius None + half_angle/apex）
  - 球面–球面（Center + Center）
  - 仍拒绝：圆锥–圆锥、圆锥–圆柱、平面–平面、边、整组件（`tangent_pair_supported` 文档注释）；
    新文案只列已支持组合，不暗示圆锥–圆锥/圆锥–圆柱。
- 同轴心支持清单（`crates/cad-app/src/assembly/assembly_mate.rs` `sub_element_delta`
  `MateKind::Concentric` 分支与 `assembly_mate_tests.rs`）：轴线–轴线（圆柱/圆锥面轴）、
  球心–轴线（球面中心落到轴线，或轴线移到过球心）、球心–球心（第二球心移到第一球心）；
  `MATEFLIP` 按名拒绝含球面的同轴心行。新文案对应“两条轴线、轴线与球心或两个球心对齐”。
- 新文案不含开发措辞（DEV_COPY：未实现/未建模/宿主/本构建/pending/not implemented/ADR 等）。

## 3. 删除键的 grep 证据

删除前全量 grep（`apps/desktop-ui/src`、`apps/desktop-ui/test`、`crates`，含 `*.ts/*.tsx/*.rs/*.json`）：

- 源码（`apps/desktop-ui/src`）与 Rust/crates（除 i18n 目录自身）**0 引用**；
- 仅两处测试引用，均为旧文案精确断言/键清单：
  - `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`：`drawing.pending.bom`、
    `drawing.pending.model_items`、`drawing.pending.projected_view`、
    `drawing.pending.properties`、`drawing.pending.smart_dimension`、
    `drawing.pending.weld_symbol`（KEYS 清单 + 旧文案断言，共 13 行断言）；
  - `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`：`mechanical.pending.configurations`、
    `assembly.pending.more_mates`（KEYS 清单 + 旧文案断言，共 5 行断言）。
- 历史 `docs/validation-*.md` 中仍有对旧键的文字记载（历史记录，不在本轮修改范围）。

删除后复查命令：

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r133-pendingcopy
grep -rn -E "mechanical\.pending\.configurations|drawing\.pending\.(projected_view|smart_dimension|model_items|bom|weld_symbol|properties)|assembly\.pending\.more_mates" \
  apps/desktop-ui/src apps/desktop-ui/test crates \
  --include='*.ts' --include='*.tsx' --include='*.rs' --include='*.json'
# 结果：0 命中（exit 1）；仅 crates/cad-ui-core/i18n/*.json 已删除后为 0
```

删除理由：8 个键在 `src` 0 引用、在 crates 0 引用；仅测试中作为陈旧断言存在，已按新事实同步。
选择删除而非保留：它们描述的能力（工程图视图/智能尺寸/模型项目/BOM/焊接符号/图纸属性、配置
管理器、额外配合类型）均已实现或已由真实按钮/键呈现，继续保留会误导并扩大陈旧文案面；测试同步
为“键不存在 + 源码/测试无引用”。

## 4. 测试同步

### 既有测试

- `apps/desktop-ui/test/ui-copy-clean-batch4.test.ts`
  - `drawing.*` 分组从 9 键删为 3 键（保留 `drawing.bom_panel.rollup_hint`、
    `drawing.item.smart_dimension.hint`、`drawing.sheets.hint`）；
  - `KEYS.length` 断言 `35 → 29`；
  - 删除 6 个 `drawing.pending.*` 键的专门断言（旧文案精确匹配），其它断言未放宽。
- `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`
  - `KEYS` 移除 `assembly.pending.more_mates`、`mechanical.pending.configurations`；
  - `KEYS.length` 断言 `118 → 116`；
  - 旧断言替换为当前事实断言：
    `mechanical.pending.drawing` 含“活动图纸”/`MAKEDRAWING` 且不再含旧“没有工程图/不会创建视图或图纸”；
    `assembly.mates.pending` 含“相切配合支持…”/“同轴心配合支持…”且不再含旧“适用于圆柱面与平面”，
    en 对应断言；
  - 两个键仍留在 KEYS 中，继续接受存在性与 DEV_COPY 检查。

### 新测试

`apps/desktop-ui/test/pending-copy.test.ts`（5 项）：

1. 两目录键集一致且总键数各 `10998`；
2. 两条保留键的 zh-CN / en 文案**精确等于**新文案，并通过 DEV 词检查；
3. `ribbon.ts` 仍含 `mechanical.pending.drawing`、`MateList.tsx` 仍含
   `assembly.mates.pending`（解释键为何保留）；
4. 8 个被删键在 zh-CN / en 中均为 `undefined`；
5. 8 个被删键在 `apps/desktop-ui/src` 与 `apps/desktop-ui/test`（递归读取全部
   `*.ts/*.tsx`，含本测试自身）中 0 引用。被删键在测试源码里以
   `['drawing.pending', 'model_items'].join('.')` 形式拼接，避免本测试自身命中。

### 其它计数/键集检查

- `grep` 确认无测试断言 `11006` 或 `drawing.*`/`mechanical.*`/`assembly.*` 命名空间计数；
  仅历史验证文档提到 `check-i18n PASS 11006 keys`。
- `ui-copy-clean-batch5/10` 的 `draw.kind.*` 键数与摘要（887 / 752 / digest）不涉及本轮删除的
  命名空间，不变。
- `check-i18n.py` 的键集一致性、静态引用检查：被删除键在 `src` 与 Rust 无匹配，保留的两个键
  仍存在；`mechanical.pending.drawing` 在 `ribbon.ts` 以普通 `const` 引用，键保留； 
  `assembly.mates.pending` 在 `MateList.tsx` 的 `t('…')` 静态引用，键保留。

## 5. 主控验证命令（全部 NOT RUN）

子智能体未运行任何 `cargo test/build/check`、`npm test`、`npm run build`、`npx tsc`、截图或项目
门禁脚本。静态核对仅用只读 python 解析两个 JSON 确认可解析、键集一致、键数 10998（不作为
门禁证据）。以下均由主控执行：

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r133-pendingcopy
(cd apps/desktop-ui && node --test \
  test/pending-copy.test.ts \
  test/ui-copy-clean-batch4.test.ts \
  test/ui-copy-clean-batch9.test.ts)          # NOT RUN
(cd apps/desktop-ui && npm test)              # NOT RUN（含 tsc）
python3 scripts/check-i18n.py                 # NOT RUN
python3 scripts/check-file-size.py            # NOT RUN
python3 scripts/check-file-naming.py          # NOT RUN
```

## 6. 风险点 / 供主控确认

1. `mechanical.pending.drawing` 当前是 `ribbon.ts` 中的**未使用常量**（仅声明 `NO_DRAWING`，无
   条目渲染）；其新文案在真实 UI 中暂时不会显示。同文件第 58 行 `/** The shared "no drawing/sheet
   model" sentence. */` 注释已与事实不符，但本 lane 不改源码，留给主控决定是否顺手清理。
2. `assembly.mates.pending` 的渲染条件是 `PENDING_MATE_KINDS.length > 0`，而该数组当前为空
   （9 种配合全部实现），所以该新文案当前也不会显示。若未来 `PENDING_MATE_KINDS` 非空，这条
   描述“已支持范围”的 hint 会出现在面板底部——后续如需措辞可再调整，但当前按“更新为真实当前
   支持范围”的指示保留键名。
3. 删除的 8 个键若被仓库外（插件/其它未纳入 grep 的生成物）引用则可能缺键；本仓库
   `apps/desktop-ui/src`、`apps/desktop-ui/test`、`crates` 全量 grep 为 0，`check-i18n.py`
   为最终兜底。
4. 历史 `docs/validation-*.md` 中旧键/旧文案文字保留，不影响代码与词条目录。

## 7. 证据边界

本文件所有项目级验证（测试、`check-i18n.py`、文件大小/命名检查、构建）均为 **NOT RUN**，
由主控在合并前运行并记录；本 lane 仅保证源码/测试/文档编辑与静态 grep 结果。未运行任何
截图或运行期 UI 检查。
