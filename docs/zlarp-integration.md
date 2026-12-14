# zlarp 整合说明

## 当前社区 main 覆盖状态（2026-12-13）

社区 `larpcity/larp` 当前复核锚点为 `d951c502431b375af64004b2dd7a458cd4943c01`。固定历史锚点至该版本的累计规模为 1,826 个提交、579 个路径；这些差异尚未逐项全部评估和整合。各批次接入和延期项见 [社区 main 兼容复核](community-main-1ecdb2e3-compat-2026-12-13.zh-CN.md)；此前各节只代表对应锚点与功能范围，不是当前 main 的全量覆盖证明。

## VODKA 负载旋钮 + 安全 CPU + GPU 评估（2026-12-11）

对照本地 VODKA `8c65543`（v0.5.5），在 zlarp 工作树做选择性兼容，**未**整文件覆盖 GPU/shader，未提交或推送。画面安全：密度与合成视距默认 **100%**。

- **负载旋钮**：接入 `crowd_density` / `traffic_density`（`larp_hle::population` + naked density detours）与合成 `draw_scale`（仅缩放未单独覆盖的 `object_detail_distance` / `grass_lod` / 反比 `small_cull_threshold`）。环境变量 `LARP_CROWD_DENSITY`、`LARP_TRAFFIC_DENSITY`、`LARP_DRAW_SCALE`；11 种语言文案已补。
- **安全 CPU**：`pipeline/make.rs` 的 `DONE_WAITERS` 与 `wait_for_commit_headroom`（提交 + 物理 RAM）；`frame.rs` 的 `SPIN_MARGIN` 1.5 ms sleep+spin；`draw.rs` 适配 zlarp Lasts 模型的 `lasts_mask` / `dirty_mask`（非整搬 vodka Buffers/Textures 拆分）。
- **GPU 评估**：完整 migrate/park/keep 矩阵见 [vodka-gpu-migration-matrix-2026-12-11.zh-CN.md](vodka-gpu-migration-matrix-2026-12-11.zh-CN.md)；heapfeed 分片与深 GPU 快路径本轮 park。

验证：`larp-hle` population 2 项通过；GPU 定向单测（dirty_mask / spin split / compile slots）见本轮命令输出。未做实机城市 A/B。

## 社区 larpcity/larp / v1.3.1-rc.4 兼容整合（2026-12-11）

**完整度：未做 rc.4 全量评估。** 发布说明约 167 PR（锚定 `dd35cab6`）；先前对照 tip `13952d1` 已落后于当前 `larpcity/main`。诚实覆盖矩阵见 [rc.4 覆盖评估](community-rc4-coverage-2026-12-11.zh-CN.md)。

对照本地基线 `E:\Sources\gta6\larp\larp`（`0d7bfe4`）做选择性兼容接线，未整文件覆盖本地性能与并行改动，未提交或推送。已接入：warm manifest 输入旋钮、Present 仅计 S_OK、LARP_LOG 规范化、分辨率/启动选项 env、DStorage/存档/xmem/files/xg、RPF/nv-profile/winmm；着色器 fog / bounded scalar / rounded points；本轮再补 **#1117 `3840x1200`**、**#3260 compact pixel exports**、**#3102 DualSense 95%**。仍缺 mesh/t252、legacy_mul 符号零、#5145、双摇杆 hotwire 等。细节见 [13952d1 报告](community-main-13952d1-2026-12-11.zh-CN.md) 与上引覆盖评估。

## v1.3.1-rc.3 累计功能组兼容整合（2026-12-10）

本轮直接修改唯一权威本地主库 `E:\Sources\gta6\larp\zlarp`，以社区 `larpcity/larp` 的 `e142346`（v1.3.1-rc.3）为固定比较基线，继续处理上一轮遗漏的累计功能组。没有新建工作树、提交或推送。以下为**当前未提交工作树**的实现状态，不代表 zlarp 的 `79fab8a` 已包含这些功能，也不代表实机验收完成。详细取舍与验证见 [本轮报告](community-rc3-compat-2026-12-10.zh-CN.md)。

### 本轮新增兼容接线

