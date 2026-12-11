# 输出分辨率 vs 内部 stage（2026-12-09）

- 日期：2026-12-09。
- 范围：Series X 路径上把 `settings.ini` / 菜单的 `resolution` 设为非 4K 时，实际改的是什么；为何多指标会与 4K 接近；真·原生分辨率需要什么。
- **当前目标（主线）**：Series X、`resolution = 1920x1080`（仅降输出；stage 仍 4K）、**默认画质**、超分关、插帧关、`scaling_mode=1/1`、`frame_rate=unlimited` 下，角色重窗 **原生稳定 ≥60 FPS（ms ≤ 16.7）**。验收多指标：**ms + fps + draws + ms/1k + CPU**。
- **兜底（非主线）**：降 `lighting`/`shadow` 等画质档、开 DLSS/FSR 等超分——仅在主线未达标时的可选退路；**不得**把兜底 WIN 写成主线完成。
- 约束：stage 钉 4K 已证实；勿把「1080p 输出」写成「原生 1080p 渲染」。
- 相关证据目录（运行树）：
  - `performance-evidence/native1440p60-baseline-20261209-153715`（首轮；含手动 4K 干扰，已作废为基线）
  - `performance-evidence/native1440p-stage-verify-20261209-154256`（干净验证；无 4K 菜单）
  - `performance-evidence/native1080p60-series-s-20261209-155035`（Series S 对照）
  - `performance-evidence/output1080p60-series-x-*`（Series X 1K 输出目标窗）

## 1. 两轮发生了什么

### 1.1 首轮：以为在采「原生 1440p ≥60」

操作：`resolution = 2560x1440`，超分关、插帧关，`series-x.cmd` 普通正式版，角色窗约 45 s。

多指标中位（窗内）：约 **29.2 ms / 34.2 fps / draws 7233 / ms/1k 4.613**。  
对照 4K 普通窗（alike-default）：约 **27.5 ms / 36.3 fps / draws 6407 / ms/1k 4.283**。

现象：所谓 1440p 与先前某轮 4K **同量级**，甚至 draws 更高。用户指出采样窗内曾**手动切到 4K**；日志也出现 `2560x1440 → 3840x2160 → 2560x1440`。该轮基线裁决改为 `INVALID_SAMPLE_STAGE_STILL_4K`，不再当「2K 失败」。

### 1.2 次轮：干净验证「是否只改输出」

操作：干净启动 `resolution = 2560x1440`，**不经过任何 4K 菜单**。启动后仅有 swapchain `2560×1440`，尚无 `RenderLayout` 同步行（未触发输出重置时不会打印）。

为打出布局同步日志，用文件 + F10 **仅在 1440p ↔ 1080p** 间往返（仍不进 4K）。日志：

| 事件 | output | stage | separate_ui |
| --- | --- | --- | --- |
| 离开干净 1440p（previous） | 2560×1440 | **3840×2160** | true |
| 进入 1080p（next） | 1920×1080 | **3840×2160** | true |
| 回到 1440p（next） | 2560×1440 | **3840×2160** | true |

裁决：`CONFIRMED_STAGE_STILL_4K`。

## 2. 机制（源码）

Series X 零售映像上，[`apps/larp/src/resolution.rs`](../apps/larp/src/resolution.rs) 与 [`ui_layout`](../crates/larp-hle/src/settings.rs)：

- 安装时 `layout_changed((3840, 2160), output)`：stage 默认钉在控制台 4K。
- `separate_ui: output != (3840, 2160)`：输出不是 4K 时开启独立 UI/虚拟平面（4K UI）。
- **实机否证（2026-12-09）**：曾试 16:9 `stage==output` / 关 `separate_ui`——**画面与帧率无明显变化，仅 UI 错位**；已回滚。结论：**RenderLayout.stage / 4K UI 平面不是帧率杠杆**，只服务内部 UI；勿再沿此刀。
- 重置边界 `sync_renderer_layout` 仍同步视频设置里的 output/stage。

## 3. 为何只降输出，帧率有时仍会升？

帧时间不全是 stage 上的全分辨率 3D：

- Present / 合成：更小交换链、4K→小窗缩放拷贝的带宽更低。
- 按 output 分配的缓冲与部分后处理更小。
- 显存与提交压力略降，可能减少个别卡顿。

这些可以带来**有限** FPS 上升，但**不会**按像素面积比（1440p/4K ≈ 0.44）缩短帧时间。首轮与干净 1440p 采样仍停在约 28–29 ms，与「stage 仍是 4K」一致。

## 4. 若要真正的目标分辨率

| 目标 | 可行路径 |
| --- | --- |
| 缩 3D 像素负载、保留 4K UI | 标题 **`scaling_mode`**（如 `2/3`），或超分输入（当前目标约束为默认/`1/1` 时需另议） |
| 降 Present/输出面压力 | `resolution` 仅改 output（已采：增益有限） |
| 勿再试 | 把 UI stage 强行改成 output（已否证：无 FPS，UI 坏） |

后续文档与证据应区分：**output 尺寸**、**RenderLayout.stage**、**标题 scaling_mode / 超分输入** 三者，禁止把「窗口 1440p」写成「原生 1440p 渲染」。

## 5. Series S 原生 1080p 多指标（同日）

证据：`performance-evidence/native1080p60-series-s-20261209-155035`。

- 启动：`series-s.cmd`，`resolution=1920x1080`，超分/插帧关，`scaling_mode=1/1`；日志 `console Xbox Series S`，swapchain **1920×1080**。
- 角色窗中位：**23.8 ms / 41.4 fps / draws 6398 / ms/1k 3.939**。
- 对照 Series X 4K 普通窗：约 **27.5 ms / 36.3 fps / draws 6407 / ms/1k 4.283**（draws 同量级）。
- 读数：相对 4K 约 **−3.7 ms / +5 fps**，ms/1k 更好；**未到 60**（`BELOW_60`）。改善远小于「面积比 1080p/4K≈0.25」的期望。
- 布局提示：同次 `ui layout` 写明 `output 1920x1080; the title's UI plane as it came: on 1, 3840x2160`。即 Series S 输出已是 1080p，但当前分辨率补丁下 **UI/stage 平面仍可见 4K**；不能把本轮写成「stage==output 的纯原生 1080p」。Series S 与 Series X 的标题配置、影片尺寸等仍不同，故相对 4K 的增益是**真实但部分**的。

