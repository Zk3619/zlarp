# VODKA v0.6.3 性能改动与 zlarp 兼容评估

日期：2026-12-12  
比较基线：VODKA `8c65543`（v0.5.5）→ `b419376`（v0.6.3）；zlarp `0d829ed` 加当前未提交工作树。  
范围：GPU 提交、draw/descriptor、shader 编译、纹理流式传输、资源驻留和 pipeline 预热。此文是源码差异评估，没有运行游戏或 A/B。

上一轮局部分析：[绘制命令、Shader 与上传优化差异](vodka-unported-draw-shader-upload-analysis.zh-CN.md)。本文扩展到 VODKA v0.6.3，并按当前 zlarp 工作树重新校正覆盖状态。

## 结论

这轮 VODKA 更新的性能重心从单次 draw/shader 降指令，转向**降低纹理流式加载与场景转换的停顿、减少显存/系统内存峰值、把 pipeline 工作移出 gameplay 热路径**。zlarp 当前工作树已经有 GPU mip detile、纹理保留与显存压力回收、alias pool/residency 优先级、warm pipeline manifest、drawn-pipeline 保留和编译内存门控等同领域实现。因此不能把这些功能简单列作 zlarp 缺失，也不应再次整套移植。

新一轮值得继续做源码级适配评审的差异集中在：

1. **draw list 内重复 buffer view 的缓存**：VODKA 在 list 生命周期中缓存转换后的 byte view/slot。zlarp 的 `State::view_entry` 当前仍会分配单 view slot、创建/持有资源并调用 `readable`；周边的 table/root/descriptor cache 不是同一个缓存。优先级高，像素风险低，但必须核对 descriptor 更新、heap epoch 和 list reset 的失效规则。
2. **上传 arena 与 heap 的共享、预建和保留策略**：VODKA 让 arena 由单一生产者创建、保留 spare 并提前 refill，也能串行化每类 heap 的增长并预建 upload heap。zlarp 当前 texture event queue 只有一个 arena，耗尽时创建替换 arena；placed-buffer heap 则允许多个并发创建，未见同等的 arena spare/refill 或 heap-growth-ahead 策略。它们可能减少资源密集场景的分配等待，但也会增加峰值内存和驻留容量。
3. **异步 residency**：VODKA 可让只读纹理初始保持 nonresident，再经 paging queue 使其驻留并令使用它的队列等待。zlarp 当前 `residency.rs` 主要设置 WDDM priority；未发现同类 `EnqueueMakeResident` 流程。此差异或可移出创建线程的同步等待，但需检查 queue wait 与 texture 首次使用间的依赖。
4. **DStorage 解压缓存**：VODKA 在 0.6.2 新增 inflate cache；当前 zlarp 的 DStorage 模块目录未发现同名缓存实现。它针对重复压缩数据的 CPU 工作，适合先核实请求键、缓存上限与命中率，再评估是否补入。
5. **sharded upload coalescer 与 draw byte-view cache**：这两项在 zlarp 都没有找到同构实现。前者可能减少小 copy，但要求严格处理写入顺序及 owned ranges；后者有较低的画面风险，需先证明 list/heap 内的 slot 复用有效。

submit-ahead 则不是明确缺口：zlarp `host::late` 已将 submission 送到独立 lander thread，并维护自己的 queue order/fence/flight 生命周期。它和 VODKA 的 `submitahead.rs` 是不同架构，不能据模块名/实现不同断言 zlarp 没有该优化，也没有直接移植 VODKA 队列的必要。

GPU detile、纹理 heap compaction、alias/tiled heap、分层 residency、pipeline warm manifest 和 drawn-pipeline 保留已在 zlarp 当前代码或本地文档中有对应实现。direct VRAM write 只确认存在相邻的 GPU-owned/write-combined 上传路径，尚未证明与 VODKA 的 direct-write 协议等价。已有覆盖的项目应记为**已有覆盖或策略不同**；后续更重要的是检查 zlarp 的正确性修复、限制条件和长期内存行为，而不是重复移植。

