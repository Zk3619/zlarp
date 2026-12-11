# 社区 PR 中的 DLSS／Streamline／MFG 兼容对照（2026-12-08）

- 对照队列：[pr-open-queue-2026-12-09.md](pr-open-queue-2026-12-09.md)（开放 **959**；[12-08 stub](pr-open-queue-2026-12-08.md)）、[pr-evaluation-2026-12-07.md](pr-evaluation-2026-12-07.md)
- 产品／真实性锚点：[authenticity](dlss-authenticity-and-defects-2026-12-08.zh-CN.md)、[功能差异评估](dlss-mfg-feature-assessment-2026-12-07.zh-CN.md)、[RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)
- 本文件只做**开放 PR 与本地实现的兼容裁定**；开放数已过 900+ 时仍以本表收口为准，不因队列膨胀自动重开；不宣称与社区分支逐行等价。

## 1. 政策（与队列标注一致）

| 标签 | 含义 |
|------|------|
| **已覆盖** | 本地已有等价或更完整路径；开放 PR 勿整包移植 |
| **部分覆盖** | 本地有主干；社区 diff 仍可能含值得窄移植的边角 |
| **本轮已兼容** | 本工作日从定向 diff／评估摘入的安全补丁 |
| **已接线·RR** | 光线重建；F10／`LARP_UPSCALER=dlss-rr`（非默认） |
| **延期·其他** | （本轮无；XeSS／MAKO／Apex 已接线） |

**大功能收口：** SR／NGX FG／可选 Streamline SR·FG／动态 MFG／**RR（`dlss-rr`，NGX 13）**／**内置 NR（#3157）**／**NR HDR10（#3190）**／**Apex ANR（#3384，id 5）**／**XeFG（#2422，id 6）**／**MAKO（#601，id 7）**／菜单·文档·i18n 已收口。

## 2. 本轮已兼容（代码）

| PR | 内容 | 本地落点 |
|----|------|----------|
| **#3414** | RTX 20/30 上勿与已启用的 DLSSG-SM86 `version.dll` 并排加载外置 MFG Unlocker（避免 NGX `0xBAD00007`） | [`apps/larp/src/mods.rs`](../apps/larp/src/mods.rs) `sm86_proxy_in`／`load_mfg` |
| **#1371** | Streamline FG 已选中时软化 Ampere MFG／DLSS 警告 | 同上：`choice.streamline` 时降为 `info` |
| **#3140** | `sl::Resource` 填充 D3D12 2D 元数据（宽高／格式／mip／array） | [`slfg::resource_from_texture`](../crates/larp-gpu/src/slfg.rs)；SR／FG 标签路径共用 |
| **#3369／#1971（部分）** | Streamline FG tag HUD-less；`hudless::wanted` 按 `asked_count` 门控 | [`hudless.rs`](../crates/larp-gpu/src/hudless.rs)、[`slfg::before_present`](../crates/larp-gpu/src/slfg.rs)、[`host` present](../crates/larp-gpu/src/host.rs) |
| **#2650** | Streamline FG `mvecScale` 按向量 extent 归一化到屏幕空间；**勿**套到 NGX（会把转视角 MV 缩没） | [`dlssfg::normalized_motion_scale`](../crates/larp-gpu/src/dlssfg.rs)／`ForStreamline::constants`；NGX／ANR 用 [`pixel_motion_scale`](../crates/larp-gpu/src/dlssfg.rs) |
| **#3362** | 去掉标题快速转视角的相机夹角限制，避免 MV 过短导致 FG／超分重影 | [`hooks::turn_limit`](../apps/larp/src/hooks.rs)、[`larp_game::hooks::turn_limit`](../crates/larp-game/src/hooks.rs)；`LARP_TURN_LIMIT=1` 逃生 |
| **#3157** | 内置 DLSS 5 Neural Rendering（opt-in，默认关） | [`dlssnr`](../crates/larp-gpu/src/dlssnr.rs)、F10「DLSS 5」、`LARP_DLSS_NR`／`LARP_DLSS_NR_PATH`、`dlss5.ini`、F11；见 [docs/dlss5.md](dlss5.md) |
| **#3479** | 显式 `LARP_MFG_UNLOCKER=0`/`false`/`off` 压过 `LARP_MFG_UNLOCKER_DLL` | [`mods::mfg_asked_by`](../apps/larp/src/mods.rs)；env／quickstart 已注明 |
| **#2480** | FG 输出大于客户区时一次性警告（#2445） | [`host::frames_generated`](../crates/larp-gpu/src/host.rs)；`dlssfg`／`slfg` 生成路径调用 |
| **#3452**（Auto 质量表） | F10／`LARP_DLSS_PRESET=auto` 按画质模式选 K／M／L | [`dlss::preset_for`](../crates/larp-gpu/src/dlss.rs)／`auto_preset`；Streamline SR 同表 |
| **#3190** | NR HDR10 bridge（opt-in，默认关） | [`dlssnr/bridge.rs`](../crates/larp-gpu/src/dlssnr/bridge.rs)、PASS 2／3、`LARP_DLSS_NR_HDR`／`hdr_bridge` |
| **#3384** | Apex Neural FG（opt-in `Generator::Anr`） | [`anrfg`](../crates/larp-gpu/src/anrfg.rs)、`dlssfg::Generator::Anr`、host ANR fence、`LARP_FRAME_GENERATOR=anr`／`5`；需自备 `anr\dlssg\anr_fg.dll` |
| **#601** | MAKO 外置 FG（opt-in id **7**） | [`mako`](../crates/larp-gpu/src/mako.rs)：仅改 `LARP_MAKO_CONFIG` 中 `Larp MAKO FG` 倍率；选中时层内 FG=0；见 [linux.md](linux.md) |
| **#2422** | Intel XeFG（opt-in id **6**） | [`xefg`](../crates/larp-gpu/src/xefg.rs)：自备 `xess\libxess_fg.dll`／`libxell.dll`；原生 Windows＋AMD 门控；切换需重启；与 Streamline FG 互斥 |

