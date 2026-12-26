# 机械设计域 UI / 能力复刻第 134 轮验收（2026-12-27）

本轮 1 条 lane（`threadextra2`，Rust+前端螺纹规格表；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1e2a87d46` | **HOLE THREAD 追加 5 个公制细牙**（lane `threadextra2`，13 文件）：`METRIC_THREADS` 15→20（交织按公称排序）：新增 `M3x0.35` 3/0.35/2.7、`M4x0.5` 4/0.5/3.5、`M5x0.5` 5/0.5/4.5、`M14x1.5` 14/1.5/12.5、`M18x1.5` 18/1.5/16.5；全表顺序 M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5；名称规范 `M`+数字+小写 `x`+螺距（输入大小写不敏感）；Rust `app_hole/thread.rs`（`[MetricThread; 20]`）、`hole_grammar.rs`（20 名 + 错误消息 20 名）、`hole_argument.rs`/`payload_extra/hole.rs` 文档；宿主同一底孔校验（`M3x0.35 needs the 2.70 tap-drill hole diameter, got 2.50`）；构造圆半径 nominal/2；粗牙 9 与既有细牙 6 不变；前端 `hole.ts` `METRIC_THREADS` 20 项同序、`argument-hole-grammar.ts` 20 名、`HolePanel` select 自动含 5 新项；i18n `hole.hint` 两目录更新 20 名列表；测试 `hole_thread_fine_arguments.rs`（新 5 规格 × 3 形式 × 大小写/规范名 + 消息列表同步）、`hole_thread_arguments.rs` 消息列表同步、`hole_thread_fine.rs` +2（新 5 规格成功/半径/诊断；错底孔零写入 + 精确消息）、`mechanical-hole.test.ts` 同步；无 schema/minor/命令/前端语法变化。 |
| `737fd3efd` | 主控：`cargo fmt --all`（仅 `hole_thread_fine_arguments.rs` 格式）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r134-threadextra2.md` + `docs/evidence/mechanical-ui-r134-2026-12-27/`。 |

## 2. 本轮用户可见变化

- 孔“标准螺纹”下拉新增 M3x0.35、M4x0.5、M5x0.5、M14x1.5、M18x1.5 五个公制细牙规格；底孔
  不符时提示对应底孔（如 M3x0.35 需要 2.70）；提示文案列出全部 20 个标准名。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-ui-core hole_thread_fine_arguments --locked     PASS 5 passed
cargo test -p cad-ui-core hole_thread_arguments --locked          PASS 7 passed
cargo test -p cad-app --lib hole_thread_fine --locked             PASS 6 passed
cargo test -p cad-app --lib hole_thread_standard --locked         PASS 6 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 18 passed
cargo test -p cad-app --lib --locked                              PASS 5006 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && node --test test/mechanical-hole.test.ts)  PASS 16 passed
(cd apps/desktop-ui && npm test)                                  PASS 6557 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10998 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7338 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r134-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r134-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r134-fine-thread-more.png/.log`（probe `probe-r134-fine-thread-more.js`，`/tmp/sw26-r94-a.ymodel`） | typed（`cad_command` 逐条读 `cad_status.error`）：`HOLE FACE 2.5 12 THREAD M3x0.35` → `HOLE FACE 12.5 12 THREAD m14x1.5` → `HOLE FACE 16.5 12 THREAD M18X1.5` → `HOLE FACE 5 12 THREAD M3x0.5` | `M3x0.35` 直径 2.5 → `hole.thread_standard: M3x0.35 needs the 2.70 tap-drill hole diameter, got 2.50`（新规格被宿主接受并校验底孔）；`m14x1.5`（小写）直径 12.5、`M18X1.5`（大写 X）直径 16.5 → 语法/底孔通过、进入执行报 `hole.face_selection`（需选择面）；未列名 `M3x0.5` 在前端本地被语法拒绝（状态保持上一条错误，未到宿主）。 |

未能验证：
- 新规格实际在面/点上切孔并生成构造圆（Rust：`hole_thread_fine` 6、`hole_thread_fine_arguments` 5；
  未做带选择的 UI 探针）；HolePanel 下拉新增 5 项的视觉（前端表/断言；`mechanical-hole.test.ts` 通过）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；镜像零部件无派生零件/镜像实例
   标记；`MATE TANGENT` 圆锥–圆锥未做。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧
   （非圆）；SYMMETRIC 仅 3 种形式；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；20 个公制粗牙/细牙规格（无自定义螺距/英制）；`HOLE POINT` 的 z 规则
   只在严格体内生效；FACE 拓扑与面积/距离已精确（Unsupported/倾斜映射回退采样）；`app_hole.rs`
   模块文档仍列旧 9 个粗牙名（历史遗留）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点；设计表导入/导出：配置按名称序（非表头
   顺序）、单元仅数字（无表达式）、不改基值/不删配置、parent 继承子配置会存显式覆盖；`DRAWTITLE`
   依赖底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动
   到选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；BOMROLLUP 只汇总一致额外列、
   旧读取器往返丢 rollup 行 values。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt、`npm test`/`npm run build`、
`cargo build` 与 headless Weston + lavapipe 软件渲染探针；不能推广为真实 GPU、真机、物理输入或
其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名
（新命令 ID 计数保持 **33/100**；能力计数 147 → **148**）；`.ymodel` minor 保持 **97**。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/
`084d1c7`/`b70ad82`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
