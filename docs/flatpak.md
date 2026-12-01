# Linux Flatpak 打包（React/Tauri 宿主）

> **状态（2026-10-17）：打包流水线已重启，产物仅本地**。`packaging/flatpak/**` 与
> `scripts/package-linux-release.sh` 曾于 2026-10-16 随早期桌面 UI 退役删除（commit `7d83572`），
> 本轮为 **React + Tauri** 宿主 `apps/app-linux`（bin `yacr`）**重新引入**。产出的 Flatpak bundle
> **不提交 Flathub、不发布**；没有 Flathub 提交、审核或 CI 发布流水线。逐条运行证据见
> `docs/validation-flatpak-linux-2026-10-17.md`；早期桌面 UI 流水线的历史事实见 `docs/linux-app.md`
> （历史小节，**不是**当前分发路径）。

本文记录 manifest、打包流程、前置条件与**本机实际执行**结果。所有数字均为**实测**，除显式标注者。

## 1. 设计

- **app-id / 运行时**：`io.github.zenglanmu.yacr`，`runtime: org.gnome.Platform//51`，
  `sdk: org.gnome.Sdk//51`，`command: yacr`。运行时由构建用的 SDK 同代提供（见 §2 前置条件）。
- **打包方式：预构建二进制**。`scripts/package-linux-release.sh` 先构建 React 前端
  （`apps/desktop-ui`：`npm ci` + `npm run build`），再以
  `cargo build --release --locked -p app-linux --bin yacr --features tauri/custom-protocol` 构建
  宿主，然后把 `bin/yacr` 与字体包落到 `target/flatpak/payload`；manifest 以
  `type: dir` source 安装进 `/app`。**沙箱内不编译、不联网下载字体**。
- **字体包**：默认 `WITH_FONTS=1` 在 **host 侧**调用 `scripts/fetch-fonts.sh`，把
  `mlightcad/cad-data` 全量目录与提交的 `fonts/`（osifont + Noto Sans CJK SC）合并进 payload
  （需要网络）；`FONTS_DIR=<dir>` 复用预置目录（CI 缓存/离线），`WITH_FONTS=0` 只放提交包
  （离线）。下载失败是硬失败，**不产出“看起来有字体”的空包**。同一个暂存目录还通过
  `YACR_FONT_PACKAGE_DIR` 交给 Vite，嵌入二进制里的 `dist/fonts`（X11/XWayland 的
  `dom-canvas` 页面从 `/fonts/` 懒加载）与 `/app/fonts` 因此是**同一份**全量包。
- **UI 不单独发运**：`ui/dist` 在构建时**嵌入**二进制；`--features tauri/custom-protocol` 是**必需**
  的（否则二进制指向 Vite dev server，无法独立运行）。脚本按 `ui/dist/assets` 里的 **hashed 文件名**
  验证嵌入；**不**用 `http://localhost:1420` 当判据（嵌入的 `tauri.conf.json` 在 dev 与 release 都带
  `build.devUrl`，该串恒存在，第一版守卫是**假阳性**，本轮修正）。
- **bundle 内只有 GUI 宿主**：`/app/bin/yacr` + `/app/fonts/` + 桌面项/AppStream/图标。
  旧 UI 包里的 `cad-cli-tools` **不再**随包分发。
- **不打包宿主共享库**：运行时提供 glibc、GTK3、WebKitGTK 4.1、fontconfig/freetype、GL/Vulkan 加载器
  与 Wayland/X11 客户端库；把宿主库塞进 `/app/lib` 会与运行时代际耦合。
- **finish-args**：`--share=ipc`、`--socket=wayland`、`--socket=fallback-x11`、`--device=dri`、
  `--filesystem=home`。前四条是窗口 + GPU + 共享内存；`--filesystem=home` 的理由是**图纸的同级文件**：
  图像等外部参照按**图纸自身目录**解析，而 document portal 只转发被打开的那一个文件，
  纯 portal 沙箱会隐藏同级文件并**静默**少渲染——故保留家目录读访问。

### `/app` 布局

