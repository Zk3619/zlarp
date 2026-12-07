# 社区 PR 评估清单更新（2026-12-07）

本次固定快照采集完成于 **2026-12-07 04:07:41 北京时间**。唯一权威代码仓库为 `E:/Sources/gta6/larp/zlarp`，本地提交 `c7ad72a1dbf1b954d3b0e7625dc61032721bb59d`，已兼容整合的社区来源止于 `0890fd3009923a129944a3ae8eff21adc47c72c7`。

上述 04:07 PR API 快照是清单采集阶段，随后本轮已将社区 main 固定至 `56e8ad0` 并进行兼容整合。来源、73 个源码路径、完整历史差异与验证见 [新一轮整合记录](community-main-56e8ad0-2026-12-07.md) 和 [逐路径清单](community-main-56e8ad0-decisions.json)。并行源码及用户明确排除的启动/打包工作保留，不纳入本轮源码提交。API 计数未在整合阶段重新采集，不将旧快照声称为当前 GitHub 状态。

## 数量与来源

- 本次公开 API 返回 611 个 PR：374 个开启、131 个已合并、106 个关闭未合并。
- 相比上一版 205 个开启项：新增 210，head 更新 80，head 未变 84；原列表中 38 项确认关闭，其中 11 项已合并、27 项关闭未合并。
- 原列表 #608、#615、#623 未出现在分页中，单项 API 也返回 404；更早历史项 #552 同样返回 404。四项均保留为“状态待确认”，不能推断已合并或删除。
- 合并三次历史评估后，完整目录共 **615 项**。开启项均保存 API 固定 head、比较 base、路径、完整 binary patch 和 SHA-256；80 项更新另存新旧 head 的完整树差异，不能将 rebase 全部算作新增功能。
- GitHub 分页并非原子快照，采集时间窗与 Git/API 身份见本地 `metadata.json`。GitHub 的合并状态与 zlarp 的功能覆盖独立记录。

本地交互报告位于仓库同级目录：[打开清单](../../pr-refresh-2026-12-07/index.html)、[完整逐项报告](../../pr-refresh-2026-12-07/评估报告.md)、[结构化数据](../../pr-refresh-2026-12-07/evaluation.json)、[采集元数据](../../pr-refresh-2026-12-07/metadata.json)。这些是本机审阅附件，不随本仓库发行；本文件及下列已提交兼容记录提供仓库内可追溯摘要。

## 五项历史延期结论更新

以下实现已存在于固定本地提交中，不再笼统列为“仍延期”。完整设计与测试边界见 [历史兼容整合](historical-compatibility-2026-12-07.md)。

