# larpcity/larp main d951c502 兼容整合复核（2026-12-13）

## 比较范围与结论

社区比较端为 `larpcity/larp` 的 `community/main`，本次刷新到 `d951c502431b375af64004b2dd7a458cd4943c01`。固定历史锚点 `459db1396fe1703265add4bccf81753bbd016c0c` 至该版本共有 1,826 个提交、579 个变更路径（238,662 行新增、65,084 行删除）；上一轮锚点 `13c765778177491a6a3c258f8d1987c9b680edba` 至当前有 56 个变更路径（7,405 行新增、477 行删除）。这些数字描述 Git 差异规模，不表示所有提交或路径均已逐项审查。

**结论：尚未完成全部社区变更的逐项评估与兼容整合。** 本报告记录近期新批次的代码级对照、接入和未接入原因；不能把它解读为累计 579 个路径或 1,826 个提交全部完成。zlarp 的工作树是唯一整合目标，所有既有并行改动均予保留；本轮未提交或推送。

## 上一刷新批次：`1ecdb2e3` → `13c76577`

本轮新增的 4 个提交按其实现边界分别处理，没有按整文件替换社区 GPU/优化器文件：

| 社区提交 | 评估与本地处理 | 验证及剩余边界 |
|---|---|---|
| #5590，`9e562c07`：GFX10 `v_dot4_i32_i8` / `v_dot4c_i32_i8` | 已在 `crates/larp-shader/src/emit/lower/dot.rs` 增加独立 lowering，并从本地 `integer` 路径接入。VOP3P 依照 `op_sel` / `op_sel_hi` 组成 32-bit 操作数；VOP2 使用旧目的寄存器作累加值；只接纳无 clamp、negate、omod 修饰的形式。利用精确的 signed-byte 浮点乘加，避开目标 AMD 驱动对 packed dot 指令常量权重的错误 lowering。 | 新增精确性边界测试覆盖所有 65,536 个有符号字节乘积和极值累加；`cargo test -p larp-shader --lib emit::lower::dot::tests::signed_byte_float_products_and_accumulator_are_exact` 通过。完整 shader lib 套件 164 通过、5 忽略；该套件是在新增单测前运行，新增测试另行通过。尚无对应游戏 shader fixture、DXIL 反汇编对照或目标 AMD 卡运行验证。 |
| #6203，`db0d228a`：type-`0x1a` record-set 的 16-bit 容量保护 | 未接入运行时 hook。上游实现有精确 build hash 与指令字节检查，且默认关闭；但仍需假设 record-set 字段布局、push 大小和 kill/compact ABI，回调无法锁住标题原始 push，并会在探测到第二线程后永久停用该地址的整理。社区说明要求先做 retail 长会话验证。直接激活会把实验性原生状态修改引入运行路径，zlarp 当前也没有等价的所有者/共享 set 协议。 | 上游单测只验证模型和 mock set，不验证 retail 可执行文件上的 ABI、并发时序及 compact 后消费者引用。保留为实验性待评估项；先需用对应 retail build 采集前后 count/used、校验 compact 后 walk，并确认锁及 generation 生命周期，再讨论 opt-in 接入。 |
| #5978，`36b33a35`：opt-in DXIL LICM（bit 256） | 未移植。上游补丁与 HOIST（bit 128）、GUARDED（bit 512）共享 pass 调度、effect 分类、CFG/phi/preheader 更新和 shader-opt 位图；当前 zlarp `opt.rs` 只有 `DEAD/FOLD/REUSE/FACTS/LOADS/FIXED/FIRST`，优化位图仍为 127。本地工作树另有未跟踪的 `opt/guarded_facts.rs` 并行改动，暂不覆盖或擅自接线。 | 上游有 loop、潜在 trap、discard、写入与 read-only SRV/CBV 等定向单测，但其 `127`/`383` A/B 不可直接证明与 zlarp 当前优化器组合同义。需要先确定本地并行 guarded-facts 的归属，再按单独 bit 重做移植和 A/B、validator 测试；当前默认路径不变。 |
| #3624，`13c76577`：FSR FG 的 FidelityFX DX12 proxy swapchain pacing | 未替换。zlarp 已有 FidelityFX FSR FG SDK context/dispatch（`fsrfg.rs`），但 present 侧采用本地 `dlssfg` / host / queue 生命周期，没有社区的 proxy swapchain pacing 链。社区变更同时改动 `fsrfg.rs`、`dlssfg.rs`、`host.rs` 与 overlay 统计；本地这些文件有未提交并行改动。 | 这会影响 swapchain create/resize/present、生成帧节奏和 teardown；编译通过不足以证明一致。需要在 AMD 原生 Windows 上验证 FSR 2x 的实际 presents、resize、Alt-Tab、切换 FG、device removal 及退出回收，才能决定逐接口适配。 |

