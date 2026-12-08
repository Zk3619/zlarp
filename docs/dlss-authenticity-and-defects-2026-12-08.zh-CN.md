# zlarp DLSS 真实性与缺陷评估

- 评估日期：2026-12-08。
- 状态：源码与打包声明审计；**未做游戏内硬件／画质对照验证**。
- 范围：仅本仓库 `zlarp`；不修改代码。
- 本地基线：`c6e7d830b8450aff99856f3a36740a4cce60e54a`（评估时工作区另有未相关的 `scripts/release` 改动，不影响本结论）。
- 相关既有文档：[DLSS／MFG 功能差异评估](dlss-mfg-feature-assessment-2026-12-07.zh-CN.md)（补齐动态 MFG、预设、RR、神经渲染的缺口清单）。本文回答的是不同问题：**当前「DLSS」是不是真的 NVIDIA DLSS，以及现有路径有哪些严重缺陷**。

## 1. 结论（先看这里）

**它是真正的 NVIDIA DLSS Super Resolution（NGX Super Sampling），不是自研双线性／伪滤镜冒充。**

证据链成立的条件是：FidelityFX 挂钩成功、驱动 `_nvngx.dll` 可加载、模型目录有可用的 `nvngx_dlss.dll`，且每帧 `CreateFeature`／`EvaluateFeature` 成功。此时超分由 NVIDIA 运行库完成。

同时存在三类容易让人觉得「不是真 DLSS」的问题：

1. **集成形态不是第一方游戏认证接入**：游戏以为在调 Xbox FidelityFX／FSR 超分；larp 用自定义 Project ID + 动态加载 NGX 注入。技术上是真 NGX，合规／官方意义上不是「游戏原生 DLSS」。
2. **失败与能力缺口会被误读成假功能**：NGX 不可用时默默回退 FSR 或游戏原生 TAA2；evaluate 失败时**不写输出**（保留旧画面），外观像坏掉的超分，而不是假算法。
3. **打包与口头表述曾偏大**：`bin/dlss` 含 `nvngx_dlssd.dll`；当前 [`RUNTIME-NOTICE.md`](../packaging/windows/RUNTIME-NOTICE.md) 已标明 **not wired**。代码**从未创建 RR 功能**；锐化走 NIS，不是 DLSS 内置锐化。

一句话：算法侧是真 DLSS；工程侧是「非官方、有条件完整」的兼容层注入。若 hook／输入／运行库任一环断裂，体验可以严重缺损，根因通常是**没跑成 NGX**或**输入语义不对**，不是用假 DLL 顶替。

## 2. 调查方法

- 精读 [`crates/larp-gpu/src/dlss.rs`](../crates/larp-gpu/src/dlss.rs)（SR 全路径）、[`dlssfg.rs`](../crates/larp-gpu/src/dlssfg.rs)／[`slfg.rs`](../crates/larp-gpu/src/slfg.rs)（帧生成）、[`mfg.rs`](../crates/larp-gpu/src/mfg.rs)。
- 核对启动挂钩：[`apps/larp/src/run.rs`](../apps/larp/src/run.rs)（替换 `amd_fidelityfx_loader_xbox` 的 `ffxCreateContext` 等）、[`apps/larp/src/hooks.rs`](../apps/larp/src/hooks.rs)（模式选择、渲染分辨率、frame reset）。
- 核对交付物：[`packaging/windows/RUNTIME-NOTICE.md`](../packaging/windows/RUNTIME-NOTICE.md)、[`runtime-manifest.json`](../packaging/windows/runtime-manifest.json)。
- 对照 NVIDIA 公开 DLSS 编程指南要求的每帧输入（颜色、深度、屏幕空间运动矢量、子像素 jitter、曝光／Reset 等）；对照既有 MFG／RR 评估文档。

未做：NSight／帧捕获、MV 可视化、与官方参考实现的像素对比、实机 Denied／驱动版本矩阵。