| 路径 | 内容 |
|---|---|
| `/app/bin/yacr` | GUI 宿主（React chrome + 原生 CAD 分区） |
| `/app/fonts/` | CAD 字体包（二进制解析 `<exe dir>/fonts`，无需 `--fonts-dir`） |
| `/app/share/applications/io.github.zenglanmu.yacr.desktop` | 桌面项（`Exec=yacr %F`） |
| `/app/share/metainfo/io.github.zenglanmu.yacr.metainfo.xml` | AppStream 元数据（AGPL-3.0 / CC0-1.0） |
| `/app/share/mime/packages/io.github.zenglanmu.yacr.xml` | shared-mime-info 关联定义（只定义非标准类型，host 侧 `update-mime-database` 编译） |
| `/app/share/icons/hicolor/{scalable,256x256}/apps/io.github.zenglanmu.yacr.{svg,png}` | 图标 |

### `Exec` 必须是 `%F`

宿主 **拒绝**任何含 `://` 的参数（`LaunchOptions::parse_args` 显式诊断），因此 `Exec=yacr %U`
会让文件管理器打开失败（收到 `file://…` URI）。`%F` 传普通路径，裸位置参数按 `--open <path>` 处理。

### 文件关联集合

唯一权威是 `packaging/mime/formats.json`（`extensions` / `mimeTypes` / `sharedMimeInfo`）：
桌面项的 `MimeType=`、AppStream 的 `<mediatype>`、本包安装的
`/app/share/mime/packages/io.github.zenglanmu.yacr.xml` 都由它派生。

- **不重复定义**（shared-mime-info 已自带，host 数据库权威）：`image/vnd.dwg`（`*.dwg`）、
  `image/vnd.dxf`（`*.dxf`）、`model/obj`（`*.obj`）、`model/stl`（`*.stl`），以及 DWG/DXF 的
  别名/旧名 `application/acad`、`application/dwg`、`application/x-dwg`、`application/autocad_dwg`、
  `application/dxf`。桌面项与元数据里列出它们，只是为了“成为候选”。
- **本包定义**（`sharedMimeInfo`，按 globs 判别）：`model/step`（`*.step` / `*.stp`，
  别名 `application/step`；shared-mime-info ≥ 2.5 才有标准类型，故一并放在这里）、
  `model/ply`（`*.ply`，别名 Cura 的历史名 `application/x-ply`）、`model/off`（`*.off`）、
  `application/x-geomview-coff`（`*.coff`）、`application/x-ifc`（`*.ifc`，`sub-class-of text/plain`）、
  四个 Revit 私有类型（`application/x-revit` / `-template` / `-family` / `-family-template`，
  globs 为 `*.rvt/.rte/.rfa/.rft`）、`application/vnd.sketchup.skp`（`*.skp`）、
  `application/x-dgn`（`*.dgn`，别名 `image/vnd.dgn` / `application/dgn`）。
- **`.coff` 绝不能复用 `application/x-coff`**：从 shared-mime-info 2.5 起那是 **Windows 目标代码**
  （globs `*.o`、`*.obj`）。`.coff` 是 Geomview 的彩色 OFF 变体，故用私有名
  `application/x-geomview-coff` 自己定义 glob，不碰系统名。
- **IFC 没有 magic**：IFC 与 STEP 都以 `ISO-10303-21;` 开头，给 IFC 写这条 magic 会把 `.step`
  文件误判成 IFC；`model/step` 占住该 magic，IFC 只靠 glob 区分。Revit 四个类型同理只有 glob
  （它们都是 OLE/CFB 容器，magic 分不出项目还是族）；`.dgn` 的 V8 同样是 OLE/CFB、V7 头又太短，
  所以只有 glob；`.skp` 的 UTF-16LE 签名也无法写成紧凑的 magic pattern。
- **关联只让 Yacr 成为候选**：默认应用仍由用户在桌面环境里选择（“打开方式”/默认应用设置），
  Flatpak 安装不会抢占。检查用 `xdg-mime query filetype <file>`（看类型判定）与
  `gio open <file>` / `xdg-mime query default <type>`（看默认项是否指向
  `io.github.zenglanmu.yacr.desktop`）。`update-mime-database` 由 flatpak 的安装触发器在 host
  侧执行，manifest 里**不需要**也无法在沙箱内跑它。