本轮代码改动仅为 #5590 的 shader lowering 与测试以及本报告和索引更新。完整社区历史仍有此前表中未完成的 optimizer、GPU 资源生命周期、缓存、崩溃转储、CI 和文档评估项。

## 本轮确认的兼容接入

| 社区变更 | zlarp 处理 | 验证与边界 |
|---|---|---|
| #4383，`b2014581`：重定位扫描按 `SizeOfImage` 限制 PE 读取 | 已按本地 `relocate::layout` 结构适配。对 PE 头、可选头、目录数量、可执行节、异常/重定位目录和 DIR64 槽位做边界检查；没有替换整个重定位实现。 | `cargo test -p larp-loader --lib`：35 通过、0 失败。新增畸形偏移、截断可选头、越界目录/节和目录计数测试。 |
| #4913，`9670f4c6`：XAsyncSchedule 任务绑定到调度时的调用 | 已接入。排队任务持有对应 `Call` 的 `Arc`，运行时核对 AsyncBlock 当前仍映射到同一调用；取消后复用同一块不会让旧任务执行新调用的 `DoWork`。拒绝或丢弃任务时回收所有权引用。 | 接入后 `cargo test -p larp-hle --lib` 曾通过：488 通过、9 忽略、0 失败。随后补了两项直接针对块复用和被拒任务回收的测试；当前完整测试命令在编译依赖时被并行修改的 `crates/larp-gpu/src/overlay.rs` 阻断（数组声明长度 6、初始化长度 5），因此这两项新增测试尚未执行。 |
| #6198，`a6fb249f`：汇总无效环境变量覆盖提示 | 当前 zlarp `settings.rs` 已保留汇总式警告，并覆盖有效值接受、无效值回退及分辨率回退路径。 | 本轮 HLE 套件中的对应设置测试通过。 |
| #6248，`342140d2`：XG 零格式 1D tiling 探测 | 当前 zlarp 已有该探测兼容路径和回归用例。 | 记录为已接入；不据此推断其他 XG 路径全部等价。 |
| #6214，`b0cef1a4`：正常退出时清除 Safe Mode 标记 | 当前工作树已有独立 `safe_mode.rs`，并接入预加载退出路径；崩溃恢复标记逻辑也保留。 | 当前改动来自本地工作树，按现有状态保留；本轮未单独运行应用构建。 |
| #6267，`3771517c`：避免每次 DirectStorage 文件读取都查询长度 | 已由本地读取路径覆盖。zlarp 的 `dstorage::reader::read_exact_at` 使用共享 overlapped 句柄做定位读取，不在每个请求前调用 `metadata()`；短读按 EOF 处理。 | `cargo test -p larp-hle --lib modules::dstorage::reader::tests`：2 通过、1 个吞吐基准忽略。 |

## 最近刷新后的额外差异（`a6fb249f` → `1ecdb2e3`）

