# 社区 main 0d5e92c 兼容整合（2026-12-07）

本轮固定来源为社区 `eb85fe362f24b4c7379e20e68ad657e33910d0b6..0d5e92c06a7fc1be570585f40814d51d4bb549f2`，共 **43 个提交、92 个变更路径**。本地提交基线为 `65a71278ee95544f62e2ac135d325f4a8e495d35`，唯一权威仓库为 `E:/Sources/gta6/larp/zlarp`。

## 兼容适配

- bufobj/regions/finals 的 seqlock bounds、read-before-write/零 Arc 快路径、原地范围合并，indirect 分组 clamp、root constants 局部更新、RT 排序游标及 HUD/query/allocator 容量复用已接入。Indirect 保留本地 SPLIT=12 容量界限。
- 上传范围合并、有序不重叠复制/预排序 runs、提前 copy fence、alias 单次查找已适配。保留本地 extracted queue 与零分配 outside 游标，没有用社区队列整体替换本地生命周期。
- WDDM residency priority、零拷贝 pipeline catalog、共享 Arc GraphicsState/cached describe、rectangle fallback skipped 语义已接入。world-load retention 与 quad prewarm 默认关闭，前者还要求 render-phase hook 安装成功；保留本地 256 marks/十分钟边界及 RAM/commit guard。
- shader 翻译热路径与源级回归检查、1024 点安全标量 real-FFT 卷积已接入。社区声称的 wave32/wave64 翻译收益不是本地测量结果。
- NULL event fence wait 改为阻塞等待，完成值结算及唤醒避免锁内重入；XAsync 增加 per-queue work accounting/RAII 结算及 Terminate(wait) 等待。未执行的 mip 读丢弃时调用 landed(false)。旧存档 blob 读取失败不再当成缺失并丢弃迁移数据。
- live DualSense lightbar、USB haptics/gain、trigger strength 接入本地设置表、环境变量锁及导入导出事务。F10 对 held keys/pad 的释放等待有上限，漂移不当成数字按键阻塞；鼠标捕获增加菜单打开观测、焦点/挂起/地图及控制器优先保护。键盘、pad 临时缓冲复用保留本地输入路由。
- title memory 为提供给游戏的可选统计，**不替代复杂帧率面板的 RAM 工作集或 Commit**。六个开关接受显式 0/off；word 环境值统一 trim/校验。无 DXR 默认启动拒绝并给出 exit 78，tier 1.0 警告；绕过开关不提供缺失的 RT 功能。
- FG 自身 GPU list timing 接入；本地 frame pacing、Streamline/OTA/DLL 能力门槛保持。旧 shader-replace 目录过滤只识别已知目标三元组，显式/Unicode/自定义 target 路径保持兼容。
- 本地 ZIP 日志已有 create_new、碰撞重试和失败清理，保留现有实现。离线 tools/measure 工具及测试已接入；MFG、DXR、可选性能设置文档按本地行为改写。

## 多语言遗漏修复

十语言（de/en/es/fr/pl/pt-BR/ru/tr/zh-CN/zh-TW）每种新增 **47 个键**：17 个 DualSense 入口/选项键，以及复核发现的 **30 个性能面板标签、说明、颜色、位置与大小键**。每份 catalog 现有 750 个消息键；保留现有本地翻译和占位符。

性能面板本来已有菜单入口，但缺少消息；此前“十语言已补齐”不能代表这些动态菜单引用已经覆盖。本轮先增加实际 LAYOUT/STARTS 引用检查，测试以 `missing menu translation: look.section.panels` 失败，再补齐十语言后通过。该测试与既有全 catalog 完整性/排序/占位符检查共同覆盖动态菜单键。

面板说明按本地 Off/Small/Medium 模型重写，不照搬社区 large panel/全屏缩放承诺。社区仍有 29 个键没有按原名复制：键盘驾驶、二态输入选择、vehicle section、预设及分享菜单使用不同本地布局/命名空间；本地逐键预设、集中输入和 `settings.share.*` 事务消息继续保留。缺少社区同名键不直接等于缺功能，也不作为完整 PR 分支等价证明。新键及这 29 个差异键的确切名称见机器清单。

## 完整树差异及历史范围