- **`Exec=%F` 的代价**：普通路径意味着 **flatpak 的 file-forwarding 不会被启用**，沙箱只按
  `finish-args` 里声明的 `--filesystem=home` 取文件，**`$HOME` 之外的路径不可读**（打开会失败，
  不是静默空白）。这是与“图纸同级外部参照必须可见”一起权衡后的**已记录取舍**，不是 bug：
  改用 file-forwarding（`%U`/`@@`）只会转发被打开的那一个文件，反而丢掉同级 `images/` 参照。

## 2. 前置条件（实测）

| 项 | 值（本机实测） |
|---|---|
| `flatpak` | **1.16.6** |
| `flatpak-builder` | **1.4.8** |
| 运行时 | `org.gnome.Platform//51`（user scope） |
| SDK | `org.gnome.Sdk//51`（user scope） |
| 运行时 glibc | **2.44**（`org.gnome.Platform//51`） |
| 二进制 glibc 需求 | 最高符号 **`GLIBC_2.43`**（`objdump -T target/release/yacr`） |
| 运行时 webkit/gtk | `libwebkit2gtk-4.1.so.0`、`libgtk-3.so.0`（均在本运行时内） |

- **为什么是 GNOME 51 而不是 50**：二进制要求至多 `GLIBC_2.43`，GNOME 51 运行时给 **2.44**；
  GNOME 50 运行时为 glibc 2.42（低于该要求）⇒ 无法加载该二进制。**算术推论**：本轮**未**安装
  GNOME 50 单独跑加载失败（标为未测），只实测了 51 能加载并运行。
- **镜像说明（实测）**：运行时/依赖经本机 **`flathub-mirror`** 远端取得（直连 CDN 约 **38 KB/s**）；
  脚本的 `FLATPAK_REMOTE_DEPS` / `FLATPAK_REMOTE_BUILD` 默认即 `flathub-mirror`，可用别处配置的远端覆盖。
  摘要签名以官方 key 校验通过（subkey `562702E9E3ED7EE8`，属 Flathub Repo Signing Key
  `4184DD4D907A7CAE`）⇒ 这是**传输镜像**，不是替代信任根。
- **字体下载（打包期，host 侧）**：默认 `WITH_FONTS=1` 访问 `FONT_BASE_URL`（默认 jsDelivr）与
  `FONT_FALLBACK_BASE_URL`（默认 raw.githubusercontent.com）。下载按文件缓存在 `FONT_CACHE_DIR`
  （默认 `${XDG_CACHE_HOME:-$HOME/.cache}/yacr/fonts`），重复打包复用；`FORCE=1` 刷新缓存。
  离线或受限网络用 `FONTS_DIR=<已组装目录>` 或 `WITH_FONTS=0`（只放提交包），二者都不联网。

## 3. 构建 / 安装 / 运行

```bash
# 一次性准备（user scope；缺 runtime/SDK 时脚本硬失败并给出安装提示）
# 用本机配置的远端（脚本默认 flathub-mirror；有官方 flathub 远端时也可用 flathub）
flatpak install --user <remote> org.gnome.Platform//51 org.gnome.Sdk//51

# 打包（前端 + release 宿主 + 字体全量组装 + flatpak-builder + build-bundle）
scripts/package-linux-release.sh

# 离线 / 预置字体包
WITH_FONTS=0 scripts/package-linux-release.sh            # 只放提交的 fonts/
FONTS_DIR=/path/to/fonts scripts/package-linux-release.sh  # 复用已组装目录，打包步骤免联网

# 安装与运行
flatpak install --user target/release/dist/yacr-0.1.2-linux-x86_64.flatpak
flatpak run io.github.zenglanmu.yacr --open /absolute/drawing.dwg
```