VODKA 的 HLSL 替换、OceanDrive froxel 改动、Frame Warp、DLSS 输入尺寸对齐属于画面/呈现路径变更，不纳入“不破坏画面质量”的性能整合。VODKA 0.6.3 的 DLSS 16 像素对齐是反射线条修复，不是通用性能优化。Wave 4 的一部分 shader/RT 优化已在 VODKA 后续提交中被显式 revert，不能按历史提交列表误报为当前有效优化。

## 版本增量与用户可见目标

VODKA 从 `8c65543` 到 `b419376` 快进了 122 个文件（32,907 行增加、3,510 行删除）。这个总量包含启动器、输入、翻译、发布流程和多语言内容；不能用文件数或总代码行数代表性能优化规模。对当前目标相关的有效改动如下：

| VODKA 版本/改动 | 直接针对的问题 | 性能机制 | 视觉/正确性约束 |
|---|---|---|---|
| 0.6.0 Wave 1–3：alias pool、heap sizing、texture compaction、DXIL shedding | 场景切换和纹理堆压力 | 复用稀疏/别名堆；压力达到阈值时搬迁仍有价值的 mip，并丢弃可重建项；缩减 pipeline DXIL 常驻 | heap mapping 与 copy queue 顺序敏感；回收必须尊重 fence、资源存活和 budget。DXIL shedding 可能增加之后的 shader/pipeline 重建 CPU 工作 |
| 0.6.0 Wave 2/6：direct VRAM write | upload copy 与同步成本 | 让部分上传直接落到 GPU 可见内存，减少 staging/copy | CPU/GPU 并发可见性、映射页与 post-cut 时序要求严格；有后续竞态修复，需按最终代码评估 |
| 0.6.0 Wave 4：shader/RT 调优 | 特定 shader 延迟和 RT 负载 | LDS barrier、wave/load、RT 构建调整 | **部分内容随后由 `d29b40a` revert**；不可作为 v0.6.3 仍启用的净变化。逐个对照当前文件和 revert 后状态 |
| 0.6.0 Wave 5：`LARP_SUBMIT_AHEAD` | CPU 端命令提交停顿 | FIFO 工作队列提前提交已准备的列表 | 保序、依赖 fence 和 shutdown drain；不改变 shader 数学，但错误可造成资源提前释放/帧次序变化 |
| 0.6.0/0.6.1：arena/heap 预建与复用、异步 residency | 纹理流式尖峰时的资源创建/驻留等待 | 共享 upload arena、spare/refill、串行 heap growth、upload heap 保留；只读纹理通过 paging queue 异步驻留 | 降低同步分配等待的同时可能提高常驻/峰值内存；queue 必须在资源首用前等待 residency |
| 0.6.0 Wave 6B / 0.6.1：GPU mip detile、纹理 streaming | 纹理上传 CPU 峰值与瞄准/战斗卡顿 | 适用格式走 GPU compute detile；保留近期解码纹理、回收/上传更少阻塞渲染线程 | 输出字节应与 CPU detile 精确相等；线程切换要保证资源状态和 copy queue 同步 |
| 0.6.0 Wave 7：heapfeed backoff、线程优先级等 | upload worker 争用 | 睡眠退避、CPU 调度策略和更适当的编译设置 | 调度依赖硬件/系统；属于调度适配，收益不能外推到所有机器 |
| 0.6.0：drawn/shadow pipeline preload | cutscene 或进场时 PSO 尚未准备 | 加载前预热已出现的 draw、shadow-caster 与阻塞 compute pipeline | 增加启动工作和驻留内存，需受 RAM/commit headroom 限制 |
| 0.6.2：纹理缓存、DStorage inflate cache、descriptor/pipeline 内存 | 瞄准 zoom 和重复流式读取；缓存/分配压力 | 复用近期纹理解码结果；复用压缩流 inflate 结果；减少 descriptor/pipeline 侧不必要分配 | VODKA changelog 报告一次 11 次 zoom 测量中最慢帧中位数 62.8→45.1 ms；这是 VODKA 单机测量，不是 zlarp 收益预测 |
| 0.6.3：DLSS 反射 tile 对齐 | 特定反射表面线条 | 恢复缩放输入尺寸 16 像素对齐 | 画面正确性修复；不得作为性能差异合并 |