- **推荐设置**：新增硬件识别、`larp recommend [exe] [--apply]`、首次启动询问、两种 F10 菜单的推荐复核面板。逐行显示当前值、建议值、理由；默认不应用。适配本地设置键、环境固定项、启动选项及性能预设备份；使用独立日志的双文件保存事务、逐键冲突检测和失败恢复。只将成功写入的建议项发布到运行时。见 [使用说明](recommended-settings.md)。
- **外部 FG/OptiScaler**：新增 PE 版本资源与 INI 探测链，接入 mods 加载、日志和多语言 F10 状态；普通代理 DLL 文件名不单独作为工具身份依据。显式后端/禁用设置优先，保留本地 MFG 架构与 DLL 门槛。未安装、禁用和缺少配置的工具不自动开启补帧。
- **HDR**：新增 HDR10、paper white、peak nits 的设置入口及 11 种语言；复用本地 HDR 输出链。paper white 即时生效，HDR 输出和峰值需重启；支持有限浮点亮度值、范围钳制及环境变量优先。Windows HDR、显示器和真实输出仍需实机验收。
- **session watch**：接入周期性会话诊断和帧率塌陷/恢复记录，可用 `LARP_SESSION_WATCH=0` 关闭；不改变内存驻留或回收策略。原 RAM、private commit、system commit 的独立显示保留。
- **输入**：在本地集中输入路由内补齐车辆物品轮的配置键映射、非 gameplay camera 的 Classic Ctrl 路径；保留菜单隔离、松键释放及自定义键。移动键上的鼠标按钮默认动作抑制和重复键清理沿用本地已有实现。

### 已复核覆盖及保留本地实现

- **共享 alias heap 驻留**：本地已有 `cardmem::share_pool`、`residency::alias_pool` 和创建堆时的优先级标记链；默认按首次报告的预算低于 10 GiB 判断共享。实际开关为 `LARP_ALIAS_SHARE`、`LARP_RESIDENCY_PRIORITY`、`LARP_RESIDENCY_ALIAS_POOL`，此前清单中的 `LARP_ALIAS_RESIDENCY` 名称不正确。保留本地资源生命周期和 API 不支持时的降级。
- **shader/build/heap**：site planner/GFX10 分桶、`Free`、DXC 路径解析、heap 变体与 pipeline manifest 已有对应实现。本轮按社区源码差异复核，保留本地 `LARP_HOST_FLOAT` 缓存身份、Condvar/extracted queue、Wine 栈和单池 DXC 调度；不重复整文件替换。
- **DirectStorage**：保留本地 overlapped 并发归档读取，未移植社区每 worker 同步句柄的 `seek_read`；本地 store 的普通文件读与归档句柄分开。四档优先级、打开失败排空和 worker 退出放下 compiling shader 已有实现。
- **构建与日志**：DXC 的 PATH/PATHEXT 探测、构建身份、日志/文本/BUILD.txt/管线旁注收集、崩溃故障指令已有对应实现，保留本地路径隐私处理和 ZIP 保护。相关范围已无 `source_path` 残留。
- **发布策略**：继续使用本地 PowerShell 启动/打包流程，不接社区 Radicle mirror 和另一套 release bat。并行启动/打包改动不作为本轮交付内容。

### 此前工作树接线保持

Weather fix / season 继续采用 [天气取舍](weather-integration-2026-12-10.zh-CN.md)：本地唯一挂钩、任务保护与训练器手动天气优先，吸收社区全组预检、hold 到期、季节有界重试和读回确认。本地默认开启，社区默认关闭。四种 FOV、vignette、film grain、lens flares 的版本门控及多语言入口保留。天气存档、跨章节和画面效果均未做实机验收。

### 验证边界

本轮 GPU 库 689 项通过、42 项忽略；游戏库 91 项通过；shader 库 139 项通过、5 项忽略；DXC 路径 8 项通过；设置事务模块独立测试 9 项通过；FG 探测模块独立测试 13 项通过；日志打包模块独立测试 26 项通过。隔离训练器后的实际 HLE 库测试 436 项通过、9 项忽略、0 失败；通过独立验证 manifest 运行实际应用源码测试，185 项通过、1 项忽略、0 失败。11 种语言键集合一致，推荐/HDR/外部 FG 的 51 个消息键及编号占位符检查通过。

正常工作区的完整应用检查曾被用户确认仍在重写的训练器阻塞，之后应用测试又被并行新增但缺少 Cargo.toml 的 crates/translations 目录阻塞；保留这些并行文件。独立验证 manifest 绕过成员发现问题，仅替换训练器，完成上述应用测试；不能以该结果冒充完整真实依赖构建通过。隔离检查与定向测试结果记录在 [本轮报告](community-rc3-compat-2026-12-10.zh-CN.md)。尚未验证真实游戏、HDR 显示器、外部 FG DLL、键鼠/控制器共存以及长时间 GPU 驻留，不能将源码接线和单元测试称为完整运行验收。