[逐路径处置清单](community-main-0d5e92c-decisions.json) 比较本地基线完整导出（616 文件）、社区旧完整导出（554 文件）、社区新完整导出（566 文件）与本轮候选。按 no-renames 路径联合集记录存在性、CRLF→LF 文本哈希/原始二进制哈希及本轮变动，生成文件不纳入候选。

92 个新变更路径逐项处置。未改动的历史差异标记为沿用旧评估，**未声称本轮重新逐行或实机验收所有历史差异**。历史 ownerless 有界 RAM/磁盘记录、逐键预设/设置分享事务、飞行/解谜输入、extracted queue、受限 RT barrier/5120 patch 按[历史记录](historical-compatibility-2026-12-07.md)、[补齐记录](compatibility-completion-2026-12-07.md)和[v1.2.3 复核](community-v1.2.3-coverage-2026-12-07.md)保留。磁盘记录增长、驱动内存峰值、跨进程编辑最终 rename、别名/池化及硬件布局验证仍是既有边界。

本地组合工作树含其他并行工作；启动/打包、分辨率、窗口、帧率/输入探针等未作为本轮整合整体提交。重叠文件从本地已提交基线提取本轮净修改，另用独立源码候选验证。社区 README/发布渠道不覆盖本地入口。

## 验证

- 独立候选：`cargo test --workspace --all-targets --features diagnostics --target-dir F:/zlarp-historical-compat-target`，**901 passed / 44 ignored / 0 failed**。
- 同一候选：`cargo build --release -p larp --features diagnostics --target-dir F:/zlarp-historical-compat-target` 通过；Release `--version` smoke 通过。不宣称无警告构建。
- `tools/measure` unittest：59 项，**58 passed / 1 skipped**；跳过项依赖可选 jsonschema，未把跳过算作通过。
- 较早实际组合工作树测试为 **952 passed / 52 ignored / 0 failed**，早于最终键盘/菜单翻译调整；仅为辅助诊断，不替代最终独立提交证明。并行 shader lowering probe 的源清单测试也已修复，但 probe 及其 source-inventory 配套修改仍留在本地未提交范围。
- 本轮未重跑启动/打包测试（对应入口为并行工作），未运行 ignored D3D12/NVIDIA 用例、游戏、真实 USB/蓝牙手柄、Wine、长时间内存或性能 A/B。构建通过不证明 GPU 顺序、实机输入或性能收益已验收。

日志哈希、43 个提交及全部路径处置见机器清单。PR 评估页更新本轮 main 功能覆盖；原 04:07 GitHub API 清单未重新采集，不改变 CI/review/mergeability 的历史含义。

## 社区提交范围

