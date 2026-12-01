# Linux 客户端：太阳投射阴影（house.skp，2026-12-01）

范围：[ADR-0113](adr/0113-sun-cast-shadows.md)（`SHADOWS CAST ON|OFF` + 原生 wgpu 深度图）。
真实 Linux 客户端（`app-linux`，native Wayland `native-below`）打开本地 `house.skp`；
`YACR_PROBE_CAD_SCRIPT_FILE` 执行 `scripts/lib/linux-concept/shadows.js`。命令/读取证据不需要点击；
合成 DOM 输入的边界见文末。

## 1. 命令与读取（PASS）

```bash
cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh --sequence shadows \
  --out /tmp/opencode/linux-shadows-20261201T005650 \
  --at 15 --readback 60 --timeout 180
```

读回（`cad_display`，宿主日志原样）：

```json
before    = {"shadows":{"enabled":false,"cast":false,"azimuth":135,"elevation":45}, ...}
castOn    = {"shadows":{"enabled":true, "cast":true, "azimuth":135,"elevation":45}, ...}
shadingOff= {"shadows":{"enabled":false,"cast":true, "azimuth":135,"elevation":45}, ...}
castOff   = {"shadows":{"enabled":false,"cast":false,"azimuth":135,"elevation":45}, ...}
final     = {"shadows":{"enabled":true, "cast":true, "azimuth":135,"elevation":45}, ...}
```

含义：`SHADOWS CAST ON/OFF` 真实写入 `tables/display.json` 的 `shadows.cast`，`cad_display`
读回；`SHADOWS OFF` 后 cast 仍为 `true`，证明“用太阳着色”和“投射阴影”是两个独立开关。
宿主日志仍是 Vulkan + `Quadro P620`。

## 2. 契约/编译验证（已运行）

- `cargo test -p cad-domain --lib display` 33 passed；`cad-db` display 34；`cad-store-zip`
  全绿（minor-56 写读、无 cast 文档仍 22、伪造 minor-55 带 cast 被 `unsupported_minor` 拒绝；
  场景 `display` 带 cast 也升 56 并有拒绝用例）。
- `cad-app --lib` 3694 passed（`SHADOWS CAST` 一步 revision/一步撤销、no-op、Viewer 拒绝）。
- `cad-ui-core` display 14、`cad-host` display 17、`cad-engine` cast plumbing 1。
- `cad-render-wgpu`：`wgsl_validation` 16 passed；lib 串行 374 passed / 5 ignored；
  `plan::shadow` 7 passed；真实 GPU 的 `cast_shadows_darken_the_ground_under_an_occluder`
  在 P620/Vulkan 上通过。`cad-render-wgpu` 的默认并行 GPU 用例会争用同一适配器，按
  `AGENTS.md` 必须串行运行。

## 3. 边界

- 只验证 Linux 原生 wgpu：`dom-canvas`（Web 与 X11/XWayland）对 `SHADOWS CAST ON` 按
  `unsupported-runtime: shadows.cast` 拒绝；Windows/macOS/Android 只有编译/契约证据，
  运行时 **NOT VERIFIED**。
- 阴影实现是硬边、单太阳、mesh 自阴影/互遮挡：没有地面接收体、软阴影/半径、light/dark 滑杆、
  日期时间/北向角、逐面 cast/receive、拖动实时预览。
- light pass 用可见批次的 AABB，完全在相机视锥外的遮挡物不会投射到视野内。
- 合成 DOM 输入的边界同其它概念域证据；没有性能/帧时间断言。
- `house.skp` 仍是本地样本（`.gitignore`，再分发许可未确认）。