## DelusionFix 兼容整合（2026-12-08）

对照本地 DelusionFix `v1.7.2` 源码及 [整合评估](delusionfix-integration-assessment-2026-12-08.zh-CN.md) 后，已接入评估 §5.1 的其余低风险项目：AMD wave64 条件分支 16-bit wave sum、默认关闭的 DLSS 网格填充裁剪，以及命令列表的自拷贝跳过、无有效标志时的 DSV 清除跳过和查询输出 checked 范围。wave64 求和依据活动 lane ballot 选择伙伴块内的活动值，缺席块以 `+0` 参与六步半精度加法树；wave32 双半波仍要求完整到达。裁剪只收窄 NGX 收到的 render subrect，`LARP_DLSS_CROP_PADDING=1|on|true` 才开启，不改变标题纹理分配和默认行为。相关实现位于 `crates/larp-shader/src/emit/lower.rs`、`crates/larp-gpu/src/dlss.rs` 与 `crates/larp-gpu/src/list.rs`。

DelusionFix v1.7.2 的 8 GB 显存看护阈值修正未移植：zlarp 当前没有 `memwatch` 模块或对应的显存保留/提示策略，不能只搬阈值而不引入其整套后台采样与预算持有逻辑。DelusionFix README 所列的旧低显存、帧生成、设置和启动修复已在 zlarp 中有自身实现或不同策略，不重复覆盖。

验证：`cargo test -p larp-shader --lib`（63 通过、5 忽略、0 失败）；`cargo test -p larp-gpu --lib`（581 通过、40 忽略、0 失败）。本次未执行真实游戏或 AMD 硬件验证。

## 最新同步：社区 f9d8aee（2026-12-09）

社区 `main` 固定为 `f9d8aeef342a809195cc261b1c57cee183646c4f`（`9135afc` 之后 38 个提交）。在当前工作区上三方合并，没有整文件覆盖本地性能优化和着色器重写，也没有提交或推送。同日稍后另刷开放 PR Search 快照：**959** 开放（已过 900+），见 [评估清单](pr-evaluation-2026-12-07.md) 与 [队列](pr-open-queue-2026-12-09.md)；该刷新不改变本轮源码适配范围。

已接入，且保留本地近期改动：

- 着色器：`bitcode/opt.rs` 增加 CFG 化简和仅 bitcast 的 float phi 重定型（#3758、#3883）。本地的循环不变 `FIXED` 缓冲读取外提仍在这些 pass 之前。`lower.rs` 保留倒数舍入、`LARP_HOST_FLOAT` 和 `USER_ZERO`，并接上 f16 插值目标与修饰符（#4584）。`rayquery` 在排序和 `TraceRayInline` 之前把负的 TMin 钳到 0（#3586）。
- 绘制与描述符：`draw.rs` 保留准备 IO、CBV 复用、稳定描述符和 bind memo。同时接入堆缓冲 span 缓存、常量区间和矩形顶点范围的溢出检查（#4178）。typed buffer 视图会对照主机 D3D12 格式支持（#4179）。
- 管线工人退出时放下正在编译的着色器，避免同一条新着色器被编译两次（#4434）。本地的 `spawn_worker`、内存封顶和 Wine 栈保留不动。
- 堆的空闲表改为设备释放类型（#4363）。启动时把流预算设得过低会警告一次（#4320）。
- 标题 fence 忙等改为短自旋后 `WaitOnAddress`（#4477），`LARP_OPT_FENCE_WAIT=0` 可关。本地其余 `LARP_OPT_*` 开关保持原样。
- DirectStorage 保留 overlapped 归档读取和本地 backfill。调度时钟改为四档优先级，实时请求不再被降级（#4014）。磁盘 store 在打开失败时排空队列并停止写入（#3292）；`seek_read` 只用在 store 自己的普通文件上。
- 日志开头写构建、系统和显卡；崩溃记录故障指令；`zip-logs` 额外收入 `*.txt`、`BUILD.txt` 和管线旁注，并继续收入本地的 `play.err`。顾问堆修复命令由程序生成，各语言 `advisor.nv_heap_fix` 使用 `{0}`。
- NGX 在任意分辨率都拒绝 DLSS 帧生成特性时，本轮直接放弃而不是换尺寸重试（#3280）。缺运行库时说明原因（#4191）。

