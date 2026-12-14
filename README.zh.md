# zlarp

[English](README.md) · 简体中文

**zlarp 整合 CNF-Larp 官方版与 Larp 社区增强版。** 项目基于 [VIctory](https://github.com/Marvisak/VIctory)，通过兼容层在 Windows 上原生运行用户自行提供的 Xbox Series 游戏文件。可执行文件仍名为 `larp.exe`，现有 `LARP_*` 配置名称继续沿用。

本仓库提供兼容层、替换着色器及附带来源哈希清单的 Windows 基础包运行库，不包含专有游戏代码或游戏资源。游戏文件需由用户自行提供。项目与游戏开发商、发行商无隶属或背书关系。

社区性能优化已兼容适配至 `6ef5191`，保留本地内存预算、防饥饿调度及设置保护。详见[本轮整合报告](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-6ef5191-2026-12-07.md)。

## 整合状态

最初整合采用用户提供的两个本地快照：

- **CNF-Larp 官方版：** `345fcde44a671b57ef3ff3a296e7d5cc6acb6d90`，版本 `v2026.12.05.11.18 UTC`。
- **Larp 社区增强版：** `459db1396fe1703265add4bccf81753bbd016c0c`，作为 zlarp 的代码与 Git 历史基础。

此后已适配社区更新至 `1cb294f`，保留 zlarp 已有改动。范围与验证见 [2026-12-06 社区同步记录](docs/community-main-1cb294f-2026-12-06.md)。

两份来源历史分别保存在本地 `official/main` 和 `community/main` 引用中。接入的修复、重叠实现的取舍和后续同步方法见 [整合说明](docs/zlarp-integration.md)。

zlarp 需要从本目录构建。两个上游发布的下载包属于各自版本，不包含本次本地整合。下文提到的完整运行包及其启动脚本来自社区发行内容，与本源码目录分开提供。

## 功能概览

- **官方渲染修复：** 按实际输出尺寸、图块分配与对齐要求计算输出和 UI 缓冲预算；恢复 4K 输出时重置独立 UI 平面；接入水面 tile allocator 的逐 lane 分配修正。二进制和着色器补丁保留版本、原始字节或哈希检查。
- **音频：** 结合官方逐音轨 XMA 解码调度、解码锁与环形缓冲锁隔离，以及社区版跨输入缓冲的 carry/resume、环形索引边界处理、CPU mono FFT 混响与 Opus 到 PCM 的语音转换。
- **鼠标键盘与手柄：** Raw Input、设置菜单实时改键、多手柄，以及通过 USB / 蓝牙原生接入 DualSense、DualSense Edge 和 DualShock 4。按设备能力提供 DualSense 自适应扳机和手柄反馈。
- **渲染选项：** DLSS / FSR 超分辨率、MVFG / Ditto 等社区补帧后端，以及带 Reflex 接入的可选 Streamline 路径。可用功能取决于后端、硬件、驱动与配套运行库。
- **显示与设置：** 设置持久化、曝光 / HDR 选项、原生超宽屏和实验性虚拟 HUD。缓冲预算补丁会与超宽屏路径协调；标为下次启动生效的设置需要重启。
- **工具：** NVIDIA Shader Heap 驱动配置的检查与管理、路径配置检查、日志打包，以及分别适配鼠标键盘、Xbox 和 PlayStation 按键提示的启动模板。
- **其他社区增强：** AMD 着色器修复、内置 DLL / ASI 模组加载器、启动时硬件 / 驱动建议、DirectStorage / 预加载调节，以及通过 `LARP_PIPELINE_WAIT_MS` 启用的可选管线等待预算。
- **行驶卡顿修复：** DirectStorage 有限补位调度与资源包并发定位读取；自动记录最多 4,096 条请求过的图形管线，在下次启动时提前创建并保留原生 PSO。需要先运行学习、再重启，新管线首次使用仍可能等待。详见 [行驶卡顿排查指南](docs/performance-and-stutter.zh.md)。
- **明确指定附加内容许可：** `LARP_OWNED` 接受用户已购 durable 内容的 Store ID，以逗号分隔；未配置或列表为空时不授予附加内容许可。
- **九种界面语言：** 翻译目录覆盖控制页及 24 个改键动作的名称和说明。构建时校验消息键和占位符；中日韩文本使用不会截断 UTF-8 字符的换行与截断逻辑。

## 环境要求

构建需要：

- Windows 10 / 11 x64 与 MSVC 工具链。
- Rust **1.98.1**，由 [rust-toolchain.toml](rust-toolchain.toml) 固定版本。已安装 rustup 时，Cargo 会使用该工具链文件。
- 支持 C++17 的 Visual Studio C++ 构建工具及 Windows SDK。
- DirectX Shader Compiler，即 `dxc.exe`。构建依次检查 `DXC` 环境变量、已安装的 Windows SDK 工具及 `PATH`。

运行需要用户自行提供的解包游戏文件、兼容的 D3D12 显卡 / 驱动，以及包含所需运行库并已配置好的运行目录。可选超分与补帧功能还需要对应运行库。目录结构见 [安装与首次启动说明](docs/setup-and-quickstart.md)（英文）。本次验证在 Windows 上完成，尚未验证本整合版在 Linux / Proton 下的运行情况。

## 构建与部署

在 Visual Studio C++ 构建环境中进入 zlarp 源码目录，执行：

```powershell
cargo build --release -p larp
```

可执行文件输出到 `target\release\larp.exe`；构建也会将替换着色器编译到 `target\shader-replace\`。如果单独安装了 DXC，可先指定其可执行文件路径：

```powershell
$env:DXC = 'C:\Tools\DXC\bin\x64\dxc.exe'
cargo build --release -p larp
```

更新**已有的完整运行目录**时，先备份其中的可执行文件和替换着色器，再同时复制两项构建产物。请将 `D:\Larp` 改为实际运行目录：

```powershell
Copy-Item .\target\release\larp.exe 'D:\Larp\bin\larp.exe' -Force
Copy-Item .\target\shader-replace\* 'D:\Larp\bin\shader-replace\' -Recurse -Force
```

基础包运行库位于私有 Git 子模块 `packaging/`（[Zk3619/zlarp-runtime](https://github.com/Zk3619/zlarp-runtime)，Git LFS）。请使用 `--recurse-submodules` 克隆，并在 `packaging/` 内执行 `git lfs install` 与 `git lfs pull`。可直接从本仓库构建并打包完整发布包与更新包，包含配套[启动入口](scripts/launchers/README.md)：

```powershell
.\scripts\build\build.ps1
.\scripts\release\package.ps1 -Version 1.2.0
```

构建与打包分别执行。打包脚本只使用已有产物，生成 `dist/zlarp-v1.2.0-windows-nvidia-FULL.zip` 和 `-UPDATE.zip`；缺少产物时会报错并提示先构建。文件名与包内版本信息统一使用传入版本，安装根目录始终为 `Larp/`。已有构建产物的打包方式、脚本分层、运行库来源及验证命令见[脚本与发布说明](scripts/README.md)。

## 首次启动

1. 准备完整运行目录，按上节部署 zlarp 可执行文件和替换着色器。
2. 执行运行包中的 `configure.cmd` 或 `scripts/launchers/1-Select-Game-Folder.bat`，选择包含 `game_scarlett_master.exe` 的游戏目录。请保留包内完整的 `scripts/` 目录；手动安装路径参见[脚本分层说明](scripts/README.md)。
3. NVIDIA 显卡按下节检查并配置 Shader Heap。笔记本或多显卡系统需在 Windows 图形设置中为 `Larp\bin\larp.exe` 选择高性能显卡。
4. 通过运行包的 `series-s.cmd` / `series-x.cmd`，或对应启动模板运行。这些脚本负责设置运行库、缓存和数据路径。显存较少时可先尝试 Series S；Series X 的内存需求较高。这些仅是起步配置，不代表硬件兼容性保证。
5. 等待首次管线预编译完成。预编译期间输入会被暂时阻止，计数到 100% 后再测试操作。
6. **F10** 打开设置与实时改键菜单，**F9** 切换性能覆盖层；F10 或 Alt+Tab 可以释放被捕获的鼠标。

离线修改菜单已整合进 zlarp 运行时。默认按 **F8** 打开，按 **F6** 执行动作；可在菜单中把这两个按键改写到 `trainer.ini`。F10 仍是 zlarp 的设置与语言入口，修改菜单沿用同一套语言选择和回退策略。上游修改器中的联机功能及其他非修改工具不纳入整合范围。

如果运行环境已经配置完毕，也可直接执行：

```powershell
.\bin\larp.exe --lang zh-CN run 'D:\Game\game_scarlett_master.exe' --console series-s --execute
```

绕过启动脚本时，需要自行设置缓存 / 数据目录、替换着色器路径及可选 SDK 路径，具体见 [直接启动说明](docs/setup-and-quickstart.md)（英文）。

## NVIDIA Shader Heap 配置

zlarp 保留社区版驱动配置管理器，通过明确的命令或菜单操作修改配置，没有同时启用官方另一套启动时自动写入逻辑。

在普通 PowerShell 窗口中检查当前设置：

```powershell
& 'D:\Larp\bin\larp.exe' nv-profile
```

需要应用设置时，**以管理员身份**打开 PowerShell，按配置选择其中一条：

```powershell
# 12 GB 及以上显存的起步值：
& 'D:\Larp\bin\larp.exe' nv-profile --mb 2048
# 8–10 GB 显存可尝试的起步值：
& 'D:\Larp\bin\larp.exe' nv-profile --mb 1024
```

以上数值沿用社区安装指南。Shader Heap 会占用显存，仍需结合本机情况调整游戏配置和内存预算。配置完成后，正常权限启动游戏即可。

如果使用 [NVIDIA Profile Inspector](https://github.com/Orbmu2k/nvidiaProfileInspector/releases/download/v3.0.2.3/nvidiaProfileInspector.zip) 手动设置，先新建或选中配置，打开全部设置显示，搜索 `0x001ABC0F` 并应用所选值：`0x40000000` 表示 1024 MiB，`0x80000000` 表示 2048 MiB。配置应关联实际宿主程序，通常是 `larp.exe`；仅关联旧名称 `victory.exe` 的配置不会应用到 `larp.exe`。这是按 zlarp 可执行文件名称调整后的官方手动配置方法。

`nv-profile --remove` 需要管理员权限，仅移除受管理的 **Larp (shader heap)** 配置。若设置写入了原本就存在的其他驱动配置，该命令不会将其重置。

## 多语言与操作

内置语言：英语（`en`）、德语（`de`）、法语（`fr`）、西班牙语（`es`）、波兰语（`pl`）、巴西葡萄牙语（`pt-BR`）、土耳其语（`tr`）、简体中文（`zh-CN`）、繁体中文（`zh-TW`）、俄语（`ru`）和意大利语（`it`）。

默认跟随系统界面语言，无匹配时回退到英语。可在 F10 菜单实时切换，通过 `--lang <语言代码>` 指定，或在运行启动脚本前设置环境变量：

```powershell
$env:LARP_LANGUAGE = 'zh-CN'
.\series-s.cmd
```

`--lang` 优先于 `LARP_LANGUAGE`，`auto` 表示跟随系统。翻译覆盖已接入目录的设置、覆盖层和命令输出；命令行帮助、诊断日志、配置键、环境变量名和按键代码并非全部翻译。补全范围与维护方法见 [多语言说明](docs/translations.md)。

输入模式使用 `LARP_CONTROLS=auto|mnk|pad`；按键提示使用 `LARP_PROMPTS=auto|keys|xbox|playstation`。改键与手柄选项见 [操作说明](docs/controls-and-input.md) 和 [controls.ini 示例](docs/controls.example.ini)（英文）。自适应扳机适用于 DualSense 系列，不适用于 DualShock 4。

## 设置、存档与可选功能

- 通过 F10 调整设置，通过 `controls.ini` 配置绑定。部分设置即时生效，仅限启动时应用的设置需下次启动生效。`options.ini` 属于运行包启动脚本配置。
- 默认按 F8 打开离线修改菜单、按 F6 确认操作；可直接在菜单中修改 trainer 按键，菜单文字跟随 F10 中 zlarp 选择的语言。
- **面板鼠标控制（可选）：** 启动前设置 `LARP_PANEL_MOUSE=1`、在 `trainer.ini` 写入 `panel_mouse=1`，或在 F10 → 控制 → 面板鼠标控制中开启。鼠标悬停高亮行、左键执行、右键返回、滚轮滚动。面板打开时游戏释放鼠标捕获并显示系统光标，点击只作用于面板，不会开枪或转动视角。键盘操作保持不变，默认关闭。
- **键盘驾驶：** 支持的 1.0.2.1 版本默认使用 W/S 加速与刹车／倒车。若旧配置明确设为 `keyboard_driving = 0`，请在 F10 开启“键盘驾驶（W/S）”；F5 可临时切回步行映射。详见 [输入整合与验证记录](docs/input-integration-2026-12-06.md)。
- 迁移存档时保留 `saves` 和 `storage` 两个目录。运行包的对应游戏数据位于 `Larp\data\7952987A\`；先备份原数据，避免误嵌套出两层 `7952987A`。操作步骤见 [存档迁移说明](docs/setup-and-quickstart.md)（英文）。
- 正常启动时保留缓存。如果排查确认翻译 / 管线缓存过期或损坏，可先备份或重命名相关缓存，再重新生成。存档数据与缓存分开存放。
- Streamline 通过 `LARP_FG_BACKEND=streamline` 显式启用；其他后端与 DLL 路径见 [环境变量参考](docs/environment-variables.md)（英文）。
- `LARP_OWNED` 仅填写自己已购 durable 内容的 Store ID；该选项不会下载或提供内容。

## 常见问题排查

- **行驶或进入新区域时卡顿：** 使用 release 构建、保留缓存，并按 [测量与调优指南](docs/performance-and-stutter.zh.md) 区分资源流送、编译和 GPU 等待。调度修复自动生效，游戏帧时间是否改善仍需固定路线实测。
- **`-2005270523` / `0x887A0005`（Device Removed）：** 检查崩溃日志、适用时的 NVIDIA Shader Heap 设置、显卡选择和内存预算。此错误可能有多种原因。
- **`-1073741819` / `0xC0000005`（访问冲突）：** 根据出错模块和日志定位；仅当错误指向 `amdxc64.dll` 时采用 AMD 专项排查步骤。
- **`WaterTarget` / `-1073740791`：** 检查是否选用了独立显卡，以及当前配置是否超出可用显存。
- **找不到替换着色器：** 检查 `bin\shader-replace\`，部署同一次源码构建生成的着色器；自定义目录结构还需检查 `LARP_SHADER_REPLACE`。
- **缺少数据或启动断言失败：** 核对解包游戏文件及支持的游戏版本。UI 池问题与版本和输出配置有关，反馈时需附上这些信息。
- **操作无响应：** 等待预编译结束，检查输入模式和绑定，再检查 Steam Input 或手柄映射软件是否发生冲突。

进一步排查见 [崩溃指南](docs/troubleshooting-and-crashes.md) 和 [FAQ](docs/faq.md)（英文）。帧率 / 占用类问题的用户自测步骤见 [性能自测与日志反馈](docs/user-perf-selftest.zh-CN.md)（发布包内为 `Larp/PERF-SELFTEST.zh-CN.md`，可用 `scripts\diagnostics\zip-logs.cmd` 打包日志）。使用 `larp.exe config` 检查实际路径；在已配置的运行环境中执行 `larp.exe zip-logs` 收集日志，包括安装根目录和可执行文件旁 `logs` 文件夹内的 `*.log` 与 `play.err`（名称匹配忽略大小写，不收集其他 `*.err`）。工具会遮盖文本中的常见 Windows / Linux 用户目录；分享前仍需检查文件名及内容中的个人信息。反馈时附上源码提交、显卡 / 驱动、游戏版本、主机配置及复现步骤。社区上游的发布信息和支持渠道见 [上游发行说明](docs/releases.md)（英文）。

## 验证情况

**2026-12-06**，在 Windows / MSVC、Rust 1.98.1 环境中记录的结果：

- 默认及 `diagnostics` 功能下，工作区全目标检查均通过。
- 工作区库与可执行文件测试：**244 项通过、15 项忽略、0 项失败**。
- release 优化构建通过 `--version`、`--help`，以及简体 / 繁体中文 `config` 启动检查。

复现检查可执行：

```powershell
cargo check --workspace --all-targets
cargo check --workspace --all-targets --features diagnostics
cargo test --workspace --lib --bins --config profile.dev.debug=0 --config profile.dev.incremental=false
cargo build --release -p larp
```

尚未验证真实游戏启动及行驶帧时间。长时间音频、不同显卡补帧与超宽屏表现仍需实机测试；原有被忽略的测试仍需专门环境或手动执行。

## 来源、致谢与许可

- [CNF-Larp](https://git.gtahub.st/recklessfish/CNF-Larp)：本次适配的官方修复来源。
- [Larp 社区增强版](https://github.com/gamingwithhomie/larp)：整合基础、增强功能、运行文档和启动模板；其 [Codeberg 镜像](https://codeberg.org/gamingwithhomie/larp) 属于上游资源。
- [VIctory — Marvisak](https://github.com/Marvisak/VIctory)：原始兼容层基础，GPL-3.0-or-later。
- [Darner — tyr0nsur](https://github.com/tyr0nsur/Darner)：社区上游注明的 DualSense HID、按键提示、NVIDIA 配置管理、HDR10、曝光、AMD 修复及手柄长按支持来源，GPL-3.0-or-later。
- [XCL — ivall](https://github.com/ivall/xcl)：行为参考，GPL-2.0-only；上游致谢说明相关修复采用重新实现。

zlarp 沿用 **GPL-3.0-or-later**。详见 [LICENSE](LICENSE)，以及各依赖和运行库随附的第三方声明与许可。