刷新发现 14 个提交、41 个路径（7,266 行新增、4,483 行删除）。其中只有上表 #6267 经代码路径核对为本地已有等价覆盖；其余变更没有被这次刷新自动合并。初步按功能风险归档如下，尚不宣称完成逐文件评审：

- **需要代码级对照和回归**：#6200 提前提交 heap copy；#6195 reaper 准入上限和无尺寸资源退场；#5982 wave-uniform descriptor join。
- **需要验证本地约束是否允许采用**：#6236 菜单预热期间保持可操作；本地 Condvar 队列、BUSY/worker 计数和 Wine 栈预留与社区执行模型不同。
- **流程或测试变化**：#5593 Windows 启动器代码页读取（社区 `.bat` 与本地 PowerShell 启动链不同）；#1589 堆栈快照文档；#4959 CODEOWNERS/PR guardrails 文档与流程；#2960 shader 测试覆盖。保留本地发布策略，仍需按仓库政策核对。

最近这 14 个提交横跨 host、heapfeed、descriptor、list、pipeline、RT、shader 和格式解码；其中多份文件正有本地工作树改动。未做逐项三方语义审查前，不以整文件替换方式吸收这些改动。

## 本轮续评：描述符驻留与录制线程优先级

| 社区变更 | zlarp 处理 | 验证与剩余边界 |
|---|---|---|
| #3438，`0d8cd4ec`：再次请求的 ownerless descriptor 获得 FIFO 第二机会 | 已适配到 `descriptor/ownerless.rs` 的有界驻留缓存。RAM 命中用每条目的原子位记录再次请求；插入时，每个被标记的旧条目至多轮转一次，然后淘汰未再次请求者。只追加 backing file 与单调 ID 保持不变；被逐出缓存的旧 ID 仍从文件读取，不回收 generation 或令槽位失效。 | `cargo check -p larp-gpu --lib` 通过。已新增缓存边界测试，检查容量保持、近期条目获一次第二机会及机会消耗后的淘汰；测试命令因并行工作树里的 DLSS、sampler、texheap 和 pipeline 测试代码共 26 个编译错误未能运行。该改动只优化驻留命中率，不宣称解决磁盘增长、generation 回收或 I/O 失败等其他 ownerless 生命周期问题。 |
| #6004，`79a3a467`：标题录制线程提高到 HIGHEST | 已由本地 `LARP_OPT_RECORD_PRIORITY`、F10 性能设置及首次 list reset 接线覆盖；实现会记住每线程原优先级，支持会话 A/B 相位，并且只恢复本层实际提高的线程。保留本地测量后默认开启策略（可用 `0`/`off` 关闭），不照搬社区本轮 opt-in 默认。 | 本地线程优先级测试和测量记录见 `docs/resolution-output-vs-stage-2026-12-09.zh-CN.md`；上游约 3.6 ms 的 benchmark 不是本机复测。未重新测量本轮并行工作下的性能。 |
| #6124，`559c45bc`：BLAS `live_parts` 去重共享 slab buffer | 已在 `crates/larp-gpu/src/rt.rs` 按 buffer COM 地址使用本地 `host::FastSet`，只为每个唯一 buffer 保留一份 COM 引用；每个 BLAS 的实例表、offset、range、lease 和 span 仍逐项保留。避免原流程对所有 BLAS 克隆 COM 引用后再排序去重。 | `cargo check -p larp-gpu --lib` 通过，rustfmt 与 `git diff --check` 通过。新增共享 slab 两 BLAS 的边界测试；GPU lib 测试仍被并行源码中 DLSS、sampler、texheap 和 pipeline 的 26 个编译错误阻断，因此测试尚未执行。未在真实 D3D12 workload 测量 AddRef/Release 或构建时间收益。 |
| #5928，`63302cab`：warm manifest 覆盖 pipeline/shader source 与 build 配置 | 代码级核对后确认为本地已有等价且身份更严格的覆盖。zlarp 的 `pipeline/manifest.rs` 将当前运行 exe 的完整 BLAKE3、translation settings、shader replacement identity、静态 sampler identity、D3D12 runtime 模块、影响 pipeline 的环境变量、驱动与 cache 目录都纳入 manifest 身份。exe digest 已覆盖构建时 feature、target、profile、rustc flags、Cargo.lock、着色器和 pipeline 源码的实际编译结果；无须再增加社区手写源文件清单/build.rs 身份字段。 | 本地 `Parts::identity` 单测逐项翻转身份输入；`exe_hash` 读取当前 exe 的全部字节。完整 GPU 测试仍受前述并行测试编译问题影响；此项判为已有覆盖，不作重复移植。 |
| #6190，`1ecdb2e3`：提取 Wine UMA 启发式并一次性提示误判退出方法 | 本地没有社区的 Wine DXGI dedicated/shared 数值启发式或对应的 `is_uma` 状态，因此仅移植纯谓词/警告不会补足本地功能。该阈值会把部分 4 GiB AMD 独显也判成 UMA（社区将其保留为已知误报）；本地不引入该猜测。 | 视为本地策略差异，不接入误判 heuristic。若需要 Wine UMA 调优，应先基于实际 adapter/driver 数据设计显式选项或更可靠的能力检测，并在 AMD APU 与独显上验证。 |
| #3784，`9791c96c`：以 fast-bcpack crate 替换 BCPack decoder | 本地保留单体 Rust decoder、线程本地 scratch 和 `IDENTITY` 对解码器/表格的缓存身份绑定；工作树另有未跟踪的 `bcpack/avx2.rs`、`bcpack/bc7_fast.rs`、`bcpack/reference.rs`，均按用户要求保护。社区 crate 声称支持更多合法 BC1/BC4 流，并修复 BC7 dictionary 对齐，同时改了截断/尾随字节语义及 decoder store identity。由于当前并行 decoder 文件未跟踪且未接入，不能安全用社区文件替换或覆盖它们。 | `cargo test -p larp-formats bcpack` 通过：2 项通过。它们只覆盖 scratch 复用与 BC7 字典索引对齐，不覆盖社区提交提供的各格式 GDK digest、#1855 BC1/BC4 流、截断输入和尾随字节行为。暂不移入依赖或改写 decoder；下一步先明确并行未跟踪 SIMD/参考实现的来源与预期，再以跨格式 GDK 样本做差分。 |