明确不改的本地行为：

- Streamline 帧生成默认向 SDK 提供可用的标题相机及相邻帧变换，以减少镜头移动时的残影；`LARP_SLFG_CAMERA=identity`（或 `unit`）可显式退回单位轴，社区开关 `LARP_SLFG_NO_CAMERA` 在被设置时优先（`1` 单位轴，`0` 标题相机）。运动向量无效值仍是 `f32::MAX`。首帧日志带 `camera=`。
- 替换着色器的 DXC 已改为一个池，按源文件从大到小开工。`LARP_DXC_JOBS` 默认仍是 `min(cores, 4)`，`1` 则整池一个一个编译，上限仍是 16。依据是同一套源、同一 `dxc`（Windows SDK 10.0.26100.0）下两轮 180/180 个 DXIL 哈希一致：超过 150 KiB 先串行时 130.7s / 123.3s、峰值约 253–254 MiB；单池 36.9s / 35.2s、峰值约 897–901 MiB。着色器替换源文件没有改。
- 与社区 `f9d8aee` 的 `shaders/replace` 相比，7 个已有 HLSL 的 DXIL 不同：6 个把 `rt_count` 的原子加收进 `LARP_REPLACEMENT_RT_COUNTS`（默认不定义，DXIL 大约少 1.0–1.8 KiB），`191ecaed66eea3b1` 把 tile list 改成 `RWBuffer<uint>`（`-O3` DXIL 少 48 字节）。另有 3 个社区没有的重建 compute（`776d835da5ffa646`、`8bbcbda6008eaa37`、`915ed81ea580a276`）和一份 `926c46bab3b86bd6` 的采样器接口。这些会改变命中对应程序时的运行时代码；本次没有重跑 4K 原生固定路线探针，所以不报帧时间。
- 不接入社区 Radicle CI，也不恢复 `docs/launchers` 的 bat（本地启动是 `scripts/runtime/launch.ps1`）。
- 上一轮已保留的 ownerless 磁盘后备、Classic 飞行导入和 `LARP_HOST_FLOAT` 默认策略不动。

验证：`cargo check -p larp-shader --tests`、`cargo check -p larp-gpu --tests`、`cargo check -p larp-hle --tests`、`cargo check -p larp --tests` 均通过。着色器侧跑过 CFG 化简 14 项、float phi 重定型 7 项、f16 插值 2 项、负 TMin 2 项、循环外提 1 项、host float 6 项。另有 DirectStorage 四档优先级、流预算警告、矩形范围、显卡日志行和 NGX 拒绝尺寸的定向测试。未做实机、D3D12 压力或全量工作区测试。

## 此前同步：社区 9135afc（2026-12-09）

社区 `main` 固定为 `9135afc`（`06c7b85` 之后 29 个提交，含 v1.3.0 集成合并）。在本地主库上按功能适配，没有整树覆盖，也没有提交或推送。并行中的 DLSS、输入路由、打包和翻译改动保留。

已接入：

- 着色器缓存按子系统分桶。`rayquery`、`alike`、`own_bits`、lane pairs、BVH intersect、`perm` 和 counted 只进入命中程序的 key；测试与辅助源（含本地 `lowering_probe`）不再进入全局 key。包版本不再参与翻译器 key。
- site planner 拆到 `emit/sites/plan.rs`。GFX10 增加按代码特征扫描，供上述分桶使用。
- 32 车道 host 才把含其他标量的 lane pair 收成一对（#432 的后续修正）；64 车道 host 仍逐标量搬运。平铺阴影与 NVIDIA `USER_ZERO` 沿用已有实现。
- `LARP_HOST_FLOAT` 在 NVIDIA 上默认开启（`0b111`），可用 `0`/`off` 关闭；写入 shader cache 与管线 manifest 身份。离线 `larp translate` 可用 `LARP_HOST_NVIDIA` 模拟厂商。
- DXC 的 `PATH`/`PATHEXT` 解析与测试接入。这一轮大着色器仍串行编译；现行调度是上一节的单池。
- 设置导入里的 Classic 飞行键改为 W/S 油门、数字键俯仰（#3864）。文件里整段旧 Classic 飞行键会升级；改过其中一键则保持原样。本地运行时的飞机默认键（Shift/Ctrl 油门、WASD 俯仰）不改。

明确不替换现有本地行为：