## 与 zlarp 当前代码的覆盖判断

判断基于当前 zlarp 工作树，而非只看 `HEAD`。工作树已有 233 个改动/新增路径，覆盖多项此前进行中的兼容开发；本文没有修改这些文件。CodeGraph 索引已因磁盘满而停止自动同步，变更文件以磁盘源码和仓库内既有文档为准。

| 能力 | VODKA v0.6.3 | zlarp 当前代码 | 判断 | 下一步 |
|---|---|---|---|---|
| Draw buffer byte view 缓存 | list 内以 heap、descriptor 内容、view 类型为 key 复用已创建 slot | `draw.rs::State::view_entry` 仍分配 slot、`make_held`、`readable`；未见同构 per-list map | **确认存在差异** | 先梳理 descriptor epoch/内容变化、heap reset、resource hold；再设计本地实现。可能减少 CPU/view 创建次数，不改渲染数据 |
| 低层 byte-offset view API | VODKA `byteviews.rs` 通过 `ID3D12Device15::TryCreateShaderResourceView` 在支持设备上按 byte offset 建立 view | zlarp 已有同名 `byteviews.rs`，也调用该 API，并提供设备不支持时回退和 4 GiB 安全处理 | **已有覆盖，名称易混淆** | 与上一行的 draw 缓存分开记录；避免重复移植 |
| Upload arena spare/refill | 单一创建者、spare arenas、余量达到四分之一后后台 refill；可选 upload heap reserve | zlarp `texevents::Queue` 只有当前 arena；空间不足时在锁外创建替换 arena并释放旧者，未见 spare pool/refill；`heaps.rs` 在短缺时直接创建，未见增长预热 | **确认策略差异** | 可先评估只读 upload arena refill 和 heap reserve；加预算/上限，避免多个大 arena 增加峰值内存 |
| Heap growth serialization/ahead | `LARP_HEAP_GROW_ONE` 为每类 heap 串行创建并可提前创建 upload heap | zlarp `heaps::take` 在池锁外创建 heap；注释明确允许两个并发 miss 各自创建 | **确认策略差异** | VODKA 的串行化可减少突发重复分配，但会让竞争者等创建；要比较并发分配行为，避免盲目套一把全局锁 |
| Async texture residency | 只读纹理创建为 nonresident，paging queue 发起 `EnqueueMakeResident`，graphics/compute 队列等待 fence | zlarp `residency.rs` 当前设置 resource/heap priority；未发现 `EnqueueMakeResident` 或同类 paging-fence path | **确认策略差异** | 有降低创建时驻留等待的潜力；先确认纹理首用、回收与设备移除的同步处理 |
| upload 小写入分片与 gap bridging | 8 个 producer shard、sequence 顺序、受限 gap/span 聚合 | zlarp `heapfeed.rs` 有 safecopy、cards-owned 区间及严格连续 copy coalesce；未见相同 shard + gap snapshot 合并 | **策略差异仍在** | 需要按 zlarp epoch/ownership/队列模型重做；不要照抄 gap 常量。性能是否值得需看 copy 数与 P99 CPU submit |
| GPU mip detile | VODKA `detile_gpu.rs`，部分格式走 compute，超限/不支持时 CPU fallback | zlarp 有 `detile_gpu.rs`，`mips.rs` 调用 GPU detile；代码注释明确包含 VODKA/LarpCity 适配，且有字节对照测试 | **已有覆盖** | 关注后续同步和异常回退差异；不再重复迁算法 |
| texture heap compaction / budget response | 显存接近目标或超目标时压缩 heap、转移/释放 mip | zlarp `mips.rs`、`texheap.rs`、`cardmem.rs` 有 pressure-gated compaction 和统计 | **已有覆盖，策略不同** | 检查压力阈值、资源保留上限、低预算显卡和长时间往返区域的峰值；不直接换成 VODKA 阈值 |
| tiled/sparse alias pool 与 residency | VODKA 支持 sparse alias-pool，配合资源优先级 | zlarp `poolheap.rs`、`regions.rs`、`residency.rs` 已有 alias pool、`LARP_ALIAS_TILED` 和 tiered priority 开关 | **已有覆盖，保留本地策略** | 特别保留 Wine/NVIDIA fallback 和当前默认值；不要复制 VODKA 默认硬件开关 |
| Direct VRAM writes | VODKA 有 `heapfeed/direct.rs`、`shadow/objdirect.rs`，随后继续修 post-cut、memcpy 顺序和 epoch race | zlarp 有 GPU-owned range/copy stream/安全读写和 alias pool 路径，但这不证明与 VODKA direct-write 协议等价 | **部分覆盖/不可判定等价** | 若继续评估，先对照时序协议及修复提交，不以“都有 direct/alias”作等价结论 |
| Submit-ahead FIFO | VODKA 新增 `submitahead.rs` 与 `LARP_SUBMIT_AHEAD` | zlarp `host::late` 已将 submissions 送到独立 thread，维护 `QUEUE_ORDER`、flight 与 fence 状态；实现和 VODKA 结构不同 | **已有同领域覆盖，策略不同** | 不移植第二套提交线程；若后续要比性能，只量阻塞分布、等待时间与队列深度 |
| DStorage inflate cache | VODKA 新增 `larp-hle/modules/dstorage/inflate_cache.rs` | 当前 zlarp DStorage 模块没有同类路径 | **候选缺口** | 先根据重复读取率、压缩输入身份和内存预算评估；若 cache key 不稳定或命中低则不做 |
| Warm pipeline manifest / drawn PSO retention / commit guard | warm start、drawn/shadow-caster 提前物化、受 RAM/commit 控制 | zlarp 已有 warm manifest、draw history、`DONE_WAITERS`、commit headroom 与 worker cap | **已有覆盖且策略更贴合本地架构** | 比对具体的 blocking dispatch 和 shadow-caster 预热集合，若现有覆盖不足再补小范围缺口 |
| Barrier merge / scoped RT UAV barriers | 减少冗余 host barrier 调用 | zlarp 有自有 `barriers/`、RT barrier dedup 和状态模型 | **很可能已有部分覆盖** | 逐点检查 D3D12 state transition/cross-queue visibility；差异不能仅靠 barrier 数判断安全 |
| Shader guarded-select / Wave 调优 | v0.5.5 已有 guarded-select 修复；v0.6.0 Wave 4 一些后续被 revert | zlarp 有自己的 bitcode simplification、CFG/IR pass、lane-pair lowering、by-hash LDS 规则 | **不应继续按“缺少整套 guarded-select”处理** | 用当前 VODKA 最终源码对照 zlarp 现有 pass 语义；只把确切缺失的、可证明等价的规则列成独立候选 |
| OceanDrive froxel/HLSL 替换 | 新增替换 shader / include | zlarp shader replacements 独立，且文件集不同 | **排除** | 属于着色内容/特定游戏修正，无法用源码声称画面无损 |
| DLSS 尺寸对齐 | v0.6.3 恢复 16 像素对齐修反射条纹 | zlarp 有本地 DLSS 输入尺寸策略 | **画面正确性差异，非本轮性能迁移** | 单独做兼容性问题处理，不能只按耗时取舍 |