## 仍未完成或选择延期

| 社区变更/功能组 | 状态与取舍 | 需要的下一步 |
|---|---|---|
| #3732，`aad14254`：纹理 `read_late` 与并发释放时恢复上传队列字节 | 已按本地 arena 队列适配。reservation 前复核状态仍为 `Reading`；按 reservation 所在 epoch 撤销字节；drain 清零时推进 epoch，避免旧读取 settle 扣到新批次。 | `cargo check -p larp-gpu --lib` 通过。新增 epoch 计数单测尚未运行：`cargo test -p larp-gpu --lib upload_accounting_tests` 被多处并行修改的 GPU 测试源码编译错误阻断（DLSS、samplers、texheap、pipeline blobs/created 等）。未做 GPU 压力验证。 |
| #6234 / #6235，`e180dc90` / `2fac2bf2`：阴影 ray query 共用与全局 float atomic CAS 循环压缩 | 暂缓。属于替换 shader 和同步/数值路径变化，社区结果不能证明本地替换 shader、lowerer 与驱动组合等价。 | 做 DXIL/IR 语义比对，并在目标 GPU 上核验图像、原子结果和性能后再决定。 |
| #6148：Wine 下低于 16 GiB 提高共享 alias pool 驻留优先级 | 不改本地策略。本地 alias sharing/residency 开关、阈值和资源回收模型不同；本地历史决策将 10 GiB 以下作为不同场景条件。 | 需要按显存预算、Wine 与原生路径分别采集峰值和长时间复用数据。 |
| #6202：shader cache 元数据复用与后台持久化限流 | 本轮未逐项比较本地缓存锁、写回和 cache identity 行为，不能标为等价或已接入。 | 对照实现和并发写回/退出边界单独评估。 |
| #6188：延迟崩溃转储时保留异常数据 | 本地工作树包含独立 crash dump 及崩溃处理改动，但本轮未完成与社区新生命周期语义的逐路径对应。 | 对照异常线程、延迟任务、卸载与进程退出顺序补充核查。 |
| `#6196` GFX10 IR 构建、`#4316` 直接写 DXIL bitcode、`#4871` 手写 ray-query TMin、`#6127` DLSS tile 限制、#6204 RT AS copy 顺序等 GPU/着色器修复 | 本轮只确认提交存在，未完成针对本地不同 shader/queue/resource 生命周期的逐项审查。 | 按功能分别对照 IR、替换 shader、D3D12 状态与设备移除行为，不以社区测试通过代替本地硬件验证。 |
| CI、Radicle mirror、发布和文档 | 本地 GitHub 工作流、PowerShell 发布链和本地文档已有并行差异；未整树覆盖社区配置。部分 CI/文档变更尚未逐文件评估。 | 按仓库维护策略逐项核对，保护本地授权、触发条件和发布目标。 |