配置 `FLATPAK_GPG_KEY_ID` / `FLATPAK_GPG_PRIVATE_KEY` / `FLATPAK_GPG_PASSPHRASE` 后，
`package-linux-release.sh` 会签 OSTree commit，并把公钥嵌入 bundle；此时上面的 `flatpak install`
会验证 commit 签名，同时产物旁会多一个 `*.flatpak.gpg` 供显式 `--gpg-file=` 使用。未配置时
bundle 是未签名的，CI summary 会明确写 `UNSIGNED`。

- 脚本接受 `FLATPAK_REMOTE_DEPS` / `FLATPAK_REMOTE_BUILD`（默认 `flathub-mirror`）；缺少
  `cargo`/`node`/`npm`/`flatpak`/`flatpak-builder`/`python3` 或 runtime/SDK 时**非零失败**，不产出包。
- 字体：默认 `WITH_FONTS=1` 在 host 侧跑 `scripts/fetch-fonts.sh`（需网络，体量随全量目录增长）；
  `WITH_FONTS=0` 只放提交的 `osifont` + `Noto Sans CJK SC`；`FONTS_DIR=<dir>` 用已组装目录
  （目录必须含 `fonts.json`），此时打包步骤不联网。非法 `WITH_FONTS` 值直接失败。
- 若本机没有系统 `flatpak-builder`，可用 `flatpak run --command=flatpak-builder org.flatpak.Builder`
  的包装脚本（脚本只要求 `flatpak-builder` 在 `PATH` 上）。
- 脚本自检包括：前端产物存在、**hashed asset 已嵌入二进制**、payload 的 `fonts/fonts.json` 存在；
  任一项失败即中止，不产出半成品。

## 4. 实测结果（2026-10-17，本机 GNOME/Mutter + Quadro P620 + `scale=1`）

> **历史 app-id 说明**：下表是 2026-10-17 的实测记录，当时 app-id 仍为 `dev.yacr.app`。
> 当前 app-id 已统一为 `io.github.zenglanmu.yacr`；历史命令/输出不改写，避免伪造证据。
> 该轮 payload 字体为提交包；当前默认 `WITH_FONTS=1` 会额外打入 mlightcad 全量目录，bundle 体积
> 会明显大于下表，下表数字**不可**当作当前产物体积。

| 项 | 结果（实测） |
|---|---|
| `scripts/package-linux-release.sh` | **exit 0** |
| 产物 | `target/release/dist/yacr-0.1.2-linux-x86_64.flatpak`，**6,724,496 B** |
| sha256 | `cd453e230aac16f64583c25f34552c561ce0761f7338a9c4d31fbde484661e90` |
| `flatpak info dev.yacr.app` | 0.1.2 / AGPL-3.0 / runtime `org.gnome.Platform//51` / branch `master` |
| 安装 | `flatpak install --user` 成功，同 app-id/branch **覆盖**旧 0.1.1 版本的包 |
| MIME 关联 | `xdg-mime query default image/vnd.dwg` → `dev.yacr.app.desktop` |

沙箱内运行（同 UID、无 root/sudo、无屏录、Wayland 会话；命令形状如下，路径参数以日志里的
`startup drawing:` / `documentLabel` 为准，逐帧探针由宿主环境继承 `YACR_PROBE_CAD_LOG=1` 打开）：

| 运行 | 结果（实测） |
|---|---|
| `flatpak run dev.yacr.app --open <debug-default-fonts.dwg>` | `tauri://localhost` Finished；Vulkan `Quadro P620`；`entityCount=10656`；`pulled=active`；exit 0 |
| `flatpak run dev.yacr.app --open <complex-test.dwg>` | 523 帧 `pulled=active`；`entityCount=44591`；`device-limits … granted_max_buffer_size=4292870144 … degraded=false`；exit 0；**无 panic、无 `is invalid`** |
| `flatpak run --file-forwarding dev.yacr.app @@ <home path> @@` | 路径**原样**传入（**home** 可见），4 实体 |
| `flatpak run --file-forwarding dev.yacr.app @@ <tmp path> @@` | 变为 `/run/user/1000/doc/9f5d78c3/fwd-outside.dwg`（document portal），4 实体；该模式下**同级文件不可见** ⇒ 保留 `--filesystem=home` |

