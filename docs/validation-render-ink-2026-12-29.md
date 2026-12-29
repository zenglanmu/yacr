# 实体网格白底发黑修复（2026-12-29，总第 311 轮附带）

## 问题

真实 Linux Wayland + Vulkan Quadro P620 截图中（`docs/evidence/bim-r3-2026-12-29/01-steel-tab.png`、
`02-systems-tab.png`，以及 `docs/evidence/bim-r2-2026-12-29/04-3d.png`），新建的 BIM 精确实体
（`PLATE`、`BUILDINGPAD`、`MECHANICALEQUIPMENT` 等）在浅色画布上呈现 **顶面纯黑 + 侧面浅灰/米白** 的块。

## 根因

`crates/cad-render-wgpu/shaders/mesh.wgsl`、`mesh_merged.wgsl`、`mesh_pulled.wgsl` 的
`ink_for_background` 在浅色背景（`camera.light.a > 0.5`）下对**光照后**颜色做
`min(rgb) >= 0.75 → 纯黑` 翻转。近白实体（base=1）顶面 diffuse≈1 → lit≈1 被翻成纯黑；
侧面 diffuse<1 → lit<0.75 不翻，仍近白，于是同一实体出现黑顶+浅色侧面的反差。
线与文字（line/arc/line_instanced/line_pulled）的后置翻转是既有白底可读性设计，未改动。

## 修复

- 三个实体网格 shader 新增 `LIGHT_BACKGROUND_SURFACE_SCALE = 0.2` 与
  `surface_for_background(base)`：在**光照前**对浅色背景下的近白 `base`（`min(base) >= 0.75`）
  乘 0.2 重映射为深中性灰，再进入原有 diffuse 光照（`lit = base * (0.25 + 0.75 * diffuse * shadow)`）。
  顶/侧面按同一光照因子得到中深灰明暗（顶面亮、侧面暗），不再有纯黑面。
- 深色背景（`light.a <= 0.5`）与非近白颜色走原分支，输出不变；原 `ink_for_background` 保留作兜底。
- `mesh_pbr.wgsl`（非 IBL 的 legacy 分支）仍保留旧后置 ink-flip、`mesh_textured.wgsl` 不做翻转，
  均未改动（见边界）。
- `src/renderer_impl/background_ink.rs` 仅更新文档注释。
- 测试：
  - `tests/wgsl_validation.rs` 新增 `solid_mesh_shaders_remap_near_white_base_before_lighting`：
    锁定三个实体网格 shader 包含 `surface_for_background`、`light.a > 0.5`、
    `min(base...) >= 0.75`、scale=0.2 且调用在 `let lit = base *` 之前；同时断言
    `mesh_pbr`/`mesh_textured`/line/arc 不出现该重映射。
  - `tests/headless_render/oblique_cube/light_background_solid.rs`（`size.rs` 抽出
    `render_cube_on(camera, tier, clear_color)`，旧 `render_cube` 黑底行为不变）：白底渲染近白斜视立方体，
    断言三面均非黑/非白、三面可区分且保持 `+Z > -Y > +X`；Universal/Pixel 两档输出 = `[104, 80, 113]`
    （修复前顶面会翻黑）。这是 headless 适配器（软件 Vulkan/lavapipe）像素证据，**不是真实 GPU 证据**。

## 验证（子任务执行，由主控合并）

| 命令 | 结果 |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo test -p cad-render-wgpu --offline --locked -- --test-threads=1` | 全通过（含 `wgsl_validation` 18、`headless_render` 57），0 failed |
| `cargo clippy -p cad-render-wgpu --all-targets --offline --locked --no-deps -- -D warnings` | PASS（不加 `--no-deps` 时既有 `cad-db`/`cad-kernel-adapter` 的 `module_inception` 失败，与本次无关） |

## 真实宿主复验

- 主控在修复后重建 `app-linux`（`cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked`，exit 0），
  并重拍：
  - `docs/evidence/bim-r4-2026-12-29/01-system-browser.png`：System Browser 面板打开、6 个构件；
    画布中未选中实体为灰色明暗面（顶灰侧深灰），不再黑顶；选中风管仍为橙色高亮。日志 `cad command rejected` 0 条、
    `entityBefore=4`→`entityAfter=10`、`browserPresent=true`、`browserDisciplines=3`、`browserCategories=5`、
    `browserRows=6`、点击选择后 `selection.count=1`。
  - `docs/evidence/bim-r3-2026-12-29/01-steel-tab.png` 与 `02-systems-tab.png` 同法重拍：
    两图日志 `cad command rejected` 0 条、`entityBefore=4`→`entityAfter=16`、`done:true`；目视可见原黑色块变为
    灰色明暗面。
- 探针运行期间若其它编译进程占用 Cargo 构建锁，`capture-full.sh` 的 `cargo run` 会等待锁而超时
  （第一次重拍即因此失败、PNG 仍是旧图）；等待所有 agent 编译结束后重跑成功。

## 未验证边界

- 真实 GPU（Quadro P620）上的像素值未做断言；真实宿主截图只做目视/布局证据。
- `mesh_pbr.wgsl` legacy 分支（非 IBL）近白标量 PBR 网格在浅色背景上仍可能有同类顶面翻黑；
  `mesh_textured` 仍不做 ink-flip；近白渐变 HATCH 填充走同一 `mesh` shader，浅色背景下由纯黑变为
  深灰（0.2 缩放），无专门 golden。
- 全 workspace 测试 / 其它载体运行时：NOT RUN。