- ownerless 视图继续用本地磁盘后备和 `shape_limit`。不采用社区在超限时回收表项的 FIFO，也不把 `LARP_OWNERLESS_VIEWS` 改成那种回收上限。描述符 stage 的提交锁外清扫已经在本地。
- DirectStorage 继续用 overlapped 并发读。社区的每 worker 同步句柄会在 overlapped 句柄上调用 `seek_read`，与本地读路径冲突。
- 静态采样器代际标签已在本地；没有再改 blob 名字的编码方式。

验证：`cargo check -p larp-shader --tests --locked` 通过。着色器相关测试包括 host float、64 车道 lane pair、平铺阴影、sources/scoped 完整性。`apps/larp` 的 `dxc_path` 8 项通过。设置导入 7 项通过，其中含 Classic 飞行升级。`pipeline::manifest` 的 float 身份测试通过。未做实机、GNU 交叉编译或全量工作区测试。

## 此前同步：社区 06c7b85（2026-12-08）

已在本地主库拉取社区 main `0d5e92c..06c7b85`，建立 195 条非 merge 提交、162 个变化路径的完整目录。同日继续适配上一轮残留功能组，沿用该快照，本次未再次 fetch。原 29 个部分适配路径已逐项复核：25 个适配、3 个已有覆盖、1 个明确排除 LOD 永久后台轮询策略。另处理 11 个依赖路径后，整体为已适配 111、部分适配 1、已有覆盖 15、保留本地策略 19、待适配 16，不能据此声称全部社区功能已经接入。

除此前 PSO、共享堆、spatial/XMA、LOD/range 和设置编码适配外，本次接入 Streamline 投影/输入/历史及适配器匹配、与本地 extracted queue 相容的 stamped-prefix/提交快路、DRED/能力/多队列排序和 presenter 桥、应用级 MiMalloc/实际分配器诊断、触摸板及稳定输入别名、串行 Raw Input retarget，并修正七种语言的 FG 状态英文副本。保留本地设置事务、集中输入、补帧和 Condvar；备用移动键、flight-claimed、controls 其余布局、GNU ABI 和部分维护内容仍开放。完整工作区测试 1,358 通过、0 失败、63 忽略，diagnostics GPU 测试 589 通过、0 失败、40 忽略，全目标 diagnostics 检查通过；11 个语言目录均为 884 键。范围、取舍和实机验证边界见 [本轮报告](community-main-06c7b85-2026-12-08.md) 与 [逐路径及逐提交目录](community-main-06c7b85-decisions.json)。本轮无 Git 提交或推送；保留并行 DelusionFix 及启动/打包工作。

## 此前同步：社区 0d5e92c（2026-12-07）

已从社区 main 拉取 `eb85fe3..0d5e92c`，按本地 zlarp 模型适配 43 个提交、92 个变更路径。新增内存/复制/翻译优化、Fence 与任务退出修复、实时 DualSense 设置和十语言文案。详情、逐提交取舍、历史差异清单与测试边界见 [本轮报告](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0d5e92c-2026-12-07.md) 和 [逐路径处置](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0d5e92c-decisions.json)。这不表示所有历史 PR 分支或实机性能已经验收。

## 此前同步与 PR 清单（2026-12-07）

本轮在本地主库完成社区 `0890fd3..56e8ad0` 的兼容适配，含 72 个提交、91 个社区变更路径，并核对全部历史差异。详见 [完整比较与兼容整合记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-56e8ad0-2026-12-07.md)、[逐路径处置](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-56e8ad0-decisions.json) 和 [历史五项兼容实现](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/historical-compatibility-2026-12-07.md)。保留本地设置事务、输入路由、MFG 能力门槛和 GPU 资源生命周期；后续已补齐语义设置导入导出与恢复事务、飞机/解谜拖拽、PC profiles/ADS/walk，以及 stamped-prefix 单锁回收与重入回归，见 [缺口完成记录](compatibility-completion-2026-12-07.md)；真实游戏和硬件验收仍开放。启动/打包及实时分辨率/帧率的并行改动不纳入本轮源码提交。

[PR 评估摘要](pr-evaluation-2026-12-07.md) 文首已刷新为 **2026-12-10T00:00:34+08:00** 的 Search 快照：**959** 个开放 PR（已过 900+），全目录合计 **2037**（开 959／合 479／关未合 599）；详见 [开放队列](pr-open-queue-2026-12-09.md) 与 [inventory](pr-inventory-2026-12-09.json)。下文 04:07 的 374 开启／615 历史目录等为更早固定快照，不得冒充今日计数。GitHub 合并状态、本地适配范围和硬件验收分别记录。此前 `0890fd3` 整合对应 zlarp `c7ad72a`，见 [上一轮记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0890fd3-2026-12-07.md)。