## 5. 未测 / 边界（不得省略）

- **未发布 Flathub**（用户 2026-10-17 明确决定）：bundle 未提交、未审核、无 Flathub 发布。
  2026-11-01 起 CI `linux-release` 已重新启用（仅 `v*` tag / 手工 dispatch），会上传
  `.flatpak` workflow artifact；**不是** Flathub 发布，也不代表本文件的本地运行证据已在 CI 复现。
- **NOT RUN**：沙箱内 **X11**（`--socket=fallback-x11`）；沙箱内 `xdg-desktop-portal` 文件选择器；
  沙箱窗口的**视觉/截图像素**判读；原生 Wayland 子表面的视觉判读。
- **NOT RUN**：本机之外的宿主（其它发行版/桌面/合成器）；其它 **GPU/vendor**；
  Flatpak on 非 x86_64；GNOME 50 运行时的加载失败（只做算术推论）。
- 本文件不构成视觉正确性、精度、性能或 vendor 兼容结论；单机、单适配器、`scale=1`。

## 6. 已知崩溃：NVIDIA + Wayland + 运行时 WebKitGTK 2.54.1 显式同步

> **2026-11-12 更正（报告者真机 `WAYLAND_DEBUG=1` 日志）**：这次报告的真机崩溃**不是**下面这条
> WebKit 显式同步缺陷。日志里的协议错误是
> `wl_display#1.error(wl_surface#49, 2, "Buffer size (3963x1645) must be an integer multiple of the buffer_scale (2).")`
> —— `wl_surface` error 2 = `invalid_size`，属于 **yacr 自己的 CAD 子表面**：真机 dom 为
> 1981.6x822.6，`round(1981.6×2)×round(822.6×2)` = **3963×1645**（奇数），而子表面
> `buffer_scale=2`。协议错误会杀死整条 Wayland 连接，所以不是每帧失败，也不受 WebKit/NVIDIA
> 变量影响：报告者 A/B 里 `WEBKIT_DISABLE_DMABUF_RENDERER=1` 与
> `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` **仍然崩溃**。修复是让 CAD 子表面物理尺寸向上对齐到
> 整数 buffer scale 的倍数，并由该值反推逻辑尺寸（render target == 子表面），见
> `docs/handoff-archive/2026-11.md` 2026-11-12。
>
> 下面这条 WebKitGTK 2.54.1（运行时 `libwebkit2gtk-4.1.so.0.24.4`）显式同步缺陷仍然存在
> （上游 280210 / 324551，2.54.2 已修），但它是**独立的**上游问题；本次真机日志不能证明它，
> `__NV_DISABLE_EXPLICIT_SYNC=1` 护栏对它的实效仍是 **NOT VERIFIED**，不得写成“真机崩溃已修复”。

- **现象（原归因，未在真机证实；2026-11-12 日志证明本次崩溃不是它）**：真机 5K/`scale=2` NVIDIA Wayland 宿主机上，启动时或窗口移动到 2×（5K）输出时，
  GDK 打印 `Gdk-Message: ... Error 71 (Protocol error) dispatching to Wayland display`
  （中文环境为“协议错误”），客户端被杀、应用退出。
- **原因**：`org.gnome.Platform//51` 当前携带 **WebKitGTK 2.54.1**（2026-11-05 沙箱内
  `webkit_get_major_version = 2.54.1` 实测）。其 DMA-BUF 渲染器启用了 Wayland 显式同步
  （`wp_linux_drm_syncobj`），但提交时没有设置 acquire point；Mutter 以
  `wl_display.error(..., 4, no_acquire_point)` 拒绝该提交。宿主 WebKitGTK **2.52.6** 不复现。
  上游：WebKit bug 280210。
