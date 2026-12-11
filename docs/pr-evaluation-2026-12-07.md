# 社区 PR 评估清单更新（2026-12-09／10 交接）

本次 Search 目录采集完成于 **2026-12-10T00:00:34.4544422+08:00**：社区开放 PR 由 12-08 下午 **648** 增至 **959**（已过 **900+**）。当前仓库为 [larpcity/larp](https://github.com/larpcity/larp/pulls)，仓库 ID 仍为 `1484590534`。以下数字描述本次保存结果，不代表之后的实时计数。

本工作区权威树为 `E:/Sources/gta6/larp/zlarp`，本地 HEAD `79fab8a`。社区功能同步文档已写到 `f9d8aee`；更早「已适配止于 `bcbd0f1`」的叙述仍作历史基线。**本轮只刷新开放 PR 计数与轻量编号／标题目录**，未采集 Git PR head／补丁／SHA-256，未跑 `pr-groups` 全量分组，未以本任务名义暂存／提交／推送。

## 权威文件

- **2026-12-10 rc.3 累计功能补齐**：源码比较基线更新到固定 `e142346`，推荐设置、外部 FG/OptiScaler、HDR、session watch、输入路径及 11 种语言的接线、结构性差异取舍和验证边界见 [本轮兼容整合报告](community-rc3-compat-2026-12-10.zh-CN.md)。这些变更位于未提交工作树；本次不刷新下述 PR 目录、计数或逐 PR 审阅结论，也不以功能单元测试代替真实游戏验收。
- [开放 PR 轻量队列](pr-open-queue-2026-12-09.md)：**959** 项（编号／标题／时间；文首含维护边界与最新采样）。
- [结构化目录](pr-inventory-2026-12-09.json)：**2037** 项 Search 合计口径（开 959／合 479／关未合 599）；`open_prs` 含 959 行元数据。
- DLSS 覆盖裁定：[dlss-pr-compat-2026-12-08.zh-CN.md](dlss-pr-compat-2026-12-08.zh-CN.md)（**不因开放数膨胀自动重开已收口项**）。
- RR／NR 状态：[rr-nr-kickoff](rr-nr-kickoff-2026-12-08.zh-CN.md)、[RR 门槛](dlss-rr-investigation-gate-2026-12-08.zh-CN.md)。
- 性能结构分析（非逐 PR 覆盖）：[hotspot](performance-hotspot-mining-2026-12-08.zh-CN.md)、[shader](performance-shader-layer-2026-12-08.zh-CN.md)、[原生 4K 60 方向](performance-native-4k60-directions-2026-12-08.zh-CN.md)。
- 旧文件名跳转：[12-08 stub](pr-open-queue-2026-12-08.md)、[12-07](pr-open-queue-2026-12-07.md)、[12-07 inventory](pr-inventory-2026-12-07.json)。

原始旁注见本机 [采集目录](../../pr-refresh-2026-12-09/metadata.json)。

## 相对 2026-12-08 下午快照

- 开放 **648 → 959**（Search `incomplete_results=false`；分页采完时总数曾自 956 微涨至 959）。
- 自该快照 UTC 时刻起：新建仍开放约 **375**，关闭约 **140**（时间窗查询，与净增 +311 不是同一集合运算）。
- 社区 main tip `ceab5d1ce13d` — ziplogs: take controls.ini from the settings.ini folder too (#3593)。
- 最新开放采样见队列文首（含 #4796／#4794／#4715／#4737／#4749 等）；**未**对本轮 300+ 新建项做优先级初筛或补丁审阅。
- Search 单查询结果上限 **1000**：当前开放 959，再涨需分片查询；维护约定见 [backlog-maintenance](backlog-maintenance.md)。

## 评估策略（900+ 开放）

- 继续以 **社区 main 固定 tip 的功能子集适配** 为主线，不以「扫完全部开放 PR」为完成定义。
- DLSS／FG／RR／NR／XeSS／MAKO 等大功能以对照表为准；标题含相关词不等于待移植。
- 正确性／生命周期／安全边界类窄修复优先于大包性能与仿真栈。
- 分组工具与旧逐项补丁队列仍是辅助；**旧 open 数不得冒充今日计数**。

---

## 历史记录：2026-12-08 下午快照（648 开放）

以下为 12-08 下午原文摘要；开放 PR 现状以本文件开头与 [2026-12-09 队列](pr-open-queue-2026-12-09.md) 为准。当时声称的 648 逐项补丁队列／完整 inventory 未保存在本工作区（仅留 stub）。

# 社区 PR 评估清单更新（2026-12-08 下午）

本次固定目录采集完成于 **2026-12-08T15:27:43.644105+08:00**：社区开放 PR 由中午 **618** 增至 **648**。当前仓库为 [larpcity/larp](https://github.com/larpcity/larp/pulls)，仓库 ID 仍为 `1484590534`。以下数字描述本次保存结果，不代表之后的实时计数。

本工作区权威树为 `D:/Projects/Rust/zlarp`。社区已适配记录仍止于短 SHA `bcbd0f1` 的历史叙述；**本轮刷新评估材料并把今日 DLSS／性能文档中的 PR 裁定补进清单**，未以本任务名义暂存／提交／推送。

### 当时目录（历史）

- 当时链接的逐项队列/inventory 现为 stub；请用 [2026-12-09 队列](pr-open-queue-2026-12-09.md) / [inventory](pr-inventory-2026-12-09.json)。
- 当时全目录口径 **1587**（开 648／合 418／关未合 516／未知 4）；开放优先级初筛 **P1 126／P2 472／P3 50**。
- 开放 **618 → 648**；新建仍开放 36；离开开放集 6；主线 tip 当时为 `37fa8a2be594`。

## 补齐：DLSS 对照表 → 清单（纠正过时「延期」）

中午队列曾把 **#3157／#3190／#3384** 标成延期；今日对照表与代码落点已收口，清单改为：

| PR | 清单标签 | 说明 |
|---|---|---|
| #3157 内置 NR | **local-compat** | 默认关；见 dlss5.md |
| #3190 NR HDR10 | **local-compat** | 默认关；bridge |
| #3384 Apex ANR FG | **local-compat** | opt-in；自备 DLL |
| #3376 | covered-by-3384 | 勿并行整包 |
| #3414／#1371／#3140／#3369／#2650／#3362／#3479／#2480／#3452／#2686／#3241 等 | local-compat／covered | 见对照表 §2–§5 |
| #2422 XeSS／#601 MAKO | 本轮已兼容 | id 6／7；硬件／Proton 验收仍缺 |
| #1034 DLSS-D Wine | 非主线 | Wine 优先链接；正式 RR 走 NGX 13（`dlss-rr`） |
| #2018／#2546／#3430 | 刻意不做／工具 | 见地基 §5 |

**RR 已接线**（F10／`LARP_UPSCALER=dlss-rr`，NGX 特征 13）。评估时勿把「标题含 DLSS」自动当成待移植。

## 下午新建 PR 定向（节选）

- **#3472** AMD XeSS 大包：硬件门控，拆分评估，勿与现有 FG 混并。
- **#3480** 帧率 uncap／>60：对照本地帧时钟后再移植。
- **#3471／#3527** 输入：扳机提示一致性；未收到 up 时释放按键。
- **#3517／#3518** 安全边界：dstorage u64 求和、blob 指针防护 — 优先。
- **#3469／#3470** DStorage workers／IO 模式：合并测 IO。
- **#3497／#3510／#3505／#3482** 性能／着色器簇：同负载测量，勿单凭分配或 lowering 宣称 FPS。
- **#3524／#3496** UI／分玩家存档：低优先级另册。

## 仍开放的高优先级非 DLSS 候选（延续）

#2434 pager 溢出、#2438 FG 超时／Signal、#2469 commit guard、#3438 kept view、#2572 DXBC signature、#3231 6GiB stream budget、#3434 Nsight 生命周期、#3527 鼠标 up 丢失 — 适合先于大包性能项。#3033 已在上游 main 历史中；#3429 backport 需去重。

## 社区 main 相对本地

本地历史适配止于 `bcbd0f1` 的叙述仍有效为「未宣称已追上当时 tip」。当时 tip `37fa8a2be594`（12-09 刷新时 tip 已为 `ceab5d1ce13d`，功能同步文档另见 `f9d8aee`）。中午比较的 large-ahead 结论仍成立：应做完整树差异，而非假设只差三提交。该下午轮未构建／未运行游戏。

## 多语言与显示边界（延续）

设置／面板／输入提示／超分补帧／翻译候选继续逐项多语言审查义务。性能面板保留 **RAM GB 与 Commit GB 两行**。


---

## 历史记录：2026-12-07 晚间快照（565 开放）

以下为晚间快照原文摘要；开放 PR 现状以本文件开头与 [2026-12-09 队列](pr-open-queue-2026-12-09.md) 为准。当时声称的逐项队列/inventory 未保存在本工作区。

# 社区 PR 评估清单更新（2026-12-07 晚间）

本次固定目录采集完成于 **2026-12-07 20:37:21 北京时间**：社区开放 PR 已由您提到的 557 增至 **565**。当前仓库为 [larpcity/larp](https://github.com/larpcity/larp/pulls)，原 `gamingwithhomie/larp` 已重定向；仓库 ID 仍为 `1484590534`。GitHub 分页与 Git refs 分时采集，以下数字描述本次保存的结果，不代表之后的实时计数。

唯一权威代码仓库为 `E:/Sources/gta6/larp/zlarp`，固定 HEAD `9f4c01d148873159f41e4c0b49f24a7e70145b71`，评估同时参考当前未提交代码；已适配社区 main 止于 `bcbd0f1`。本轮只刷新评估材料，保留并行源码、输入、启动和打包修改，未暂存、提交或推送。

### 当时目录与定向结论（历史）

- 当时链接的逐项队列/inventory 现已缺失；请用 [2026-12-09 队列](pr-open-queue-2026-12-09.md) / [inventory](pr-inventory-2026-12-09.json)。
- 当时优先级 **P1 26 / P2 504 / P3 35**；仅 10 项读完整补丁。关键结论已被上文“状态更新”表覆盖处，以 12-08 为准。
- 当时认为 main `45ea36ca` 仅超 `bcbd0f1` 三提交（#1716/#2392/#1717）；**该增量假设已被 12-08 的 217 ahead 比较推翻**，保留仅作历史叙述。

原始采集目录名中的 557 为当时任务标识；本机路径 `../../pr-refresh-557-2026-12-07/` 在本工作区亦不可用。

---

## 历史记录：04:07 快照及其后整合过程

以下为此前文件原文，包含后来分轮整合记录；其中“本轮”“当前”及计数均按各段记录时间理解。开放 PR 现状以本文件开头和新逐项队列为准。

# 社区 PR 评估清单更新（2026-12-07）

本次固定快照采集完成于 **2026-12-07 04:07:41 北京时间**。唯一权威代码仓库为 `E:/Sources/gta6/larp/zlarp`，本地提交 `c7ad72a1dbf1b954d3b0e7625dc61032721bb59d`，已兼容整合的社区来源止于 `0890fd3009923a129944a3ae8eff21adc47c72c7`。

上述 04:07 PR API 快照是清单采集阶段，随后本轮已将社区 main 固定至 `56e8ad0` 并进行兼容整合。来源、73 个源码路径、完整历史差异与验证见 [新一轮整合记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-56e8ad0-2026-12-07.md) 和 [逐路径清单](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-56e8ad0-decisions.json)。并行源码及用户明确排除的启动/打包工作保留，不纳入本轮源码提交。API 计数未在整合阶段重新采集，不将旧快照声称为当前 GitHub 状态。

## 数量与来源

- 本次公开 API 返回 611 个 PR：374 个开启、131 个已合并、106 个关闭未合并。
- 相比上一版 205 个开启项：新增 210，head 更新 80，head 未变 84；原列表中 38 项确认关闭，其中 11 项已合并、27 项关闭未合并。
- 原列表 #608、#615、#623 未出现在分页中，单项 API 也返回 404；更早历史项 #552 同样返回 404。四项均保留为“状态待确认”，不能推断已合并或删除。
- 合并三次历史评估后，完整目录共 **615 项**。开启项均保存 API 固定 head、比较 base、路径、完整 binary patch 和 SHA-256；80 项更新另存新旧 head 的完整树差异，不能将 rebase 全部算作新增功能。
- GitHub 分页并非原子快照，采集时间窗与 Git/API 身份见本地 `metadata.json`。GitHub 的合并状态与 zlarp 的功能覆盖独立记录。

本地交互报告位于仓库同级目录：[打开清单](../../pr-refresh-2026-12-07/index.html)、[完整逐项报告](../../pr-refresh-2026-12-07/评估报告.md)、[结构化数据](../../pr-refresh-2026-12-07/evaluation.json)、[采集元数据](../../pr-refresh-2026-12-07/metadata.json)。这些是本机审阅附件，不随本仓库发行；本文件及下列已提交兼容记录提供仓库内可追溯摘要。

## 五项历史延期结论更新

以下实现已存在于固定本地提交中，不再笼统列为“仍延期”。完整设计与测试边界见 [历史兼容整合](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/historical-compatibility-2026-12-07.md)。

- [#826](https://github.com/gamingwithhomie/larp/pull/826) ownerless FIFO/规范化：已有有界 RAM 与不复用磁盘行，旧软件 ID 不因 RAM 淘汰变成空视图。仅清除已知非活跃 union 字段。磁盘增长、I/O 与故障恢复仍开放；COM 身份去重不是覆盖证据。
- [#1109](https://github.com/gamingwithhomie/larp/pull/1109) 菜单编译优先级对应部分已有适配；更广的 burst workers 也已按本地 Condvar、RAM/commit 门槛、退场/重启与 Wine 栈策略实现。没有照搬社区线程数量，真实驱动峰值仍待测。不能以此宣称 #1109 是整个 burst 方案的来源。
- [#824](https://github.com/gamingwithhomie/larp/pull/824) 性能预设：已实现逐键备份事务、环境锁及手动/外部修改冲突检测；保存成功后应用。与外部编辑器之间最终 rename 的短窗口仍无跨进程内容 CAS。
- [#464](https://github.com/gamingwithhomie/larp/pull/464) RT barrier：仅在明确拥有资源的 AS 预处理边界缩小同步，保留其他全局顺序。PR 中 async sweep 等额外改动未因此算作覆盖；GPU 别名/池化压力验证仍开放。
- [#508](https://github.com/gamingwithhomie/larp/pull/508) 5120×1440/UI pool：已有构建哈希、原指令、code cave 和预算边界检查，未知构建拒绝。游戏画面、HUD 与标题布局仍待实机验收。

## 已提交的后续兼容适配

[社区 0890fd3 整合记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0890fd3-2026-12-07.md) 与 [逐路径处置清单](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0890fd3-decisions.json) 是下列功能覆盖的证据，均按功能子集记录，不声称完整 PR 分支等价：

- #1298/#1276/#1294：MFG 的实际 LUID、Ada/OTA gate、安全补丁、provider 最低能力与失败倍率钳制。泛用 winmm 身份识别仍开放。
- #1122/#1162/#1256：低 VRAM 预算、宿主 RAM floor、mip 与空闲上传 arena 回收。
- #1200/#1202/#1041/#1240：idle query、RT 读锁、depth-twin 不变量及逐项 recipe 解析；保留本地编译队列与预算策略。
- #1146/#1231/#1223/#1084：HDR 基底/UI 顺序、翻译面板宽度、CCD 选择、1px 鼠标捕获及本地窗口维护。
- #1018/#1045/#1199/#1272：controls 编码与不可读保护、实际配置路径打包、STALL 解析及相关文档。

后续已基于本地集中路由实现 Controls profiles、ADS sensitivity、walk scaling、双摇杆拖拽及当前有效绑定的动态提示；未知动画资源没有被完整覆盖。详见 [缺口完成记录](compatibility-completion-2026-12-07.md)。DualSense 持续输出、逐扳机效果与停止释放已在下述新一轮适配，真实硬件验证仍开放，不能由既有输入框架或单元测试推断实机覆盖。

## 社区 main 56e8ad0 本轮整合结果

来源由 `0890fd3` 前进到 `56e8ad0`，含 72 个提交、91 个变更路径；整合前实际工作树相对新社区的默认摘要为 251 项，禁用 rename 折叠后完整展开为 253 个路径。完整比较覆盖历史未整合差异，不只看新增提交。04:07 采集阶段的 `ed3d31d`（26 个提交）已被本次固定来源包含。

- #1080/#1250 Streamline 插件/model 路径、#982/#1046/#1023/#1009/#1036/#1438 配置解析、#983 行内注释、#1329 swapchain 重建、#1277 quad fallback、#1278 RT load hoist、#1279 可选 texture cache、#1492 queue suspend/resume、#1434 shadow pool 已适配。
- #1000/#1011/#1179 性能统计/面板已适配本地显示路径，补充 live/reset 行为；#1070 copy-span 和 #1291 CopyMemo 与本地描述符生命周期组合，后者仍显式选择开启。
- #840/#1285/#1380/#1617 DualSense 效果、晚连接/断开/退出释放、逐扳机 fallback 已适配；固定 RVA 钩子加构建及映像边界校验。USB/蓝牙手柄、游戏场景和强制退出仍待实机验收。
- v1.2.0 shader batch 与 #1587 write-watch 已接入并回归。#1576 最初仅接入 idle fast path；后续在基线游标实现上补齐 enqueue/extract 单锁与锁外重入回归，保留本地 extracted queue、fence 和紧急上限策略。
- #1458 后续补齐飞机/解谜拖拽、PC Profile 和输入释放兼容；#1563 后续实现语义键映射、逐键冲突、环境锁、备份保护及三文件恢复事务，均保留本地模型。五项历史延期的已有受限实现保留，验证缺口见整合记录。

上述是 main 固定快照的功能子集结论，不表示完整 PR 分支等价，也没有重新查询所有 PR 的 CI、review 或 mergeability。

## 开启候选的审阅深度与下一步

374 个开启项中：195 项范围初筛、14 项已读当前固定补丁、80 项新 head 待复核、83 项沿用未变 head 的旧评估、2 项核对已有兼容证据。上述分类互斥；“已读补丁”不代表完成本地调用路径审查、构建或运行。

已定向读取的 14 项及下一步：

- #1531：新增 ignored D3D12 suspend 测试；本轮 #1492 已适配，ignored GPU 用例仍需在实际 D3D12 环境运行。
- #1522：LEAVE_OUT 的可选 0x、规范化和去重；与本地解析及非法值策略核对。
- #1513：TLS Mine/HostHeap Drop 回收；必须证明析构顺序、全局锁与 fence 安全，不能替代 ownerless 软件记录方案。
- #1455：地图关闭后由窗口线程重获鼠标；需复现本地缺口并与已有定时维护协作。
- #1443/#1442/#1441：共享 switch 解析有重叠。本轮 `6ef5191` 已按 main 的 #774 适配单一解析器、缓存和设备初始化入口，未知非空值启用并警告；未因此宣称这三个完整 PR 分支均等价覆盖。
- #1440：统计读取不再隐式初始化 Host；先协调本地 host.rs 的并行修改，再拆出窄变更。
- #1422：Alt+Enter 持久化使用两态，不能覆盖本地窗口/无边框/独占三态模型。
- #1419：自旋 32→2048；需争用、CPU 和被抢占 writer 尾延迟测量，常量测试不能证明不卡顿。
- #1399/#1385：社区 BAT 的 UTF-8 读取和 LiteralPath；应核对本地实际 PowerShell 入口，保留用户排除的启动/打包改动。
- #1318/#1317：Windows Unicode 路径脱敏、ZIP create_new 防覆盖与竞争重试；需本地路径及失败清理/真实并发验证。

其余候选保留领域化验证要求与旧结论，不把机械路径/标记提取当作逐行语义审查。CI、review、评论线程和逐 PR mergeability 本轮未核查。

## 验证边界

04:07 清单采集阶段验证计数、head/补丁哈希、证据链接和离线页面筛选/分页，详见本地 [validation.json](../../pr-refresh-2026-12-07/validation.json)。该阶段未重跑 Rust；后续本轮源码适配已单独验证。

上轮 `568 passed / 24 ignored / 0 failed`、release 与 diagnostics 检查对应当时实际组合工作树，见 [验证记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0890fd3-2026-12-07.md)。它们不覆盖新社区 PR、后来并行修改或完整 PR 分支；ignored GPU 用例不算通过。实际 GPU、OTA DLL、手柄、长时内存、RT 别名及 5120 HUD 仍未验收。

后续 `56e8ad0` 独立源码候选：全目标检查、diagnostics 检查和 release 构建通过，测试 **658 passed / 30 ignored / 0 failed**。实际组合工作树为 682 passed / 30 ignored / 0 failed，两种范围分别记录，后者不能替代独立提交证明。详见 [本轮验证记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-56e8ad0-2026-12-07.md)。

本次 `ce2f5a9` 后的缺口补齐采用单独源码候选验证，不包含并行启动/打包/分辨率工作；最终结果见 [完成记录](compatibility-completion-2026-12-07.md)。本页 04:07 PR API 计数及审阅深度分类仍为原快照，不因功能补齐变成重新查询或全分支验收。

## 社区 main 6ef5191 性能整合复核

已拉取并适配 56e8ad0 → 6ef5191 的 29 个提交、47 个路径。#1549 保留本地 bounded backfill 防饥饿；#1640 quad 异步/常驻接入本地 commit guard；#1585 音频、#1436 3D 纹理、#1769 着色器分析、#1679 替换键、#1629 默认关闭的等待轮询，以及提交/回收热路径已适配。TAA 撤销自动关闭，九语言描述同步。详情和完整历史差异见 [本轮报告](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-6ef5191-2026-12-07.md) 与 [逐路径清单](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-6ef5191-decisions.json)。

此节记录固定 main 来源的功能适配；未重新获取 GitHub open PR 清单，不把此前 PR inventory 的采集时间或分支合并状态冒充本轮实时状态。实际游戏和硬件验收仍开放。

## 社区 main eb85fe3 新一轮兼容整合

社区由 6ef5191 前进到 eb85fe3：63 提交、63 路径。描述符锁/槽位释放、heap 缓存析构、对象空表快路径、shader cache miss 合并、NVIDIA 采样器顺序、XAsync 终止/结果竞争、输入及诊断已按本地模型适配；复杂面板保持 RAM 与 Commit 分行。部分采样器预热失败额外使用本次运行缓存键。俄语缺本地键而延期，社区 BAT/治理不覆盖本地。历史延期实现继续逐路径保留复核。

独立候选 772 passed / 32 ignored；本地组合树 814 passed / 36 ignored；两者 diagnostics 检查和 Release 通过。独立打包通过，本地并行打包因 window_topmost 未被启动脚本接受而失败，排除文件原样保留。详见[本轮报告](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-eb85fe3-2026-12-07.md)及[全历史差异清单](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-eb85fe3-decisions.json)。此前 PR API 快照不是本轮实时状态。

## v1.2.3 完整性更正

上述俄语延期、Polish 未接入及启动打包失败是当时状态，已被[完整性复核与遗漏补齐](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-v1.2.3-coverage-2026-12-07.md)更新。此前不能据此声称完整整合；本轮补齐十语言 catalog、英文复制的控制/预设说明、实际启动入口路径兼容与外置 MFG 查找，并修复打包失败。源码/独立候选/实际组合树和硬件验收范围见新记录。PR API 数量仍是原快照，未重采集。

## 社区 main 0d5e92c 新一轮兼容评估

`eb85fe3..0d5e92c` 的 43 个 main 提交、92 个变更路径已按本地模型评估与适配，含 #1531/#1491/#1317/#396/#1760/#1645/#1537/#1526/#1477/#1450/#1065/#1602/#1566/#1066/#1073/#586/#1161/#1926/#2017/#1326/#967/#1932/#1254/#1315/#1997/#2066/#1137/#2047/#1672/#2013/#1441/#1720/#1830/#1824/#970/#2167/#2166/#2159/#2158/#2152/#2151/#2201/#2215/#2233/#2231/#2194/#2217。

逐提交范围和保留项见 [本轮记录](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0d5e92c-2026-12-07.md)，完整树差异路径见 [处置清单](https://github.com/Zk3619/zlarp/blob/9f4c01d148873159f41e4c0b49f24a7e70145b71/docs/community-main-0d5e92c-decisions.json)。#1317 保留本地 create_new 的防竞争覆盖实现；#1602 保留 extracted queue；#967/#970 服从本地内存门槛；#1326/#1672 使用本地多文件设置事务并同步十语言；#396 的说明按本地 MFG 能力门槛修订。

本节更新 main 功能覆盖，不刷新 04:07 的 GitHub API 数量，也不把 main 中的功能子集视为整个 PR 分支等价。历史未整合差异仍逐路径列出；未在本轮改动的历史差异沿用原评估，没有冒充重新逐行验收。GPU、手柄、Wine、长时运行与性能测量仍开放。

本轮多语言复核额外修复 30 个性能面板动态菜单键，与 17 个 DualSense 键合计十语言各 47 个新增键；实际菜单引用回归先失败再通过。最终独立候选 Rust 901 passed / 44 ignored / 0 failed，Release 通过；性能报告工具 58 passed / 1 skipped。

## 社区 main 7203a1e 增量兼容整合（未提交）

本次 fetch 检出 `0d5e92c..7203a1e` 实际新增两个提交、9 个路径：#1442 的 GPU timing 关闭词修复，以及 #1675 的 Xbox PIX 事件解码、列表切分重放和等待队列标记排序。已适配本地 `RecentHolds` 测试构造并保留原有并行修改，补充环境变量说明。详见 [本轮记录](community-main-7203a1e-2026-12-07.md)。

#1442 在这一固定 main 版本中的 timing 修复已覆盖；这不将先前 #1443/#1441 的完整 PR 分支标为等价。PR API 数量和其他候选状态保持原快照。本轮按要求不提交、不推送，验证范围和实机缺口见本轮记录。


## 社区 main bcbd0f1 新一轮兼容整合（未提交）

`7203a1e..bcbd0f1` 的 17 个提交、31 个来源路径已按本地实际工作树评估。#2249/#2213/#2197/#2133/#2050/#2048/#2039/#2078/#2065/#1958/#2309/#2291/#2304/#2287/#2302/#2339 已适配；#2074 的 quad 追加修复与三个回归本地已有，保留本地实现，未重复添加。详情见 [本轮记录](community-main-bcbd0f1-2026-12-07.md) 和 [逐路径处置](community-main-bcbd0f1-decisions.json)。

#2309 的 21 对设置键同时接入旧配置迁移、导入别名重复检测和十语言键迁移，保留本地预设备份/环境锁/多文件事务；RAM 与 Commit 独立显示保留。diagnostics 实际组合树测试 1034 passed / 54 ignored / 0 failed，普通 GPU 401 passed / 35 ignored，普通全目标检查通过。没有 release 或游戏/硬件性能验收。

本轮未提交、未暂存、未推送；此前并行输入、启动和打包文件保留。完整当前树路径差异另存本机审计附件，历史未触及差异沿用原评估；不把路径枚举当作所有历史 PR 已重新审阅，也不刷新此前 GitHub API 快照及完整 PR 分支覆盖结论。

## 社区 main 4ec3d53 新一轮兼容整合（未提交）

固定来源 `9135afc..4ec3d53` 共 111 个变更路径。完整性按实际树差异和功能组核对，包含历史差异；不把路径数当作 111 项都应直接覆盖，也不刷新 GitHub PR API 数量。

- #5173 PE 导出 RVA 边界已加入本地解析器，`RVA >= SizeOfImage` 拒绝，边界内有效导出保留；新增三项回归。
- #4355 零字节 pipeline cache 项拒绝并重建；#4293 SOP 字段标量码与 VALU 目标字段按各自语义验证；#5280–#5292 本地测量报告解析已补充 ANSI 日志、signed HRESULT、设备移除/崩溃分类及 CSV 读取失败报告。对应代码和测试已经在本地工作树。
- #4912 XMA 上游提交恢复 i16 carry，丢失高幅度跨帧精度回归；本地保留 f32 carry 与响度压力用例。#5133/#5210 XGameSave 上游测试未替代本地 torn-manifest 检查及逐步崩溃恢复验证。
- shader CFG/bitcast、rayquery TMin、compile dedup、DXIL 大型优化和 DStorage drain 涉及不同的本地调用/生命周期与 GPU 行为；本轮没有以编译通过代替跨路径或实机等价证明，列为延期评估。社区新增 queue-report 辅助工具未并入运行时；PR groups 与本地审阅工具已有适配版本。

普通及 diagnostics 着色器测试暴露两处旧断言：aux 源码清单计数已按当前六项修正；`alike::find` 既用于核心分支分析，也用于按 shader 规则计入缓存指纹，因此删除“未列入规则就绝不调用”的错误断言，保留 own-bits 与 synthetic 路径门控检查。

本轮候选验证和剩余实机/性能证据见[整合报告](community-main-4ec3d53-2026-12-10.zh-CN.md)。本轮不提交、不推送；用户并行的输入、启动、打包、性能采样等改动保留。