## 此前同步（2026-12-06，历史记录）

已适配社区 main `5b171e5..1cb294f` 的新变更，重点为描述符回收、DirectStorage 缓存恢复、DLSS/补帧状态与可选图形管线常驻，以及后续的 Series S 默认输出、UI 尺寸、超分回退、默认直接鼠标与 MFG 更新。保留已有输入、音频、显示及管线预热策略；F10 补帧后端扩展为自动 / NGX / Streamline。范围、取舍和本轮验证见 [最新社区同步记录](community-main-1cb294f-2026-12-06.md)。

此前同步和 PR 评估见 [第二轮记录](pr-upstream-refresh-2-2026-12-06.md) 与 [首轮记录](pr-upstream-refresh-2026-12-06.md)；其中 PR 清单是当时快照，本轮未重新查询。下文为初始整合的历史记录。

## 初始来源

本次基于用户提供的两个本地仓库快照整合，没有从网络更新上游：

- `../larp`：社区增强版，`459db1396fe1703265add4bccf81753bbd016c0c`，作为 zlarp 的代码与 Git 历史基础。
- `../CNF-Larp`：官方版，`345fcde44a671b57ef3ff3a296e7d5cc6acb6d90`，版本 `v2026.12.05.11.18 UTC`。

两个来源的历史分别保存在 `community/main` 和 `official/main` 引用中。原始仓库不需要移动，整合代码位于 `zlarp`。保留上游 GPL-3.0-or-later 许可和现有第三方许可。

## 接入的官方变更

- **输出分辨率与 UI 缓冲预算**：除环境变量和社区设置文件之外，也在游戏首次应用设置时读取实际输出尺寸。按 64 KiB 图块计算输出和 UI 平面的占用，再按 2 MiB 对齐；在生成后备缓冲之前修正预算。恢复 4K 输出时关闭上次保存的独立 UI 平面。补丁仍校验对应版本与原始指令字节，异常尺寸使用受检算术。
- **XMA 音频调度**：每个音轨分别使用解码状态锁与环形缓冲锁，混音器的读取命令不再等待音频解码锁。解码器逐音轨、逐块轮转，避免一个音轨占用整个填充过程；diagnostics 构建可报告锁等待和解码耗时。保留社区版跨输入缓冲的 overlap/carry、环形索引取模及空解码步数限制。
- **水面着色器**：接入官方针对水面 tile allocator 的逐 lane 分配修正，按原有着色器长度和哈希匹配。
- **附加内容许可**：接入官方 `LARP_OWNED` 逗号分隔 Store ID 列表。只有用户明确列出的已购 durable 内容 ID 获得本地许可；未配置时仍返回无附加内容许可。

## 重叠实现的处理

整合按功能适配，避免把两套会修改同一位置的实现同时启用：

- 输入保留社区版鼠标键盘、运行时改键、多手柄与 DualSense，以及已有鼠标菜单支持。官方 `mnk` / `mouselook` 与社区版使用不同的输入状态和钩子，采用社区实现。
- 补帧保留社区版 NGX、FSR、MVFG / Ditto 和可选 Streamline。Streamline 可通过 `LARP_FG_BACKEND=streamline` 显式启用；最新同步还允许成功加载 MFG Unlocker 且所需插件齐全时自动选择，显式指定的后端优先。保留已有 Reflex 接入。
- NVIDIA Shader Heap 保留社区版 `.\larp.exe nv-profile` 和设置菜单管理，支持检查、设置和移除配置。官方自动写入另一套驱动配置的入口不重复挂载。
- 官方将启动时设置改为仅允许环境变量；zlarp 保留社区版设置文件和菜单中的启动时选项，仍在下次启动生效。
- 原生超宽屏和实验虚拟 HUD 保留社区版专用缓冲预算。普通输出的新预算补丁在该路径启用时让位，避免重复修改同一组指令。
- DSP 的 CPU mono FFT、Opus/PCM 转换、release fence 与 loader callhook 等在社区快照已有对应增强，继续使用社区版本。

## 构建与验证

### 行驶与区域切换卡顿