- **立即可用的命令**（优先保留 DMA-BUF/加速；只针对上面这条**独立的** WebKit 缺陷，2026-11-12
  报告者 A/B 说明它们不改变 yacr 自己的 `invalid_size` 崩溃）：
  - 首选：`flatpak run --env=__NV_DISABLE_EXPLICIT_SYNC=1 io.github.zenglanmu.yacr --open <dwg>`
  - 回退：`flatpak run --env=WEBKIT_DISABLE_DMABUF_RENDERER=1 io.github.zenglanmu.yacr --open <dwg>`
  - 上游源码路径（WebKitGTK 2.54.x）更干净的回退是 `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`
    （`WEBKIT_DISABLE_DMABUF_RENDERER=1` 在 2.54 可能只剩 `<video>` 可见）；**本机未验证**，
    不作为默认规避。
- **应用内护栏**：`apps/app-linux/src/nvidia_quirk.rs` 在 GTK/WebKit/EGL 初始化前，仅当
  `resolved == Wayland`、检测到 NVIDIA 驱动（读 `/proc/driver/nvidia/version`，沙箱内可见）且用户
  未设置四个覆盖变量（`WEBKIT_DISABLE_DMABUF_RENDERER`、`__NV_DISABLE_EXPLICIT_SYNC`、
  `WEBKIT_DISABLE_COMPOSITING_MODE`、`WEBKIT_DMABUF_RENDERER_FORCE_SHM`）之一时，设置
  `__NV_DISABLE_EXPLICIT_SYNC=1` 并打印稳定探针行
  `[probe] nvidia-quirk: __NV_DISABLE_EXPLICIT_SYNC=1 reason=wayland+nvidia+webkit-explicit-sync (upstream WebKitGTK bug 280210)`；
  有覆盖时只打印 `[probe] nvidia-quirk: not applied (webkit/nvidia env override present)`。原生与
  Flatpak 运行都生效。
- **证据诚实**：崩溃来自真实 5K/scale-2 NVIDIA 宿主报告；在无头 Mutter + 虚拟显示器（scale 1→2）
  下**未复现**。因此该 workaround 在失败的真机配置上仍是 **NOT VERIFIED**，直到按上面的命令重测；
  本文件不把它写成“已修复”。

## 7. 已知环境问题：GTK3 的 EGL config 请求在 Mesa 26.08 上为空（2026-12-01）

> **状态（2026-12-01）**：这是**运行时 GL 环境**的问题与**本机规避**，不是应用缺陷，也不是上游
> 已修复。证据来自同一台机器（GNOME/Mutter Wayland + Quadro P620 + 驱动 580.178.04）上的
> 可复现探针与真实截图；只在 `org.gnome.Platform//51` 上验证。

### 现象

`flatpak run io.github.zenglanmu.yacr` 打开后 GTK 标题栏正常，窗口内容**全透明**（透出桌面/其它
窗口），只剩下方原生 CAD 子表面那一块；鼠标划过偶尔闪出一个 GTK tooltip。同一 release 二进制
**不走 Flatpak** 完全正常。

### 根因链（逐条实测）

1. 沙箱内 GTK 建 GL context 失败（与 yacr 无关的最小 GTK 程序同样失败，宿主上成功）：

   ```
   ** (yacr:2): WARNING **: Disabled hardware acceleration because GTK failed to initialize GL: 指定的像素格式没有可用的设置.
   ```

2. 用 LD_PRELOAD 记录 GTK 的真实 EGL 调用：`eglGetPlatformDisplayEXT(EGL_PLATFORM_WAYLAND)` →
   `eglInitialize`（vendor = Mesa）→ `eglBindAPI(EGL_OPENGL_API)` → `eglChooseConfig`，
   属性是 `0x3033=4 0x303f=12430 0x3024=8 0x3023=8 0x3022=8 0x3021=8`——**没有
   `EGL_RENDERABLE_TYPE`**，因此 EGL 按默认 API（`EGL_OPENGL_ES_BIT`，GLES1）筛选。
3. 运行时 Mesa（`org.freedesktop.Platform.GL.default//26.08`）**没有任何 GLES1 config**：

   | 请求 | 沙箱 | 宿主 |
   |---|---|---|
   | 省略 `RENDERABLE_TYPE`（GTK 的实际请求） | **0** | 40 |
   | `EGL_OPENGL_ES_BIT`（GLES1） | **0** | 40 |
   | `EGL_OPENGL_BIT` | 50 | 40 |
   | `EGL_OPENGL_ES2_BIT` | 50 | 40 |

   枚举 config 可见沙箱的 `RENDERABLE_TYPE=0x4c`（无 ES1 位），宿主是 `0x4d`（含 ES1 位）。