此前列出的推荐设置、外部 FG/OptiScaler、天气/FOV/HDR、多语言、输入、session watch、alias residency、shader/build/heap/DirectStorage 等历史功能组，状态仍按 [zlarp 整合说明](zlarp-integration.md) 和 [rc.4 覆盖评估](community-rc4-coverage-2026-12-11.zh-CN.md) 中的具体范围认定。旧清单的“已接入”只说明对应功能范围，不表示社区 main 的后续全部改动已覆盖。Nintendo 静态提示渲染和别名解析也只覆盖对应提示链，不表示社区动态提示切换、全部输入/控制器路径都已兼容。

## 最新续评：`13c76577` → `0c0e7088`

本轮将 31 个新提交按改动边界复核；部分上游合并提交只带入 CI、文档或大功能分支，不能用一条“低风险”结论覆盖整批。zlarp 是 Windows 优先的本地实现，仍以本地队列、资源生命周期、输入路由和打包链为准。

| 社区变更 | 本地处理 | 验证与边界 |
|---|---|---|
| #2027 `7553af89`：限制 `LoadLibraryEx` 搜索路径并修复 `GetModuleFileName` 空切片 UB | 已适配到本地模块映射：标题/伪模块优先由本地映射处理，宿主 DLL 限于裸 DLL 名或直接 System32 路径并强制 System32 搜索；空指针/零长度缓冲区不构造非法切片。 | `cargo check -p larp-hle --lib` 和 HLE 库测试通过。没有覆盖未受支持的任意文件句柄加载情形；外部模块行为仍由 Windows 负责。 |
| #5858 `e9975a11`：超宽数值环境变量饱和而非回退默认 | 已接入共享十进制饱和解析，并分别应用于 DirectStorage 等待、pipeline cache 保留上限和 shader 参数；保留本地 `LARP_SHADER_OPT` 默认全开策略。 | core、shader 和 HLE 对应测试通过；GPU 测试构建受工作树既有测试源错误阻塞。 |
| #4955 `49c242ad`：DirectStorage 解压失败日志补文件身份 | 已适配：只有解压路径取得已验证的文件 ID 后，日志才输出转义 basename 与文件大小；早期参数失败和 memory source 不解引用/输出文件字段。 | HLE 新增路径组件测试；`cargo check -p larp-hle --lib` 通过。 |
| #6291 shadow idle prune，`0c0e7088` / `389ef420` | 部分适配：内存压力和显存预算查询移出 `LOOSE` map 锁，并独立尝试清理失效 `CARDED` 弱引用。保留本地逐项 retire 与 fence 生命周期；未引入社区的批量 16 MiB 释放。 | `cargo check -p larp-gpu --lib` 通过；尚无并发 map / 长时压力测试。 |

