# 机械设计域 UI / 能力复刻第 270 轮验收（2026-12-28）

本轮 1 条代码 lane（`sectiontwo`：`SECTIONVIEW` 可与一个已存在的投影侧视图共用图纸，最多 3 个 viewport；worktree 隔离，完成后清理）+ 主控真实宿主截图证据（工程图 Markup/Layout 页签，项目自带 `scripts/capture-full.sh`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `4b8d14879`） | **SECTIONVIEW 与侧视图共存**（6 文件）：`app_drawing_section.rs` 797→897 行；2 个已有 viewport 时既有侧视图重 fit 右上带、新剖视占右下带；旧 1-view 路径逐字保持；`>2` viewport 仍 `drawing.section_limit` 新文案；`VIEWSCALE` 围绕右下带中心；mark layer 仅父可见、第二视图冻结 section/mark；新 `section_beside_view.rs` 642 行 5 项；旧 `section.rs` 1 项同步；`tests/drawing/mod.rs` 743 行；`AGENTS.md`。 |
| 主控修复 | `section_beside_view.rs` undo revision 期望改为 `Revision(revision.0 + 2)`（命令 + undo 各 bump 一次，与既有 `section_hatch_scale` 契约一致）；lane 验证文档追加主控验证节。 |
| 主控证据 | 项目内 `scripts/capture-full.sh --no-build` + Weston headless（1600×1000，CPU adapter）打开 `drawing-mechanical.ymodel`，probe 点击 Layout 页签并读回 host；产出 `r270-ribbon.png`（1600×931，103547 bytes）与日志。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r270-sectiontwo.md`；无前端/i18n 改动。 |

## 2. 本轮用户可见变化

- 在工程图里先放一个投影侧视图（`DRAWVIEW FRONT/ISO/...`）后，现在还能再生成一个剖视图 `SECTIONVIEW ...`：
  原侧视图缩到右列上半、剖视图放在右列下半，左侧父视图保留剖切线与箭头；总视图数最多 3 个。没有侧视图时
  旧的两栏布局完全不变。剖视图仍每张图纸最多一个；已有 3 个视图（如标准三视图）时仍明确拒绝并给出新提示。
- 真实宿主截图确认：工程图 CommandManager 顶部出现“工程图 / 标记 / 布局 / 草图 / 评估 / 视图 / 选项”七页签，
  当前激活 Layout（布局）页显示新建图纸、布局（LAYOUT）、材料明细表、标准三视图、图纸表格、视图调色板 6 个按钮；
  Markup（标记）页读回 12 个按钮（工程图符号、图纸注释、零件序号、基准要素、几何公差、表面粗糙度、孔标注、
  焊接符号、智能尺寸、模型项目、中心标记、中心线）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib section --locked                       PASS 108 passed
cargo test -p cad-app --lib --locked                               PASS 5541 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1637 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
python3 scripts/check-i18n.py                                      PASS 11115 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7527 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
# 真实宿主截图证据（项目工具，Weston headless 1600×1000，CPU adapter）
YACR_PROBE_ALLOW_CPU_ADAPTER=1 YACR_PROBE_CAD_SCRIPT_FILE=docs/evidence/mechanical-ui-r270-2026-12-28/probe-r270-ribbon-tabs.js \
  bash scripts/capture-full.sh --dwg docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel \
  --out docs/evidence/mechanical-ui-r270-2026-12-28/r270-ribbon.png --at 22 --timeout 900 --no-build
PASS  r270-ribbon.png 1600×931 / 103547 bytes（日志：tabs 7 项、markupTab=true、layoutTab=true、error=no error）
```

未运行：前端 `npm test`/`npm run build`（本轮无前端/i18n 改动，沿用 r269 6801 / build OK 基线）；其他 crate 全量（沿用上一轮 clippy/各基线）；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与项目截图基础设施采集的真实宿主截图（Weston headless + CPU adapter，WebView 真实 IPC/DOM 读回）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。截图仅证明窗口写出 PNG、页签/按钮 DOM 存在与可见（经模型查看确认），不作逐像素/性能结论。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 276 → **277**）；`.ymodel` minor 保持 **99**；无 schema 变更；i18n 保持 11115。

边界：`SECTIONVIEW` 与第二个已有视图共存仅在 `viewports.len()==2` 时启用，第二视图可为投影侧视图或详情视口，按其自身可见层重 fit 到右上带（不恢复 DRAWVIEW 原显式 SCALE；无自身层/bounds 时保持原 clip/transform，可能与新剖视带重叠）；3+ 已有 viewport 仍 `drawing.section_limit`（新文案 "this build places a section view beside at most one projected view"）；含剖视 viewport 的图纸追加 `DRAWVIEW` 仍按旧 `drawing.view_limit` 拒绝；剖视仍是显示包围盒矩形+剖面线，无空腔/阶梯/局部剖/真实实体剖切/关联更新；2-view 标签位置 (164,123) 为本轮设计选择、1-view 旧位置 (164,193) 不变；`app_drawing_section.rs` **897 行**、`section_beside_view.rs` 642 行、`tests/drawing/mod.rs` 743 行；`docs/evidence` 被 `.gitignore` 忽略（本轮 `git add -f` 提交 png/log/js）；r270 截图仅覆盖工程图 Markup/Layout 页签，孔面板分组/剖视新布局无截图；未做 DOM 像素对比。