两个来源快照的 DirectStorage 调度器都存在跨队列阻塞：优先请求放不进剩余暂存空间时，即使其他队列的首个请求可执行，也停止派发。zlarp 改为单次扫描选出优先和可容纳请求，最多补位八次后等待在途请求释放空间，兼顾容量利用和大请求进展。diagnostics 增加补位次数报告；新增四项回归测试覆盖空闲容量、内存复制、防饿死、队列顺序及空闲时超大请求。旧代码在两个核心复现用例中失败，修复后通过。

已审查首次管线编译等待：部分等待用于保证一次性光照 / 天空等结果正确，不能直接取消。环境变量文档已纠正 `LARP_PIPELINE_WAIT_MS` 能“消除行驶卡顿”的表述；它只作用于符合条件管线的首次预算丢弃，后续仍可能等待。CPU 解压与后台编译争用尚无实机证据，不据此改动默认线程数。复现步骤和逐项调优见 [性能指南](performance-and-stutter.zh.md)。

### 命令

在 Windows 的 Visual Studio C++ 构建环境中执行：

```powershell
cargo build --release -p larp
cargo check --workspace --all-targets
cargo check --workspace --all-targets --features diagnostics
cargo test --workspace --lib --bins
```

本次使用已安装的 Rust `1.98.1-x86_64-pc-windows-msvc`，可将命令中的 `cargo` 写成 `cargo +1.98.1`。磁盘空间有限时可增加 `--config profile.dev.debug=0 --config profile.dev.incremental=false`，减少开发构建产物。

自动回归覆盖分辨率预算、XMA 读取锁隔离和环形缓冲、翻译目录完整性与占位符、UTF-8 / 中日韩显示列宽，以及原有工作区测试。原有标记为 ignored 的测试仍需专门环境或手动运行。

2026-12-06 验证结果：默认和 diagnostics 的工作区全目标检查通过；工作区 lib / bin 测试共 244 项通过、15 项忽略、0 项失败。release 优化构建位于 `target/release/larp.exe`，`--version`、`--help` 和简体 / 繁体的 `--lang … config` 启动检查通过。

未进行真实游戏启动、长时间音频播放、不同显卡补帧和超宽屏实机测试；编译和单元测试通过不代表这些硬件路径已实测。源码构建得到的 `larp.exe` 需要配合原有运行目录及第三方运行库使用，目录结构见 [安装说明](setup-and-quickstart.md)。

## 继续同步上游

后续更新应先记录两个本地仓库的新提交，再分别比较来源引用与新快照。优先按功能审查输入、补帧和分辨率代码，这些部分有不同的状态模型和互斥钩子，不宜直接覆盖。完成适配后执行上面的检查和测试。


## 2026-12-08：06c7b85 剩余 17 路径续整合

在本地主库继续处理原 16 个待适配路径和 1 个输入部分适配路径：16 个完成兼容适配，`settings/file.rs` 确认已有覆盖。固定区间全部 162 路径现为 127 个适配、16 个已有覆盖、19 个明确本地策略排除，待适配/部分适配路径均为 0。保留本地输入布局、稳定键与事务、前台窗口和集中光标模型；GNU ABI 源码/检查脚本已接入，GNU 工具链检查及实机验收未完成。历史 342 路径目录不代表全部历史差异已整合。

本次工作区测试 1,368 通过、0 失败、63 忽略，HLE 378 通过，PR 分组 18 项通过，diagnostics 全目标检查通过；当前树含保留的并行工作，不将测试数量增量全部归于本轮。未 fetch、提交或推送。详情及验证边界见 [整合记录](community-main-06c7b85-2026-12-08.md) 和 [逐路径清单](community-main-06c7b85-decisions.json)。

## 2026-12-10：larpcity/larp 新一轮兼容评估

社区来源现为 `https://github.com/larpcity/larp`，不再使用已被取代的 `gamingwithhomie/larp`。本轮先对比 `0f50bf7..30f036e` 的 2 个提交、6 个路径，再刷新到 `06a065e`，补评 `30f036e..06a065e` 的 3 个提交、4 个路径；当前轮次共评估 5 个提交、10 个变更路径。本地 `zlarp` 仍为权威实现，未提交或推送。