## 最新续评：`0c0e7088` → `d951c502`

| 社区变更 | 兼容处理 | 验证与边界 |
|---|---|---|
| #6288 D3D12 texture dimension / mip 限制 | 已整合到本地 `Layout::new`：按 1D、2D、3D 各自限制轴尺寸、数组层数和完整 mip 链。与本地并行 detile 分带优化不冲突。 | `cargo test -p larp-formats texture::tests`：18 项通过。 |
| #4255 SGD5 非 ASCII 名称解析及 #558c483d 长名称/歧义修正 | 已整合严格 ASCII 首选、UTF-8 回退、前一记录边界和歧义拒绝；保留本地 shader 记录和解压接口。 | `cargo test -p larp-game sgd5::tests`：8 项通过，覆盖长名称、非 ASCII 和连续记录边界。 |
| #6280 PR patch-id 工具字节保持 | 已整合：GitHub diff 以原始字节传输，明确校验 Git 版本和多 patch-id 输出；匹配时用退出码 3，报告说明不检测部分重叠及二进制内容。 | `python -m unittest test_patch_duplicates.py`：17 项通过；本地调用方检索未发现依赖旧的“匹配仍返回 0”行为。 |
| #6286 PresentX 的等待越队修复 | 已评估，暂不移植。社区把强制越过未满足 wait 的行为限制在发起 PresentX 的队列；本地队列释放与 PresentX 还叠加本地诊断计时和不同测试布局，需把跨队列顺序回归用例移植到本地测试结构后再改核心队列语义。 | 本轮未对 GPU 核心队列运行测试；保留现有行为，作为明确未整合项跟踪。 |
| #6300 / #2926453d PlacedRT pipeline source 分类 | 未移植测试清单行：社区的 `crates/larp-gpu/tests/pipeline_sources.rs` 在本地不存在，本地 manifest/构建审计路径不同；PlacedRT 属于运行时 heap 分配能力，不能仅凭分类标签宣称覆盖。 | 未改变本地 pipeline 或 placed resource 行为。 |

