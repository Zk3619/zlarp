# DelusionFix 与 zlarp 整合评估

- 查阅日期：2026-12-08（北京时间，约 17:32 起）。
- 本文只记录评估。本轮不改 zlarp 代码、配置、脚本、`Cargo.toml` 或着色器。
- DelusionFix tip：[`342f53d82434ba49cef5d1f5ce9ba8ab05092204`](https://github.com/DelusionalWizard/DelusionFix/commit/342f53d82434ba49cef5d1f5ce9ba8ab05092204)（2026-12-08 15:55:55 +1000，`main`）。
- zlarp 对照树：`11fdd8e2fcd8696d672ecc5ae86667055d5df85c`（2026-12-08 17:25:13 +0800，`main`）。对照的是该提交的工作区源码。

## 1. 摘要

DelusionFix 是面向 **larp**（可执行文件仍为 `larp.exe`）的社区修复发行：低显存策略、独立启动诊断工具 `LarpGpuFixer.exe`，以及叠在社区增强版源码上的渲染、着色器、音频与天气补丁。根目录 README 把它写成 GPL-3.0-or-later 的社区补丁包；`larp-src/README.md` 仍自称为 [VIctory](https://github.com/Marvisak/VIctory) 的社区增强叉，并指向 [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp) 作为 v1.1.0 基线。Git 远程只有 `origin` → `https://github.com/DelusionalWizard/DelusionFix.git`。历史从 2026-12-06 的初始提交 `d0d091e2b355987c5592880f8317e811735abb4b` 导入整棵源码，之后 69 个提交都在这条线上。名为 “Merge upstream larp-main” 的 `aef5baa` 只有一个父提交，Git 上没有与 Marvisak/VIctory、CNF-Larp 或 larpcity/larp 共用的祖先提交。

与 zlarp 的关系：**同源谱系上的独立快照**。两边都从 VIctory / 社区 Larp 长出来，许可都是 GPL-3.0-or-later，可执行文件都叫 `larp.exe`。DelusionFix 的 Git 历史不接在 zlarp 上，也接不上本次能解析到的上游提交，整包合并没有共同祖先可用。

**整合建议：按功能挑选。** 值得单独看的是天气推进、AMD 64-lane 上的 16 位 wave 求和、显存监视（含 v1.7.2 的 8 GB 修剪点）、若干默认关闭的着色器/光追/色调开关，以及命令列表上的自拷贝、空深度清除和查询范围检查。Skodar 第二套 Streamline 呈现、F10 光线重建、12 GiB 别名池阈值和 8 GB 低显存整包，与 zlarp 已有补帧、RR 门槛和显存政策冲突，不整段接入。本文不改代码。

## 2. 来源与方法

查阅时间：2026-12-08。DelusionFix 浅克隆在 `%TEMP%\DelusionFix`（本机 `C:\Users\JUHAI-ZK\AppData\Local\Temp\DelusionFix`），随后 `git fetch --deepen=400`，历史不再处于 shallow：`git rev-list --count HEAD` 为 69，根提交为 `d0d091e`。克隆没有放进 zlarp 工作区，没有对 zlarp 的 remote 做 `git fetch`，没有改 zlarp 的 git 状态。

对照双方：

| 树 | SHA | 日期 | 说明 |
|---|---|---|---|
| DelusionFix `main` | `342f53d82434ba49cef5d1f5ce9ba8ab05092204` | 2026-12-08 15:55:55 +1000 | 默认分支 tip。提交说明：Document DelusionFix v1.7.2 |
| zlarp `main` | `11fdd8e2fcd8696d672ecc5ae86667055d5df85c` | 2026-12-08 17:25:13 +0800 | 提交说明：Fix packaging CI without the private runtime submodule |

zlarp 文档记载的历史基线仍是社区 Larp `459db1396fe1703265add4bccf81753bbd016c0c` 与 CNF-Larp `345fcde44a671b57ef3ff3a296e7d5cc6acb6d90`（`README.md` 第 13–16 行，`docs/zlarp-integration.md` 第 23–24 行）。本次在 zlarp 的 refs 里解析不到 `community/main` 与 `official/main`。功能对照以 HEAD 源码为准，以上面两份文档里的 SHA 作为来源叙述。

GitHub API 的仓库对象（查阅时 `id` 1485429629）给出 `"fork": false`，响应里没有 `parent`。上游判断同时来自克隆后的 `git remote -v`、`git log`、根 README 与 `larp-src/README.md`。

本轮没有构建 DelusionFix 或 zlarp，没有运行 `larp.exe`，没有进游戏。下面每一条“代码里能证实”都停在源码与提交说明，不包含帧率、崩溃率或画面结论。

## 3. DelusionFix 自身做了什么

### 3.1 仓库结构与许可证

tip 顶层是 `larp-src/`（完整 larp 工作区）、`larp-gpu-fixer/`（独立 crate）、`template/`（发行包装脚本）、根 `README.md`、`LICENSE`、`build.ps1` / `build.cmd`。

许可证文本是 GNU GPL 第 3 版全文（根 `LICENSE`）。根 README 第 367 行与 `larp-src/Cargo.toml` 第 9 行都写 **GPL-3.0-or-later**。`larp-gpu-fixer/Cargo.toml` 没有单独的 `license` 字段，它随该仓库的 GPL-3.0-or-later 声明一起发布。

### 3.2 仓库声称的上游，以及 Git 能证实的历史

根 README「Credits & License」（第 356–367 行）点名：

- gamingwithhomie/larp，称为 v1.1.0 基线，GPL-3.0-or-later
- VIctory（Marvisak），GPL-3.0-or-later
- XCL（ivall），GPL-2.0-only，作为行为参考
- Darner，GPL-3.0
- v1.6.0 / v1.7.x 还指向 CNF、larp-dilih、sov87/larp-weather-fix、Thanos-Larp、larpcity/larp 的若干 PR

`larp-src/README.md` 第 1–3 行写明它是 VIctory 的修改版。第 30–37 行把「原版 `1c2a608`」和社区增强叉并列，并链接到 gamingwithhomie/larp 的 `stock-original`。`larp-src/docs/faq.md` 第 69 行把 `1c2a608` 记为 CNF 发布的 `src.zip`。`larp-src/docs/cnf-integration.md` 第 1–7 行写 v1.6.0 使用 `CNF-larp-source-2026-12-07.zip`，叠在 DelusionFix v1.5.2、DelusionUMFIX 地址表和 Skodar 补帧之上。

Git 能证实的范围更窄：唯一 remote 是 DelusionFix 自己；69 个提交从 `d0d091e`（2026-12-06 15:38:32 +1000，“Initial commit”）到 tip；`aef5baa` 的父提交只有 `4d8883a`。因此 **不存在一个可 `git merge-base` 的上游 SHA**。v1.1–v1.5 的 README 长清单是发行说明，本轮没有一份上游树可以对着做逐文件 diff。第 4 节以 tip 源码为准。

### 3.3 tip 上能读到的实质行为

下列每一项都在 `342f53d` 的源码里。提交 SHA 是引入或最后改写该行为的提交。

**显存监视（默认开，v1.7.2 改了修剪点）。** `larp-src/crates/larp-gpu/src/memwatch.rs` 第 1–38、67–77 行：独立线程每 60 秒看 DXGI 预算、进程私有字节和层内计数；`LARP_MEM_WATCH=0` 关闭。修剪把 `cardmem` 预算压到当前占用（第 19–24 行）。v1.7.2 提交 `e7fcdcc` 把默认修剪点改成预算的 100%（`TRIM_PCT`，第 77 行）；注释写明 8 GB 卡平时就在 90–98%，按 90% 修剪会一直压纹理。`LARP_MEM_TRIM_PCT=90` 恢复旧点。README「New in v1.7.2」与这段注释一致。

**AMD 64-lane 主机波上的 16 位浮点求和。** 提交 `753a8aa` 只改 `larp-src/crates/larp-shader/src/emit/lower.rs`。`half_sum`（第 3492–3529 行）在 64-lane 主机波上、并非每条 lane 都执行时，调用 `half_sum_active`（第 3565 行起），用 `waveActiveBallot` 只加正在跑的 lane，缺席 lane 当加法单位元。32-lane 分成两半的路径仍然拒绝不满波。README 把触发着色器写成 `CS_TransposeVecMatMulAlignedOperation`，并指向 Bad3r/larp、larp-linux `58d61c9`、larp-dilih 1.2.4。哈希 `0xb22a16a178976e1b` 出现在 `larp-src/crates/larp-shader/src/emit/by_hash/stripped_gone.rs` 第 77 行的注释里。本轮没有证明该哈希就是唯一会走到 `half_sum_active` 的程序。

**天气不再卡在任务之后（零售构建默认开）。** `larp-src/apps/larp/src/weather.rs` 第 1–9、37–47 行：在标题运行前安装 `larp_game::hooks::Weather`，挂钩清除持久天气、重置覆盖、季节查找、动态交接和时钟存读。等价表在运行时从已加载的 `DayPattern` 表建立，源码里没有嵌入天气名称表。`LARP_WEATHER_FIX=0` 关闭（同文件后部约第 1085–1099 行）。提交 `b7932ac`。README 把七处修复归于 sov87 的 larp-weather-fix。本轮读了模块边界和开关，没有逐个核对七个 detour 与上游补丁字节是否一致。

**Skodar：另一条 Streamline 补帧，RTX 40/50 上 Automatic 会自动选它。** `larp-src/crates/larp-gpu/src/skodar.rs` 第 1–30、171–201 行：Streamline 的交换链负责显示和节奏；层内 `slfg` 在选中 Skodar 时保持不加载（注释写明只能加载一个 Streamline）。菜单值在 `larp-src/crates/larp-game/src/settings.rs` 第 387–395 行：`frame_generator` 含 `skodar = 5`。`choose_automatically` 在 Automatic、有待生成帧、未设置 `LARP_FG_BACKEND`、非 Wine、存在 `sl.interposer.dll`、且某适配器 PCI ID 落在 `0x10de` / `0x2680..=0x2fff` 时调用 `ask_generator(Some(5))`。`LARP_SKODAR_AUTO=0` 跳过自动选择。提交 `3aa6aad`。

**DLSS 裁剪网格多出来的行（默认关）。** `dlss.rs` 第 309–324 行：`LARP_DLSS_CROP_PADDING=1` 时，把网格取整超出输出宽高比的最多 16 行从 DLSS 输入尺寸里拿掉。提交 `b2455cc`。

**两条默认关闭的着色器翻译开关。** `lower.rs` 第 1026 行起：`LARP_W32_DST_READS=1`（提交 `9736a4e`，注释指向 larpcity/larp #2096）让 wave32 上读自己目标的累加/交换/点积按 lane 出结果。同文件第 1038 行起：`LARP_ISA_EXACT=1`（提交 `524d3a5`，注释指向 #2095）用位运算做符号翻转，并走精确舍入。`larp-shader/src/lib.rs` 第 96、105 行把这两个变量列入会改变翻译的环境变量。

**光追 BLAS 前的边界检查（默认关）。** `rt.rs` 第 3803 行起：`LARP_RT_SANITIZE=1`。提交 `eca7e04`，注释指向 larpcity/larp #2004。

**实例贴图查找在缺键时返回（默认关）。** `apps/larp/src/tintfix.rs` 第 1 行与第 79–100 行：`LARP_TINT_FIX=1` 才安装。提交 `e4a2aef`。zlarp 没有同名 `LARP_VIEW_FINISH_GUARD` 开关，但 `heap_events::without_unheld` 已默认过滤缺失映射的对象；上游说明这类过滤与底层 lookup 兜底可以并存。

**陈旧缓冲槽释放（默认关）。** `descriptor/keptsweep.rs` 第 1–31 行：`LARP_KEPT_SWEEP=1`。提交 `7a6a4b4`。环境变量表写明在一块 RX 6650 XT 上大约掉 3.5 fps，所以默认关。

**8 GB 开关（默认关）与低显存阈值（默认按预算）。** `pager.rs` 约第 192 行：`LARP_STREAM_AUTO=1` 在未指定串流预算时按显存三分之一要预算，下限 1536 MB。`cardmem.rs` 第 281–320、344–352 行：预算低于 10 GiB（或 `LARP_LOW_VRAM=1`）时，`may_place` 上限从预算的 80% 降到 50%；别名池共享线 `SHARE_UNDER` 是 **12 GiB**。提交 `65c7a8a`、`edb89fe`（v1.3.3 把共享线抬到 12 GiB）。

**WDDM 驻留优先级（默认开）。** `residency.rs` 第 1–29 行：四档 `SetResidencyPriority`，`LARP_RESIDENCY_PRIORITY=0` 关闭。提交 `50d4185`。文件头与 zlarp 的同名文件前 29 行一致。

**回读序号锁。** 提交 `e67d988` 改 `copyback/readbacks.rs`。tip 上 `compare_seqlocked` 在约第 160–181 行：偶数 `seq` 下采样并与已发布哈希比较，序号在采样期间变化则放弃判断。

**命令列表守卫。** 提交 `1dfce89` 改 `list.rs`。tip 上：`copy_resource` 第 1223–1224 行在宿主资源指针相同时直接返回；`clear_dsv` 第 1783–1785 行在深度/模板标志都为 0 时返回；`resolve_range_fits` 第 2636–2639 行用 checked 乘加拒绝越界的 `ResolveQueryData`。

**顶层 `WM_CLOSE` 结束标题。** `lifecycle.rs` 第 293–302、340–345 行。提交 `3cd77ee`。注释指向 larpcity/larp #2035。退出路径第 443 行调用 `gameinput::stop_all_rumble`（提交 `8b3bd68`）。

**地址目录的三档放置。** `memory.rs` 第 214–233、262–267 行：`LARP_STAGED_MEMORY_DIRECTORY` 默认 `auto`，有 CPU 映射显存时用它，否则系统内存；`1` 强制 staged VRAM 表（`memory/staged.rs` 第 85 行打出 “DelusionUMFIX”）。提交 `5c59a87`、`ca0828f`。

**Streamline 同时拿到 DLSS 目录。** `slfg.rs` 约第 235–250 行把 `LARP_DLSS_PATH` 放进 `paths_to_plugins`。提交 `31004db`。Skodar 路径在 `skodar.rs` 第 217–220 行做同样的第二目录。

**F10 可选光线重建。** `settings.rs` 超分选项含 `dlss-rr = 4`（约第 288–290 行）。`dlss.rs` 第 65–71、374–375、848–879 行：非常量默认；查询 Ray Reconstruction 可用性；可用时 `Ngx` 记下 `rr: true` 和 `LARP_DLSS_RR_PRESET`（`default` / `d` / `e` / `f`）。特征号常量是 **13**（第 375 行）。`make_feature` 在 `rr` 时用该特征号创建，并设置 `DLSS.Denoise.Mode`、`DLSS.Roughness.Mode`、`DLSS.Use.HW.Depth`（约第 1405–1445 行）。评估前 `rr_guides` 经 `gbuffer.rs` / `rrdecode.rs` 解码；有引导时写入 `DLSS.Input.DiffuseAlbedo`、`DLSS.Input.SpecularAlbedo`、`GBuffer.Normals`（约第 1737–1771 行），没有引导则不评估。槽位布局写在 `gbuffer.rs` 文件头，来源注明 DropItLikeItsHot。本轮没有在 zlarp 的管线里复核这组绑定。

**发行构建 `codegen-units = 1`。** `larp-src/Cargo.toml` 第 66–73 行。提交 `85944f4`。这是编译单元设置，不改变运行时接口。

**独立 GPU 启动修复器。** `larp-gpu-fixer/src/main.rs` 第 243–248、298–306、362 行：向 `HKCU\Software\Microsoft\DirectX\UserGpuPreferences` 写 `GpuPreference=2;`，探测 D3D12 Enhanced Barriers，并调用 `larp.exe nv-profile`（先 `--mb 2048`，再试 `nvprofile`）。`Cargo.toml` 描述它诊断 GPU 选择、缺运行库和 NVIDIA shader heap。

**README 里写了、本轮没有逐行复核的历史叙述。** v1.2–v1.5 的自定义帧率、XMA overlap、描述符、管线预热、`Warm::All`、DualSense、AVX2 BCPack、`precompile` 等，写在根 README 第 246–327 行和 `cnf-integration.md`。它们可能已经在 tip 树里，也可能只留在发行说明里。没有上游基线 SHA，就不能把每一条都标成“相对社区 main 的独有 diff”。

## 4. 与 zlarp 的差异

关系用五种：zlarp 已有等价或更完整、部分重叠、DelusionFix 独有、冲突、无法判定。

| 功能 | DelusionFix 做法（来源） | zlarp 现状（来源） | 关系 |
|---|---|---|---|
| 谱系与许可 | 初始提交导入社区增强树；README 指向 gamingwithhomie/larp v1.1.0 与 VIctory；`Cargo.toml` `license = "GPL-3.0-or-later"` | `README.md` 第 5、13–16 行：整合 CNF-Larp 与社区 Larp，基于 VIctory；`Cargo.toml` 第 9 行同样是 GPL-3.0-or-later | 同源独立快照。许可兼容 |
| 显存监视与“内存偏低”提示 | `memwatch.rs` 默认开；v1.7.2 修剪点 100%（`e7fcdcc`，`TRIM_PCT` 第 77 行） | 全库 `*.rs` 无 `LARP_MEM_WATCH` / `memwatch` | DelusionFix 独有 |
| 16 位 wave 求和，不满 wave 的 64-lane | `half_sum` 转 `half_sum_active`（`lower.rs` 3523–3528、3565 行；`753a8aa`） | `lower.rs` 3602–3638 行：注释写明不满 wave 直接 `Err`，没有 `half_sum_active` | DelusionFix 独有 |
| 动态天气挂钩 | `weather.rs` 默认开，`LARP_WEATHER_FIX=0` 关（`b7932ac`） | `*.rs` 无 `LARP_WEATHER_FIX`；仅有风化高度图相位（`rainrange.rs` 第 5–7 行），那是另一条渲染路径 | DelusionFix 独有 |
| Skodar 补帧与自动选择 | 菜单 `skodar=5`；Automatic + RTX 40/50 自动 `ask_generator(5)`（`skodar.rs` 171–189 行） | 全库无 `Skodar`。`slfg.rs` 第 1–21 行已是 Streamline 交换链呈现；`dlssfg.rs` 第 190–199、378 行有动态 MFG（`eDynamic`） | 冲突。zlarp 的 Streamline 路径更完整，Skodar 是第二套加载 |
| Streamline 搜索 DLSS 模型目录 | `slfg.rs` 把 `LARP_DLSS_PATH` 放进插件路径（`31004db`） | `slfg.rs` 第 573–580 行已把 DLSS 目录接在 Streamline 目录后面，并写明漏掉会导致 NGX `0xBAD00004` | zlarp 已有等价或更完整 |
| DLSS 预设 | README 称已文档化 `LARP_DLSS_PRESET`（`b2455cc` 同时加了裁剪开关） | `dlss.rs` 第 1050–1059 行解析 `LARP_DLSS_PRESET`；F10 `dlss_preset` 在 `apps/larp/src/run.rs` 第 866 行 | zlarp 已有等价或更完整（预设本身） |
| DLSS 输入裁掉网格填充行 | `LARP_DLSS_CROP_PADDING`，默认关（`dlss.rs` 312–324 行） | `dlss.rs` 无 crop / padding 匹配 | DelusionFix 独有 |
| 着色器 `LARP_W32_DST_READS` / `LARP_ISA_EXACT` | 默认关（`lower.rs` 1026、1038 行） | `lower.rs` 无这两个变量 | DelusionFix 独有 |
| `LARP_RT_SANITIZE` | 默认关（`rt.rs` 3803 行） | `*.rs` 无该变量 | DelusionFix 独有 |
| `LARP_TINT_FIX` | 默认关的标题挂钩（`tintfix.rs` 1、79 行） | 本轮接入 `apps/larp/src/tintfix.rs`，限定已知 hash，逐字节校验 code cave 与入口补丁 | 已兼容整合 |
| `LARP_KEPT_SWEEP` | 默认关（`keptsweep.rs` 1–31 行） | `*.rs` 无 `keptsweep` | DelusionFix 独有 |
| 别名池共享阈值 | `SHARE_UNDER = 12 GiB`（`cardmem.rs` 352 行）；`LARP_ALIAS_SHARE` 仍可强制 | `SHARE_UNDER = 10 GiB`（`cardmem.rs` 278–282 行）；`LARP_ALIAS_SHARE` 同样可强制。性能文档把 ≥10 GiB 写成每资源一份宿主副本 | 冲突。阈值政策不同 |
| 低显存放置上限 | `< 10 GiB` 或 `LARP_LOW_VRAM=1` 时 `may_place` 为预算 50%（`cardmem.rs` 302–320 行） | `may_place` 固定为预算 80%（`cardmem.rs` 242–254 行），无 `LARP_LOW_VRAM` | DelusionFix 独有；会改同一函数的预算政策 |
| 8 GB 串流/堆/别名驻留开关 | `LARP_STREAM_AUTO`、`LARP_TEX_BLOCK_MB`、`LARP_ALIAS_RESIDENCY`，默认关 | `*.rs` 无这三个名字。本地有自己的串流预算与堆策略 | 部分重叠。开关本身是独有的，作用点与本地预算重叠 |
| WDDM 驻留优先级 | `residency.rs` 默认开 | 同路径文件头第 1–29 行与对方一致；`LARP_RESIDENCY_PRIORITY` 默认开 | zlarp 已有等价或更完整 |
| 回读“落地后再上传”竞态 | `readbacks.rs` `compare_seqlocked`（约 160–181 行，`e67d988`） | `readbacks.rs` 用 `landed_sent` 发布最新落地副本（第 67–68、552–569 行）。另有 `finals.rs` / `bufobj.rs` / `regions.rs` 的序号锁，服务的是索引快照，不是这条回读哈希 | 无法判定。协议不同，不能直接说修的是同一处 |
| 自拷贝 / 空深度清除 / 查询越界 | `list.rs` 1223、1783–1785、2636–2639 行 | `copy_resource` 第 1277 行只跳过 stand-in 格式不一致，没有宿主指针相同则返回。`clear_dsv` 第 1830–1834 行把 `flags & 3` 直接交给 `ClearDepthStencilView`。无 `resolve_range_fits` | DelusionFix 独有（三处小守卫） |
| 顶层 `WM_CLOSE` | `lifecycle.rs` 293–302 行把顶层 `WM_CLOSE` 当成关闭 | `lifecycle.rs` 316–320 行处理 `WM_SYSCOMMAND` / `SC_CLOSE`，注释写控制台标题不会看到 `WM_CLOSE` | DelusionFix 独有（窗口过程上多一条关闭来源） |
| 退出时停震动 | `lifecycle.rs` 443 行 `stop_all_rumble` | `lifecycle.rs` 454–460 行：`shutdown` 之后 `stop_rumble_before_exit`，注释写明否则 DualSense 马达继续转 | zlarp 已有等价或更完整 |
| 地址表放在 CPU 映射显存或 staged VRAM | `memory.rs` 214–233 行，`LARP_STAGED_MEMORY_DIRECTORY` | `memory.rs` 第 1–38 行是按页目录 + 阴影副本，没有该环境变量，也没有 DelusionUMFIX 日志。`nvapi.rs` 另有 Resizable BAR / CVV 堆 | 部分重叠。目录职责相同，放置策略无法判定为同一实现 |
| 光线重建 | F10 `dlss-rr`，NGX 特征号 13（`dlss.rs` 65–71、375、878 行） | 已接线：F10／`LARP_UPSCALER=dlss-rr`；NGX 特征 13；`gbuffer`／`rrdecode`；无引导回退 SR。`dlssrr.rs` 为库存／探针 | 已兼容整合（opt-in，非默认） |
| 帧率上限 | README 称 F10 有 90/120/144/240/uncapped，`options.ini` 接受 1–1000 | `settings.rs` 第 379–389 行：默认 unlimited，档位含 30、40、60、90、120、144、165、240 | zlarp 已有等价或更完整 |
| 键鼠、手柄、设置菜单 | README 第 76–89 行描述 `controls.ini`、`bindings.ini`、F10、直接原始鼠标 | 本地输入走社区版状态与钩子（`docs/zlarp-integration.md` 第 39 行）。本轮没有逐函数对照两边的 `gameinput` | 无法判定等价程度。输入栈不整包替换 |
| 音频 / XMA / DSP | README 与 `cnf-integration.md` 第 37–40 行列了跨缓冲重组、DSP 顺序、增益和混响 | `modules/audio.rs`、`larp-formats/src/xma.rs` 已有 XMA 解码与优先级。本轮没有对照 carry / DSP 顺序是否同一套 | 部分重叠。不整包接入音频 |
| 超宽与输出分辨率 | README 的社区叉说明列出超宽 UI 池；`options.ini` 管启动分辨率 | `settings.rs` 第 339–349 行含 `3440x1440` 与自定义宽高比。整合说明第 43 行写明超宽预算与普通输出预算互斥 | 部分重叠。不接入对方的分辨率补丁 |
| DirectStorage | `cnf-integration.md` 把调度修复算进 v1.6 / dilih 1.2.3 | `modules/dstorage.rs` 第 1 行起即控制台 DirectStorage。本地另有调度与工人预算 | 部分重叠。不整包接入 |
| 着色器替换 | `cnf-integration.md` 第 70–72 行写明水面 tile `1aa247ed3653b616` 与修订版局部光阴影 HLSL **不在** 所提供的压缩包里 | `shader_replace.rs` 第 1–10 行按可执行文件旁的 `shader-replace` 加载 | 部分重叠。对方树缺少它自己点名的修订着色器，不能当完整 shader replace 来源 |
| NVIDIA shader heap | `LarpGpuFixer` 调用 `nv-profile --mb 2048`（`main.rs` 305–306 行） | `apps/larp/src/main.rs` 与 `settings/extra.rs` 第 469–495 行已有 `nv-profile` | zlarp 已有等价或更完整（CLI）。修复器是额外的交互程序 |
| 混合显卡首选高性能 GPU | 修复器写注册表 `GpuPreference=2`（`main.rs` 243–248 行） | `host.rs` 第 2486 行用 `EnumAdapterByGpuPreference` 高优先级适配器。本轮没有在运行时路径看到同一条 HKCU 写入 | 部分重叠。手段不同 |
| 发行构建单 codegen unit | `Cargo.toml` 第 73 行 `codegen-units = 1` | 工作区 `Cargo.toml` 无 `codegen-units` | DelusionFix 独有的构建开关，无运行时接口 |
| 动态 MFG、内置 NR、FSR/XeSS 菜单 | 补帧菜单最高 4x（`settings.rs` 380–385 行）；生成器含 Skodar，无动态 MFG 字段 | `dlssfg.rs` 动态 MFG；NR/HDR10/Apex ANR／RR 已接线且默认关 | zlarp 已有等价或更完整（补帧、NR、RR） |

## 5. 整合评估

许可：两边工作区 `license` 都是 GPL-3.0-or-later，把 DelusionFix 的片段合进 zlarp 在许可证上说得通。根 README 把 XCL 标成 GPL-2.0-only 的行为参考，这是社区叉 README 里原有的句子，DelusionFix 新改的 Rust 文件没有另写一套许可证。若复制代码，保留 README 已给出的作者与 PR 编号（sov87、larpcity 各 PR 作者、larp-dilih、Thanos-Larp、Skodar）。本轮没有逐文件核对版权头是否写全。

下列建议都不含补丁步骤。

### 5.1 接入

这些改动面小，并且 zlarp 对应点目前缺少同一行为。

- **64-lane 16 位 wave 求和。** 只碰着色器翻译（`lower.rs` 的 `half_sum`）。打开后着色器缓存会重译。验收缺口：本轮没跑 AMD，也没证明 `0xb22a16a178976e1b` 一定命中这条路径。接入前要用本地翻译测试锁住“满 wave 结果不变、不满 wave 的 64-lane 不再拒绝”。
- **DLSS 裁剪填充（保持默认关）。** 只碰 `dlss.rs` 的渲染尺寸。与本地 DLSS 预设、Streamline 超分、补帧输入矩形相邻。验收缺口：没有画面对比，无法确认 1920×1088 相对 1920×1080 的裁剪是否适合本地网格。
- **命令列表三处守卫。** 自拷贝跳过、深度/模板标志为 0 时不调用清除、查询 resolve 的 checked 范围。落点是 `list.rs`，和绘制、拷贝、遮挡查询共用。验收缺口：没有驱动日志证明本地确实会发出这些调用。

### 5.2 挑选后接入

值得要行为，不值得整文件覆盖。

- **天气模块。** 独有，默认在对方树上是开的。它挂钩标题天气函数，会影响任务、存档季节和暂停菜单（`weather.rs` 文件头与 watchdog 字段）。本地没有对等实现。挑选时要决定默认开关，并只接挂钩表与看门狗，不改本地输入或设置事务。验收缺口：没有任务后天气的实机记录；挂钩字节是否匹配 zlarp 认定的零售构建，本轮没对。
- **显存监视 v1.7.2。** 独有。它通过 `cardmem::press` 改预算，会碰到本地 `may_place`、别名池和纹理堆。v1.7.2 把修剪点放到 100%，就是因为 90% 在 8 GB 上误伤。若接入，沿用“超过预算才修剪”的规则，不把对方的 50% `may_place` 一起带上。验收缺口：没有 8 GB 与 16 GB 的占用曲线。
- **`LARP_W32_DST_READS` 与 `LARP_ISA_EXACT`。** 保持默认关。会改变着色器翻译并触发缓存重建，和本地 shader replace、管线 blob 键相邻。验收缺口：没有“开/关”的画面差分。
- **`LARP_RT_SANITIZE`。** 保持默认关，只碰 `rt.rs` 的 BLAS 构建。与本地光线追踪和未接线的 RR 相邻，但本身是构建前丢弃非法顶点，不创建 RR 特征。验收缺口：没有崩溃复现。
- **`LARP_TINT_FIX`。** 本轮已按默认关闭接入，仅对已知 build 生效。zlarp 已有默认开启的 `heap_events::without_unheld` 过滤；此补丁进一步在标题 lookup 内检测真正空槽，并将 `0xFE` 删除标记视为继续探测。验收缺口：尚未在游戏中复现房屋维修挂起或验证实机字节写入。
- **`LARP_KEPT_SWEEP`。** 保持默认关。对方自己的环境变量表写了约 3.5 fps 的代价。落点是描述符槽，和本地描述符回收相邻。验收缺口：没有长会话显存曲线。
- **`LARP_STREAM_AUTO` / `LARP_TEX_BLOCK_MB` / `LARP_ALIAS_RESIDENCY`。** 三个开关默认关，可以单看。它们改串流预算、纹理堆大小和别名堆驻留，与本地 DirectStorage、`cardmem` 和驻留优先级重叠。不要连同 `SHARE_UNDER = 12 GiB` 或 50% `may_place` 一起搬。验收缺口：没有预算数字对照。
- **顶层 `WM_CLOSE`。** 本地已处理 `SC_CLOSE` 并在 `end()` 里停震动。缺的是另一程序发来的顶层 `WM_CLOSE`。只扩展窗口过程的关闭条件，不替换 `gameinput`。验收缺口：没有 `taskkill` 试验。
- **回读序号锁。** 先对照本地 `landed_sent` 协议再决定是否引入 `compare_seqlocked`。两套序号锁叠在同一缓冲上会互相误判。落点 `copyback/readbacks.rs`，与上传、阴影副本相邻。关系在表里是无法判定，所以这里是“挑选”，不是直接接入。
- **地址目录的系统内存回退。** `auto` 在没有 CPU 映射显存时避开 staged 等待，这个策略值得单独读。staged 路径（`LARP_STAGED_MEMORY_DIRECTORY=1`）会让每次目录上传等待更早的读者（`memory.rs` 第 217–219 行），和本地拷贝队列、fence 重叠。本轮无法判定它和 `nvapi` CVV 堆是否重复。默认不把 staged 打开。
- **`LarpGpuFixer`。** 可作为可选的独立程序，不进 `larp.exe`。它写 HKCU `UserGpuPreferences`，并调用已有的 `nv-profile`。本地运行时已经按高性能适配器枚举设备。若只要诊断输出，注册表写入要保持可关闭。验收缺口：没有在混合显卡上跑过该 exe。

### 5.3 不接入

- **整包 `larp-src`。** 历史不是 zlarp 的祖先。整包会盖住本地输入路由、音频锁、显示预算、shader replace、DirectStorage、设置事务、NGX/Streamline 补帧和动态 MFG。
- **Skodar 与 `LARP_SKODAR_AUTO`。** `skodar.rs` 写明与 `slfg` 互斥。zlarp 的 `slfg.rs` 已经用 Streamline 交换链呈现，并有动态 MFG。再装一套生成器会碰到 F10 帧生成器、`LARP_FG_BACKEND` 和 Reflex。DLSS 目录搜索 zlarp 已经有了。
- **F10 `dlss-rr`。** 本地 `dlssrr.rs` 明确未接线，正式实施还停在调查门槛。对方特征号是 13，本地常量是 12。对方 Evaluate 会绑定漫反射、镜面反照率和法线，但 `gbuffer.rs` 里的槽位没有在 zlarp 的管线里复核。接入菜单选项会把“未接线”说成已提供。
- **`SHARE_UNDER` 从 10 GiB 改成 12 GiB，以及低显存 50% `may_place`。** 这是本地显存政策（`cardmem.rs` 278–282、242–254 行；性能文档按 10 GiB 解释别名池）。对方数字服务 12 GB 卡的宿主副本共享，和 zlarp 现在的“预算 ≥ 10 GiB 则不共享”直接相反。
- **`codegen-units = 1`。** 只拉长发行构建，没有功能差。
- **对方的启动模板、`options.ini` 预设、输入绑定和着色器替换目录。** 本地已有设置文件、超宽分辨率和 `shader-replace` 加载。对方还声明缺少两份修订着色器。
- **帧率档位、驻留优先级、退出停震动、`nv-profile` CLI、DLSS 预设。** 本地已有等价或更完整的实现。

风险集中在四条已有路径上：输入（不要换钩子）、音频（不要换 XMA/DSP 锁）、显示与 shader（不要换预算补丁和替换着色器）、补帧（不要加第二个 Streamline）。设置菜单若增加天气或着色器开关，需要沿用本地 F10 / `settings.ini` 的持久化，而不是换一套 `options.ini`。

验收缺口对上述每一项都成立：本轮没有编译，没有启动，没有 8 GB / AMD / RTX 40/50 的实机记录。源码里的默认开关不等于该行为在 zlarp 的标题构建上能装上钩子。

## 6. 明确不做的事

- 不修改 zlarp 的代码、配置、脚本、`Cargo.toml`、着色器。本文件是本轮唯一新增文件。
- 不把 DelusionFix 克隆进 zlarp 工作区，不把其 remote 加进 zlarp，不 fetch、不提交、不推送。
- 不构建任一树，不运行游戏，不把 README 的“测试步骤”当成已复现的结果。
- 不把 v1.2–v1.5 的发行说明逐条翻译成补丁。

证据不足：

- 没有一个 Git SHA 能代表“DelusionFix 相对哪个社区或 CNF 提交”。`1c2a608` 与 `CNF-larp-source-2026-12-07.zip` 只出现在文档里，不在本克隆的提交对象中。
- GitHub 仓库对象已确认 `fork: false`，且没有 `parent`。这不证明源码与某一个上游提交逐字节对应。
- 光线重建的 Evaluate 在 tip 上绑定了反照率、镜面和法线。`gbuffer.rs` 注释里的槽位是否就是 zlarp 这棵树上的延迟光照目标，没有在本地管线里复核。
- DelusionUMFIX 的 CPU 映射目录与 zlarp `memory.rs` + NVAPI CVV 是否重复，没有逐函数对齐。
- 回读序号锁修的竞态是否仍存在于 zlarp 的 `landed_sent` 路径，没有对照失败用例。
- 输入、音频、DirectStorage、shader replace 只有模块级重叠，没有函数级 diff。
- 天气挂钩、色调挂钩、AMD wave 求和都没有在本地标题构建上验证字节或缓存。
- zlarp 文档中的 `community/main`、`official/main` 引用本次不在 refs 里，历史同步点以 `README.md` / `docs/zlarp-integration.md` 的文字 SHA 为准。

## 7. 来源附录

- DelusionFix 仓库：https://github.com/DelusionalWizard/DelusionFix
- tip：https://github.com/DelusionalWizard/DelusionFix/commit/342f53d82434ba49cef5d1f5ce9ba8ab05092204 （`342f53d82434ba49cef5d1f5ce9ba8ab05092204`，2026-12-08 15:55:55 +1000）
- 发行标签页（README 所链，本轮以 git tip 为准，没有单独核对 Release 资产）：https://github.com/DelusionalWizard/DelusionFix/releases/tag/v1.7.2
- 历史根：`d0d091e2b355987c5592880f8317e811735abb4b`（2026-12-06 15:38:32 +1000）
- 单父“合并”提交：`aef5baa`（父提交 `4d8883a`）
- 克隆位置：`C:\Users\JUHAI-ZK\AppData\Local\Temp\DelusionFix`（`git remote -v` 仅 `origin` → 上述 GitHub URL）
- 关键提交：`753a8aa`（16 位 wave 求和）、`e7fcdcc`（显存监视修剪点）、`b7932ac`（天气）、`3aa6aad`（Skodar 自动）、`b2455cc`（DLSS 裁剪）、`9736a4e`、`524d3a5`（着色器开关）、`eca7e04`（RT sanitize）、`e4a2aef`（tint）、`7a6a4b4`（kept sweep）、`1dfce89`（D3D12 守卫）、`3cd77ee`（`WM_CLOSE`）、`e67d988`（回读序号锁）、`31004db`（Streamline 的 DLSS 目录）、`5c59a87` / `ca0828f`（地址表）、`50d4185`（驻留优先级）
- DelusionFix 关键路径：`README.md`，`LICENSE`，`larp-src/README.md`，`larp-src/Cargo.toml`，`larp-src/docs/cnf-integration.md`，`larp-src/docs/environment-variables.md`，`larp-src/apps/larp/src/weather.rs`，`larp-src/apps/larp/src/tintfix.rs`，`larp-src/crates/larp-gpu/src/memwatch.rs`，`skodar.rs`，`dlss.rs`，`cardmem.rs`，`residency.rs`，`list.rs`，`memory.rs`，`copyback/readbacks.rs`，`descriptor/keptsweep.rs`，`larp-src/crates/larp-shader/src/emit/lower.rs`，`larp-src/crates/larp-hle/src/modules/lifecycle.rs`，`larp-src/crates/larp-game/src/settings.rs`，`larp-gpu-fixer/src/main.rs`
- zlarp HEAD：`11fdd8e2fcd8696d672ecc5ae86667055d5df85c`
- zlarp 关键路径：`README.md`，`Cargo.toml`，`docs/zlarp-integration.md`，`crates/larp-gpu/src/cardmem.rs`，`residency.rs`，`dlss.rs`，`dlssrr.rs`，`dlssfg.rs`，`slfg.rs`，`list.rs`，`memory.rs`，`copyback/readbacks.rs`，`crates/larp-shader/src/emit/lower.rs`，`crates/larp-game/src/settings.rs`，`crates/larp-hle/src/modules/lifecycle.rs`，`crates/larp-hle/src/modules/dstorage.rs`，`crates/larp-gpu/src/shader_replace.rs`
- 文档中的上游名字（本轮没有克隆这些仓库）：https://github.com/Marvisak/VIctory ，https://github.com/gamingwithhomie/larp ，https://github.com/larpcity/larp ，https://github.com/sov87/larp-weather-fix

## 8. 后续兼容移植记录（2026-12-08）

本节记录评估完成后的实现进展；上文第 5、6 节保留当时的取舍和基线，不代表这些代码仍未修改。

- **已移植并验证：** 16 位 wave 求和的 active-lane 处理、DLSS 裁剪填充（默认关闭）、命令列表自拷贝/空 DSV 清除/resolve 范围守卫，以及窗口过程对直接 `WM_CLOSE` 的兼容。关闭消息继续走 zlarp 原有标题关闭和退出清理流程。
- **本轮新增：** `LARP_W32_DST_READS=1` 选择更精确的 wave32 lowering，并纳入 shader 翻译缓存键；默认保持原 lowering。`LARP_RT_SANITIZE=1` 在 host RT decode 中保护越界 meshlet block/vertex 索引及异常量化坐标；默认关闭，未接入 RR 特征。
- **验证：** `cargo test -p larp-shader --lib` 曾通过（64 passed、5 ignored）；本轮 `cargo test -p larp-gpu --lib` 通过（582 passed、40 ignored），新增 `rt::sanitize_tests::decode_and_positions_guards_compile` 单测通过。该测试通过 `D3DCompile` 检查两个内置 shader 的语法；没有 GPU/游戏实机验证。
- **格式检查限制：** 全工作区 `cargo fmt --check` 会报告大量现存的格式差异，包含本任务之外的文件；没有对整个工作区执行格式化。新增代码已按局部 rustfmt 建议整理。
- **待审差异仍按第 5.2 节处理：** 天气、显存监视、色调修复、kept sweep、streaming/alias 预算和 staged-memory 回退尚未移植；需要进一步按本地挂钩、设置持久化和内存/描述符协议核对后再逐项落地。明确冲突项仍按第 5.3 节排除。

## 9. tint lookup 兼容兜底（2026-12-08）

- **移植：** 加入 `LARP_TINT_FIX` 默认关闭的 build 专属补丁。仅匹配 `b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93`；先校验并写入 34 字节 `int3` code cave，再校验并替换探测入口的 7 字节指令。非目标 build 或任一旧字节不匹配时拒绝跳转补丁。
- **兼容：** 保留 `vpabsb` 的语义，仅 `0x80` 被判为空；`0xFE` 删除标记继续探测，避免漏掉后续有效键。与 zlarp 现有 view-finish 缺键对象过滤并存，作为 lookup 层的额外兜底。
- **验证范围：** 新增 toggle、空槽标记、删除标记探测与分支目标单测。未做游戏实机复现或 GPU 验证；默认关闭。
- **本轮边界：** 按用户要求，本轮完成该项后暂停继续移植；第 5.2 节其他候选保留待后续处理。

## 10. 默认不改画面与预算的后续移植（2026-12-09）

对照本地 `E:\Sources\gta6\larp\DelusionFix`。默认路径保持 zlarp 现有放置上限（预算的 80%）、别名池共享线（10 GiB）和纹理堆大小（64 MB）。下列开关未设置时，着色器翻译、描述符写入和别名堆优先级与移植前相同。

- **已接入，默认关闭：** `LARP_ISA_EXACT=1`（`v_mov_b32` / `v_cndmask_b32` 的符号位与 `v_cvt_rpi_i32_f32` 的精确舍入，并写入着色器缓存键）。`LARP_TEX_BLOCK_MB` 只接受 8–256 的显式堆大小，不随低显存自动改成 32 MB。`LARP_ALIAS_RESIDENCY=high` 只提高别名池堆的驻留优先级。`LARP_KEPT_SWEEP=1` 才分配清扫用的种类表，并只把常量/缓冲槽写成同类型空描述符；关闭时制作路径只多一次空切片查找。
- **显存监视：** 默认开启，独立线程每分钟看一次。修剪点沿用 v1.7.2 的 100%（`LARP_MEM_TRIM_PCT`），只用 `cardmem::press` 在超过预算时把层内预算压到当前占用，不改 `may_place`。`LARP_MEM_WATCH=0` 关闭。低内存提示只撤掉自己的顶栏面板。
- **天气：** 已知构建 `b99f876b…` 默认安装 sov87 的动态天气挂钩；每个入口先校验字节，不匹配则跳过该处。`LARP_WEATHER_FIX=0` 整表关闭。不改输入和设置事务。
- **串流预算：** 小于 10 GiB 的卡仍自动按显存三分之一降低（这是 zlarp 已有行为，不是 DelusionFix 那个默认关闭的 `LARP_STREAM_AUTO`）。仅当该三分之一低于 1536 MB 且进程预算装得下时，抬到 1536 MB，避免共享显卡时串流饿死。8 GB 卡在满预算下的三分之一仍高于该地板，数字不变。
- **光线重建（后续）：** 已按 DelusionFix／dilih 路径接入 NGX 特征 13：`gbuffer`／`rrdecode`／`dlss` Create·Evaluate，F10／`LARP_UPSCALER=dlss-rr`（非默认）。无 guides／相机时当帧回退 SR；创建／评估失败后本局固定 SR。详见 `docs/dlss-rr-investigation-gate-2026-12-08.zh-CN.md`。
- **仍不接入：** Skodar、`SHARE_UNDER` 12 GiB、低显存 50% `may_place`、`codegen-units = 1`、第二套回读序号锁、staged 地址目录，以及会写 HKCU 的 `LarpGpuFixer`。zlarp 已按高性能适配器枚举设备，并自带 `nv-profile`。