## 评估说明

**“同名文件”不等于“同一功能”。** 例如 zlarp 的 `byteviews.rs` 已提供 D3D12 byte-offset view API，但 VODKA draw 缓存的 `byte_views` 是另一层优化：把重复 descriptor→host view 的转换结果缓存在 list 中。前者已覆盖，后者仍有差异。

**“路径都存在”也不等于“同步/生命周期等价”。** zlarp 的纹理流式处理和 direct upload 已有本地实现，但 VODKA 0.6.x 后续专门修了 copy queue、alias-pool tile mapping、post-cut 和 epoch race。需要确认这些约束在 zlarp 的 queue/fence/epoch 模型中由哪段代码承担，不能只看功能名。

**性能报告需按证据分层。** VODKA 0.6.2 changelog 给出同一台 PC、同一 DLSS Quality 设置下 11 次 zoom 的最慢帧统计，是有用的上游动机；它不能直接预测另一 fork、GPU、driver、缓存状态或游戏版本的效果。源码结构只能支持“可能减少某类工作”的判断，不能支撑 zlarp FPS 提升百分比。

**画质保持要求更严格。** 缓存、队列和减少重复 descriptor 创建在正确实现下不应改变 draw 数据；代价是生命周期/顺序错误会造成闪烁、设备移除或 stale resource。纹理搬迁需保证字节一致。shader lowering 和 HLSL 替换则会触及输出像素，除非逐规则证明语义等价并检查渲染结果，否则不作为默认兼容移植。