- **DualSense 灯条颜色输入：已兼容。** `LARP_DS_LIGHTBAR` 只有在去除可选 `#` 后为六个 ASCII 十六进制字符时才解析颜色；Unicode、符号、错误长度均安全拒绝，避免按字节切片造成 UTF-8 边界 panic。保留本地颜色配置语义。
- **DSP 卷积的非有限输入：已兼容。** NaN、正负无穷在进入 FFT 前按静音样本处理，保留同一块内的有限样本，并以多块回归测试确认输出有限且与等价静音输入一致。
- **诊断 F7/F8 键位让渡：已兼容。** F7 仅在 `LARP_CAPTURE` 实际启用帧采集时被诊断层取走，否则继续交给标题切换第一人称；F8 仅在 pass recorder 已启用时被取走。保留本地集中输入路由和训练器拦截顺序。
- **设置环境变量解析：已兼容。** 空值按未设置处理；非法值的警告现在列出当前设置实际接受的选择、数字范围和别名，同时保留本地帧率、输出尺寸与 DLSS-NR 扩展解析。
- **缓存提示类随活动设备切换：未整合，继续开放。** 社区实现依赖 ABC 导出类名重定向、生成多个 AS3 外观类并切换缓存类。zlarp 的提示路径通过重绘 GFx 图标资源和运行时输入映射工作，钩子覆盖电影地址与按钮格式化调用，没有可等价复用的 ABC 类重写机制。现有动态键帽不覆盖原始 AS3 资源链接类的缓存切换语义；直接移植会改变类定义和加载失败回退，尚无兼容性证明。
- **社区文档：不照搬功能承诺。** 新增的说明对应上述缓存类切换行为；本地待接入该行为后再决定是否更新用户文档。

验证：`cargo test -p larp-hle --lib` 通过（395 项通过、9 项忽略、0 失败），并通过 `cargo test -p larp-hle blank_environment_value_is_treated_as_unset`、`cargo check -p larp-hle --features diagnostics` 与 `git diff --check`。本轮未运行全工作区测试、游戏实机或控制器硬件验证。

## 2026-12-13：larpcity/main 续评
本轮又刷新至社区 `0c0e7088`。已按本地模型适配 DLL 搜索路径保护、`GetModuleFileName` 空缓冲防护、超宽数值环境变量饱和处理、DirectStorage 解压失败的文件身份诊断，并部分适配 shadow idle sweep 的锁外预算查询。保留本地 HostList/队列、pager 预算与释放模型、输入路由、GPU barrier 生命周期及 Windows 打包链；这些社区路径仍需逐项复核或目标硬件验证。累计历史差异远大于本轮审查范围，本轮不宣称全量社区差异完成。详情见 [本轮续评报告](community-main-1ecdb2e3-compat-2026-12-13.zh-CN.md)。`cargo check -p larp-gpu --lib` 与 `cargo check -p larp-hle --lib` 通过；GPU 定向测试仍被工作树中并行测试源码编译错误阻断。未提交或推送。
继续处理 `13c76577` 评估清单：社区 #3438 的 ownerless descriptor 再次请求第二机会已按本地只追加 backing file 和有界 RAM 驻留缓存适配，旧 ID 仍可从文件恢复；#6004 录制线程优先级确认本地已有等价且更完整的开关、F10 设置与 A/B 相位；#6124 BLAS slab hold 去重已按本地 FastSet 接入，逐 BLAS 的 range/offset 保持不变；#5928 warm manifest 已确认由本地完整 exe BLAKE3 指纹等输入覆盖；#6190 的误报 Wine UMA 启发式不符合本地策略，未移植。#3784 BCPack 快速解码评估后暂缓切换，因当前未跟踪的本地 SIMD/参考解码文件需先保留并完成 GDK 差分。待继续审查的 GPU 核心组为 #6200、#6195、#5982 三项；GPU 定向测试受工作树中并行源码的编译错误阻塞，结果见 [本轮续评报告](community-main-1ecdb2e3-compat-2026-12-13.zh-CN.md)。未提交或推送。

社区 main 已继续刷新到 `d951c502`。本轮把 D3D12 纹理维度、数组和 mip 上限，SGD5 长/非 ASCII 名称的边界安全解析，以及 PR patch-id 工具的原始字节处理接入本地；PresentX 跨队列 wait 行为因核心语义和本地 GPU 测试布局不同，先保留为待适配项。PlacedRT 分类测试不适配本地 manifest 结构，未把测试清单视为运行时功能。纹理 18 项、SGD5 8 项和 PR 工具 17 项定向测试通过。累计社区差异仍未全部评估，细目见 [最新社区兼容复核](community-main-1ecdb2e3-compat-2026-12-13.zh-CN.md)。本轮未提交或推送。