## 3. 已覆盖（勿再当移植主线）

| PR | 本地证据 |
|----|----------|
| **#3366** NGX DLSS-G jitter／`MvecScale` 用 render pixels；`CameraMotionIncluded` 时 clip-to-clip 用单位阵（与 Streamline 同） | [`dlssfg::write_eval_to_map`](../crates/larp-gpu/src/dlssfg.rs)；Streamline jitter 仍为像素、`mvecScale` 仍归一化 |
| **#1446** F9 报 Streamline 呈现 FPS | `overlay/perf::generation` |
| **#2243** 未命名 FG 时 DLSS 不能则 FSR | `dlssfg::chosen` |
| **#2340** DittoSR FG | `Generator::Ditto` |
| **#487** DLSS 后锐化 | 本地为 **NIS**（`sharpen.rs`），非 RCAS；勿再宣称缺锐化 |
| **#3142**（菜单侧）`auto` 预设 | 已被 **#3452** 质量表收口：菜单 `auto` → env `auto`；未设 env 仍默认 `M` |
| **#1080／#1250** 等历史 Streamline 路径／模型目录 | 已在社区 main 适配史与本地 `slfg` 搜索路径中 |

## 4. 本轮 SR／FG 收口后已覆盖的边角（2026-12-08 续）

| PR／主题 | 落点 |
|----------|------|
| **#3369／#1971** HUD-less | Streamline tag `BUFFER_HUDLESS_COLOR`；UI／UIAlpha **刻意不做**（无稳定 UI 源；见地基文档） |
| **#3318** why-counter | `WHY_NO_INPUTS`／`WHY_TAG_FAIL`／`WHY_SWITCH_FAIL`／`WHY_REARM` |
| **#2014** stuck rearm | `needs_rearm`（present_error／非零 status／switch 失败） |
| **#1558** reactive／bias | FFX `0xD8` → NGX `Bias.Current.Color`／SL `BUFFER_BIAS_CURRENT_COLOR_HINT` |
| **#2080** InputSample | `reflex::Kind::InputSample` 于 `tick_begin` |
| **#3201** sleep↔buffers | `LARP_REFLEX_SLEEP=0` → 默认 `LARP_SL_BUFFERS=3` |
| **#1416** 标量清洗 | 非有限 `frame_ms`／`pre_exposure` 回退默认 |
| NGX fail 填色／状态 | `LARP_DLSS_FAIL_FILL`；`status.dlss_evaluate_issues` |

## 5. 刻意不做（不阻塞动态 MFG／RR／NR）

`#2018` LARP_MIP_BIAS（已有游戏侧 bias）· `#2546` 默认 E（保持 M）· `#1034` Wine 链接（非阻塞）· `#3430` 诊断工具 · UI／UIAlpha 独立平面 · warm-manifest 豁免。见 [地基文档](dlss-foundation-for-mfg-rr-nr-2026-12-08.zh-CN.md)。

`#2686` MFG Unlocker 确认与 `#3241` 动态 MFG 已接线（F10／env／Streamline `eDynamic`／状态）；硬件验收仍缺。

## 6. 明确延期／门槛内进展

| PR／主题 | 标签 | 依据 |
|----------|------|------|
| RR／`nvngx_dlssd`／#1034 中的 DLSS-D | **已接线·RR** | NGX 特征 13：`gbuffer`／`rrdecode`／F10 `dlss-rr`。#1034 仍仅 Wine 优先链接。Streamline `sl.dlss_d` 非默认路径。[RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md) |
| **#3376** Apex Neural FG（NVIDIA 草案） | **已覆盖·由 #3384 收口** | 与 #3384 重叠；本树以 #3384 的跨厂商／自托管 NGX 路径为准 |

## 7. 队列维护约定

更新 [pr-open-queue](pr-open-queue-2026-12-09.md) 定向摘要或逐项「本地覆盖」时：

1. 命中本文件 **已覆盖／本轮已兼容** 的，写清本地符号，勿再标「可整包移植」。
2. **延期·*** 必须链回 authenticity／RR 门槛／本文件 §6，禁止写成已实现。
3. 新开 DLSS 相关 PR 评估时先查本表，再决定是否定向 diff。
