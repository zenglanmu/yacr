# 机械设计域 UI / 能力复刻第 212 轮验收（2026-12-28）

本轮 1 条 lane（`mechanicalcatalog`，前端命令目录：机械域 22 个命令补目录行 + 双语标签，命令面板/建议可搜索；另尝试补 BOM 行编辑/THICKEN 域归属但为避免插件权限镜像漂移回退为共享基座；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `f288a6a58`） | **机械域命令目录补齐**（12 文件）：新 `catalog-mechanical.ts` 37 行（22 行：MAKEDRAWING/NEWSHEET/DRAWTITLE/DRAWVIEW/SECTIONVIEW/DETAILVIEW/DRAWDIM/DRAWSMARTDIM/DRAWMODELITEMS/DRAWBOM/DRAWNOTE/DATUMAXIS/DRAFTCHECK/INTERFERENCECHECK/SECTIONPROPS/BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/BOMSORT/BOMCLEAR/BOMRENUMBER；icon/group 均现有合法值）；`catalog.ts` 246→250（import + 末尾 spread）；i18n zh/en 各 +22 键（draw.kind.*，11036→**11058**）；`pending-copy.test.ts` 11058、`detail-ellipse-panel`/`detail-scale` 11058、`ui-copy-clean-batch5` zhKeys 887→909、`ui-copy-clean-batch10` LABEL_COUNT 887→909 与两 digest 更新（HINT_COUNT 752 不变）；新 `mechanical-catalog.test.ts` 141 行；`command-domains.ts` 增加 8 个归属（后被主控回退）。 |
| 主控修复提交 | ① 回退 `command-domains.ts` 的 8 个归属改动（BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/BOMSORT/BOMCLEAR/BOMRENUMBER/THICKEN）：`agent-plugin.test.ts` 要求插件子模块 `command-ownership.ts` 镜像与宿主域表一致，本轮不改子模块 → 这 8 个命令保持共享基座；对应新测试改为共享基座断言（owner 为空、各域准入）；② `test/helpers-host-names-b.ts` `HOST_NAMES` 补 13 个缺失机械路由名（BOMCLEAR/BOMCOPY/BOMINSERT/BOMMOVEDOWN/BOMMOVEUP/BOMRENUMBER/BOMSORT/DATUMAXIS/DRAFTCHECK/DRAWMODELITEMS/DRAWSMARTDIM/INTERFERENCECHECK/SECTIONPROPS）——之前 `commands.test.ts` “目录恰为路由拒绝死项”与准入测试因镜像缺名失败；③ DRAWTITLE/DRAWNOTE 图标 `text`→`pencil`（`text-tool-affordance` 测试要求 TEXT/MTEXT 专用图标列表），同步新测试期望。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r212-mechanicalcatalog.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令面板/命令建议现在能搜到并看到 22 个机械域命令（此前虽可键入但不在目录中）：新建工程图/新建图纸、
  编辑标题栏、投影/剖面/局部视图、线性尺寸/智能尺寸、模型项目、插入材料明细表、图纸注释、基准轴、
  拔模分析、干涉检查、截面属性，以及 BOM 行插入/复制/上移/下移/排序/清空/重编号；每项都有中英文
  名称与图标（无实现/开发说明）。BOM 行编辑与加厚命令仍保持共享基座（各应用域可用，不额外限制）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6677 passed / 0 failed（含 tsc；较上轮 +3）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11058 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7444 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/check-fixture-manifest.py PASS 50 fixtures
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 219 → **220**）；`.ymodel` minor 保持 **97**。

边界：机械域仍缺目录行 22 项（SCENE、BOMSET、BOMDELETE、BOMTEMPLATE、BOMCOLUMN、BOMROLLUP、BOMDERIVED、BOMTEMPLATESAVE/APPLY/DELETE、FEATUREEDIT、FEATURESUPPRESS、FEATUREUNSUPPRESS、ROLLBACK、ROLLFORWARD、STRUCTURALMEMBER、ENDCAP、GUSSET、WELDBEAD、WELDPROFILE、ENDTRIM、WELDSYMBOL；本轮明确清单只补 22 行，其余留后续；SCENE 为 concept 共用）；BOM 行编辑与 THICKEN 归共享基座（未改域归属——插件子模块 `plugins/ai-agent/src/domains/command-ownership.ts` 镜像需与宿主域表一致，本轮不动子模块）；`draw.kind` 标签计数 909 与两个 digest 后续再增需同步；目录行数为 append-only（新行加在 `catalog-mechanical.ts` 末尾/`catalog.ts` 末尾 spread）；新目录标签无 `.hint` 键（机械帮助中心 `.hint` 回退读 ribbon/menu，不受影响）；`command-domains.ts` 177 行、`catalog-mechanical.ts` 37 行、`catalog.ts` 250 行、`mechanical-catalog.test.ts` 141 行；`argument-commands.ts` 999 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