本轮相对 `0c0e7088` 的净代码差异为 11 个路径；其余累计变化已记入历史审查段，不由这 11 个路径代表。社区 #6286 等功能组仍有明确延期项。
| #6100 Linux screensaver inhibition 与启动/打包入口 | 未移植。当前 zlarp 没有社区 `linux/common.sh`、`linux/run.sh` 和 screensaver inhibitor 的产品运行链；`linux/` 仅有本地测试与配置样例。 | 这是 Linux launcher/runtime 功能组，不是可直接接入现有 Windows 应用的独立补丁；需单独建立并验证完整 Linux 运行入口。 |
| #2416 HostList::list7、`keep_pipeline` 单锁和 TLS SentObjects | 未移植。社区改动跨 HostList 缓存、pipeline 保活、draw 与线程局部提交集合；本地使用不同 HostList / 引用退役 / list reset 生命周期，文件也有并行本地改动。 | 需分别对照并发录制、提交顺序、list reset、PSO 保活和对象退役后再决定；不能整文件套用。 |
| #3890 radial wheel positional unit-disc selector | 部分覆盖，未确认逐项等价。本地已有 wheel 队列、鼠标直连相机与 radial-wheel 状态缓存，但集中输入映射及本地设置解析与社区不同。 | 尚未确认对角线位置、扇区边界、菜单焦点、控制器共存及释放行为等价；相关输入路径保持开放。 |
| #6271 pooled texture zeroing / barrier refactor | 未宣称整合。社区变更涉及资源池新借出时的清零、Enhanced Barrier 状态以及清零后的同步顺序；本地已有不同的 barrier/texture pool 工作树改动。 | 需按 alias reuse、format/subresource、写后读、队列 fence 和 GPU validation 层分别比较，并运行本地硬件压力测试；本轮不覆盖并行 barrier 源码。 |
| #6282 UMA pager share / WDDM local budget | 未移植。社区改动将 UMA dedicated-memory 门槛替换为 WDDM local/system budget，并将自动预算下限提高到 2400 MiB；这会改变 pager 对 UMA 的实际占用上限。 | 本地只在显卡类别、预算可用性和用户显式 `--stream-budget` 的条件下调低池预算；不能把经验性更高下限当作无风险修复。需要 UMA/APU 设备上验证预算边界、拒绝重试与画面资源加载。 |
| #6276 release-after-lock（owned slab / MIPS） | 未移植。释放移出锁的安全性取决于本地 waiter、Arc/COM 所有权、回收队列与设备移除时序。 | 需要锁序和并发释放专项对照；GPU 构建通过不能证明释放时序等价。 |
| #4573 placed committed RT 与 #6277 shader package audit | 未完成逐项对照。RT 路径跨 D3D12 heap placement、barrier 和资源别名；本地另有并行 shader audit 工具工作。 | RT 需在硬件上验证 placed heap 对齐、池化复用和 AS/UAV 同步；audit 需与本地工具的提取身份和差异判定逐项比对。 |
| #2669 duration parity / hard-link-safe report comparison | 待评估。本地 `tools/measure` 正在并行修改且有未提交改动，无法在本轮安全判定输出命名、原子替换和报告窗口逻辑已等价。 | 后续对照持续时间筛选、硬链接写入及失败时保留报告的行为，再运行本地 Python 测试。 |
| #14621 `fix runtime-only manifest array length` | 当前本地 manifest 使用不同的固定字段模型，没有该提交修正的同形数组初始化。 | 判为无直接代码对应；不能由此推断 manifest 其他身份字段等价。 |
| #6012 `v_mbcnt_lo` hardware test determinism | 本轮不移植测试改动。当前本地 shader hardware-test 文件没有同名测试场景，且本地 shader test builder 已分化。 | 上游改动是消除单一 GPU 测试的跨波写竞争，不改 shader runtime lowering；应在本地建立对应硬件夹具时直接保证 lane 0 独占输出。 |

## 验证与环境

- `cargo test -p larp-loader --lib`：35 通过、0 失败、0 忽略。
- `cargo test -p larp-hle --lib`：490 通过、9 忽略、0 失败；包括两项新增 XAsync 回归测试。
- `cargo test -p larp-hle --lib modules::dstorage::reader::tests`：2 通过、1 个吞吐基准忽略。
- `cargo check -p larp-gpu --lib`：通过。GPU 定向测试命令受多处并行测试源码编译错误阻断；错误涉及 DLSS 符号、samplers、texheap 和 pipeline 测试，不在本轮改动范围。
- `cargo test -p larp-hle --lib file_name_tests`：本轮针对 DirectStorage 文件名日志路径运行；见命令结果。完整 HLE 套件在本轮早先通过 493 项、9 项忽略；新增日志测试随后单独执行。
- `cargo test -p larp-gpu --lib`：仍不能完成编译，工作树并行 GPU 测试源码有 26 个既有错误，涉及 DLSS preset、samplers、texheap、pipeline retry/created 测试；不得把该阻塞归因于本轮库代码。
- 应用层 Windows 构建此前因缺少 `clang-cl.exe` 失败；本轮没有把它记为成功。
- 没有进行真实游戏、D3D12 压力、特定显卡/Wine 对照或完整工作区构建验收。
- 构建目录确认为本仓库的 `E:\Sources\gta6\larp\zlarp\target`；最近检查 E 盘剩余约 7.8 GB，没有发生磁盘空间不足，因此没有运行 `cargo clean`。