## 6. 无边框 / 独占全屏会不会把 stage 钉在 4K？

**不会。** `RenderLayout.stage` 由 [`apps/larp/src/resolution.rs`](../apps/larp/src/resolution.rs) 在 Series X 零售补丁里默认写成 `(3840, 2160)`（`output != 4K` 时 `separate_ui=true`），与 `LARP_DISPLAY_MODE` / 无边框 / 独占无关。环境变量说明也写明显示模式「Keeps render resolution」。

Series S 采样同样在 `display_mode=borderless` 下出现 `UI plane … 3840x2160`，进一步说明 stage 钉 4K 来自分辨率/虚拟平面逻辑，不是全屏模式。

## 7. 无边框 ↔ 窗口卡死（与 FG 同类）

2026-12-09 实机：菜单 `display_mode → 窗口` 后，约 1 秒内连续大量 `display mode: applied requested="windowed"`，随后长时间无 Present，内存与磁盘打满——与 FG Off↔On 的「重置风暴」同类症状。

根因（代码）：Present 路径用**整字**比较 `DISPLAY_REQUEST` 与 `display_request`。焦点/计数器会在**模式位不变**时抬高请求字，导致每帧重新 `settle` + FG teardown + `configure`，Present 被跳过并空转。无边框↔窗口且缓冲尺寸不变时，本不应走 DXGI Exclusive 那套 drained `ResizeBuffers`。

修复方向（已落代码）：按**模式 nibble** 判断是否切模式；Windowed↔Borderless 且尺寸未变时跳过重 settle / FG teardown / `ResizeBuffers`；apply 时吞掉同模式的 revision bump。FG 开启下的 upscaler 询问改为轻重置（不 `empty_kept`），避免另一条磁盘风暴。

其它 `When::Reset`（画质项、`scaling_mode`、超分档）仍走标题帧重置并可能 `empty_kept`——在**抬高**渲染规格时有意为之；与 FG 同开时仍有风险，应优先用已有 `request_fg_light_frame_reset` 同类策略，而不是在显示模式切换里再触发标题重置。

## 8. Series X · 1K 输出目标窗（修订目标验收）

证据：`performance-evidence/output1080p60-series-x-20261209-160746`。

- 启动：`series-x.cmd`，`resolution=1920x1080`，超分/插帧关，`scaling_mode=1/1`，exe `723794D6…`（显示模式轻路径构建）。
- 角色窗中位：**26.45 ms / 38.0 fps / draws 6981.5 / ms/1k 3.888** → 裁决 **`BELOW_60`**（目标稳定 ≥60 未达成）。
- 对照：Series X 4K 普通窗约 **27.5 / 36.3 / 6407 / 4.283**；Series S 1080p 输出约 **23.8 / 41.4 / 6398 / 3.939**。
- 资源（同窗 `Sample-Resources`）：CPU **约 70% 逻辑核占用（中位 ~5.6 / 8 核等效）**；GPU 3D 中位 **~67%**；专用 VRAM 均约 **8.9 GB**。相对 4K 常见 ~90% 卡占用，降输出确实减轻 GPU，但帧时仍 ~26 ms，且 CPU 仍偏高——符合「瓶颈不全在输出面」的判断。
- 读法：降输出把 GPU 从打满 (~90%) 降到 ~67%，帧时仍 ~26 ms，**CPU 仍 ~70%** → 1K 目标窗下更像 **CPU/录制上限**，不是 UI stage。改 UI 平面已否证（无 FPS、UI 坏）。
- **`scaling_mode=2/3` A/B**（证据 `output1080p-scaling-2-3-20261209-163349`）：中位 **26.6 ms / 38 fps**，相对 `1/1` 基线 26.45 **Δ≈+0.15 ms** → **H1 否决**（缩 3D 内部分辨率不是主杠杆）。同窗 CpuTimes（`cputimes-1080p-output-20261209-163056`）热点在 **`record.prepare_draw` / `table_lists` / `table_build`**。
- **未读槽 prior-carry 刀**（`stand` 对 defer 槽继承 prior word）：两轮 `output1080p-unread-carry-*` 帧时 **NO_WIN**（~26 ms 横盘）；v2 虽压低 `table_build` 估聚合，但 `table_lists`/`prepare_draw` 与标题 ms 未过门 → **已回滚**。

## 10. 根因重读（2026-12-09，停刀诊断）

证据：`performance-evidence/rootcause-1080p-20261209-165317`（`series-x` 1080p、`scaling_mode=1/1`、`-CpuTimes -PresentTimes`）。

### 10.1 指标分别量的是什么（勿混读）

| 读数 | 含义 |
| --- | --- |
| 标题 / present 间隔中位 **~26.8 ms** | 帧节奏（墙钟） |
| 帧行 **preparing ~3.3 ms** | 仅提交锁上的 preparing（`SUBMISSION_US[0]`），**不含**并行 `record.*` 录制工 |
| 帧行 **on the GPU = 0** | 提交线程**没有**堵在等 GPU（`SUBMISSION_US[1]`）；**不是**「GPU 空闲」 |
| Present **queue~0.4 + call~2.3 ms** | 异步 Present 投递/调用墙钟；远小于 27 ms → **不是 Present 门闩** |
| host **card busy ~80–87%** | 卡侧忙碌；与 preparing 低、gpu_wait=0 一起读 = **CPU 喂得上，GPU 管线满** |
| WDDM GPU 3D ~57% | 另一套引擎利用率；与 host busy 不可直接等同，但同方向 |
| CpuTimes `record.prepare_draw` 等「估聚合 ms」 | **并行/含嵌套**，禁止相加当临界路径；解释进程 **~5.5 核** 占用，不单独解释 27 ms |