4. GTK 因此关闭 GL；WebKit 的合成器需要 GL，而 `native-below` 要求 WebView 透明。首帧之后
   WebKit 不再向 GTK toplevel 缓冲提交内容（直接读它的 `wl_shm` 缓冲可见：约 1.5 s 时仍有完整
   React chrome，约 2 s 后只剩标题栏且不再恢复）→ 整块 chrome 全透明。同一沙箱里**不透明**
   窗口（`YACR_PROBE_OPAQUE=1`）和最小 GTK+WebKit 页面都正常，只有“需要加速合成的透明
   WebView”受害。
5. 沙箱的 NVIDIA EGL 也不可用：`eglGetPlatformDisplay(EGL_PLATFORM_WAYLAND)` 返回
   `NO_DISPLAY`，默认 display 初始化后 **0 config**（宿主上同样如此，glvnd 因此回落到 Mesa）。
   所以不能靠“改用 NVIDIA EGL”绕过。

### 规避（本机已生效）

`packaging/flatpak/egl-config-fallback.c` 是一个 LD_PRELOAD 小垫片：当调用方**没给
`EGL_RENDERABLE_TYPE` 且原请求匹配 0 个 config** 时，按当前绑定的 API（`eglQueryAPI`）重试一次，
并打印 `[eglfix] ...` 行。GL 正常的宿主上它什么都不做。

```bash
mkdir -p ~/.local/lib/yacr
gcc -shared -fPIC -O2 packaging/flatpak/egl-config-fallback.c \
    -o ~/.local/lib/yacr/eglfix.so -ldl
flatpak override --user \
    --env=LD_PRELOAD=$HOME/.local/lib/yacr/eglfix.so \
    io.github.zenglanmu.yacr
flatpak run io.github.zenglanmu.yacr --open <dwg>
```

- **移除顺序**：先 `flatpak override --user --unset-env=LD_PRELOAD io.github.zenglanmu.yacr`，
  再删 `.so`。否则 LD_PRELOAD 指向不存在的库会让每次启动失败。
- **不随 bundle 分发**：manifest 不安装它、也不设置该环境变量；`/app` 里没有这个文件。这是
  **本机环境规避**，不是产品路径。
- GTK 通过 `dlsym` 从自己的 `libEGL.so.1` 句柄取 `eglChooseConfig`，所以垫片拦截的是
  `dlopen`/`dlsym`，不是符号本身。

### 规避后的实测（2026-12-01，本机）

| 项 | 结果 |
|---|---|
| `flatpak run`（无文档） | 完整 chrome + 开始页；7 s 与 11 s 两次截图一致，不再 2 s 后变透明 |
| `flatpak run --open fixtures/dwg/synthetic-four-lines.dwg` | 完整 chrome + 视图立方 + 四条线；`cad input rejected: Cancelled` **0** 次 |
| `Disabled hardware acceleration` 警告 | **0** 次（规避前每次启动 1 次） |
| 宿主（非 Flatpak）加同一垫片 | 无 `[eglfix]` 输出、GL 行为不变（原请求已能匹配 config） |

### 边界

- 只在 **GNOME 51 runtime + Mesa 26.08 + 本机 NVIDIA/Wayland + 单一适配器** 上验证；其它
  runtime、其它 GPU/驱动、X11/`dom-canvas`、Windows/macOS/Android 均 **NOT RUN**。
- 上游修复方向是 GTK3 在 `eglChooseConfig` 里带上 `EGL_RENDERABLE_TYPE`，或 Mesa 保留
  GLES1 config；本文件记录的是**规避**，不写成“已修复”。
- 该垫片在应用进程内拦截 `dlopen`/`dlsym`（只特判 `eglChooseConfig`），没有泄漏到其它进程；
  仍然是环境级 workaround，不能替代上游修复。