- [#826](https://github.com/gamingwithhomie/larp/pull/826) ownerless FIFO/规范化：已有有界 RAM 与不复用磁盘行，旧软件 ID 不因 RAM 淘汰变成空视图。仅清除已知非活跃 union 字段。磁盘增长、I/O 与故障恢复仍开放；COM 身份去重不是覆盖证据。
- [#1109](https://github.com/gamingwithhomie/larp/pull/1109) 菜单编译优先级对应部分已有适配；更广的 burst workers 也已按本地 Condvar、RAM/commit 门槛、退场/重启与 Wine 栈策略实现。没有照搬社区线程数量，真实驱动峰值仍待测。不能以此宣称 #1109 是整个 burst 方案的来源。
- [#824](https://github.com/gamingwithhomie/larp/pull/824) 性能预设：已实现逐键备份事务、环境锁及手动/外部修改冲突检测；保存成功后应用。与外部编辑器之间最终 rename 的短窗口仍无跨进程内容 CAS。
- [#464](https://github.com/gamingwithhomie/larp/pull/464) RT barrier：仅在明确拥有资源的 AS 预处理边界缩小同步，保留其他全局顺序。PR 中 async sweep 等额外改动未因此算作覆盖；GPU 别名/池化压力验证仍开放。
- [#508](https://github.com/gamingwithhomie/larp/pull/508) 5120×1440/UI pool：已有构建哈希、原指令、code cave 和预算边界检查，未知构建拒绝。游戏画面、HUD 与标题布局仍待实机验收。

## 已提交的后续兼容适配

[社区 0890fd3 整合记录](community-main-0890fd3-2026-12-07.md) 与 [逐路径处置清单](community-main-0890fd3-decisions.json) 是下列功能覆盖的证据，均按功能子集记录，不声称完整 PR 分支等价：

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

上轮 `568 passed / 24 ignored / 0 failed`、release 与 diagnostics 检查对应当时实际组合工作树，见 [验证记录](community-main-0890fd3-2026-12-07.md)。它们不覆盖新社区 PR、后来并行修改或完整 PR 分支；ignored GPU 用例不算通过。实际 GPU、OTA DLL、手柄、长时内存、RT 别名及 5120 HUD 仍未验收。

后续 `56e8ad0` 独立源码候选：全目标检查、diagnostics 检查和 release 构建通过，测试 **658 passed / 30 ignored / 0 failed**。实际组合工作树为 682 passed / 30 ignored / 0 failed，两种范围分别记录，后者不能替代独立提交证明。详见 [本轮验证记录](community-main-56e8ad0-2026-12-07.md)。

本次 `ce2f5a9` 后的缺口补齐采用单独源码候选验证，不包含并行启动/打包/分辨率工作；最终结果见 [完成记录](compatibility-completion-2026-12-07.md)。本页 04:07 PR API 计数及审阅深度分类仍为原快照，不因功能补齐变成重新查询或全分支验收。

## 社区 main 6ef5191 性能整合复核

已拉取并适配 56e8ad0 → 6ef5191 的 29 个提交、47 个路径。#1549 保留本地 bounded backfill 防饥饿；#1640 quad 异步/常驻接入本地 commit guard；#1585 音频、#1436 3D 纹理、#1769 着色器分析、#1679 替换键、#1629 默认关闭的等待轮询，以及提交/回收热路径已适配。TAA 撤销自动关闭，九语言描述同步。详情和完整历史差异见 [本轮报告](community-main-6ef5191-2026-12-07.md) 与 [逐路径清单](community-main-6ef5191-decisions.json)。

此节记录固定 main 来源的功能适配；未重新获取 GitHub open PR 清单，不把此前 PR inventory 的采集时间或分支合并状态冒充本轮实时状态。实际游戏和硬件验收仍开放。

## 社区 main eb85fe3 新一轮兼容整合

社区由 6ef5191 前进到 eb85fe3：63 提交、63 路径。描述符锁/槽位释放、heap 缓存析构、对象空表快路径、shader cache miss 合并、NVIDIA 采样器顺序、XAsync 终止/结果竞争、输入及诊断已按本地模型适配；复杂面板保持 RAM 与 Commit 分行。部分采样器预热失败额外使用本次运行缓存键。俄语缺本地键而延期，社区 BAT/治理不覆盖本地。历史延期实现继续逐路径保留复核。

独立候选 772 passed / 32 ignored；本地组合树 814 passed / 36 ignored；两者 diagnostics 检查和 Release 通过。独立打包通过，本地并行打包因 window_topmost 未被启动脚本接受而失败，排除文件原样保留。详见[本轮报告](community-main-eb85fe3-2026-12-07.md)及[全历史差异清单](community-main-eb85fe3-decisions.json)。此前 PR API 快照不是本轮实时状态。

## v1.2.3 完整性更正

上述俄语延期、Polish 未接入及启动打包失败是当时状态，已被[完整性复核与遗漏补齐](community-v1.2.3-coverage-2026-12-07.md)更新。此前不能据此声称完整整合；本轮补齐十语言 catalog、英文复制的控制/预设说明、实际启动入口路径兼容与外置 MFG 查找，并修复打包失败。源码/独立候选/实际组合树和硬件验收范围见新记录。PR API 数量仍是原快照，未重采集。