### 10.2 三类门控分类（含 CardTimes）

证据续：`performance-evidence/rootcause-cardtimes-20261209-165640`（`-CpuTimes -PresentTimes -CardTimes`；**仅分类，不作 FPS 基线**）。

| 门控 | 判据 | 本窗结果 |
| --- | --- | --- |
| Present | `PresentTimes.block_ms` 接近帧缺口 | **否决**（`block_ms≈0`；call~2 ms） |
| GPU 硬底 | CardTimes **graphics queue** 墙钟 | **确认**：约 **20.5 ms/帧**（已 **>16.7**）；`submissions stood… queue wait = 0` |
| 标题/录制 | present 间隔 − graphics | **次要**：约 **7 ms** 空隙；并行 `record.*` 解释 ~5.5 核，但不能单独打到 60 |

解读对齐：[Critical-path frame accounting](b395c2a6-9803-4c17-92fc-ccf0b7fdd6c5) 的指标定义——`preparing`/`on the GPU` 不是整帧分解；CpuTimes 估聚合不可相加。

### 10.3 根因结论（更新）

1. **GPU 独占标记工作**约 **draws 7.3 + dispatch 10.9 ≈ 18 ms**（已 **>16.7**）→ 要 60 **必须砍 GPU 内容**；只砍 defer/UI **不够**。
2. 同窗「between lists: **submission not yet sent ~5.3 ms**」→ 队列间歇等 CPU 送单，解释 present 间隔（~27）相对 graphics 标记工作的空隙；高 CPU 占用与这段喂单滞后相关，但是**次要**（即使喂满，18 ms 独占仍过不了 60）。
3. **`scaling_mode=2/3` 无收益** → 18 ms 里大量工作不跟该缩放；下一刀 **CardScopes** 点名（优先 dispatch/lighting 类），再动刀。
4. Present **否决**（`block_ms≈0`）。停猜 `stand`/UI/`scaling` 微刀。

### 10.4 CardScopes 点名（2026-12-09）

证据：`performance-evidence/rootcause-cardscopes-20261209-170049`（`LARP_CARD_TIMES=scopes`；**仅归因，不作 FPS 基线**）。角色窗约 6900 draws。

| 排序 | 作用域标记（ms/帧，近窗均值） | 读法 |
| --- | ---: | --- |
| 1 | **`phase 1: lighting: dispatches` ~3.92** | 最大单项；对上 CardTimes 的 ~11 ms dispatch 长尾 |
| 2 | `phase 11: scene, water: dispatches` ~1.41 | 水相关 CS |
| 3 | `phase 67: draws` ~1.10 | 未命名 draws 桶 |
| 4 | `phase 36: dispatches` ~0.75 | |
| 5 | `phase 1: lighting: draws` ~0.60 | 同阶段图形 |
| 6 | `phase 78: layer: ray-tracing structure builds` ~0.51 | 层侧 BVH |
| 7 | `phase 15: scene, post effects: dispatches` ~0.51 | |

结论：**第一刀对准 lighting CS**（非 stand/UI/`scaling_mode`）。已有杠杆：`LARP_HOST_FLOAT`（NVIDIA `FMax`/`FMin`/`med3`/`legacy_mul`）。

**HOST_FLOAT A/B（本机 Series X · 1K 输出 · Americas 日景阳台）：**

| 窗 | lighting:dispatches | 普通帧时（关计时） |
| --- | ---: | ---: |
| 基线（scopes / `output1080p60`） | ~3.92 ms | **26.45 ms / 38 fps** |
| `LARP_HOST_FLOAT` on | ~3.81 ms（Δ≈−0.1） | 见 `hostfloat-ordinary-fps-*` |

日景角色窗上 **lighting 相位几乎不动** → 本场景 **非 Foxhound 夜城 tiled-lighting 量级收益**。仍将 NVIDIA **默认开启**（夜城/体积光场景可再采；`0`/`off` 可关；首次开启需重编缓存）。

**`async_compute_enabled=on` A/B**（普通关计时，`async-on-ordinary-20261209-173233`）：中位 **32.2 ms / 31 fps**（draws~7795）相对基线 26.45 → **NO_WIN（更差）**；已把 settings 改回 `default`（源码 `ASYNC_COMPUTE_DEFAULT=false`）。日景窗上开异步计算不是杠杆。

下一刀应继续对着 **不随 HOST_FLOAT / async 动的 GPU 硬底**（water CS / 未命名 draws / BVH layer，或喂单 ~5 ms 空隙），不要回到 stand/UI/`scaling`。

### 10.5 喂单空隙与 Classified 长尾（续）

