# zlarp DLSS／MFG 功能差异评估与后续实施依据

- 评估日期：2026-12-07；**落地状态更新：2026-12-08**。
- 状态：§1–§4 中的预设／菜单／可选 Streamline SR·FG／状态诚实度已在本仓库落地（见 [authenticity §10](dlss-authenticity-and-defects-2026-12-08.zh-CN.md)）；**动态 MFG 已接线**（F10／`LARP_FRAME_GENERATION=dynamic`／Streamline `eDynamic`；硬件验收仍缺）；**内置 NR（#3157）／NR HDR10（#3190）／Apex ANR FG（#3384）已接线（默认关／opt-in；硬件验收仍缺）**；**RR 仅调查门槛**。覆盖裁定见 [dlss-pr-compat](dlss-pr-compat-2026-12-08.zh-CN.md)。
- 开放 PR 兼容裁定：[dlss-pr-compat-2026-12-08.zh-CN.md](dlss-pr-compat-2026-12-08.zh-CN.md)。
- 修改范围：后续实现仅限本仓库 `zlarp`，不修改同级社区版 `larp` 和官方版 `CNF-larp`。
- 本地基线：`c7ad72a1dbf1b954d3b0e7625dc61032721bb59d` 所在工作区；评估时存在未提交改动，因此该提交号不能完整代表工作区快照。
- 对照项目：[MFG-Unlocker v1.7.3](https://github.com/dashdogy/MFG-Unlocker/tree/753953773d4925bece82f92f191d0747b9973105)，固定提交 `753953773d4925bece82f92f191d0747b9973105`。

## 1. 结论

**截至 2026-12-08：** SR／FG 预设与 F10／env、可选 Streamline SR·FG、状态文案与 MFG 安全边角（含 #3414／#1371）已补齐；**非 RR 路径已收口**。仍按原优先级排队的大项：

1. ~~完善 SR／FG 预设、设置持久化、多语言及实际运行状态。~~ **已落地**（下次启动生效；热切换重建 feature 仍非目标）。
2. ~~在现有 Streamline 路径接入动态 MFG（#3241 等）。~~ **已接线**（硬件验收仍缺）。
3. ~~在兼容运行库与显卡上验证独立神经渲染原型（#3157／#3384 等）。~~ **代码已接线**（默认关／opt-in；**硬件验收仍缺**；勿与「未实施」混淆）。
4. 调查 RR 所需的游戏渲染数据，再决定是否正式实施（[RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)；**正式未落地大功能：RR**；XeSS／MAKO 另册延期）。

菜单可选、参数写入成功、DLL 加载成功与功能实际运行是不同状态。后续实现必须分别报告请求值、能力检查、已应用状态和失败原因。

## 2. 当前架构与上游的主要差异

zlarp 已有直接 NGX 帧生成、自有呈现和帧调度，以及可选的 Streamline 帧生成路径。它不只是一个解锁补丁。

当前硬件策略为：

- RTX 40：使用经过提供者匹配、代码特征检查与安全校验的内置解锁。
- RTX 50：尊重活动运行库报告的原生能力上限。
- RTX 20／30：已有外置解锁器加载与 Streamline 入口，但未内置 MFG-Unlocker 完整的兼容后端。

MFG-Unlocker 通过代理 DLL 和 Hook 调整已有游戏集成，包含 Streamline 帧生成控制、NGX SR／RR 预设覆盖、旧架构兼容处理及独立神经渲染接入。其旧架构支持涉及提供者、计算程序与呈现节奏等多处逻辑，不能等同于简单修改显卡名称或放开倍率数字。

zlarp 的 F10 已提供关闭及固定 2x～6x。6x 表示每个真实渲染帧加五个生成帧；菜单列出 6x 不代表任意显卡、驱动、运行库和当前路径都能启用该倍率。上游也明确说明，可用倍率取决于活动运行库和 NVIDIA 的相关限制。

本地入口：

- [解锁、架构策略与能力上限](../crates/larp-gpu/src/mfg.rs)：`try_unlock_loaded_providers`、`effective_max_generated_with`。
- [直接 NGX 帧生成和呈现](../crates/larp-gpu/src/dlssfg.rs)：`available_dlss`、`make_ngx`、`evaluate`、`switch`。
- [Streamline 路径](../crates/larp-gpu/src/slfg.rs)：`before_present`、`switch`。
- [外置解锁器加载](../apps/larp/src/mods.rs)：`load_mfg`、`fg_choice`。
- [F10 设置定义](../crates/larp-game/src/settings.rs)与[设置应用](../crates/larp-hle/src/settings.rs)。

## 3. 动态帧生成档位

### 当前状态

F10 仅提供固定倍率。现有 Streamline ABI 已声明：

- `DlssgOptions.dynamic_target_frame_rate`。
- `DlssgState.is_dynamic_mfg_supported`。

但 `slfg.rs` 仍使用开启／关闭及固定 `num_frames_to_generate`，没有接入动态模式和动态能力标志。直接 NGX 路径中的 `DLSSG.DynamicResolution` 是动态分辨率参数，不能作为动态 MFG 已实现的依据。

### 上游与官方接口

MFG-Unlocker 提供动态模式，目标可选择显示器刷新率或自定义 FPS，并检查运行库版本、动态能力和有效倍率范围。

NVIDIA 当前 Streamline 接口包含 `DLSSGMode::eDynamic`；动态目标为 `0.0` 时自动检测显示器刷新率。官方 NVIDIA App 文档介绍的动态 MFG 面向 RTX 50；旧架构解锁后的行为需另行验证，不能直接继承官方支持结论。

参考：

- [Streamline DLSS-G 接口](https://github.com/NVIDIA-RTX/Streamline/blob/main/include/sl_dlss_g.h)。
- [NVIDIA 动态 MFG 与兼容限制](https://www.nvidia.com/en-us/geforce/news/nvidia-app-dlss-4-5-dynamic-multi-frame-generation-available-now/)。
- [上游动态能力判定](https://github.com/dashdogy/MFG-Unlocker/blob/753953773d4925bece82f92f191d0747b9973105/source/native/ui_dynamic_mfg.h)。

### 建议实现

优先复用现有 Streamline 路径，增加动态模式、跟随刷新率／自定义目标、持久化及多语言说明。未知能力应显示检查中；明确不支持时显示原因，避免仅依据 ABI 字段存在就开放选项。

NVIDIA 当前文档提示动态模式与限帧器、VSync 不兼容；上游也限制动态模式下的手动 Reflex 限帧。后续必须明确处理游戏限帧、Reflex 限帧、VSync 和动态目标之间的冲突，并区分应用设置与驱动覆盖。

直接 NGX 路径若自行实现自动切档，应作为独立方案评估：使用真实渲染帧时间，结合生成开销、平滑和滞回，处理切档时的历史重置与呈现节奏。该方案不能直接标为已接入 NVIDIA 原生动态 MFG。现有 `switch` 在倍率变化时会重新准备生成状态，不宜未经验证就高频切换。

### 验收要点

- 运行库明确支持时才启用动态模式；不支持时保留固定倍率回退。
- 目标刷新率与自定义 FPS 正确应用，显示请求模式及实际呈现统计。
- 场景负载变化时无持续档位振荡、明显卡顿或生成帧积压。
- 验证刷新率变化、窗口模式切换、切场景和 FG 开关。
- 分别验证 RTX 50 原生能力与其他架构的解锁能力。

## 4. DLSS 模型与预设

### 当前状态（2026-12-08 更新）

[dlss.rs](../crates/larp-gpu/src/dlss.rs) 的 `preset()` 已解析 `LARP_DLSS_PRESET`：接受 A～O 或数字，默认 M，并向各质量模式写入预设提示。F10／`menu_style.ini` 的 `dlss_preset` 与启动映射已接入（**下次启动**生效；非热切换重建 feature）。状态行区分 NGX／Streamline 与 evaluate 失败同帧回退。

能解析某个预设不代表当前 DLL 支持或实际采用该模型；状态区仍应区分请求值与可确认的已应用信息。

必须区分三组设置：

- SR：超分辨率模型／预设。
- DLSS-G：帧生成模型／预设。
- RR：光线重建模型／预设，仅在 RR 真正接入后有意义。

当前未找到独立的 DLSS-G 预设控制。上游菜单提供 SR J／K／L／M、RR D／E／F，以及条件支持的 FG A／B／C；这些范围及附加条件应以活动运行库支持为准。

### 建议实现与验收

优先增加“驱动默认／指定预设”、保存和多语言说明。切换需要更新缓存并安全重建对应功能实例，处理 GPU 在途工作和时序历史，失败时恢复可用状态。

状态区应显示请求预设、运行库版本，以及能够确认的已应用信息；无法查询有效模型时明确标注无法确认。预设选择不能替代运行库更新，也不能据此宣称模型已经更新。

验收需覆盖即时切换、重启保存、不同质量模式、分辨率改变、无效或不支持的预设回退，并检查画面历史残留、显存释放和稳定性。

## 5. 光线重建 RR

### 当前状态与能力边界

评估时，打包运行库目录包含 `nvngx_dlssd.dll`，但现有 DLSS 路径创建的是 Super Sampling，未发现 RR 功能创建或对应的完整输入绑定。DLL 存在不能证明 RR 已运行。

MFG-Unlocker 的 RR 预设功能针对游戏已经运行的 RR，修改其预设并管理功能实例。它不会自动给任意未集成 RR 的游戏建立光线重建管线。

zlarp 已有光线追踪支持；是否支持光线追踪与是否正确接入 RR 是两个问题。

### 主要工作与不确定性

RR 需要正确的漫反射／镜面反射反照率、法线、粗糙度等信号，并满足相应深度、运动矢量、坐标和时序约定。还需根据具体集成模式确认其他光照／命中距离相关输入，以及如何衔接或替换原有降噪和合成阶段。

当前 SR 已使用颜色、深度、运动矢量、曝光等数据，但没有证据表明上述 RR 材质和光照输入已经完整映射。不能直接从最终画面可靠替代这些信号。

参考：[NVIDIA RR 接入指南](https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuideDLSS_RR.md)。

### 实施前置条件与验收

先做资源调查：定位游戏对应通道，验证格式、分辨率、坐标空间、动态分辨率和资源生命周期。通过调试输出验证其语义后，再决定 NGX／Streamline 接入方式和原有降噪管线的处理方案。

完整验证需覆盖反射、细小几何、透明物体、遮挡变化、镜头切换及动态分辨率。必须有可对比的画面和 GPU 耗时证据，并能回退到原渲染管线。在这些前置条件成立前，不建议加入看似可用的正式 RR 开关。

## 6. 神经渲染

### 对照功能的含义

本评估中的神经渲染指上游称为 DLSS 5／DLSSNR 的独立处理阶段，使用 `nvngx_dlssnr.dll`，与 SR 预设、RR 是不同功能，也不等于自动获得游戏材质层面的神经着色能力。

上游实现使用独立参数、输入输出纹理与队列同步，支持不同处理位置及模型／强度控制。其源码将观察到的 NGX 特性编号 `18` 识别为 DLSSNR；该事实来自上游实现，不应视为跨版本稳定的公开 ABI 保证。

参考：

- [上游神经渲染策略与参数](https://github.com/dashdogy/MFG-Unlocker/blob/753953773d4925bece82f92f191d0747b9973105/source/native/dlss5_policy.h)。
- [上游运行库调用](https://github.com/dashdogy/MFG-Unlocker/blob/753953773d4925bece82f92f191d0747b9973105/source/native/dlss5_provider.cpp)。
- [上游菜单、运行库及显卡要求](https://github.com/dashdogy/MFG-Unlocker/blob/753953773d4925bece82f92f191d0747b9973105/docs/menu.md)。

### 当前基础与建议

zlarp 已有 NGX、D3D12、颜色、深度和运动矢量入口，具备原型接入基础。可以先验证超分前或超分后的独立处理阶段，不必以 RR 已接入为前提。

评估时，`packaging/windows/runtime/bin/dlss/` 中 SR、RR、FG 三个 DLL 的文件版本均为 `310.9.16.0`，未发现独立的 `nvngx_dlssnr.dll`。其他 DLL 版本相同不能证明神经渲染可用；需要兼容目标显卡的提供者和能力检查。上游本身也不随包提供或自动下载该 DLL。

原型应默认关闭；仅在提供者存在且能力检查成功时开放。优先验证一次创建、求值、释放及明确的 GPU 完成同步，再加入模型和强度等控制。

### 验收与风险

- 检查提供者版本、显卡兼容、初始化和实际求值结果。
- 测量单帧 GPU 耗时、显存及最终帧率，避免增加效果后反而显著压低真实渲染帧率。
- 验证 HUD、HDR／颜色空间、缩放、切场景及与 SR／FG 的处理顺序。
- 失败时能旁路恢复原画面；功能切换和退出没有在途资源释放错误。
- 图像风格变化需单独评估，不能把效果强度等同于画质提升。

## 7. 后续实施约束

- 本文记录评估与建议，不代表相关功能已经实现或通过验证。
- 后续修改继续限定在 `zlarp`；保留已有用户改动。
- 先确认活动后端、驱动、运行库和显卡能力，再决定可开放选项。
- 每项功能同步补齐配置保存、多语言、状态说明和失败回退。
- 验证同时观察真实渲染帧率、最终呈现帧率、延迟、GPU 耗时和画面表现，不能只看帧率计数。
- 参考上游代码时保留适用的许可证和来源说明；上游 MIT 许可不自动覆盖 NVIDIA 运行库或其他第三方数据。
- 如 Rust 构建遇到磁盘不足，核实当前工作区及实际 target 目录后使用 `cargo clean`，在原构建目录重试；不得为绕过磁盘不足擅自迁移构建缓存。

源码位置使用相对文件链接和符号名，便于后续代码变化时检索。正式实施前应重新核对活动运行库及官方接口；本文引用的 NVIDIA 在线文档可能更新，上游对照源码已固定到上述提交。