## 建议顺序

1. 先审 per-list draw byte-view 缓存：定义 cache key 与失效边界，确认能复用的是同一 host heap/descriptor slot；避免覆盖 `State` 中现有 held-resource 与 staged descriptor 规则。
2. 接着评估 texture upload arena spare/refill 与 heap-growth-ahead。优先做资源上限和分配时延分析，再选一个可控子路径；避免提高长期显存/RAM 占用。
3. 对 async residency 评估首用等待、paging queue fence 与设备移除处理；不把 priority tagging 当作异步驻留的等价实现。
4. 审 DStorage inflate cache：统计真实重复输入、构造缓存 key 和上限策略；若当前游戏请求没有可复用输入，收益不成立。
5. 对 heapfeed sharding/gap bridging 做本地数据分布分析；若 gap 大多为零或目标区间常与 GPU-owned ranges 相交，保持当前严格连续合并更合适。
6. submit-ahead 记为已有本地实现、待性能对照而非迁移缺口；GPU detile、compaction、priority、pipeline preload 进入“对照后修补”状态。
7. shader/HLSL/DLSS 变化另案处理。此次未运行 A/B 或游戏；画质等价和运行时收益尚无新证据。

## 证据与边界

- 用户提供的 `git pull` 输出：`8c65543..b419376`，v0.6.0–v0.6.3 tags，122 files changed。
- VODKA `CHANGELOG.md`：0.6.0 texture/heap/pipeline 目标；0.6.2 zoom 11-run frame-time 统计与 DStorage/内存调整；0.6.3 DLSS 对齐说明。
- VODKA 关键提交：`ec760fe`, `505b2e6`, `3fa131b`, `5803249`, `c0014e1`, `ddc2baa`, `682ed12`, `ab873b8`, `88d765f`, `3db3d95`, `a3afc7a`, `bc10254`, `b419376`；`d29b40a` 是需要纳入的 Wave 4 revert。
- zlarp 当前文件的对应线索：`crates/larp-gpu/src/draw.rs`、`byteviews.rs`、`heapfeed.rs`、`detile_gpu.rs`、`mips.rs`、`texheap.rs`、`poolheap.rs`、`residency.rs`、`heaps.rs`、`texevents.rs`、`host.rs`、`pipeline/make.rs`、`pipeline/manifest.rs`，以及 `crates/larp-hle/src/modules/dstorage/`。
- zlarp 工作树仍有大量未提交修改；本评估只新增文档，没有改动源码，也没有运行测试或游戏。CodeGraph 同步因空间耗尽而停用，本次对当前代码的判断来自工作树直接读取；若后续继续做源代码修改，应先恢复索引或重新核实目标文件。