- **`between lists: submission not yet sent ~5 ms`**：从上一 list GPU 结束到下一次 `ExecuteCommandLists` 打点；整段 `Host::submit` 准备都算进去。高 CPU（`record.table_lists` / `prepare_draw`）解释占用与空隙，但 **单独填不满到 60**（GPU 独占仍 ~18 ms）。
- **`LARP_OPT_SKIP_UNTOUCHED_LISTS`**：改为 **默认开**（与其它 `LARP_OPT_*` 同极性）。普通 1K 日景窗相对 26.45 ms **未见 ≥2 ms 收益**（`skip-untouched-ordinary-*`）→ 空隙刀不够当主杠杆。
- **日景最重单 CS**：`915ed81ea580a276` = **`CS_Gather_Classified_3`**（~0.7 ms/帧）；次重 Classified 含 `_2`（`8bbcbda6…`）。`776d…`（`_18`）/`7c1419…`（`_4`）已有 `march_k`。
- **`march_k` 落地（`_3`/`_2`）**：`shaders/replace/915ed81ea580a276.compute.hlsl`（`march_k[423]`，32×1→8×4 + 保留 2×`WaveActiveBitOr`）与 `8bbcbda6008eaa37.compute.hlsl`（`march_k[415]`，与 `_18` 同构）。启动日志已确认 `shader replaced` 三者。生成器在 `F:\tmp\decompile-tools\work\`（对 776d 原始反编译可复现既有 replace）。
- **普通关计时**（`classified-march-ordinary-20261209-181231`，阳台/夜景 draws≥5000）：中位 **28.35 ms / 35.3 fps / draws 5755 / ms/1k≈4.93**；相对日景基线 26.45 → **REGRESS Δ≈+1.9 ms**（场景更重、样本仅 10 窗；**不作否决刀口本身**）。CPU≈6.15 核；GPU 3D 中位≈61%；专用显存≈8.7 GiB。
- **CardStages 单 hash**（`classified-march-cardstages-20261209-181924`，归因用）：`915ed81…` 尾中位 **0.676 ms** vs 同机日景 `rootcause-cardtimes` 先验 **0.783** → **Δ≈−0.11 ms**。`_2` 本窗未进 heaviest 列表。Graphics 独占仍 ~18–20 ms。
- **结论**：Classified `march_k` **微正于目标 CS**，但 **整族仍只有约 1 ms 量级**，推不动 26→16.7。**下一刀离开 Classified 单点**，回到更大的 GPU 硬底（`lighting:dispatches` 整段 / water / 未命名 draws / BVH）或可证的喂单路径；replace **保留部署**（`bin\shader-replace\`）。

### 10.6 更正：1K 下帧周期由 CPU 侧录制循环决定，不是 GPU 硬底

10.3 第 1、2 条（「必须砍 GPU」「喂单空隙次要」）与同批证据不符，以本节为准。

- **帧账闭合**：`rootcause-cardscopes-*` 稳态角色窗（每 5 s 一报，约 15 窗）里，每帧 GPU 工作 **17.0–19.1 ms**，列表之间 **7.8–10.1 ms**，其中「a submission not yet sent」**6.2–7.9 ms**；两项之和与窗口帧时（25.1–28.6 ms）相差在 0.1 ms 以内。`rootcause-cardtimes-*` 中每帧约 4800 个计时区间，GPU 被抬到 19.7–20 ms，是计时本身造成的。普通窗 WDDM 3D 57–67% × 26.5 ms ≈ 15–17.7 ms，方向一致。
- **GPU 不定周期的证据**：同口径 CardScopes 下，4K 的 GPU 工作约 32 ms，1K 约 17.6 ms，少了约 14 ms；普通帧时只从 27.5 ms 降到 26.45 ms。`scaling_mode=2/3`、HOST_FLOAT、`march_k`、async 都减了 GPU 工作，帧时都没动。如果帧时等于「GPU 工作 + 空隙」的串行和，这些改动应当直接缩短帧时。结论：一个约 26 ms 的 CPU 侧循环决定帧周期，GPU 缩短多少，喂单空隙就补多少。4K 时 GPU（约 27–30 ms）恰好也落在这条线附近，所以两种分辨率的帧时看起来差不多。
- **这条 CPU 循环里有什么**（`framewaits`、`cpu-phases`）：present 后约 **0–12 ms** 几乎不录 draw（约 5%），是**标题前置段**（与录制线程数/输出分辨率无关；本层可见等待合计 ≤2 ms，其余约 10 ms 仍未拆到具体标题函数）。约 **第 12–13 ms** 起录，之后约 **15 ms** 是录制/提交集中段（约 95% draw + 多次 ECL）。标题各录制阶段墙钟合计约 44 线程·ms/帧；同窗层内 `prepare_draw`+`bind_compute` 约 42–59 线程·ms/帧（含嵌套）。单条 draw 准备 ~3.3 µs、dispatch 绑定 ~5.6–9.3 µs；7000 draw + 3500 dispatch 的乘积与聚合对得上。录制窗中段约 6 ms 可打满 8 线程，起/尾约 9 ms 只有 ≤3 线程活跃（依赖/单阶段尾巴：lighting、water surface、reflection 等墙钟很长）。
- **为何 GPU 余量换不成 FPS**：第 N 帧 GPU 要等首个 ECL（约 present+13 ms）才开工；追着录制跑完后进入「submission not yet sent」空等，直到下一帧再录。4K→1K GPU −~14 ms → 只是更早跑完、not_sent 更大；**帧周期仍 = 前置段 + 录制段**。
- **核 / 线程（已量）**：SMT **关**（8c=8t）。把录制线程从默认 **8 砍到 5**（标题原生 `BUILT=5`）→ ordinary 角色窗 **31.4 ms / 32 fps**（`workers5-ordinary-*`，相对 26.45 **REGRESS +4.95 ms**）；CardTimes 下 not_sent 中位 **10.56 ms**、between **12.19 ms**（`workers5-cardtimes-*`），相对 workers=8 角色窗 not_sent ~5.5 / between ~7.4 **喂单更差**。峰值事件吞吐约按 5/8 缩放 → **「8 路录制超订拖死」否决**；录制段是线程算力受限，默认 8 比 5 更好。`Sleep(0)` 单次 1.1–1.5 ms 仍是小额让核税，不是主因。
- **缺陷归类**：**组合**——①标题前置段 ~12 ms（主机 30 fps / 14 线程作业图残留，未归因完）；②录制段 ~15 ms 里本层逐条绑定翻译占主导。只修一边到不了 60。
- **达 60 的期望（收紧）**：前置不动则录制须 ≤~4.7 ms（约 3×）；且 5.5 核×26.45 ms ≈ 146 核·ms/帧，8 核×16.7 ms 只有 ~133 → **按现单条成本，8c/8t 总量预算也紧**。record-behind / 降 `table_build` 单条墙钟现实约 **45–55 fps**；稳 60 还需 **绑定税大幅下降** 与/或标题侧降负载（视距/LOD），可选地尝试 BIOS 开 SMT（见下，非强制）。GPU 单点刀在 CPU 链 <17 ms 前收益为 0。
- **绑定税上限（已量）**：`LARP_CEILING_SKIP_BIND=1`（`ceiling-skip-bind-20261209-185634`，`on=true`）。标题计数器 draws=0（`prepare` 直接返回），但日志 `dropped per frame` 中位约 **2500**（无 host pipeline），Priv≈19 GB → 重负载窗。关绑后中位约 **17.5 ms / 57 fps**（preparing≈2.4 ms，GPU≈0）；相对普通基线 26.45 → **绑定墙钟约 −9 ms**。解读：**录制段里绑定税是主可砍块**，但剩下的 ≈17.5 ms 已是**标题前置 + 非绑定 CPU 地板**——纯 record-behind 在本机约 **55–57 fps**，到不了稳 60。软件主线：降单条/`table_build`/表查找（copy-memo 等）+ 前置；硬件侧 SMT 仅可选。
- **`LARP_OPT_STEADY_UAV`**：**未证明帧收益**（勿跨局硬比 26.45）。`steady-uav-ordinary-*`（`on=true`）ms/1k≈4.14，像噪声。
- **`LARP_OPT_CBV_REUSE`（close-fill CBV 槽复用）**：已落地（`-CbvReuse`）。**同日配对**（关→开，不比冻结基线）`cbv-reuse-pair-cmp`：off **26.4 ms / ms/1k 4.04**，on **26.4 ms / ms/1k 4.21**（`on=true`）→ **NO_WIN_OR_NOISE**（Δms=0，ms/1k 略差属场景噪声）。`byte_srv` 历史约 3k/帧过预检，但配对帧时不动 → 单点 CBV 复用不是 ≥2 ms 杠杆。
- **`LARP_OPT_BIND_MEMO` Skip 已撤回**：粗指纹漏了 fill/表突变，跳过整次 `bind` 会导致**严重画面错误**。配对亦见 REGRESS（off 25.8 → on 27.9，hit_rate≈0）。现仅允许 `count` 测命中率；`1`/`skip` 强制 off。勿再开 Skip。
- **`LARP_FRAME_WAITS`（已量，角色窗）**：`frame-waits-20261209-202712`（SHA `3BE19072…`，`-FrameWaits`，无 GPU 时间戳）。稳态约 **27 ms / 37 fps / draws~6.6k / card~86%**。结论：
  - **draw 录制**：present 后 **0–3 ms ≈0**，约 **第 4 ms** 起有零星，**~12 ms 起**才进入主录段（与旧「前置 ~12 ms」一致）。
  - **本层 flip EventWait**：角色窗 **~0 ms**（菜单才 ~16 ms）→ **前置不是本层翻页等待**。
  - **fence signal→value**：约 **7–9 ms** 均值（GPU 尾延迟）。
  - **标题阻塞（线程·ms 加总，非墙钟）**：最重为内核 **wait**，不是 `Sleep(0)`。`+0x221c3c2` 约 **750 次/帧** 紧轮询（0–6/6–12/12–28 均有）；`+0x22511f` 约 **9–14 次长 wait**，**0–6 桶占绝大多数**（~200+ 线程·ms）；`+0x43c421e` 约 8 次、几乎全在 0–6。若干 `Sleep(13–16)` / `Sleep(1000)` 各约一帧时长，属节拍而非前置主因。
  - **解读**：前置 0–12 ms 的「本层看不见」块，主要是**标题线程间 `WaitForSingleObject`**（作业图/池同步），不是本层 Present/flip；砍前置优先对准这些 wait 点或 **record-behind** 与前置重叠，而不是再改 bind。
- **`LARP_WAIT_SPIN_US=50` 配对**（同日 `-RecordingThreads 8`）：off **26.3 ms / ms/1k 4.16**，on **27.6 ms / ms/1k 4.37**（`wait-spin-pair-cmp-*`）→ **NOISE / 略差**（Δms=+1.3，未达 −2 ms）。本机 **SMT 关 8c/8t**；短轮询易抢录制核。上游 #1606 的紧 wait 返回点即本窗 `+0x221c3c2`。
- **`LARP_OPT_RECORD_PRIORITY`（WIN，现已默认开）**：同日配对 `record-prio-pair-cmp-*`（SHA `41478204…`，`-RecordingThreads 8`）。off **25.7 ms / 38.5 fps / ms/1k 3.86 / draws 6665** → on **22.3 ms / 44.6 fps / ms/1k 3.21 / draws 6926** → **Δms≈−3.4，ms/1k 同步变好**。日志确认 8 条录制线程升到 `HIGHEST`。与上游 #3674 / 未合入 PR #3751（−2.3–3.6 ms）同量级；本机 SMT 关 8c/8t 争核更剧。画面路径不变。**默认开启**（`0`/`off` 可关）；F10 → **性能** 页可改（`[performance] record_priority`，重启生效）。复测轻景中位约 **18 ms**、峰值破 56。
- **在 RecordPriority 基线上否决/噪声**：
  - `-DisableDriverBackgroundWork`：`bgwork-pair-cmp-*` → **NOISE**（Δms=+0.9；Dev Mode 已开、日志确认 disabled）。
  - `-DescriptorStripes 2`：`stripes-pair-cmp-*` → **NO_WIN**（Δms≈−0.2）。
  - `LARP_OPT_FEED_SPIN`（FEED 锁 50µs 自旋）：`feedspin-pair-cmp-*` → **NO_WIN**（Δms=+0.7）。
  - 晚帧跳过 `Sleep(0)`（`frame.rs`，#3350）：`zerosleep-pair-cmp-*` → 旧门 NOISE；**新门（≤−0.5）WIN**（Δ≈−0.9，ms/1k 同向）；代码已在主线。
- **剩余账**：RecordPriority 后中位 ~22 ms → 稳 60 还差 ~5 ms。CEILING_SKIP_BIND 地板 ~17.5 ms ⇒ 主可砍块是 **绑定税**（prepare/bind/table_*），前置 wait 次之；调度微刀已挤干。
- **BIOS SMT（可选建议，非本仓库改动）**：本机日志显示 SMT **关**（8c=8t）。在固件里打开 SMT/超线程可把逻辑线程翻倍，可能缓解录制与标题 job 争核；**仅作可尝试建议**——是否开启、如何开由本机 BIOS/主板文档决定，**不纳入启动脚本或默认配置**，也**不做无 SMT 对照的硬验收**。软件主线继续啃绑定税。
- **绑定税主线（本轮）**：
  - `LARP_OPT_COPY_MEMO`（`-CopyMemo`）`copymemo-pair-cmp-*`：22.3→21.3 ms / ms/1k 3.15→3.04 → 旧门 NOISE；**新门 WIN** → **默认开**（`=0`/`off` 可关）。
  - `LARP_OPT_TABLE_SNAPSHOT_REUSE`（`-TableSnapshotReuse`）`tablesnap2-pair-cmp-*`（SHA `30B83860…`，`-RecordingThreads 8 -RecordPriority`）：prio **18.6 ms / ms/1k 2.51 / draws 7395** → +snap **19.3 ms / ms/1k 2.68 / draws 7100** → **NO_WIN_OR_NOISE**（Δms=+0.7；勿跨局硬比晚间 ~22 ms）。机制：`tablesnap-cardtimes-*` 角色窗 **~127k snapshot reads/帧、reused ~1.6k（命中率 ≈1.3%）**——双读去重几乎碰不到；新建 list 在 TableRead 前 return，standing 无 owed 不读，仅 owed carry 才二次读。**保留开关与代码**，不作推荐常开。
  - `CBV_REUSE` 扩至 **`Constants::At`**（与 Closed 同槽）+ CopyMemo 叠在 RecordPriority：`bindstack-pair-cmp-*` → **NO_WIN**（Δ≈−0.7）。槽复用/查找 memo **不够砍掉 ~9 ms 绑定税**。
  - `LARP_OPT_EXACT_PRIOR_CARRY`（`-ExactPriorCarry`）`exactcarry-pair-cmp-*`（SHA `F64B6989…`）：prio **18.3 ms / ms/1k 2.56** → +carry **18.5 ms / ms/1k 2.47** → **NO_WIN_OR_NOISE**（Δms=+0.2；ms/1k 略好但未达 −2 ms）。机制 `exactcarry-cardtimes-*`：plain ~67k/帧（transient 免 stripe 生效），**own-view=0 / refused≈3**——`from_before` 已匹配指纹的几乎都是原有 staged/null/place carry，扩 View 无量；stripe 争用本就不重 → 免 stripe 不够 ≥2 ms。**保留开关**，不作推荐常开。
  - `LARP_OPT_STABLE_DESC`（`-StableDesc`）`stabledesc-pair-cmp-*`（SHA `014752AB…`）：prio **18.1 ms / ms/1k 2.57 / best≈55.6** → +stable **18.8 ms / ms/1k 2.66** → **NO_WIN_OR_NOISE**（Δms=+0.7）。机制 `stabledesc-cardtimes-*`：probe≈57k、eligible≈7.5k、**hit≈9.1k/帧（≈16%）**——未过 15k 门槛；HashMap 查找开销可能抵消免 `list_entry` 收益。整表全同快路已否（CarriesInPlace≈7% prior）。**保留开关**，不作推荐常开。
  - `LARP_OPT_PREPARE_IO`（`-PrepareIo`）`prepareio-pair-cmp-*`（SHA `76A00E15…`）：prio **18.5 ms / ms/1k 2.62 / best≈55.6** → +io **18.6 ms / ms/1k 2.65 / best≈55.6** → **NO_WIN_OR_NOISE**（Δms=+0.1）。机制：角色窗 **~6.4k skips/帧 vs ~170 full**（命中率很高），但省掉的 `used_by`/`note_open_use` 不够动墙钟——`used_again` 仍每 draw 跑。**保留开关**，不作推荐常开。
  - **再下一刀**：标题 wait 与 record 重叠（软件侧难在 Wait 内帮忙录制）；BIOS **SMT**（建议）；勿再堆 prepare/bind 微快路。距稳 60 ≈1–2 ms，本机轻景峰值已贴 56。
  - **`LARP_OPT_SENDPREP`（WIN，已默认开）**：`sendprep-pair-*-20261210-195351`（PresentQueue graphics + CopyMemo on）：off **26.0 ms / 38 fps / ms1k 2.571** → on **23.8 / 42 / 2.262**（Δms≈−2.2）。旧配对 `*-041045` 亦为 Δ≈−0.5 边缘。`=0`/`off` 可关。
  - **账务翻转（RecordPriority 后）**：1K 角色窗帧周期已贴近 **GPU 独占 / CEILING 地板（~17–19 ms）**，不是 not_sent。下一刀回到 **GPU 硬底**（lighting/water/未命名 draws/BVH）或标题前置 wait；#2733 三级优先级主打编译期抖动，暖缓存中位噪声大，且与录制 HIGHEST 争核，暂次优。
  - **`scaling_mode` 重测（RecordPriority 后，同日配对）** `scaling-pair-*-20261210-041714`：`1/1` **17.9 ms / 56 fps / draws~5466 / ms/1k 3.14 / GPU3D≈95%** → `2/3` **18.1 / 55 / ~5757 / 3.02 / GPU3D≈95%** → **仍 NO_WIN**（Δms≈+0.2）。高 GPU 占用≠分辨率绑定；缩内部 3D 推不动墙钟 → 固定成本（CS/RT/layer）+ 标题前置/非绑定地板仍主导。旧 §10「CPU 循环」在轻景 RecordPriority 后需改读：**喂单空隙已消，但缩分辨率仍无效**。
  - **`LARP_OPT_THREAD_PRIORITY`（`-ThreadPriority`，默认关，移植上游 #2733）**：relay/land/late-wait/value-wait/pacer → HIGHEST；textures/wide → ABOVE_NORMAL。有效配对 `threadprio-pair-*-20261210-042328`（SHA `1013B9CB…`，`on=false`/`on=true`）：heavy **off 19.5 ms / draws~7165 / ms/1k 2.81** → **on 18.8 / ~5855 / 3.11**（Δms≈−0.7 但 ms/1k **变差**、draws 不对齐）→ **NO_WIN_OR_NOISE**。**保留 opt-in，不默认开**。

### 10.7 帧率不稳 / 抽帧 / 掉帧（2026-12-10）

- **最新源码部署初看（2026-12-10 17:43，diagnostic only）**：release SHA `0435C6A4…` 已部署并通过 `series-x.cmd` 启动，设置为 1920x1080 output、stage 3840x2160、超分/插帧 off、scaling 1/1、unlimited。阳台角色窗标题约 **19.5–19.8 ms、51 fps、~10.2k draws**；当前进程继承/设置了 `LARP_CARD_TIMES`，故不作 ordinary FPS 结论。同期 release.log.err 有多条 `queues: a wait for a memory value was not met at a present`，对象为 copy queue wait reference 24–39；需在无计时器 ordinary 窗复核，不能先归因为性能根因。证据 `performance-evidence/latest-cardtimes-1k-20261210-174802`。

角色窗 **无** `waited for its pipeline`（站立采样），宏观编译卡顿不是本机阳台主因。Present 间隔才是真值：

| 配置 | Present med_of_med | med Δp95（帧间） | med p99 | 备注 |
|---|---:|---:|---:|---|
| `unlimited` + `reflex=off` | ~16.8–20 ms | **~6–10 ms** | ~31 | 最短可到 3 ms，随后甩到 30–60 → 抽帧感 |
| `60` + `reflex=on` | 常贴 16.7 | 仍高；最长曾 **175 ms** | ~30 | Reflex 在 GPU 贴墙时 **加重尾巴** → **勿开** |
| `60` + `reflex=off` | ~18.7（场景更重） | **~5.5**（标题窗 dms_p90 3.5→1.7） | ~32 | **稳定性 WIN**：帧间差约减半；中位帧时不升 |

**裁决（已修订）**：`frame_rate=60` 仅作抽帧备选，**不是主目标**。用户要求 unlimited 下尽量高。根因：标题帧钟钉在 **16.667 ms**（`frame::SIXTIETH`），F10 unlimited 以前只改标题 cap、**不驱动 larp 帧钟** → 轻场景也顶死 ~60（#2447）。已移植上游 **#3480**：F10 `unlimited` / `LARP_FRAME_RATE=uncap` 使帧钟 interval=0（仅受帧工作限制）。重场景掉帧仍是 GPU/CPU 成本（draws 上升），与假 60 顶无关。剩余 p99 尖峰 → `LARP_SPIKE_MS`（#1724，尚未落地）或 FrameWaits。
- **证据**：`pacing-pair-*-20261210-043011`、`cap60-pair-*-20261210-043443`（旧钟：unlimited 标题 fps_max=60、Present med≈17.4）。**uncap WIN** `uncap-pair-uncap-20261210-045550`：日志 `interval=0ns asked=Uncut`；标题 **fps_max=92 / ms_p50=19.7 / draws_p50=7520**；轻画 draws≈2.4–2.7k → **72–92 fps**；重画 draws≥5k → **43–53 fps**；GPU 3D≈98.6%。破旧 60 顶已证实；重场景掉帧随 draws/GPU，不是再限帧。
- **`lighting_quality`/`volumetrics_quality`（NO_WIN）**：`lightingq-pair-*-20261210-050009` default **22.5 ms / 44 fps / draws~10431 / ms/1k 2.191** → medium **21.9 / 46 / ~10322 / 2.339**（Δms≈−0.6，ms/1k 变差）；同日 `lightingq-pair-low-20261210-050512` → **21.0 / 48 / ~9491 / 2.215**（Δms≈−1.5，未达 −2；draws 略低、ms/1k 横盘）。标题画质档推不动 1K 重窗。
- **单 shader 否决（2026-12-10）**：`1k-cardtimes-prio-on-*` 角色窗 exclusive ≈ **draws 8.5 + disp 10 + layer 0.7 ≈ 19 ms**；最重单个 compute（含 `6f225b64`）仅 **~0.19–0.32 ms/帧**，top15 乐观加总 ≈ **3.2 ms**。CardScopes「lighting: dispatches ~3.9」是相位聚合，不是 `6f225b64` 单项 → **hand replace 单点达不到 ≥2 ms 墙钟**。
- **`LARP_LEAVE_OUT` 顶 12（破画）**：`leaveout-pair-*-20261210-051901` base **21.0 ms / 48 fps / draws~9740 / GPU≈97%** → leave12 **18.4 / 54 / ~7491 / ≈78%**（Δms≈−2.6 但 **满屏脏污/鬼影**）。证明砍顶 compute 簇最多吃约 2–3 ms 且不可验收。**勿在可视 QA 再跑**。
- **胜负门（修订）**：配对 Δms **≤ −0.5** 且 ms/1k 同向（或兜底刀 fps 同向）即 **WIN**（由 −2 → −1 → **−0.5**）。
- **阴影档 default↔low（兜底候选，非主线）** `shadowq-pair-*-20261210-182038`：default **20.8 ms / 48 fps / draws~9607 / ms/1k 2.162** → low **19.3 / 52 / ~8909 / 2.166** → Δms≈−1.5、ms/1k 横盘。按新门 Δms 过线，但 ms/1k 未改善且属降画质 → **不作主线默认**。
- **DLSS performance（兜底 WIN，非主线）** `dlss-pair-*-20261210-182413`：off **21.3 ms / 47 fps / ms/1k 2.187** → DLSS Performance **19.2 / 52 / 1.853** → Δms≈−2.1。**主线仍是默认画质 + 超分关 + 1K 输出原生稳 60**；降画质/开 DLSS 仅作达不到时的兜底。Streamline SR `missing viewport`→NGX 回退另跟。
- **`LARP_PRESENT_QUEUE` graphics 默认（WIN，已落地）** `presentq-pair-*-20261210-184650`：旧 NVIDIA 自有 present 队列 **23.1 ms / 43 fps / draws~9389 / ms/1k 2.445** → graphics（`=0`/unset）**21.8 / 46 / ~9739 / 2.209**（Δms≈−1.3，ms/1k 更好）。按新门 **WIN**；代码改为 **unset 默认 graphics**（`LARP_PRESENT_QUEUE=1` 才开自有队列；经典非 Streamline FG 需要时再开）。
- **`LARP_OPT_COPY_MEMO`（WIN，已默认开）**：历史 `copymemo-pair-cmp-*` Δ≈−1、ms/1k 同向 → 新门 WIN；`perf_flags` unset 默认开；F10 `copy_memo` **`default_on=true`**（旧 ini `=off` 会经 `apply_startup_env` 写成 `LARP_OPT_COPY_MEMO=0`——已改 `on`）。
- **叠刀地板** `ordinary-baseline-20261210-1943*`：PresentQueue=graphics + CopyMemo=on → heavy **20.1 ms / 50 fps / draws~9423 / ms1k 2.130**（同脚本 CopyMemo 误关时 22.6/44/2.400）。距稳 60 约 **~3.4 ms**。
- **`LARP_OPT_SENDPREP`（WIN，已默认开）** `sendprep-pair-*-20261210-195351`：off **26.0 / 38 / ms1k 2.571** → on **23.8 / 42 / 2.262**（Δms≈−2.2）。部署 SHA `44CAF3E7…`；日志 `sendprep … on=true`。
- **叠刀地板（SendPrep 后）** `ordinary-baseline-20261210-201306`：PresentQ+CopyMemo+SendPrep → heavy **23.8 ms / 42 fps / draws~9661 / ms1k 2.452**（重景 draws 对齐 sendprep-on 腿；勿与 1943* 轻/中景 20.1 跨局硬比）。距稳 60 约 **~7 ms**（该重窗）。
- **主线下一刀（picture-safe，默认画质不动）**：可证 host 刀已尽；重窗 exclusive 仍 ≈ **16–19 ms**。画质档（`tree_quality` / `grass_lod` / shadow / lighting / DLSS）**仅兜底**，不作主线下一刀。
  - **Mesh tight counts（保留，已默认开）** `mesh-tight-counts-pair-*-214313`：off **19.9→19.5 ms**（Δ−0.4，ms1k 2.042→1.960）。未过 −0.5 门但同向可留。`LARP_OPT_MESH_TIGHT_COUNTS` 默认开（`0`/`off` 关）。df4b/adc5 在 body-gate firstlane（`000390`）提前 counts；其余 mesh 仍 `GS_ALLOC` m0。再抠 ≥0.5 需 amp/`DispatchMesh(0)`。
  - **SendPrep PARTS（下一测优先）**：默认 2 路已 WIN；`LARP_OPT_SENDPREP_PARTS=3` picture-safe（`Sample-1k-SendPrepParts-Pair.ps1`）。
  - **SendPrep held 路径**：`LARP_OPT_SENDPREP_HELD` 默认开；配对 `Sample-1k-SendPrepHeld-Pair.ps1` 尚未裁决。
  - pixel `d9fc`：358 IR / live-quad；不走 march_k HLSL。
  - disp top15 ~2.0 ms，单 CS ≤0.28 ms。
  - 兜底（已量、不改默认）：`grass_lod` 0.25 Δ−0.6；DLSS Perf Δ−2.1；shadow low Δ−1.5（ms1k 横盘）。`tree_quality` 脚本保留但不排主线。
  - host：`SendPrep` 叠刀复测 **WIN** → **已默认开**。
  - **`CS_Gather_Classified_16/17` march_k（当前翻译 NO）**：与 `_4` 同 wrap `255b235d`，但现行 translator DXIL 已把 dword Load 提到 march 外 → hoist `march_k=0`；空手替已删。
  - **`CS_GenerateShadowMasks_Checkerboard_NoHair`（`5cf00dc39042edaf`）**：console **wave32**（勿 WaveWide）。hoist ~20 dword → replace 已应用（日志 `shader replaced`），ordinary 配对 `shadowmasks-marchk-pair-*-20261210-191613`：**NO_WIN**（20.5→20.6 ms，ms/1k 2.138→2.192）。源归档在该证据目录，**未合入** `shaders/replace/`。
  - **Classified_16/17 march_k**：现行翻译已把 Load 提到循环外 → hoist=0；空手替不落地。
  - 同窗其它：`ShadeVerify`/`Primary_Shade` ~6 hoist；`GatherRaymarched16`/`FinalGather` uniform≈0。
  - 否决作主刀：画质档作默认、单点 `6f225b64`、破画 LeaveOut、5cf00 WaveWide、5cf00 march_k、单点 `d9fc` pixel ALU。

## 9. 读法备忘

- 多指标：ms + fps + draws + **ms/1k** + **CPU（逻辑核占用 / 等效核数）**；draws 作上下文，不作硬门。
- **禁止跨局硬比冻结基线毫秒**（如单次 26.45）：场景实时变化，无法钉死同一机位/天气/AI。刀口裁决用：**①同日同存档关→开（或关-开-开-关）配对**；②优先比 **ms/1k** 与机制计数（CpuTimes/`tablefill`）；③绝对 ms 仅作同配对内参考，方向不一致记 **NOISE** 而非 REGRESS。`output1080p60` 的 26.45 只作历史锚点与「是否已达 60」的量级参照。
- 含手动改分辨率或 `RenderLayout` 在采样窗内翻转的片段，不得并入基线。
- CardStages / CardScopes 计时扰动重叠，不作 FPS 基线。
- 「窗口/output 分辨率」≠「stage 平面」≠「标题 scaling_mode / 超分输入」。
- 「显示模式」≠ stage；无边框↔窗口卡死按 Present/configure 风暴排查，不要归因成 stage 4K。
- 当前目标窗是 **1K 输出 + 全默认 → 稳定 60**；未达标前勿把「降输出有小幅 ms 改善」写成通过。
