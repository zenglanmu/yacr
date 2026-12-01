# ADR-0113：太阳投射阴影（原生 wgpu 深度图）

- 状态：**已接受（决策，2026-12-01）**；**已实现（Linux 原生 wgpu；其它载体见边界）**
- 关联：ADR-0065/0080（Shadows/Fog 文档记录与场景快照）、ADR-0015（显示诊断分级）、
  ADR-0037（`.ymodel` 档位）、ADR-0112（最近一次档位提升）

## 背景

ADR-0065 把文档太阳作为方向光替换相机 key light，但只有漫反射明暗，没有阴影：渲染器没有
light-space 深度图、没有 shadow sampler、没有地面接收体。SketchUp 的 “Shadows” 是用户可见的
投影阴影，而不是“换一个光照方向”。本 ADR 只做最小可信的一步：**硬边、太阳单光源、自阴影/
互遮挡的 shadow map**。

## 决策

### 1. 文档字段与命令

- `ShadowSettings` 增加 `cast: bool`（默认 `false`），与既有的 `enabled`（是否用太阳着色）**独立**。
  `SHADOWS OFF` 不会关掉 cast；`SHADOWS CAST ON` 也不会自动打开着色。
- `tables/display.json` 只在 `cast=true` 时写 `"cast"`；缺失按 `false` 解码；非 bool 是显式的行错误。
- `.ymodel` 新档 **56**（`FORMAT_MINOR_CAST_SHADOWS`）。文档自身或**任一场景行的 `display`
  快照**带 `cast=true` 时写 56；`minor < 56` 携带该字段按 `unsupported_minor` 拒绝读取
  （不静默保留/丢弃）。场景行必须参与判定：实时文档可以在场景保存后把 cast 关掉，但场景行仍然
  携带该字段。
- `SHADOWS CAST ON|OFF` 是一次整记录写入 = 一次 revision = 一步撤销；裸 `SHADOWS` 报告包含
  cast 状态；`cad_display` 的 `ShadowsRow` 增加 `cast`。托盘 Shadows 面板有 cast 复选框。
- **载体能力**：`dom-canvas`（Web 与 X11/XWayland）对 `SHADOWS CAST ON` 按
  `unsupported-runtime: shadows.cast` 拒绝（`CAST OFF` 仍接受），因为该渲染器本轮没有 shadow
  pass；不得静默成功。

### 2. 渲染

- `ViewSnapshot` 增加 `cast_shadows`；宿主只在**三维视图**填充它，太阳方向在 cast 开启时取
  `shadow_direction()`（忽略 `enabled`），否则沿用 `sun_direction()`。
- 原生 wgpu 渲染器：可见 mesh 批次的 AABB 并集 → light-space 正交视锥（包含球，eye = 2r，
  far = 4r，2% x/y padding），一次 **2048×2048 `Depth32Float`** 深度 pass，比较采样器 +
  **3×3 PCF**（reference bias `0.0008`；深度管线 constant bias 2、slope scale 2.0）。
- shadow uniform 独立于 `Camera`（80 B：`mat4x4` + `vec4`，动态偏移 256 B 对齐），
  `Camera` 仍是 192 B；slot 0 是永久“关闭”常量，对象 slot 从 1 开始。
- 只有太阳漫反射项乘阴影因子；环境光/IBL 不变。cast 关闭时 `params.z == 0` → 因子恰为 `1.0`，
  输出像素与之前一致。
- cast 开启时强制走 universal tier（关闭 pulled 加速路径），避免两条编码路径的阴影行为分叉。
- 2D 视图、无太阳、空场景：不建 pass、不采样。拾取/id/mask/线/overlay 不参与 shadow map。

### 3. 边界（明确未建模）

- **地面接收体 / shadow catcher**：没有地面几何，因此阴影只落在同场景的 mesh 上；没有
  “ground shadows” 开关。
- **软阴影 / 半径、light/dark 滑杆、日期时间、北向角、地理定位**：仍是手动方位角/高度角。
- **逐面 cast/receive**：网格没有该标志；所有 mesh 都参与投射与接收。
- **何时候选被剔除**：light pass 用可见批次的 AABB，完全在相机视锥外的遮挡物不会投射到视野内
  （这是实现边界，不是 SketchUp 语义）。
- shadow pass 的 draw 不计入 `FrameStats::draw_calls`（该指标仍是可见 pass）。
- **其它载体**：Linux 原生 wgpu 有运行证据；Windows/macOS/Android 只有编译/契约证据，
  运行时 **NOT VERIFIED**。`dom-canvas` 明确拒绝；打开一个由 native 保存的
  `cast=true` 文档时，dom-canvas 渲染器没有 shadow pass（该读取边界写进 ADR 与兼容表，不是
  “已支持”）。

## 后果

- 用户能在原生 Linux 客户端打开太阳反射阴影；关掉 cast 时像素不变，档位也不抬高。
- 低档归档不会静默携带 `cast`；场景快照不会绕过档位门禁。
- 地面、软化、时间/日期与逐面控制保持 pending，不以“太阳换向”冒充已完成阴影。