## 3. 为什么说它是「真 DLSS」

### 3.1 调用的是 NVIDIA NGX，不是本地替代算法

[`dlss.rs`](../crates/larp-gpu/src/dlss.rs) 明确：

- 运行时 `LoadLibrary` 驱动核心 `_nvngx.dll`／`nvngx.dll`（注册表 `NGXPath`／`FullPath`），**不静态链接** NVIDIA 库。
- 解析并调用 `NVSDK_NGX_D3D12_Init_ProjectID`、`AllocateParameters`、`CreateFeature`、`EvaluateFeature`、`ReleaseFeature`。
- 创建特征类型为 `NGX_FEATURE_SUPER_SAMPLING`（`1`）。
- 模型目录来自 `LARP_DLSS_PATH` 或 `larp.exe` 旁 `dlss\`（即打包的 `nvngx_dlss.dll`）。
- 初始化前读取 `SuperSampling.Available`／`NeedsUpdatedDriver`／`FeatureInitResult`；不可用则标记 DLSS missing，不假装成功。

### 3.2 每帧绑定了官方 SR 所需的核心参数

`make_feature`／`dispatch` 向 NGX 写入（键名与 NGX 定义一致）：

| 类别 | 参数／资源 |
|------|------------|
| 创建 | `Width`／`Height`、`OutWidth`／`OutHeight`、`PerfQualityValue`、`DLSS.Feature.Create.Flags`、各档 `DLSS.Hint.Render.Preset.*` |
| 求值 | `Color`、`Depth`、`MotionVectors`、`Output`、`ExposureTexture`（可空→自动曝光标志）、`Jitter.Offset.*`、`MV.Scale.*`、`Reset`、`DLSS.Render.Subrect.*`、`DLSS.Pre.Exposure`、`FrameTimeDeltaInMsec` |

仓库内**没有**另一条「用全屏拉伸／双线性写 Output 却仍计为 DLSS 成功」的路径。`EVALUATED` 计数仅在 NGX `succeeded(result)` 时增加。

### 3.3 游戏侧接口是 FidelityFX，后端按设置分流

架构概要：

```text
标题（Xbox FidelityFX upscaler API）
        │  hook：ffxCreateContext / Query / Dispatch / Destroy
        ▼
larp Context
   ├─ DLSS 就绪 → NGX Super Sampling（真 DLSS）
   ├─ FSR／Ditto → AMD／Ditto FidelityFX runtime
   └─ 都不可用 → 标题自有 TAA2（OWN）