- `73cc417` queue: test that suspend returns once the flights have landed (#1531)（integrated-with-local-context）
- `de9b9cd` xmem: count the title's own memory (opt-in LARP_TITLE_MEMORY=title) (#1491)（integrated-with-local-context）
- `3d1a55a` fix(ziplogs): avoid overwriting diagnostic archives (#1317)（retain-existing-local-implementation）
- `f9ea03c` docs: MFG Unlocker setup with the Streamline backend (#396)（adapt-local-documentation）
- `71db814` fix(xgamesave): a save blob that cannot be read is not lost moving the old layout (#1760)（integrated-with-local-context）
- `a8d0dee` chore(tools): tools/measure/analyze.py, a redacted report of one measurement run (#1645)（integrated-with-local-context）
- `e81f3a0` perf(gpu/bufobj): lock-free per-heap bounds fast path, read-before-write releases, and zero-Arc in_one (#1537)（integrated-with-local-context）
- `9a11900` perf(gpu/regions): lock-free seqlock fast paths for owned, execute-read, and graphics-heap queries (#1526)（integrated-with-local-context）
- `81f6c0e` perf(gpu/indirect): eliminate per-thread global atomics and CAS retry loop in argument clamp shader (#1477)（adapt-to-local-model）
- `6308c71` perf(gpu): set tiered WDDM residency priorities to prevent VRAM eviction stalls (#1450)（integrated-with-local-context）
- `3bf768c` gpu: limit root constant updates to the changed word range (#1065)（integrated-with-local-context）
- `73c684b` perf(gpu/heapfeed): coalesce contiguous copy-queue regions, stack-first outside(), and lock-free metadata (#1602)（adapt-to-local-model）
- `0db921c` perf(gpu/finals): per-class live seqlock bounds, zero-alloc probes, and in-place interval merge (#1566)（integrated-with-local-context）
- `1045aa3` gpu: skip overlap sorting for ordered disjoint copy batches (#1066)（integrated-with-local-context）
- `ea831c5` gpu: stream preordered copy runs without building an index vector (#1073)（integrated-with-local-context）
- `9dd912d` fix(gpu): do not let a stale target\<target>\shader-replace win over the build output (#586)（adapt-to-local-model）
- `0402057` perf(gpu): signal copy fence immediately after submission uploads to overlap with prep (#1161)（integrated-with-local-context）
- `b217c7e` perf(gpu): look up a mapped view's aliases in one pass (#1926)（integrated-with-local-context）
- `174ff25` core: a shared reader for word-valued environment variables (#2017)（integrated-with-local-context）
- `32fbe23` settings: live DualSense light bar & USB haptics controls in F10 menu (#1326)（adapt-to-local-model）
- `e18ef2a` feat(gpu): opt-in keep of world-load pipelines (LARP_KEEP_WORLD_LOAD) (#967)（adapt-to-local-model）
- `54f922c` fix(pipeline): read LARP_KEEP_GRAPHICS_PIPELINES trimmed and warn on other values (#1932)（integrated-with-local-context）
- `2cf1ff7` fix(input,settings): prevent F10 close from wedging input on drift/held keys (#1254) (#1315)（adapt-to-local-model）
- `111bb0d` perf(gpu/pipeline): zero-copy catalog parsing and shared GraphicsState with cached describe() (#1997)（integrated-with-local-context）
- `0a1635a` fix(gpu/pipeline): treat passed-over rectangle fallback as skipped, not refused (#2066)（integrated-with-local-context）
- `7c0dde2` card times: frame generation's own lists (#1137)（adapt-to-local-model）
- `3c6e3f7` test(gpu): run places_are_the_lists on native Windows NVIDIA only (#2047)（integrated-with-local-context）
- `018661f` feat(input,settings): add live PS5-style DualSense trigger intensity (Strong/Medium/Weak/Off) (#1672)（adapt-to-local-model）
- `5eb9796` fix(gpu): keep debug frame telemetry from initializing D3D12 (#2013)（integrated-with-local-context）
- `a8b3526` gpu: read LARP_D3D12_DRED=0 and five more set-means-on switches as off (#1441)（integrated-with-local-context）
- `6f89c27` fix(gpu): stop on a GPU without DXR, warn at tier 1.0 (#1720) (#1830)（integrated-with-local-context）
- `63b25ff` perf(dsp): 1024-pt safe scalar real-FFT convolution in chad.dll (#1824)（integrated-with-local-context）
- `19d6bdb` feat(gpu): opt-in quad mask variant prewarm (LARP_QUAD_PREWARM) (#970)（adapt-to-local-model）
- `d30dae3` perf(gpu/rt): scan instance tables with sorted cursor (#2167)（integrated-with-local-context）
- `d4e012a` perf(gpu): reuse HUD scissor buffer (#2166)（integrated-with-local-context）
- `13e71fe` perf(gpu): retain closed query vector capacity (#2159)（integrated-with-local-context）
- `09f9439` perf(gpu): retain command allocator list capacity (#2158)（integrated-with-local-context）
- `ba76d6f` perf(input): reuse PlayStation pad state buffer (#2152)（integrated-with-local-context）
- `56e9807` perf(input): avoid temporary vectors when polling keyboard (#2151)（integrated-with-local-context）
- `1a28577` fix(gpu/fence): block on ID3D12Fence::SetEventOnCompletion(NULL) (#2201) (#2215)（integrated-with-local-context）
- `dc8fb7b` perf(shader): cut translation thread-seconds by 27% (wave32) and 34% (wave64) with bit-exact hot-path fixes (#2233)（integrated-with-local-context）
- `21c1c03` fix(hle/dstorage): notify mips::landed(false) when dropping unrun mip reads (#2231)（integrated-with-local-context）
- `0d5e92c` fix(hle/xasync): track per-queue work and honor XTaskQueueTerminate wait (#2194) (#2217)（integrated-with-local-context）