```

这是**兼容层替换超分后端**，不是「菜单写 DLSS、实际永远 FSR」。默认优先 DLSS，不可用再 FSR／OWN（见 `asked_upscaler`）。

### 3.4 帧生成是另一条真 NGX／Streamline 路径

SR 与 FG 分离：

- 默认 `LARP_FG_BACKEND=ngx`：[`dlssfg.rs`](../crates/larp-gpu/src/dlssfg.rs) 使用 NGX Frame Generation。
- `streamline` 或 MFG Unlocker 成功时：[`slfg.rs`](../crates/larp-gpu/src/slfg.rs) + `nvngx_dlssg.dll`。

「有 DLSS 菜单」≠「SR＋FG＋RR 全开」；但 SR 本身在条件满足时就是 NGX Super Sampling。

## 4. 为什么仍可能「看起来不像真 DLSS」

### 4.1 非第一方集成（预期内的差异，不是假算法）

| 官方第一方集成常见要求 | zlarp |
|------------------------|-------|
| 经批准的 Project ID／引擎类型 | 自定义 GUID + `NGX_ENGINE_CUSTOM` |
| 引擎原生 DLSS／Streamline 接入点 | 劫持标题的 FidelityFX／FSR 路径 |
| 完整 UI／HUD-less／RR 管线 | FG 有 HUD-less 选项；RR 未接；NGX FG 多项 UI 资源可为空 |
| NVIDIA App／游戏内认证展示 | 不保证 |

技术定义上仍是「在自备／驱动 NGX 上调用真 Super Sampling」。若问题指「是否等于官方认证游戏集成」，答案是否定的。

### 4.2 输入质量决定画质；成功返回 ≠ 观感正确

NVIDIA 指南强调：错误或不精确的运动矢量是 DLSS 伪影的最常见原因。zlarp 把标题 FidelityFX dispatch 里的颜色／深度／MV／jitter／曝光原样（经 Host 资源镜像）交给 NGX，并用 create flags 映射 HDR、低分辨率 MV、jittered MV、反转深度等。

因此：

- NGX 可能 **Evaluate 成功**，但 MV／深度／jitter 坐标系若与标题约定不一致，画面仍可鬼影、拖影、闪烁。
- 存在应急开关 `LARP_DLSS_JITTER=negate`，说明 jitter 符号曾是已知风险点，不能假定坐标系已在所有构建上验证正确。
- DLSS 上下文上的 jitter **查询**用 Halton 序列按 FSR 方式回答标题；实际求值用的是标题 dispatch 传入的 jitter。两套来源需保持一致，否则属于集成缺陷而非「假 DLSS」。

### 4.3 失败行为容易被当成「坏掉的假超分」

| 情况 | 行为 | 观感风险 |
|------|------|----------|
| NGX／模型不可用 | `missing(DLSS)`，回退 FSR 或 OWN | 菜单若仍显示「想用 DLSS」，状态行／日志才说清原因 |
| 某帧缺 Host 资源或 list | `SKIPPED`，**不调用** NGX，输出保持原内容 | 静止／花屏／拖影 |
| Evaluate 失败 | `once_failed`，输出不写入 | 同上；日志只详述一次 |
| 跳过中间 dispatch | `History` 强制 Reset | 短暂闪烁或历史断裂 |

这些是**严重的可用性／观感缺陷**，但代码意图是「失败就不假装写了超分结果」，不是用假算法顶替。

### 4.4 表述与交付物大于已实现能力

| 声明或观感 | 实际 |
|------------|------|
| RUNTIME-NOTICE：`nvngx_dlssd.dll` 随包 | 文案已写 **not wired**；代码仍无 RR Feature 创建／材质输入绑定（见 [RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)） |
| 「DLSS 锐化」 | evaluate 后 `Sharpness = 0`，另走 NIS（`sharpen`） |
| 默认「开了 DLSS」 | 默认尝试 DLSS；硬件／运行库不足则 FSR／OWN |
| F10 高倍率 MFG | 受运行库、`mfg.rs` 门控、Streamline／Unlocker 约束；见既有 MFG 评估文档 |

## 5. 缺陷清单（按严重度）

下列「严重」指对用户观感或对「是否在跑 DLSS」判断的影响；**不是**「算法是假的」。

### P0 — 根本没跑到 NGX

- FidelityFX loader hook 未放上／构建表项缺失 → `not_used`，全程无层超分。
- `LARP_UPSCALER=off` → 明确不接管。
- `_nvngx` 加载失败、驱动过旧、`SuperSampling.Available != 1`、模型目录无可用 `nvngx_dlss.dll` → DLSS missing，回退 FSR／OWN。
- Streamline 路径若未把 DLSS 模型目录加入搜索路径，历史上可导致后续 NGX SR `FeatureNotFound`（`slfg.rs` 注释／#1080 类问题）；当前代码已尝试附带模型目录，但仍依赖打包与环境正确。

### P1 — 「已选 DLSS」但画面错误或不更新

- NGX Evaluate／缺资源时输出不刷新（见 §4.3）。Streamline SR evaluate 失败则同帧回退 NGX，状态行已标明。
- 深度／MV／jitter／曝光语义与 NGX 约定不一致时的伪影（源码无法单凭静态分析证伪或证实；需实机可视化）。
- 历史 Reset 与标题 camera cut／跳帧不同步导致闪烁。
- Host 资源别名／布局转换失败导致整帧 SKIPPED。

### P2 — 功能与文案差距（易引发「不是真 DLSS」质疑）

- Ray Reconstruction：DLL 在，功能无（唯一未落地的大功能；见 [RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)）。
- DLSS 模型预设：F10／env 已支持字母与 `1`–`15`（**下次启动**生效，非热切换重建 feature）。
- `PerfQualityValue`／Streamline `DLSSMode` 由渲染／输出宽高比分桶（含 ultra quality≈0.77）；与官方档位的严格对应仍可在实机核对。
- NGX FG 路径 UI／部分可选缓冲可为空；与完整 Streamline 集成不等价。
- 自定义 Project ID 可能触发 `Denied` 等结果（代码有结果名映射）；属环境／策略风险。

### P3 — 运维与诊断

- 未走 NVIDIA loader 的 adapter LUID 查路径；Proton／Wine 依赖注册表路径。
- FG 双后端（ngx／streamline）＋ MFG Unlocker 策略增加「明明开了却没用上」的排查成本。
- 诊断计数与 `LARP_DLSS_LOG=1` 存在，但普通用户主要看 F10 状态短句，完整原因在 `play.log`。

## 6. 与「假 DLSS」指控的对照

| 指控 | 结论 |
|------|------|
| 没有调用 `nvngx_dlss`／NGX，只是拉伸 | **不成立**。有完整 Create／Evaluate 与参数表。 |
| 菜单写 DLSS，实际永远 FSR | **不成立**。分流明确；仅 DLSS 不可用时回退。 |
| Evaluate 失败仍报成功并双线性填充 | **不成立**。失败返回 `FFX_ERROR`，不增加成功计数。 |
| 打包写了 RR 所以 RR 在跑 | **成立为表述错误**；功能未接。 |
| 画质差所以不是真 DLSS | **不能由此推断**。真 NGX + 坏 MV／jitter 同样可以很差；需输入可视化验证。 |
| 不是官方游戏集成 | **成立**，但不等于算法造假。 |

## 7. 建议的验证计划（仍不改代码也可做）

1. 启动日志确认：`NGX core ...`、`DLSS: feature made`、`upscaler: ... DLSS`；排除 `DLSS is not available`／`missing`。
2. `LARP_DLSS_LOG=1`，对照 NGX 自身日志与 `FeatureInitResult`。
3. F10 在 DLSS／FSR／OWN 间切换，确认分辨率与状态行变化；故意挪走 `nvngx_dlss.dll`，确认回退而不是假成功。
4. 高速平移／转身检查鬼影；必要时用调试叠加或抓帧核对 MV 与 jitter 符号（含试 `LARP_DLSS_JITTER=negate` 是否改善）。
5. 切场景、改分辨率、开关 FG，观察 Reset、SKIPPED、FAILED 计数（diagnostics 构建更清晰）。
6. 明确区分：SR（`nvngx_dlss.dll`）、FG（`nvngx_dlssg`／Streamline）、RR（当前应视为**未实现**）。

## 8. 对后续改动的约束建议

- 修正对外文案与 RUNTIME-NOTICE：RR 在未接入前不要写成已提供功能；锐化标明 NIS。
- 任何「修复 DLSS」优先保证：**状态诚实**（请求／能力／已应用／失败原因）、失败时可选清晰回退，而不是先加新预设菜单。
- 画质投诉先做输入语义验证，再动 NGX 参数或预设；避免在未确认 MV／jitter 前大规模改 create flags。
- RR／动态 MFG／神经渲染仍以 [既有评估](dlss-mfg-feature-assessment-2026-12-07.zh-CN.md) 的前置条件为准，不与本文「SR 是否真实」混为一谈。

## 9. 附录：关键符号索引

| 主题 | 位置 |
|------|------|
| NGX 准备与能力检查 | `dlss::prepare` |
| Feature 创建 | `dlss::make_feature` |
| 每帧求值 | `dlss::dispatch` |
| 超分选择与回退 | `asked_upscaler`、`status`、`missing`、`not_used` |
| 渲染尺度 | `render_size`、`resetting`、`ask_scale` |
| FFX 符号替换 | `apps/larp/src/run.rs` `dlss()` |
| 模式／尺寸 hook | `apps/larp/src/hooks.rs` |
| NGX FG | `dlssfg` |
| Streamline FG | `slfg` |
| Ada MFG 门控 | `mfg` |

---

**决策摘要：** zlarp 的 DLSS 超分在技术上是货真价实的 NGX Super Sampling；严重问题集中在非官方注入链的完整性、输入语义、失败时画面不更新，以及 RR 等能力的过度表述。修复优先级应是「让用户和日志能区分真在跑／已回退／已失败」，再谈画质与功能扩展。

## 10. 落地状态（2026-12-08 实现后）

已落地（默认路径仍为 FidelityFX→NGX SR + NGX FG）：

- F10／`menu_style.ini`：`dlss_preset`、`sr_backend`（及经典 Picture 页 `fg_backend`／`mfg_unlocker`）；`fg_preset` 仅 env／诊断；启动映射与状态文案。
- 超分／补帧解耦：OWN + 补帧走 1:1 passthrough，采集 depth／MV。
- 可选 Streamline SR（`LARP_SR_BACKEND=streamline` + `sl.dlss.dll`）与加固的可选 Streamline FG（含 `nvngx_dlssg.dll` 发现检查）。
- RUNTIME／环境变量文案不再宣称 RR 已提供。

后续补强（同日及续）：

- Streamline SR：挂钩相机 constants、含世界矩阵的时序、display-res MV 的 extent／`mvec_scale`、独立 viewport、跳帧 reset、启动前校验 `sl.dlss.dll` 等插件；evaluate 失败计入 `FAILED`、同帧回退 NGX，状态行如实说明；与 NGX 共用分辨率分桶（含 UltraQuality）。
- Streamline FG：未 live 时状态合并 NGX 回退说明；缺插件／签名／初始化有 `unavailable_reason`。
- OWN+FG：1:1 passthrough；query 零抖动；缺 frame-reset hook 告警。
- 菜单／i18n／环境变量：经典 Picture 页 SR／FG 启动行；隐藏无官方 API 的 `fg_preset`；状态文案区分 NGX／Streamline；预设支持字母与 `1`–`15`；`LARP_SR_BACKEND`／`LARP_SL_BUFFERS` 已文档化。

**非 RR 路径已收口。** 大功能仅剩光线重建与神经渲染的**正式接线**；动态 MFG 已接线。见 [RR 调查门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)、[开工清单](rr-nr-kickoff-2026-12-08.zh-CN.md)。

与社区开放 PR 的覆盖／延期裁定：[dlss-pr-compat-2026-12-08.zh-CN.md](dlss-pr-compat-2026-12-08.zh-CN.md)（含本轮 #3414／#1371／#3140 兼容摘入）。

**解耦优化（同日）：** 保留 SR⊥FG 四轴正交与 OWN+FG 1:1 passthrough；Streamline FG 补齐 HUD-less 采集门控与 `BUFFER_HUDLESS_COLOR` 标签；Streamline SR 连续失败后优先 NGX（周期性探测），避免双 evaluate 税；菜单文案承认 OWN+FG。

**SR／FG 收口续（同日，为动态 MFG／RR／NR 腾地）：** NGX 失败默认填色（`LARP_DLSS_FAIL_FILL`）+ 状态报 failed／skipped；FFX reactive→bias；Reflex InputSample；sleep 关时默认 3 buffer；Streamline FG stuck rearm + why 计数；标量有限性清洗。地基与开工：[地基文档](dlss-foundation-for-mfg-rr-nr-2026-12-08.zh-CN.md)、[RR／NR 开工](rr-nr-kickoff-2026-12-08.zh-CN.md)。
